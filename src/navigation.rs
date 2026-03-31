use bevy::prelude::*;
use bevy_northstar::prelude::*;
use game_types::{LookDirection, MoveSpeed};

use crate::{
    animals::Animal,
    buildings::{
        AssignedBarracks, BarracksTraining, Building, BuildingFootprint, BuildingUpgrade,
        CastleCore, ConstructionSite, HouseResidence, MonasteryResidence, StationedAt,
        TowerWatchpost,
    },
    gold::GoldNode,
    inventory::{Inventory, ItemKind},
    map::{TileKind, TileMap, cell_center_local, world_pos_to_cell},
    npcs::{
        MapCell, Npc, NpcKind, NpcMotion, NpcMotionGoal, ResidentOf, Sleep,
        NPC_ARCHER_LOW_AMMO_THRESHOLD,
    },
    resources::{
        FactionDiplomacy, FactionDiplomacyStatus, FactionPower, Player, PlayerId,
        effective_ai_status_between, faction_raid_aggression_between,
    },
    rocks::Rock,
};
use sheep::MoverOccupancy;

const NAV_CHUNK_SIZE: u32 = 8;
const NPC_HOME_STEP_MIN_SECS: f32 = 0.18;
const NPC_RAID_STEP_MIN_SECS: f32 = 0.16;
const NPC_SLEEP_EXHAUSTED_THRESHOLD: f32 = 10.0;
const ARCHER_ALERT_RANGE_CELLS: f32 = 9.0;
const ARCHER_RETREAT_RANGE_CELLS: f32 = 2.25;
const ARCHER_HOLD_RANGE_MIN_CELLS: f32 = 2.8;
const ARCHER_HOLD_RANGE_MAX_CELLS: f32 = 4.9;
const ARCHER_SUPPORT_RADIUS_CELLS: f32 = 5.0;
const LANCER_ALERT_RANGE_CELLS: f32 = 10.0;
const LANCER_ARCHER_COVER_RADIUS_CELLS: f32 = 6.0;

#[derive(Component)]
pub struct MainNavigationGrid;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct NpcNavTarget {
    pub cell: IVec2,
    pub goal: NpcMotionGoal,
}

pub fn setup_navigation_grid(mut commands: Commands, tilemap: Res<TileMap>) {
    let settings = GridSettingsBuilder::new_2d(tilemap.width, tilemap.height)
        .chunk_size(NAV_CHUNK_SIZE)
        .build();
    let mut grid = CardinalGrid::new(&settings);

    apply_static_nav(&mut grid, &tilemap);
    grid.build();
    commands.spawn((Name::new("NorthstarGrid"), MainNavigationGrid, grid));
}

pub fn rebuild_navigation_grid(
    tilemap: Res<TileMap>,
    grid: Single<&mut CardinalGrid, With<MainNavigationGrid>>,
    buildings: Query<
        &BuildingFootprint,
        (
            With<Building>,
            Without<BuildingUpgrade>,
            Without<ConstructionSite>,
        ),
    >,
    construction_sites: Query<&BuildingFootprint, With<ConstructionSite>>,
    rocks: Query<&Transform, With<Rock>>,
    gold: Query<&Transform, With<GoldNode>>,
    changed_buildings: Query<
        (),
        (
            With<Building>,
            Without<BuildingUpgrade>,
            Or<(
                Added<Building>,
                Added<BuildingFootprint>,
                Changed<BuildingFootprint>,
            )>,
        ),
    >,
    changed_sites: Query<
        (),
        (
            With<ConstructionSite>,
            Or<(
                Added<ConstructionSite>,
                Added<BuildingFootprint>,
                Changed<BuildingFootprint>,
            )>,
        ),
    >,
    changed_rocks: Query<(), (With<Rock>, Added<Rock>)>,
    changed_gold: Query<(), (With<GoldNode>, Added<GoldNode>)>,
    mut removed_buildings: RemovedComponents<Building>,
    mut removed_sites: RemovedComponents<ConstructionSite>,
    mut removed_rocks: RemovedComponents<Rock>,
    mut removed_gold: RemovedComponents<GoldNode>,
) {
    let dirty = !changed_buildings.is_empty()
        || !changed_sites.is_empty()
        || !changed_rocks.is_empty()
        || !changed_gold.is_empty()
        || removed_buildings.read().next().is_some()
        || removed_sites.read().next().is_some()
        || removed_rocks.read().next().is_some()
        || removed_gold.read().next().is_some();
    if !dirty {
        return;
    }

    let mut grid = grid.into_inner();
    apply_static_nav(&mut grid, &tilemap);
    apply_footprint_blocks(&mut grid, &buildings);
    apply_footprint_blocks(&mut grid, &construction_sites);
    apply_transform_blocks(&mut grid, &rocks);
    apply_transform_blocks(&mut grid, &gold);
    grid.build();
}

fn apply_static_nav(grid: &mut CardinalGrid, tilemap: &TileMap) {
    for y in 0..tilemap.height as i32 {
        for x in 0..tilemap.width as i32 {
            let cell = IVec2::new(x, y);
            let nav = match tilemap.get(cell) {
                Some(TileKind::Water) | None => Nav::Impassable,
                Some(TileKind::Grass | TileKind::Sand | TileKind::Shore | TileKind::Mountains) => {
                    Nav::Passable(1)
                }
            };
            grid.set_nav(UVec3::new(x as u32, y as u32, 0), nav);
        }
    }
}

fn apply_footprint_blocks<F>(grid: &mut CardinalGrid, footprints: &Query<&BuildingFootprint, F>)
where
    F: bevy::ecs::query::QueryFilter,
{
    for footprint in footprints.iter() {
        for cell in footprint.cells() {
            if cell.x < 0 || cell.y < 0 {
                continue;
            }
            grid.set_nav(UVec3::new(cell.x as u32, cell.y as u32, 0), Nav::Impassable);
        }
    }
}

fn apply_transform_blocks<F>(grid: &mut CardinalGrid, transforms: &Query<&Transform, F>)
where
    F: bevy::ecs::query::QueryFilter,
{
    for tf in transforms.iter() {
        if let Some(cell) = world_pos_to_cell(tf.translation.truncate()) {
            grid.set_nav(UVec3::new(cell.x as u32, cell.y as u32, 0), Nav::Impassable);
        }
    }
}

pub fn sync_npc_navigation_agents(
    mut commands: Commands,
    q: Query<(Entity, &MapCell), (With<Npc>, Added<Npc>)>,
) {
    for (entity, cell) in &q {
        commands.entity(entity).insert((
            AgentPos(UVec3::new(cell.0.x as u32, cell.0.y as u32, 0)),
            Blocking,
        ));
    }
}

pub fn sync_sheep_navigation_agents(
    mut commands: Commands,
    q: Query<(Entity, &sheep::SheepGridCell), (With<sheep::Sheep>, Added<sheep::Sheep>)>,
) {
    for (entity, cell) in &q {
        commands.entity(entity).insert((
            AgentPos(UVec3::new(cell.0.x as u32, cell.0.y as u32, 0)),
            Blocking,
        ));
    }
}

pub fn sync_npc_sleep_navigation_targets(
    mut commands: Commands,
    houses: Query<
        &BuildingFootprint,
        (
            With<Building>,
            Or<(With<HouseResidence>, With<MonasteryResidence>)>,
            Without<BuildingUpgrade>,
        ),
    >,
    q: Query<
        (
            Entity,
            &MapCell,
            &Sleep,
            Option<&ResidentOf>,
            Option<&NpcNavTarget>,
        ),
        With<Npc>,
    >,
) {
    for (entity, cell, sleep, resident_of, nav_target) in &q {
        if sleep.rest <= NPC_SLEEP_EXHAUSTED_THRESHOLD {
            if matches!(nav_target, Some(target) if target.goal == NpcMotionGoal::SleepHome) {
                commands
                    .entity(entity)
                    .remove::<NpcNavTarget>()
                    .remove::<Pathfind>()
                    .remove::<NextPos>();
            }
            continue;
        }

        let Some(footprint) = resident_of.and_then(|resident| houses.get(resident.0).ok()) else {
            if matches!(nav_target, Some(target) if target.goal == NpcMotionGoal::SleepHome) {
                commands
                    .entity(entity)
                    .remove::<NpcNavTarget>()
                    .remove::<Pathfind>()
                    .remove::<NextPos>();
            }
            continue;
        };

        if !sleep.sleeping || footprint.cells().any(|occupied| occupied == cell.0) {
            if matches!(nav_target, Some(target) if target.goal == NpcMotionGoal::SleepHome) {
                commands
                    .entity(entity)
                    .remove::<NpcNavTarget>()
                    .remove::<Pathfind>()
                    .remove::<NextPos>();
            }
            continue;
        }

        let target_cell = nearest_footprint_cell(footprint, cell.0);
        if nav_target.is_none_or(|target| {
            target.goal != NpcMotionGoal::SleepHome || target.cell != target_cell
        }) {
            commands.entity(entity).insert(NpcNavTarget {
                cell: target_cell,
                goal: NpcMotionGoal::SleepHome,
            });
        }
    }
}

pub fn sync_npc_raid_navigation_targets(
    mut commands: Commands,
    faction_diplomacy: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: Query<(&PlayerId, &FactionPower), With<Player>>,
    mut npcs: ParamSet<(
        Query<
            (
                Entity,
                &PlayerId,
                &MapCell,
                &Sleep,
                Option<&NpcNavTarget>,
                Option<&NpcMotion>,
            ),
            With<Npc>,
        >,
        Query<(Entity, &PlayerId, &MapCell), With<Npc>>,
    )>,
    hostile_buildings: Query<
        (&PlayerId, &BuildingFootprint),
        (With<Building>, Without<BuildingUpgrade>),
    >,
) {
    let raid_target_npcs = npcs
        .p1()
        .iter()
        .map(|(entity, owner, cell)| (entity, *owner, cell.0))
        .collect::<Vec<_>>();

    for (entity, owner, cell, sleep, nav_target, motion) in &mut npcs.p0() {
        if sleep.sleeping {
            if matches!(nav_target, Some(target) if target.goal == NpcMotionGoal::Raid) {
                commands
                    .entity(entity)
                    .remove::<NpcNavTarget>()
                    .remove::<Pathfind>()
                    .remove::<NextPos>();
            }
            continue;
        }
        if motion.is_some_and(|motion| motion.goal == NpcMotionGoal::SleepHome) {
            continue;
        }

        let mut target_cell = None;
        let mut best_score = i32::MAX;

        for (target_entity, target_owner, target_npc_cell) in &raid_target_npcs {
            if *target_entity == entity {
                continue;
            }
            if faction_raid_aggression_between(
                *owner,
                *target_owner,
                &faction_diplomacy,
                &faction_power,
            ) < 0.42
            {
                continue;
            }
            if !matches!(
                effective_ai_status_between(
                    *owner,
                    *target_owner,
                    &faction_diplomacy,
                    &faction_power,
                ),
                FactionDiplomacyStatus::Enemy
            ) {
                continue;
            }

            let delta = *target_npc_cell - cell.0;
            let score = delta.x.abs() + delta.y.abs();
            if score < best_score {
                best_score = score;
                target_cell = Some(*target_npc_cell);
            }
        }

        for (target_owner, footprint) in &hostile_buildings {
            if faction_raid_aggression_between(
                *owner,
                *target_owner,
                &faction_diplomacy,
                &faction_power,
            ) < 0.42
            {
                continue;
            }
            if !matches!(
                effective_ai_status_between(
                    *owner,
                    *target_owner,
                    &faction_diplomacy,
                    &faction_power,
                ),
                FactionDiplomacyStatus::Enemy
            ) {
                continue;
            }

            let raid_cell = nearest_footprint_cell(footprint, cell.0);
            let delta = raid_cell - cell.0;
            let score = delta.x.abs() + delta.y.abs() - 1;
            if score < best_score {
                best_score = score;
                target_cell = Some(raid_cell);
            }
        }

        let Some(target_cell) = target_cell else {
            if matches!(nav_target, Some(target) if target.goal == NpcMotionGoal::Raid) {
                commands
                    .entity(entity)
                    .remove::<NpcNavTarget>()
                    .remove::<Pathfind>()
                    .remove::<NextPos>();
            }
            continue;
        };

        let delta = target_cell - cell.0;
        if delta.x.abs() <= 1 && delta.y.abs() <= 1 {
            if matches!(nav_target, Some(target) if target.goal == NpcMotionGoal::Raid) {
                commands
                    .entity(entity)
                    .remove::<NpcNavTarget>()
                    .remove::<Pathfind>()
                    .remove::<NextPos>();
            }
            continue;
        }

        if nav_target
            .is_none_or(|target| target.goal != NpcMotionGoal::Raid || target.cell != target_cell)
        {
            commands.entity(entity).insert(NpcNavTarget {
                cell: target_cell,
                goal: NpcMotionGoal::Raid,
            });
        }
    }
}

pub fn sync_archer_tactical_navigation_targets(
    mut commands: Commands,
    tilemap: Res<TileMap>,
    occupancy: Res<MoverOccupancy>,
    faction_diplomacy: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: Query<(&PlayerId, &FactionPower), With<Player>>,
    archers: Query<
        (
            Entity,
            &PlayerId,
            &MapCell,
            &Sleep,
            &Inventory,
            Option<&StationedAt>,
            Option<&NpcNavTarget>,
            Option<&NpcMotion>,
            &NpcKind,
        ),
        With<Npc>,
    >,
    allied_npcs: Query<(Entity, &PlayerId, &MapCell, &NpcKind, &Sleep), With<Npc>>,
    hostile_npcs: Query<(Entity, &PlayerId, &MapCell), With<Npc>>,
    hostile_buildings: Query<(&PlayerId, &BuildingFootprint), (With<Building>, Without<BuildingUpgrade>)>,
    towers: Query<(Entity, &PlayerId, &BuildingFootprint), (With<Building>, With<TowerWatchpost>, Without<BuildingUpgrade>)>,
    castles: Query<(&PlayerId, &BuildingFootprint), (With<Building>, With<CastleCore>, Without<BuildingUpgrade>)>,
    animals_q: Query<
        (Entity, Option<&sheep::SheepGridCell>, &Transform),
        (With<Animal>, Without<Npc>),
    >,
) {
    for (entity, owner, cell, sleep, inventory, stationed_at, nav_target, motion, kind) in &archers {
        if !matches!(kind, NpcKind::Archer) {
            continue;
        }
        if sleep.sleeping {
            clear_tactical_navigation(&mut commands, entity, nav_target);
            continue;
        }
        if motion.is_some_and(|motion| motion.goal == NpcMotionGoal::SleepHome) {
            continue;
        }

        let low_ammo = inventory.count(ItemKind::Arrow) <= NPC_ARCHER_LOW_AMMO_THRESHOLD;
        let nearest_enemy = nearest_archer_enemy_cell(
            *owner,
            cell.0,
            &hostile_npcs,
            &hostile_buildings,
            &animals_q,
            &faction_diplomacy,
            &faction_power,
        );

        let assigned_tower_cell = stationed_at.and_then(|stationed| {
            towers
                .get(stationed.0)
                .ok()
                .filter(|(_, tower_owner, _)| *tower_owner == owner)
                .map(|(_, _, footprint)| nearest_footprint_cell(footprint, cell.0))
        });

        let desired_target = if low_ammo {
            assigned_tower_cell
                .or_else(|| nearest_owned_footprint_cell(*owner, cell.0, &castles))
                .or_else(|| {
                    towers
                        .iter()
                        .filter(|(_, tower_owner, _)| **tower_owner == *owner)
                        .map(|(_, _, footprint)| nearest_footprint_cell(footprint, cell.0))
                        .min_by_key(|tower_cell| {
                            let delta = *tower_cell - cell.0;
                            delta.x.abs() + delta.y.abs()
                        })
                })
        } else if let Some((enemy_cell, enemy_dist)) = nearest_enemy {
            if assigned_tower_cell.is_some() && enemy_dist <= ARCHER_ALERT_RANGE_CELLS {
                assigned_tower_cell
            } else if enemy_dist <= ARCHER_RETREAT_RANGE_CELLS {
                choose_archer_retreat_cell(&tilemap, &occupancy, cell.0, enemy_cell)
                    .or_else(|| choose_archer_support_cell(&tilemap, &occupancy, *owner, cell.0, enemy_cell, &allied_npcs))
            } else if enemy_dist >= ARCHER_HOLD_RANGE_MIN_CELLS && enemy_dist <= ARCHER_HOLD_RANGE_MAX_CELLS {
                None
            } else {
                choose_archer_support_cell(&tilemap, &occupancy, *owner, cell.0, enemy_cell, &allied_npcs)
                    .or(assigned_tower_cell)
            }
        } else if low_ammo {
            assigned_tower_cell
        } else {
            assigned_tower_cell.filter(|target| *target != cell.0)
        };

        match desired_target {
            Some(target_cell) if target_cell != cell.0 => {
                if nav_target.is_none_or(|target| {
                    target.goal != NpcMotionGoal::Tactical || target.cell != target_cell
                }) {
                    commands.entity(entity).insert(NpcNavTarget {
                        cell: target_cell,
                        goal: NpcMotionGoal::Tactical,
                    });
                }
            }
            _ => {
                if nearest_enemy.is_some()
                    || low_ammo
                    || matches!(nav_target, Some(target) if target.goal == NpcMotionGoal::Tactical)
                {
                    commands
                        .entity(entity)
                        .remove::<NpcNavTarget>()
                        .remove::<Pathfind>()
                        .remove::<NextPos>();
                }
            }
        }
    }
}

pub fn sync_lancer_tactical_navigation_targets(
    mut commands: Commands,
    tilemap: Res<TileMap>,
    occupancy: Res<MoverOccupancy>,
    faction_diplomacy: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: Query<(&PlayerId, &FactionPower), With<Player>>,
    lancers: Query<
        (
            Entity,
            &PlayerId,
            &MapCell,
            &Sleep,
            Option<&AssignedBarracks>,
            Option<&NpcNavTarget>,
            Option<&NpcMotion>,
            &NpcKind,
        ),
        With<Npc>,
    >,
    barracks_q: Query<
        (Entity, &PlayerId, &BuildingFootprint),
        (With<Building>, With<BarracksTraining>, Without<BuildingUpgrade>),
    >,
    allied_npcs: Query<(Entity, &PlayerId, &MapCell, &NpcKind, &Sleep), With<Npc>>,
    hostile_npcs: Query<(Entity, &PlayerId, &MapCell), With<Npc>>,
    hostile_buildings: Query<
        (&PlayerId, &BuildingFootprint),
        (With<Building>, Without<BuildingUpgrade>),
    >,
    animals_q: Query<
        (Entity, Option<&sheep::SheepGridCell>, &Transform),
        (With<Animal>, Without<Npc>),
    >,
) {
    for (entity, owner, cell, sleep, assigned_barracks, nav_target, motion, kind) in &lancers {
        if !matches!(kind, NpcKind::Lancer | NpcKind::Warrior) {
            continue;
        }
        if sleep.sleeping {
            clear_tactical_navigation(&mut commands, entity, nav_target);
            continue;
        }
        if motion.is_some_and(|motion| motion.goal == NpcMotionGoal::SleepHome) {
            continue;
        }

        let barracks_cell = assigned_barracks.and_then(|assigned| {
            barracks_q
                .get(assigned.0)
                .ok()
                .filter(|(_, barracks_owner, _)| *barracks_owner == owner)
                .map(|(_, _, footprint)| nearest_footprint_cell(footprint, cell.0))
        });

        let archer_enemy = threatening_enemy_near_archer(
            *owner,
            cell.0,
            &allied_npcs,
            &hostile_npcs,
            &hostile_buildings,
            &animals_q,
            &faction_diplomacy,
            &faction_power,
        );
        let nearest_enemy = nearest_archer_enemy_cell(
            *owner,
            cell.0,
            &hostile_npcs,
            &hostile_buildings,
            &animals_q,
            &faction_diplomacy,
            &faction_power,
        );

        let desired_target = if let Some((enemy_cell, enemy_dist)) = archer_enemy {
            if enemy_dist <= LANCER_ALERT_RANGE_CELLS {
                choose_lancer_engage_cell(&tilemap, &occupancy, cell.0, enemy_cell)
            } else {
                barracks_cell
            }
        } else if let Some((enemy_cell, enemy_dist)) = nearest_enemy {
            if enemy_dist <= LANCER_ALERT_RANGE_CELLS {
                choose_lancer_engage_cell(&tilemap, &occupancy, cell.0, enemy_cell)
            } else {
                barracks_cell
            }
        } else {
            barracks_cell.filter(|target| *target != cell.0)
        };

        match desired_target {
            Some(target_cell) if target_cell != cell.0 => {
                if nav_target.is_none_or(|target| {
                    target.goal != NpcMotionGoal::Tactical || target.cell != target_cell
                }) {
                    commands.entity(entity).insert(NpcNavTarget {
                        cell: target_cell,
                        goal: NpcMotionGoal::Tactical,
                    });
                }
            }
            _ => clear_tactical_navigation(&mut commands, entity, nav_target),
        }
    }
}

pub fn request_npc_paths(
    mut commands: Commands,
    q: Query<
        (
            Entity,
            &MapCell,
            &NpcNavTarget,
            Option<&NpcMotion>,
            Option<&Pathfind>,
        ),
        With<Npc>,
    >,
) {
    for (entity, cell, target, motion, pathfind) in &q {
        if motion.is_some() || cell.0 == target.cell {
            continue;
        }
        let desired = UVec3::new(target.cell.x as u32, target.cell.y as u32, 0);
        if pathfind.is_some_and(|pathfind| pathfind.goal == desired) {
            continue;
        }
        commands.entity(entity).insert(Pathfind::new(desired));
    }
}

pub fn advance_npc_motion(
    mut commands: Commands,
    time: Res<Time>,
    mut npcs: Query<
        (
            Entity,
            &mut MapCell,
            &mut Transform,
            &mut AgentPos,
            &mut NpcMotion,
        ),
        With<Npc>,
    >,
) {
    for (entity, mut cell, mut tf, mut agent_pos, mut motion) in &mut npcs {
        motion.timer.tick(time.delta());
        let duration = motion.timer.duration().as_secs_f32().max(f32::EPSILON);
        let t = (motion.timer.elapsed_secs() / duration).clamp(0.0, 1.0);
        let eased = t * t * (3.0 - 2.0 * t);
        let pos = motion.start.lerp(motion.end, eased);
        tf.translation.x = pos.x;
        tf.translation.y = pos.y;

        if motion.timer.just_finished() {
            cell.0 = motion.target_cell;
            agent_pos.0 = UVec3::new(cell.0.x as u32, cell.0.y as u32, 0);
            tf.translation.x = motion.end.x;
            tf.translation.y = motion.end.y;
            commands.entity(entity).remove::<NpcMotion>();
        }
    }
}

pub fn apply_npc_next_pos(
    mut commands: Commands,
    mut occupancy: ResMut<MoverOccupancy>,
    mut q: Query<
        (
            Entity,
            &MoveSpeed,
            &MapCell,
            &mut LookDirection,
            &NextPos,
            &NpcNavTarget,
        ),
        (With<Npc>, Without<NpcMotion>),
    >,
) {
    for (entity, move_speed, cell, mut look, next_pos, target) in &mut q {
        let next = IVec2::new(next_pos.0.x as i32, next_pos.0.y as i32);
        if next == cell.0 {
            commands
                .entity(entity)
                .remove::<NextPos>()
                .remove::<Pathfind>();
            continue;
        }
        if !occupancy.move_occupant(cell.0, next) {
            commands
                .entity(entity)
                .remove::<NextPos>()
                .remove::<Pathfind>();
            continue;
        }

        let start = cell_center_local(cell.0);
        let end = cell_center_local(next);
        let direction = (end - start).normalize_or_zero();
        if direction.length_squared() > 0.0001 {
            look.value = direction;
        }
        let distance = start.distance(end).max(1.0);
        let min_step = match target.goal {
            NpcMotionGoal::SleepHome => NPC_HOME_STEP_MIN_SECS,
            NpcMotionGoal::Raid | NpcMotionGoal::Tactical => NPC_RAID_STEP_MIN_SECS,
        };
        commands.entity(entity).insert(NpcMotion {
            start,
            end,
            target_cell: next,
            timer: Timer::from_seconds(
                (distance / move_speed.units_per_sec).max(min_step),
                TimerMode::Once,
            ),
            goal: target.goal,
        });
        commands
            .entity(entity)
            .remove::<NextPos>()
            .remove::<Pathfind>();
    }
}

fn clear_tactical_navigation(
    commands: &mut Commands,
    entity: Entity,
    nav_target: Option<&NpcNavTarget>,
) {
    if matches!(nav_target, Some(target) if target.goal == NpcMotionGoal::Tactical) {
        commands
            .entity(entity)
            .remove::<NpcNavTarget>()
            .remove::<Pathfind>()
            .remove::<NextPos>();
    }
}

fn nearest_owned_footprint_cell<F>(
    owner: PlayerId,
    from: IVec2,
    q: &Query<(&PlayerId, &BuildingFootprint), F>,
) -> Option<IVec2>
where
    F: bevy::ecs::query::QueryFilter,
{
    q.iter()
        .filter(|(building_owner, _)| **building_owner == owner)
        .map(|(_, footprint)| nearest_footprint_cell(footprint, from))
        .min_by_key(|cell| {
            let delta = *cell - from;
            delta.x.abs() + delta.y.abs()
        })
}

fn nearest_archer_enemy_cell(
    owner: PlayerId,
    from: IVec2,
    hostile_npcs: &Query<(Entity, &PlayerId, &MapCell), With<Npc>>,
    hostile_buildings: &Query<(&PlayerId, &BuildingFootprint), (With<Building>, Without<BuildingUpgrade>)>,
    animals_q: &Query<
        (Entity, Option<&sheep::SheepGridCell>, &Transform),
        (With<Animal>, Without<Npc>),
    >,
    faction_diplomacy: &Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: &Query<(&PlayerId, &FactionPower), With<Player>>,
) -> Option<(IVec2, f32)> {
    let mut best: Option<(IVec2, f32)> = None;

    for (_, target_owner, target_cell) in hostile_npcs {
        if *target_owner == owner {
            continue;
        }
        if !matches!(
            effective_ai_status_between(owner, *target_owner, faction_diplomacy, faction_power),
            FactionDiplomacyStatus::Enemy
        ) {
            continue;
        }
        let dist = (target_cell.0 - from).as_vec2().length();
        if best.is_none_or(|(_, best_dist)| dist < best_dist) {
            best = Some((target_cell.0, dist));
        }
    }

    for (target_owner, footprint) in hostile_buildings {
        if !matches!(
            effective_ai_status_between(owner, *target_owner, faction_diplomacy, faction_power),
            FactionDiplomacyStatus::Enemy
        ) {
            continue;
        }
        let target_cell = nearest_footprint_cell(footprint, from);
        let dist = (target_cell - from).as_vec2().length();
        if best.is_none_or(|(_, best_dist)| dist < best_dist) {
            best = Some((target_cell, dist));
        }
    }

    for (_, sheep_cell, tf) in animals_q {
        if let Some(target_cell) = sheep_cell
            .map(|cell| cell.0)
            .or_else(|| world_pos_to_cell(tf.translation.truncate()))
        {
            let dist = (target_cell - from).as_vec2().length();
            if best.is_none_or(|(_, best_dist)| dist < best_dist) {
                best = Some((target_cell, dist));
            }
        }
    }

    best
}

fn choose_archer_retreat_cell(
    tilemap: &TileMap,
    occupancy: &MoverOccupancy,
    from: IVec2,
    enemy: IVec2,
) -> Option<IVec2> {
    let mut best = None;
    let away = (from - enemy).as_vec2();
    for candidate in tactical_neighbors(from) {
        if !is_walkable_tactical_cell(tilemap, occupancy, from, candidate) {
            continue;
        }
        let candidate_dir = (candidate - from).as_vec2();
        let enemy_dist = (candidate - enemy).as_vec2().length_squared();
        let away_dot = candidate_dir.normalize_or_zero().dot(away.normalize_or_zero());
        let score = enemy_dist + away_dot * 10.0;
        if best.is_none_or(|(_, best_score): (IVec2, f32)| score > best_score) {
            best = Some((candidate, score));
        }
    }
    best.map(|(cell, _)| cell)
}

fn choose_archer_support_cell(
    tilemap: &TileMap,
    occupancy: &MoverOccupancy,
    owner: PlayerId,
    from: IVec2,
    enemy: IVec2,
    allied_npcs: &Query<(Entity, &PlayerId, &MapCell, &NpcKind, &Sleep), With<Npc>>,
) -> Option<IVec2> {
    let mut best = None;
    let self_enemy_dist = (enemy - from).as_vec2().length();

    for (_, ally_owner, ally_cell, ally_kind, sleep) in allied_npcs {
        if *ally_owner != owner || sleep.sleeping || matches!(ally_kind, NpcKind::Archer) {
            continue;
        }

        let ally_enemy_dist = (enemy - ally_cell.0).as_vec2().length();
        if ally_enemy_dist > self_enemy_dist || (ally_cell.0 - from).as_vec2().length() > ARCHER_SUPPORT_RADIUS_CELLS {
            continue;
        }

        let fallback = ally_cell.0;
        let dir_away = (ally_cell.0 - enemy).clamp(IVec2::NEG_ONE, IVec2::ONE);
        let preferred = if dir_away == IVec2::ZERO {
            fallback
        } else {
            ally_cell.0 + dir_away
        };

        let candidate = if is_walkable_tactical_cell(tilemap, occupancy, from, preferred) {
            preferred
        } else if is_walkable_tactical_cell(tilemap, occupancy, from, fallback) {
            fallback
        } else {
            continue;
        };

        let score = (candidate - enemy).as_vec2().length_squared();
        if best.is_none_or(|(_, best_score): (IVec2, f32)| score < best_score) {
            best = Some((candidate, score));
        }
    }

    best.map(|(cell, _)| cell)
}

fn threatening_enemy_near_archer(
    owner: PlayerId,
    from: IVec2,
    allied_npcs: &Query<(Entity, &PlayerId, &MapCell, &NpcKind, &Sleep), With<Npc>>,
    hostile_npcs: &Query<(Entity, &PlayerId, &MapCell), With<Npc>>,
    hostile_buildings: &Query<(&PlayerId, &BuildingFootprint), (With<Building>, Without<BuildingUpgrade>)>,
    animals_q: &Query<
        (Entity, Option<&sheep::SheepGridCell>, &Transform),
        (With<Animal>, Without<Npc>),
    >,
    faction_diplomacy: &Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: &Query<(&PlayerId, &FactionPower), With<Player>>,
) -> Option<(IVec2, f32)> {
    let mut best = None;
    for (_, ally_owner, ally_cell, ally_kind, sleep) in allied_npcs {
        if *ally_owner != owner || sleep.sleeping || !matches!(ally_kind, NpcKind::Archer) {
            continue;
        }
        if (ally_cell.0 - from).as_vec2().length() > LANCER_ARCHER_COVER_RADIUS_CELLS {
            continue;
        }
        if let Some((enemy_cell, _)) = nearest_archer_enemy_cell(
            owner,
            ally_cell.0,
            hostile_npcs,
            hostile_buildings,
            animals_q,
            faction_diplomacy,
            faction_power,
        ) {
            let dist = (enemy_cell - from).as_vec2().length();
            if best.is_none_or(|(_, best_dist)| dist < best_dist) {
                best = Some((enemy_cell, dist));
            }
        }
    }
    best
}

fn choose_lancer_engage_cell(
    tilemap: &TileMap,
    occupancy: &MoverOccupancy,
    from: IVec2,
    enemy: IVec2,
) -> Option<IVec2> {
    if (enemy - from).as_vec2().length() <= 1.25 {
        return None;
    }
    tactical_neighbors(enemy)
        .into_iter()
        .filter(|candidate| is_walkable_tactical_cell(tilemap, occupancy, from, *candidate))
        .min_by_key(|candidate| {
            let to_self = (*candidate - from).as_vec2().length_squared();
            let to_enemy = (*candidate - enemy).as_vec2().length_squared();
            ((to_self * 10.0) + to_enemy) as i32
        })
}

fn tactical_neighbors(from: IVec2) -> [IVec2; 8] {
    [
        from + IVec2::new(-1, -1),
        from + IVec2::new(0, -1),
        from + IVec2::new(1, -1),
        from + IVec2::new(-1, 0),
        from + IVec2::new(1, 0),
        from + IVec2::new(-1, 1),
        from + IVec2::new(0, 1),
        from + IVec2::new(1, 1),
    ]
}

fn is_walkable_tactical_cell(
    tilemap: &TileMap,
    occupancy: &MoverOccupancy,
    current: IVec2,
    candidate: IVec2,
) -> bool {
    if candidate == current {
        return true;
    }
    if !occupancy.is_free(candidate) {
        return false;
    }
    matches!(
        tilemap.get(candidate),
        Some(TileKind::Grass | TileKind::Sand | TileKind::Shore | TileKind::Mountains)
    )
}

fn nearest_footprint_cell(footprint: &BuildingFootprint, from: IVec2) -> IVec2 {
    footprint
        .cells()
        .min_by_key(|cell| {
            let delta = *cell - from;
            delta.x.abs() + delta.y.abs()
        })
        .unwrap_or(from)
}
