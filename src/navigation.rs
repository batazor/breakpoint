use avian2d::{
    math::{AdjustPrecision as _, AsF32 as _},
    prelude::*,
};
use bevy::prelude::*;
use bevy_northstar::prelude::*;
use game_types::{LookDirection, MoveSpeed, TamedBy};
use std::collections::VecDeque;

use crate::{
    animals::{Animal, AnimalKind},
    buildings::{
        AncientArtifact, Building, BuildingFootprint, BuildingUpgrade, CampfireAnimation,
        CastleCore, ConstructionSite, GardenPlot, HouseResidence, MonasteryResidence,
    },
    ducks::Duck,
    farming::{NpcFarmingTask, NpcFarmingTaskKind},
    gold::{GoldMine, GoldNode},
    hud::{DeveloperMode, HudPointerBlock, LocalPlayerId, NpcContextMenuState, SelectedActor},
    inventory::{spawn_world_item, Inventory, ItemKind, ItemStack, WorldItem},
    map::{MapGridDimensions, MapRootEntity, TileKind, TileMap, cell_center_local, world_pos_to_cell},
    npc_ai::{NpcCombatNavPlan, NpcUtilityIntent, NpcUtilityIntentKind},
    npc_balance::{HUNGER_SEEK_THRESHOLD, MOOD_BREAK_THRESHOLD, MOOD_SOCIAL_THRESHOLD},
    npcs::{
        CanSwim, Hunger, MapCell, Npc, NpcKind, NpcMood, NpcMotion, NpcMotionGoal, NpcNeedTuning,
        NpcWorldItemDrop, NpcWorldItemDropPhase, NPC_WORLD_DROP_THROW_SECS, ResidentOf,
        ScheduleActivity, Sleep, WorkSchedule,
    },
    resources::{
        FactionDiplomacy, FactionDiplomacyStatus, FactionPower, Player, PlayerId, Stockpile,
        effective_ai_status_between,
    },
    rocks::Rock,
    time_of_day::GameClock,
    vision::HoveredActor,
};
use crate::physics::{
    GAME_LAYER_WORLD_BLOCK, NpcMovementSlideChild, NpcMovementSlideCollider,
};
use sheep::MoverOccupancy;

use crate::buildings::ConstructionPlacementState;
use crate::buildings::{building_definition, CONSTRUCTION_SITE_WORK_RANGE};

const NAV_CHUNK_SIZE: u32 = 8;
const NPC_HOME_STEP_MIN_SECS: f32 = 0.18;
const NPC_RAID_STEP_MIN_SECS: f32 = 0.16;
const NPC_SLEEP_EXHAUSTED_THRESHOLD: f32 = 10.0;
/// Matches `SLEEP_WAKE_THRESHOLD` in `npcs`: at or above this rest, do not path to bed while awake.
const NPC_SLEEP_REST_FULL_THRESHOLD: f32 = 92.0;
pub(crate) const ARCHER_ALERT_RANGE_CELLS: f32 = 9.0;
/// Вход в режим «отступаю» (клетки).
pub(crate) const ARCHER_RETREAT_ENTER_CELLS: f32 = 2.25;
/// Пока отступаем, не выходим из режима, пока враг не дальше (гистерезис).
pub(crate) const ARCHER_RETREAT_RELEASE_CELLS: f32 = 3.15;
pub(crate) const ARCHER_HOLD_RANGE_MIN_CELLS: f32 = 2.8;
pub(crate) const ARCHER_HOLD_RANGE_MAX_CELLS: f32 = 4.9;
/// Расширение коридора «стою и стреляю», пока держим hold-защёлку.
pub(crate) const ARCHER_HOLD_HYSTERESIS_CELLS: f32 = 0.5;
pub(crate) const ARCHER_SUPPORT_RADIUS_CELLS: f32 = 5.0;
pub(crate) const LANCER_ENGAGE_ENTER_CELLS: f32 = 10.0;
pub(crate) const LANCER_ENGAGE_RELEASE_CELLS: f32 = 11.35;
pub(crate) const LANCER_ARCHER_COVER_RADIUS_CELLS: f32 = 6.0;

/// Квадрат допуска по цели пути (мир): ~1 клетка — не перепахиваем при дрожании цели.
pub const NPC_NAV_PATH_GOAL_SLACK_SQ: f32 = 32.0 * 32.0;
/// Если цель ушла дальше — пересчёт сразу, без ожидания cooldown.
pub const NPC_NAV_PATH_FORCE_REPATH_SQ: f32 = (32.0_f32 * 2.2_f32) * (32.0_f32 * 2.2_f32);
/// Минимум секунд между запросами pathfind при «среднем» сдвиге цели.
pub const NPC_NAV_MIN_PATHFIND_INTERVAL_SECS: f32 = 0.38;

#[derive(Component)]
pub struct MainNavigationGrid;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct NpcNavTarget {
    pub position: Vec2,
    pub goal: NpcMotionGoal,
}

#[derive(Component, Clone, Debug)]
pub struct NpcWaypointPath {
    pub goal_position: Vec2,
    pub waypoints: VecDeque<Vec2>,
}

/// Throttles pathfind spam when the tactical goal jitters slightly.
#[derive(Component, Clone, Copy, Debug)]
pub struct NpcNavPathPolicy {
    pub last_pathfind_request_at: f32,
}

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct ManualMoveOrder;

#[derive(Component)]
pub struct ManualMoveOrderMarker;

fn nav_target_cell(target: &NpcNavTarget, grid: &MapGridDimensions) -> Option<IVec2> {
    world_pos_to_cell(target.position, grid)
}

fn same_nav_target(target: &NpcNavTarget, goal: NpcMotionGoal, position: Vec2) -> bool {
    target.goal == goal && target.position.distance_squared(position) <= 0.01
}

fn motion_segment_end(next: IVec2, target: &NpcNavTarget, grid: &MapGridDimensions) -> Vec2 {
    match nav_target_cell(target, grid) {
        Some(target_cell) if target_cell == next => target.position,
        _ => cell_center_local(next, grid),
    }
}

fn waypoint_position(step: UVec3, grid: &MapGridDimensions) -> Vec2 {
    cell_center_local(IVec2::new(step.x as i32, step.y as i32), grid)
}

/// Клетки на отрезке между двумя клетками (Брезенхем).
pub fn path_cell_line(from: IVec2, to: IVec2) -> Vec<IVec2> {
    let mut cells = Vec::new();
    let mut x0 = from.x;
    let mut y0 = from.y;
    let x1 = to.x;
    let y1 = to.y;
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;

    loop {
        cells.push(IVec2::new(x0, y0));
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = err * 2;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }

    cells
}

fn has_ground_line_of_sight(
    tilemap: &TileMap,
    from: Vec2,
    to: Vec2,
    grid: &MapGridDimensions,
) -> bool {
    let Some(from_cell) = world_pos_to_cell(from, grid) else {
        return false;
    };
    let Some(to_cell) = world_pos_to_cell(to, grid) else {
        return false;
    };
    path_cell_line(from_cell, to_cell).into_iter().all(|cell| {
        tilemap
            .get(cell)
            .is_some_and(|tile| tile_is_passable_for_npc(tile, false))
    })
}

fn smooth_ground_waypoints(
    tilemap: &TileMap,
    waypoints: VecDeque<Vec2>,
    grid: &MapGridDimensions,
) -> VecDeque<Vec2> {
    let points: Vec<Vec2> = waypoints.into_iter().collect();
    if points.len() <= 2 {
        return points.into_iter().collect();
    }

    let mut smoothed = VecDeque::new();
    let mut anchor = 0usize;
    smoothed.push_back(points[anchor]);

    while anchor + 1 < points.len() {
        let mut furthest = anchor + 1;
        for candidate in ((anchor + 1)..points.len()).rev() {
            if has_ground_line_of_sight(tilemap, points[anchor], points[candidate], grid) {
                furthest = candidate;
                break;
            }
        }
        smoothed.push_back(points[furthest]);
        anchor = furthest;
    }

    smoothed
}

fn cell_blocked_by_ancient_artifacts(
    cell: IVec2,
    ancient_artifacts: &Query<&BuildingFootprint, With<AncientArtifact>>,
) -> bool {
    ancient_artifacts
        .iter()
        .any(|footprint| footprint.cells().any(|artifact_cell| artifact_cell == cell))
}

fn truncate_segment_for_dynamic_occupancy(
    current: IVec2,
    desired_end: Vec2,
    occupancy: &MoverOccupancy,
    ancient_artifacts: &Query<&BuildingFootprint, With<AncientArtifact>>,
    grid: &MapGridDimensions,
) -> Option<(IVec2, Vec2, bool)> {
    let desired_cell = world_pos_to_cell(desired_end, grid)?;
    if desired_cell == current {
        return Some((current, desired_end, false));
    }

    let line = path_cell_line(current, desired_cell);
    let mut furthest_free = current;

    for cell in line.into_iter().skip(1) {
        if cell_blocked_by_ancient_artifacts(cell, ancient_artifacts) {
            break;
        }
        if occupancy.is_free(cell) {
            furthest_free = cell;
            continue;
        }
        break;
    }

    if furthest_free == current {
        return None;
    }

    let reached_desired = furthest_free == desired_cell;
    let end = if reached_desired {
        desired_end
    } else {
        cell_center_local(furthest_free, grid)
    };
    Some((furthest_free, end, reached_desired))
}

fn worker_has_intent(
    kind: NpcKind,
    utility_intent: Option<&NpcUtilityIntent>,
    expected: NpcUtilityIntentKind,
) -> bool {
    matches!(kind, NpcKind::Settler | NpcKind::Goblin)
        && utility_intent.is_some_and(|intent| intent.kind == expected)
}

fn tuned_threshold(need_tuning: Option<&NpcNeedTuning>, base: f32) -> f32 {
    need_tuning.map_or(base, |tuning| base * tuning.threshold_scale)
}

fn tile_is_passable_for_npc(tile: TileKind, can_swim: bool) -> bool {
    match tile {
        TileKind::Water => can_swim,
        TileKind::Grass | TileKind::Sand | TileKind::Shore | TileKind::Mountains => true,
    }
}

pub fn can_npc_move_to_cell(
    tilemap: &TileMap,
    occupancy: &MoverOccupancy,
    target_cell: IVec2,
    can_swim: bool,
) -> bool {
    tilemap
        .get(target_cell)
        .is_some_and(|tile| tile_is_passable_for_npc(tile, can_swim))
        && occupancy.is_free(target_cell)
}

pub fn issue_manual_move_order(
    mut commands: Commands,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    hud_block: Res<HudPointerBlock>,
    placement: Res<ConstructionPlacementState>,
    context_menu: Res<NpcContextMenuState>,
    hovered_actor: Res<HoveredActor>,
    hovered: Res<crate::map::HoveredCell>,
    selected_actor: Res<SelectedActor>,
    local_player: Res<LocalPlayerId>,
    dev_mode: Res<DeveloperMode>,
    tilemap: Res<TileMap>,
    map_grid: Res<MapGridDimensions>,
    occupancy: Res<MoverOccupancy>,
    ui_blockers: Query<&Interaction, With<crate::hud::UiPointerBlocker>>,
    cats: Query<(), With<crate::cats::Cat>>,
    mut npc_queries: ParamSet<(
        Query<&mut Inventory, With<Npc>>,
        Query<&NpcWorldItemDrop, With<Npc>>,
        Query<(Entity, &PlayerId, &MapCell, Option<&CanSwim>), With<Npc>>,
    )>,
) {
    let ui_blocks_click = ui_blockers
        .iter()
        .any(|interaction| matches!(*interaction, Interaction::Hovered | Interaction::Pressed));

    if !mouse_buttons.just_pressed(MouseButton::Right)
        || hud_block.0
        || ui_blocks_click
        || placement.selected_kind.is_some()
        || context_menu.open
        || hovered_actor
            .0
            .is_some_and(|entity| cats.get(entity).is_ok())
    {
        return;
    }

    let (Some(actor), Some(target_cell)) = (selected_actor.0, hovered.0) else {
        return;
    };
    let (entity, owner_id, npc_cell, can_swim_here) = {
        let p2 = npc_queries.p2();
        let Ok((e, owner, map_cell, can_swim)) = p2.get(actor) else {
            return;
        };
        (e, owner.0, map_cell.0, can_swim.is_some())
    };
    if owner_id != local_player.0 && !dev_mode.0 {
        return;
    }

    let refund_stack = npc_queries
        .p1()
        .get(entity)
        .ok()
        .map(|d| d.stack);
    if let Some(stack) = refund_stack {
        if let Ok(mut inv) = npc_queries.p0().get_mut(entity) {
            let _ = inv.add_item(stack.kind, stack.amount);
        }
        commands
            .entity(entity)
            .remove::<NpcWorldItemDrop>()
            .remove::<ManualMoveOrder>()
            .remove::<NpcNavTarget>()
            .remove::<NpcWaypointPath>()
            .remove::<NpcNavPathPolicy>()
            .remove::<Pathfind>()
            .remove::<NextPos>();
    }

    if target_cell == npc_cell {
        commands
            .entity(entity)
            .remove::<ManualMoveOrder>()
            .remove::<NpcNavTarget>()
            .remove::<NpcWaypointPath>()
            .remove::<NpcNavPathPolicy>()
            .remove::<Pathfind>()
            .remove::<NextPos>();
        return;
    }
    if !can_npc_move_to_cell(&tilemap, &occupancy, target_cell, can_swim_here) {
        return;
    }

    commands.entity(entity).insert((
        ManualMoveOrder,
        NpcNavTarget {
            position: cell_center_local(target_cell, &map_grid),
            goal: NpcMotionGoal::ManualOrder,
        },
    ));
    commands
        .entity(entity)
        .remove::<NpcWaypointPath>()
        .remove::<NpcNavPathPolicy>()
        .remove::<Pathfind>()
        .remove::<NextPos>();
}

pub fn clear_completed_manual_move_orders(
    mut commands: Commands,
    map_grid: Res<MapGridDimensions>,
    q: Query<
        (
            Entity,
            &MapCell,
            Option<&NpcNavTarget>,
            Option<&NpcMotion>,
            Option<&NpcWaypointPath>,
            Option<&Pathfind>,
            Option<&NextPos>,
        ),
        (With<Npc>, With<ManualMoveOrder>),
    >,
) {
    for (entity, cell, nav_target, motion, waypoint_path, pathfind, next_pos) in &q {
        let Some(target) = nav_target else {
            commands.entity(entity).remove::<ManualMoveOrder>();
            continue;
        };
        if target.goal != NpcMotionGoal::ManualOrder {
            commands.entity(entity).remove::<ManualMoveOrder>();
            continue;
        }
        let Some(target_cell) = nav_target_cell(target, &map_grid) else {
            commands
                .entity(entity)
                .remove::<ManualMoveOrder>()
                .remove::<NpcNavTarget>()
                .remove::<NpcWaypointPath>()
                .remove::<NpcNavPathPolicy>()
                .remove::<Pathfind>()
                .remove::<NextPos>();
            continue;
        };
        if cell.0 == target_cell
            && motion.is_none()
            && waypoint_path.is_none()
            && pathfind.is_none()
            && next_pos.is_none()
        {
            commands
                .entity(entity)
                .remove::<ManualMoveOrder>()
                .remove::<NpcNavTarget>()
                .remove::<NpcWaypointPath>()
                .remove::<NpcNavPathPolicy>()
                .remove::<Pathfind>()
                .remove::<NextPos>();
        }
    }
}

pub fn setup_manual_move_order_marker(
    mut commands: Commands,
    map_root: Res<MapRootEntity>,
    asset_server: Res<AssetServer>,
) {
    let marker = commands
        .spawn((
            Name::new("ManualMoveOrderMarker"),
            Sprite {
                image: asset_server.load("cursors/kenney/target_a.png"),
                color: Color::srgba(1.0, 0.98, 0.78, 0.85),
                custom_size: Some(Vec2::splat(26.0)),
                ..default()
            },
            Transform::from_translation(Vec3::new(0.0, 0.0, 6.0)),
            Visibility::Hidden,
            ManualMoveOrderMarker,
        ))
        .id();
    commands.entity(map_root.0).add_child(marker);
}

pub fn sync_manual_move_order_marker(
    time: Res<Time>,
    selected_actor: Res<SelectedActor>,
    selected_q: Query<(&NpcNavTarget, Has<ManualMoveOrder>), With<Npc>>,
    mut marker_q: Query<
        (&mut Transform, &mut Sprite, &mut Visibility),
        With<ManualMoveOrderMarker>,
    >,
) {
    let Ok((mut transform, mut sprite, mut visibility)) = marker_q.single_mut() else {
        return;
    };

    let Some(actor) = selected_actor.0 else {
        *visibility = Visibility::Hidden;
        return;
    };
    let Ok((target, has_manual_order)) = selected_q.get(actor) else {
        *visibility = Visibility::Hidden;
        return;
    };
    if !has_manual_order || target.goal != NpcMotionGoal::ManualOrder {
        *visibility = Visibility::Hidden;
        return;
    }

    let pulse = 0.5 + 0.5 * (time.elapsed_secs() * 5.0).sin();
    transform.translation.x = target.position.x;
    transform.translation.y = target.position.y;
    transform.scale = Vec3::splat(0.92 + pulse * 0.12);
    sprite.color = Color::srgba(1.0, 0.98, 0.78, 0.55 + pulse * 0.3);
    *visibility = Visibility::Inherited;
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
    map_dims: Res<MapGridDimensions>,
    grid: Single<&mut CardinalGrid, With<MainNavigationGrid>>,
    buildings: Query<
        &BuildingFootprint,
        (
            With<Building>,
            Without<BuildingUpgrade>,
            Without<GardenPlot>,
            Without<ConstructionSite>,
        ),
    >,
    construction_sites: Query<&BuildingFootprint, With<ConstructionSite>>,
    rocks: Query<&Transform, With<Rock>>,
    gold: Query<&Transform, Or<(With<GoldNode>, With<GoldMine>)>>,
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
    changed_gold_mines: Query<(), (With<GoldMine>, Added<GoldMine>)>,
    mut removed: ParamSet<(
        RemovedComponents<Building>,
        RemovedComponents<ConstructionSite>,
        RemovedComponents<Rock>,
        RemovedComponents<GoldNode>,
        RemovedComponents<GoldMine>,
    )>,
) {
    let dirty = !changed_buildings.is_empty()
        || !changed_sites.is_empty()
        || !changed_rocks.is_empty()
        || !changed_gold.is_empty()
        || !changed_gold_mines.is_empty()
        || removed.p0().read().next().is_some()
        || removed.p1().read().next().is_some()
        || removed.p2().read().next().is_some()
        || removed.p3().read().next().is_some()
        || removed.p4().read().next().is_some();
    if !dirty {
        return;
    }

    let mut grid = grid.into_inner();
    apply_static_nav(&mut grid, &tilemap);
    apply_footprint_blocks(&mut grid, &buildings);
    apply_footprint_blocks(&mut grid, &construction_sites);
    apply_transform_blocks(&mut grid, &rocks, &map_dims);
    apply_transform_blocks(&mut grid, &gold, &map_dims);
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

fn apply_transform_blocks<F>(
    grid: &mut CardinalGrid,
    transforms: &Query<&Transform, F>,
    map_grid: &MapGridDimensions,
) where
    F: bevy::ecs::query::QueryFilter,
{
    for tf in transforms.iter() {
        if let Some(cell) = world_pos_to_cell(tf.translation.truncate(), map_grid) {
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
    map_grid: Res<MapGridDimensions>,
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
            Option<&NpcUtilityIntent>,
            Option<&NpcNavTarget>,
        ),
        (With<Npc>, Without<ManualMoveOrder>),
    >,
) {
    for (entity, cell, sleep, resident_of, utility_intent, nav_target) in &q {
        let sleep_intent_active =
            utility_intent.is_some_and(|intent| intent.kind == NpcUtilityIntentKind::Sleep);

        // Rested enough while awake: drop path-to-bed; no point going home to sleep.
        if !sleep.sleeping
            && sleep.rest >= NPC_SLEEP_REST_FULL_THRESHOLD
            && matches!(nav_target, Some(target) if target.goal == NpcMotionGoal::SleepHome)
        {
            commands
                .entity(entity)
                .remove::<NpcWaypointPath>()
                .remove::<NpcNavPathPolicy>()
                .remove::<NpcNavTarget>()
                .remove::<Pathfind>()
                .remove::<NextPos>();
            continue;
        }

        if sleep.rest <= NPC_SLEEP_EXHAUSTED_THRESHOLD {
            if matches!(nav_target, Some(target) if target.goal == NpcMotionGoal::SleepHome) {
                commands
                    .entity(entity)
                    .remove::<NpcWaypointPath>()
                    .remove::<NpcNavPathPolicy>()
                    .remove::<NpcNavTarget>()
                    .remove::<Pathfind>()
                    .remove::<NextPos>();
            }
            continue;
        }

        if !sleep.sleeping && !sleep_intent_active {
            if matches!(nav_target, Some(target) if target.goal == NpcMotionGoal::SleepHome) {
                commands
                    .entity(entity)
                    .remove::<NpcWaypointPath>()
                    .remove::<NpcNavPathPolicy>()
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
                    .remove::<NpcWaypointPath>()
                    .remove::<NpcNavPathPolicy>()
                    .remove::<NpcNavTarget>()
                    .remove::<Pathfind>()
                    .remove::<NextPos>();
            }
            continue;
        };

        if (!sleep.sleeping && !sleep_intent_active)
            || footprint.cells().any(|occupied| occupied == cell.0)
        {
            if matches!(nav_target, Some(target) if target.goal == NpcMotionGoal::SleepHome) {
                commands
                    .entity(entity)
                    .remove::<NpcWaypointPath>()
                    .remove::<NpcNavPathPolicy>()
                    .remove::<NpcNavTarget>()
                    .remove::<Pathfind>()
                    .remove::<NextPos>();
            }
            continue;
        }

        let target_cell = nearest_footprint_cell(footprint, cell.0);
        let target_position = cell_center_local(target_cell, &map_grid);
        if nav_target.is_none_or(|target| {
            !same_nav_target(target, NpcMotionGoal::SleepHome, target_position)
        }) {
            commands.entity(entity).insert(NpcNavTarget {
                position: target_position,
                goal: NpcMotionGoal::SleepHome,
            });
        }
    }
}

pub fn sync_npc_free_time_navigation_targets(
    mut commands: Commands,
    clock: Res<GameClock>,
    tilemap: Res<TileMap>,
    map_grid: Res<MapGridDimensions>,
    occupancy: Res<MoverOccupancy>,
    residences: Query<
        &BuildingFootprint,
        (
            With<Building>,
            Or<(With<HouseResidence>, With<MonasteryResidence>)>,
            Without<BuildingUpgrade>,
        ),
    >,
    castles: Query<
        (&PlayerId, &BuildingFootprint),
        (With<Building>, With<CastleCore>, Without<BuildingUpgrade>),
    >,
    q: Query<
        (
            Entity,
            &PlayerId,
            &MapCell,
            &NpcKind,
            &NpcMood,
            &Sleep,
            &WorkSchedule,
            Option<&ResidentOf>,
            Option<&NpcNeedTuning>,
            Option<&NpcUtilityIntent>,
            Option<&NpcNavTarget>,
            Option<&NpcMotion>,
        ),
        (With<Npc>, Without<ManualMoveOrder>),
    >,
    allied_npcs: Query<(Entity, &PlayerId, &MapCell), With<Npc>>,
) {
    let current_hour = clock.current_hour_slot();

    for (
        entity,
        owner,
        cell,
        kind,
        mood,
        sleep,
        schedule,
        resident_of,
        need_tuning,
        utility_intent,
        nav_target,
        motion,
    ) in &q
    {
        let mood_break_threshold = tuned_threshold(need_tuning, MOOD_BREAK_THRESHOLD);
        let mood_social_threshold = tuned_threshold(need_tuning, MOOD_SOCIAL_THRESHOLD);
        let scheduled_free = if matches!(kind, NpcKind::Settler | NpcKind::Goblin) {
            worker_has_intent(*kind, utility_intent, NpcUtilityIntentKind::Break)
        } else {
            matches!(schedule.activity_at(current_hour), ScheduleActivity::Free)
                || mood.current <= mood_break_threshold
        };

        if !scheduled_free || sleep.sleeping {
            clear_navigation_goal(&mut commands, entity, nav_target, NpcMotionGoal::FreeTime);
            continue;
        }
        if motion.is_some_and(|motion| {
            matches!(
                motion.goal,
                NpcMotionGoal::Raid | NpcMotionGoal::Tactical | NpcMotionGoal::AcquireFood
            )
        }) {
            continue;
        }

        let social_target = if mood.current <= mood_social_threshold {
            nearest_companion_cell(entity, *owner, cell.0, &tilemap, &occupancy, &allied_npcs)
        } else {
            None
        };
        let desired_target = social_target
            .or_else(|| {
                resident_of
                    .and_then(|resident| residences.get(resident.0).ok())
                    .map(|footprint| nearest_footprint_cell(footprint, cell.0))
            })
            .or_else(|| nearest_owned_footprint_cell(*owner, cell.0, &castles));

        let Some(target_cell) = desired_target else {
            clear_navigation_goal(&mut commands, entity, nav_target, NpcMotionGoal::FreeTime);
            continue;
        };

        if target_cell == cell.0 {
            clear_navigation_goal(&mut commands, entity, nav_target, NpcMotionGoal::FreeTime);
            continue;
        }

        if nav_target.is_none_or(|target| {
            !same_nav_target(
                target,
                NpcMotionGoal::FreeTime,
                cell_center_local(target_cell, &map_grid),
            )
        }) {
            commands.entity(entity).insert(NpcNavTarget {
                position: cell_center_local(target_cell, &map_grid),
                goal: NpcMotionGoal::FreeTime,
            });
        }
    }
}

fn nearest_companion_cell(
    entity: Entity,
    owner: PlayerId,
    from: IVec2,
    tilemap: &TileMap,
    occupancy: &MoverOccupancy,
    allied_npcs: &Query<(Entity, &PlayerId, &MapCell), With<Npc>>,
) -> Option<IVec2> {
    allied_npcs
        .iter()
        .filter(|(ally, ally_owner, _)| *ally != entity && **ally_owner == owner)
        .filter_map(|(_, _, ally_cell)| {
            tactical_neighbors(ally_cell.0)
                .into_iter()
                .filter(|candidate| is_walkable_tactical_cell(tilemap, occupancy, from, *candidate))
                .min_by_key(|candidate| {
                    let delta = *candidate - from;
                    delta.x.abs() + delta.y.abs()
                })
        })
        .min_by_key(|candidate| {
            let delta = *candidate - from;
            delta.x.abs() + delta.y.abs()
        })
}

pub fn sync_npc_food_navigation_targets(
    mut commands: Commands,
    tilemap: Res<TileMap>,
    map_grid: Res<MapGridDimensions>,
    occupancy: Res<MoverOccupancy>,
    stockpiles: Query<(&PlayerId, &Stockpile), With<Player>>,
    world_food: Query<(&Transform, &ItemStack), With<WorldItem>>,
    sheep_q: Query<
        (
            Entity,
            Option<&sheep::SheepGridCell>,
            &Transform,
            &AnimalKind,
            Option<&TamedBy>,
        ),
        (With<Animal>, Without<Npc>),
    >,
    ducks_q: Query<&Transform, With<Duck>>,
    campfires: Query<
        (&PlayerId, &BuildingFootprint),
        (
            With<Building>,
            With<CampfireAnimation>,
            Without<BuildingUpgrade>,
        ),
    >,
    castles: Query<
        (&PlayerId, &BuildingFootprint),
        (With<Building>, With<CastleCore>, Without<BuildingUpgrade>),
    >,
    q: Query<
        (
            Entity,
            &PlayerId,
            &MapCell,
            &NpcKind,
            Option<&CanSwim>,
            &Hunger,
            &Inventory,
            &Sleep,
            Option<&NpcNeedTuning>,
            Option<&NpcUtilityIntent>,
            Option<&NpcNavTarget>,
            Option<&NpcMotion>,
        ),
        (With<Npc>, Without<ManualMoveOrder>),
    >,
) {
    for (
        entity,
        owner,
        cell,
        kind,
        can_swim,
        hunger,
        inventory,
        sleep,
        need_tuning,
        utility_intent,
        nav_target,
        motion,
    ) in &q
    {
        let hunger_seek_threshold = tuned_threshold(need_tuning, HUNGER_SEEK_THRESHOLD);
        let needs_food = if matches!(kind, NpcKind::Settler) {
            !sleep.sleeping
                && worker_has_intent(*kind, utility_intent, NpcUtilityIntentKind::AcquireFood)
                && inventory.count(ItemKind::Food) == 0
        } else if matches!(kind, NpcKind::Goblin) {
            !sleep.sleeping
                && utility_intent
                    .is_some_and(|intent| intent.kind == NpcUtilityIntentKind::ForageFood)
                && inventory.count(ItemKind::Food) == 0
        } else {
            !sleep.sleeping
                && hunger.food <= hunger_seek_threshold
                && inventory.count(ItemKind::Food) == 0
        };

        if !needs_food {
            clear_navigation_goal(
                &mut commands,
                entity,
                nav_target,
                NpcMotionGoal::AcquireFood,
            );
            continue;
        }
        if motion.is_some_and(|motion| {
            matches!(motion.goal, NpcMotionGoal::Raid | NpcMotionGoal::Tactical)
        }) {
            continue;
        }

        let world_food_target = world_food
            .iter()
            .filter(|(_, stack)| stack.kind == ItemKind::Food && stack.amount > 0)
            .filter_map(|(tf, _)| world_pos_to_cell(tf.translation.truncate(), &map_grid))
            .min_by_key(|target_cell| {
                let delta = *target_cell - cell.0;
                delta.x.abs() + delta.y.abs()
            });

        let stockpile_food = stockpiles
            .iter()
            .find(|(id, _)| *id == owner)
            .map(|(_, stockpile)| stockpile.food)
            .unwrap_or(0);
        let supply_target = if stockpile_food == 0 {
            None
        } else {
            nearest_owned_supply_cell(*owner, cell.0, &tilemap, &occupancy, &campfires).or_else(
                || nearest_owned_supply_cell(*owner, cell.0, &tilemap, &occupancy, &castles),
            )
        };
        let prey_target = sheep_q
            .iter()
            .filter(|(_, _, _, animal_kind, tamed_by)| {
                matches!(animal_kind, AnimalKind::Sheep) && tamed_by.is_none()
            })
            .filter_map(|(_, sheep_cell, tf, _, _)| {
                sheep_cell
                    .map(|cell| cell.0)
                    .or_else(|| world_pos_to_cell(tf.translation.truncate(), &map_grid))
            })
            .min_by_key(|target_cell| {
                let delta = *target_cell - cell.0;
                delta.x.abs() + delta.y.abs()
            });

        let duck_target = if can_swim.is_some() {
            ducks_q
                .iter()
                .filter_map(|tf| world_pos_to_cell(tf.translation.truncate(), &map_grid))
                .min_by_key(|target_cell| {
                    let delta = *target_cell - cell.0;
                    delta.x.abs() + delta.y.abs()
                })
        } else {
            None
        };
        let shore_target = if can_swim.is_some() {
            nearest_matching_tile_cell(&tilemap, cell.0, |tile| matches!(tile, TileKind::Shore))
        } else {
            None
        };

        let desired_target = world_food_target
            .or(supply_target)
            .or(duck_target)
            .or(prey_target)
            .or(shore_target);
        let Some(target_cell) = desired_target else {
            clear_navigation_goal(
                &mut commands,
                entity,
                nav_target,
                NpcMotionGoal::AcquireFood,
            );
            continue;
        };

        if target_cell == cell.0 {
            clear_navigation_goal(
                &mut commands,
                entity,
                nav_target,
                NpcMotionGoal::AcquireFood,
            );
            continue;
        }

        if nav_target.is_none_or(|target| {
            !same_nav_target(
                target,
                NpcMotionGoal::AcquireFood,
                cell_center_local(target_cell, &map_grid),
            )
        }) {
            commands.entity(entity).insert(NpcNavTarget {
                position: cell_center_local(target_cell, &map_grid),
                goal: NpcMotionGoal::AcquireFood,
            });
        }
    }
}

pub fn sync_npc_farming_navigation_targets(
    mut commands: Commands,
    map_grid: Res<MapGridDimensions>,
    q: Query<
        (
            Entity,
            &MapCell,
            &NpcKind,
            Option<&NpcFarmingTask>,
            Option<&NpcUtilityIntent>,
            Option<&NpcNavTarget>,
            Option<&NpcMotion>,
        ),
        (With<Npc>, Without<ManualMoveOrder>),
    >,
) {
    for (entity, cell, kind, task, utility_intent, nav_target, motion) in &q {
        let Some(task) = task else {
            clear_navigation_goal(&mut commands, entity, nav_target, NpcMotionGoal::Farm);
            continue;
        };
        let worker_farm_intent = match kind {
            NpcKind::Settler => worker_has_intent(*kind, utility_intent, NpcUtilityIntentKind::Farm),
            NpcKind::Goblin => utility_intent.is_some_and(|intent| {
                intent.kind == NpcUtilityIntentKind::WorkEconomy
                    || (intent.kind == NpcUtilityIntentKind::ForageFood
                        && matches!(task.kind, NpcFarmingTaskKind::Fish))
            }),
            _ => true,
        };
        if matches!(kind, NpcKind::Settler | NpcKind::Goblin) && !worker_farm_intent {
            clear_navigation_goal(&mut commands, entity, nav_target, NpcMotionGoal::Farm);
            continue;
        }
        if motion.is_some_and(|motion| {
            matches!(
                motion.goal,
                NpcMotionGoal::Raid | NpcMotionGoal::Tactical | NpcMotionGoal::AcquireFood
            )
        }) {
            continue;
        }
        if task.target_cell == cell.0 {
            clear_navigation_goal(&mut commands, entity, nav_target, NpcMotionGoal::Farm);
            continue;
        }
        if nav_target.is_none_or(|target| {
            !same_nav_target(
                target,
                NpcMotionGoal::Farm,
                cell_center_local(task.target_cell, &map_grid),
            )
        }) {
            commands.entity(entity).insert(NpcNavTarget {
                position: cell_center_local(task.target_cell, &map_grid),
                goal: NpcMotionGoal::Farm,
            });
        }
    }
}

/// Пехотинцы и гоблины идут к ближайшей незавершённой стройплощадке союзника (в рабочие часы).
pub fn sync_npc_construction_navigation_targets(
    mut commands: Commands,
    map_grid: Res<MapGridDimensions>,
    clock: Res<GameClock>,
    sites: Query<(&ConstructionSite, &BuildingFootprint), With<ConstructionSite>>,
    diplomacy_q: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    power_q: Query<(&PlayerId, &FactionPower), With<Player>>,
    q: Query<
        (
            Entity,
            &PlayerId,
            &MapCell,
            &Transform,
            &NpcKind,
            &Sleep,
            &WorkSchedule,
            Option<&NpcUtilityIntent>,
            Option<&NpcFarmingTask>,
            Option<&NpcNavTarget>,
            Option<&NpcMotion>,
        ),
        (With<Npc>, Without<ManualMoveOrder>),
    >,
) {
    let current_hour = clock.current_hour_slot();
    let work_range_sq = CONSTRUCTION_SITE_WORK_RANGE * CONSTRUCTION_SITE_WORK_RANGE;
    let site_rows: Vec<_> = sites.iter().collect();

    for (
        entity,
        owner,
        cell,
        tf,
        kind,
        sleep,
        schedule,
        utility_intent,
        farming_task,
        nav_target,
        motion,
    ) in &q
    {
        if farming_task.is_some() {
            clear_navigation_goal(
                &mut commands,
                entity,
                nav_target,
                NpcMotionGoal::Construction,
            );
            continue;
        }
        if motion.is_some_and(|m| {
            matches!(
                m.goal,
                NpcMotionGoal::Raid
                    | NpcMotionGoal::Tactical
                    | NpcMotionGoal::AcquireFood
                    | NpcMotionGoal::Farm
            )
        }) {
            clear_navigation_goal(
                &mut commands,
                entity,
                nav_target,
                NpcMotionGoal::Construction,
            );
            continue;
        }
        if sleep.sleeping || !matches!(schedule.activity_at(current_hour), ScheduleActivity::Work) {
            clear_navigation_goal(
                &mut commands,
                entity,
                nav_target,
                NpcMotionGoal::Construction,
            );
            continue;
        }

        let mut best: Option<(i32, Vec2)> = None;
        for (site, fp) in &site_rows {
            if !matches!(
                effective_ai_status_between(*owner, site.owner, &diplomacy_q, &power_q),
                FactionDiplomacyStatus::Ally
            ) {
                continue;
            }
            let definition = building_definition(site.kind);
            if site.progress_secs >= definition.build_time_secs {
                continue;
            }
            if matches!(kind, NpcKind::Goblin)
                && !utility_intent
                    .is_some_and(|intent| intent.kind == NpcUtilityIntentKind::WorkEconomy)
            {
                continue;
            }

            let cx = fp.origin.x + (fp.size.x.saturating_sub(1) / 2) as i32;
            let cy = fp.origin.y + (fp.size.y.saturating_sub(1) / 2) as i32;
            let center_cell = IVec2::new(cx, cy);
            let manhattan = (cell.0.x - center_cell.x).abs() + (cell.0.y - center_cell.y).abs();
            let pos = fp.center_world(&map_grid);
            match best {
                None => best = Some((manhattan, pos)),
                Some((best_m, _)) if manhattan < best_m => best = Some((manhattan, pos)),
                _ => {}
            }
        }

        let Some((_, site_pos)) = best else {
            clear_navigation_goal(
                &mut commands,
                entity,
                nav_target,
                NpcMotionGoal::Construction,
            );
            continue;
        };

        let npc_pos = tf.translation.truncate();
        if npc_pos.distance_squared(site_pos) <= work_range_sq {
            clear_navigation_goal(
                &mut commands,
                entity,
                nav_target,
                NpcMotionGoal::Construction,
            );
            continue;
        }

        if nav_target.is_none_or(|target| {
            !same_nav_target(target, NpcMotionGoal::Construction, site_pos)
        }) {
            commands.entity(entity).insert(NpcNavTarget {
                position: site_pos,
                goal: NpcMotionGoal::Construction,
            });
        }
    }
}

pub fn sync_npc_raid_navigation_targets(
    mut commands: Commands,
    map_grid: Res<MapGridDimensions>,
    q: Query<
        (
            Entity,
            &MapCell,
            Option<&NpcCombatNavPlan>,
            Option<&NpcNavTarget>,
        ),
        (With<Npc>, Without<ManualMoveOrder>),
    >,
) {
    for (entity, cell, combat_plan, nav_target) in &q {
        let Some(plan) = combat_plan.filter(|plan| plan.goal == NpcMotionGoal::Raid) else {
            clear_navigation_goal(&mut commands, entity, nav_target, NpcMotionGoal::Raid);
            continue;
        };
        let Some(plan_cell) = world_pos_to_cell(plan.position, &map_grid) else {
            clear_navigation_goal(&mut commands, entity, nav_target, NpcMotionGoal::Raid);
            continue;
        };
        if plan_cell == cell.0 {
            clear_navigation_goal(&mut commands, entity, nav_target, NpcMotionGoal::Raid);
            continue;
        }
        if nav_target
            .is_none_or(|target| !same_nav_target(target, NpcMotionGoal::Raid, plan.position))
        {
            commands.entity(entity).insert(NpcNavTarget {
                position: plan.position,
                goal: NpcMotionGoal::Raid,
            });
        }
    }
}

pub fn sync_archer_tactical_navigation_targets(
    mut commands: Commands,
    map_grid: Res<MapGridDimensions>,
    archers: Query<
        (
            Entity,
            &MapCell,
            Option<&NpcCombatNavPlan>,
            Option<&NpcNavTarget>,
            &NpcKind,
        ),
        (With<Npc>, Without<ManualMoveOrder>),
    >,
) {
    for (entity, cell, combat_plan, nav_target, kind) in &archers {
        if !matches!(kind, NpcKind::Archer) {
            continue;
        }
        let Some(plan) = combat_plan.filter(|plan| plan.goal == NpcMotionGoal::Tactical) else {
            clear_tactical_navigation(&mut commands, entity, nav_target);
            continue;
        };
        let Some(plan_cell) = world_pos_to_cell(plan.position, &map_grid) else {
            clear_tactical_navigation(&mut commands, entity, nav_target);
            continue;
        };
        if plan_cell == cell.0 {
            clear_tactical_navigation(&mut commands, entity, nav_target);
            continue;
        }
        if nav_target
            .is_none_or(|target| !same_nav_target(target, NpcMotionGoal::Tactical, plan.position))
        {
            commands.entity(entity).insert(NpcNavTarget {
                position: plan.position,
                goal: NpcMotionGoal::Tactical,
            });
        }
    }
}

pub fn sync_lancer_tactical_navigation_targets(
    mut commands: Commands,
    map_grid: Res<MapGridDimensions>,
    lancers: Query<
        (
            Entity,
            &MapCell,
            Option<&NpcCombatNavPlan>,
            Option<&NpcNavTarget>,
            &NpcKind,
        ),
        (With<Npc>, Without<ManualMoveOrder>),
    >,
) {
    for (entity, cell, combat_plan, nav_target, kind) in &lancers {
        if !matches!(
            kind,
            NpcKind::Lancer
                | NpcKind::Warrior
                | NpcKind::Barrel
                | NpcKind::Torch
                | NpcKind::Goblin
        ) {
            continue;
        }
        let Some(plan) = combat_plan.filter(|plan| plan.goal == NpcMotionGoal::Tactical) else {
            clear_tactical_navigation(&mut commands, entity, nav_target);
            continue;
        };
        let Some(plan_cell) = world_pos_to_cell(plan.position, &map_grid) else {
            clear_tactical_navigation(&mut commands, entity, nav_target);
            continue;
        };
        if plan_cell == cell.0 {
            clear_tactical_navigation(&mut commands, entity, nav_target);
            continue;
        }
        if nav_target
            .is_none_or(|target| !same_nav_target(target, NpcMotionGoal::Tactical, plan.position))
        {
            commands.entity(entity).insert(NpcNavTarget {
                position: plan.position,
                goal: NpcMotionGoal::Tactical,
            });
        }
    }
}

pub fn request_npc_paths(
    mut commands: Commands,
    time: Res<Time>,
    map_grid: Res<MapGridDimensions>,
    q: Query<
        (
            Entity,
            &MapCell,
            &NpcNavTarget,
            Option<&NpcWaypointPath>,
            Option<&NpcMotion>,
            Option<&Pathfind>,
            Option<&CanSwim>,
            Option<&NpcNavPathPolicy>,
        ),
        With<Npc>,
    >,
) {
    let now = time.elapsed_secs();
    for (entity, cell, target, waypoint_path, motion, pathfind, can_swim, path_policy) in &q {
        let Some(target_cell) = nav_target_cell(target, &map_grid) else {
            continue;
        };
        if motion.is_some() || cell.0 == target_cell || can_swim.is_some() {
            continue;
        }
        let goal_drift_sq = waypoint_path
            .map(|path| path.goal_position.distance_squared(target.position))
            .unwrap_or(f32::MAX);

        if goal_drift_sq <= NPC_NAV_PATH_GOAL_SLACK_SQ {
            continue;
        }

        let desired = UVec3::new(target_cell.x as u32, target_cell.y as u32, 0);
        if pathfind.is_some_and(|pathfind| pathfind.goal == desired) {
            continue;
        }

        let force_repath = goal_drift_sq > NPC_NAV_PATH_FORCE_REPATH_SQ;
        let cooldown_elapsed = path_policy.is_none_or(|p| {
            now - p.last_pathfind_request_at >= NPC_NAV_MIN_PATHFIND_INTERVAL_SECS
        });
        if !force_repath && !cooldown_elapsed {
            continue;
        }

        commands.entity(entity).remove::<NpcWaypointPath>();
        commands.entity(entity).insert((
            Pathfind::new(desired),
            NpcNavPathPolicy {
                last_pathfind_request_at: now,
            },
        ));
    }
}

pub fn collect_npc_waypoint_paths(
    mut commands: Commands,
    tilemap: Res<TileMap>,
    map_grid: Res<MapGridDimensions>,
    q: Query<
        (
            Entity,
            &NpcNavTarget,
            Option<&Path>,
            Option<&NextPos>,
            Option<&Pathfind>,
            Option<&CanSwim>,
        ),
        With<Npc>,
    >,
) {
    for (entity, target, path, next_pos, pathfind, can_swim) in &q {
        if can_swim.is_some() || pathfind.is_none() {
            continue;
        }
        if next_pos.is_none() && path.is_none() {
            continue;
        }

        let mut waypoints = VecDeque::new();
        if let Some(next_pos) = next_pos {
            waypoints.push_back(waypoint_position(next_pos.0, &map_grid));
        }
        if let Some(path) = path {
            for step in path.path() {
                let position = waypoint_position(*step, &map_grid);
                if waypoints
                    .back()
                    .is_none_or(|last| last.distance_squared(position) > 0.01)
                {
                    waypoints.push_back(position);
                }
            }
        }
        if waypoints
            .back()
            .is_none_or(|last| last.distance_squared(target.position) > 0.01)
        {
            waypoints.push_back(target.position);
        }

        let waypoints = smooth_ground_waypoints(&tilemap, waypoints, &map_grid);

        commands.entity(entity).insert(NpcWaypointPath {
            goal_position: target.position,
            waypoints,
        });
        commands
            .entity(entity)
            .remove::<Path>()
            .remove::<Pathfind>()
            .remove::<NextPos>();
    }
}

pub fn move_swimming_npcs_directly_to_nav_target(
    mut commands: Commands,
    tilemap: Res<TileMap>,
    map_grid: Res<MapGridDimensions>,
    mut occupancy: ResMut<MoverOccupancy>,
    ancient_artifacts: Query<&BuildingFootprint, With<AncientArtifact>>,
    q: Query<
        (
            Entity,
            &MoveSpeed,
            &MapCell,
            &mut LookDirection,
            &NpcNavTarget,
            Option<&NpcMotion>,
            Option<&CanSwim>,
        ),
        With<Npc>,
    >,
) {
    for (entity, move_speed, cell, mut look, target, motion, can_swim) in q {
        let Some(target_cell) = nav_target_cell(target, &map_grid) else {
            continue;
        };
        if can_swim.is_none() || motion.is_some() || cell.0 == target_cell {
            continue;
        }

        let next = swimmer_direct_step(
            cell.0,
            target_cell,
            &tilemap,
            &occupancy,
            &ancient_artifacts,
        );
        let Some(next) = next else {
            continue;
        };
        if !occupancy.move_occupant(cell.0, next) {
            continue;
        }

        let start = cell_center_local(cell.0, &map_grid);
        let end = motion_segment_end(next, target, &map_grid);
        let direction = (end - start).normalize_or_zero();
        if direction.length_squared() > 0.0001 {
            look.value = direction;
        }
        let distance = start.distance(end).max(1.0);
        let min_step = match target.goal {
            NpcMotionGoal::SleepHome => NPC_HOME_STEP_MIN_SECS,
            NpcMotionGoal::FreeTime
            | NpcMotionGoal::AcquireFood
            | NpcMotionGoal::Farm
            | NpcMotionGoal::Construction => {
                NPC_HOME_STEP_MIN_SECS
            }
            NpcMotionGoal::Raid | NpcMotionGoal::Tactical => NPC_RAID_STEP_MIN_SECS,
            NpcMotionGoal::ManualOrder => NPC_HOME_STEP_MIN_SECS,
        };
        commands.entity(entity).insert(NpcMotion {
            start,
            end,
            timer: Timer::from_seconds(
                (distance / move_speed.units_per_sec).max(min_step),
                TimerMode::Once,
            ),
            goal: target.goal,
        });
    }
}

pub fn advance_npc_motion(
    mut commands: Commands,
    time: Res<Time>,
    map_grid: Res<MapGridDimensions>,
    move_slide: MoveAndSlide,
    mut npcs: Query<
        (
            Entity,
            &mut MapCell,
            &mut Transform,
            &mut AgentPos,
            &mut NpcMotion,
            Option<&NpcMovementSlideChild>,
        ),
        With<Npc>,
    >,
    slide_colliders: Query<&Collider, With<NpcMovementSlideCollider>>,
) {
    let delta = time.delta_secs().max(f32::EPSILON);
    for (entity, mut cell, mut tf, mut agent_pos, mut motion, slide_child) in &mut npcs {
        motion.timer.tick(time.delta());
        let duration = motion.timer.duration().as_secs_f32().max(f32::EPSILON);
        let t = (motion.timer.elapsed_secs() / duration).clamp(0.0, 1.0);
        let eased = t * t * (3.0 - 2.0 * t);
        let target_pos = motion.start.lerp(motion.end, eased);
        let current = tf.translation.truncate();

        if let Some(NpcMovementSlideChild(slide_e)) = slide_child {
            if let Ok(collider) = slide_colliders.get(*slide_e) {
                let velocity = ((target_pos - current) / delta).adjust_precision();
                let rotation = Rotation::from(tf.rotation).as_radians();
                let filter = SpatialQueryFilter::from_excluded_entities([entity, *slide_e])
                    .with_mask(GAME_LAYER_WORLD_BLOCK);
                let out = move_slide.move_and_slide(
                    collider,
                    current.adjust_precision(),
                    rotation,
                    velocity,
                    time.delta(),
                    &MoveAndSlideConfig::default(),
                    &filter,
                    |_| MoveAndSlideHitResponse::Accept,
                );
                let p = out.position.f32();
                tf.translation.x = p.x;
                tf.translation.y = p.y;
            } else {
                tf.translation.x = target_pos.x;
                tf.translation.y = target_pos.y;
            }
        } else {
            tf.translation.x = target_pos.x;
            tf.translation.y = target_pos.y;
        }

        if motion.timer.just_finished() {
            if let Some(arrived_cell) = world_pos_to_cell(motion.end, &map_grid) {
                cell.0 = arrived_cell;
            }
            agent_pos.0 = UVec3::new(cell.0.x as u32, cell.0.y as u32, 0);
            tf.translation.x = motion.end.x;
            tf.translation.y = motion.end.y;
            commands.entity(entity).remove::<NpcMotion>();
        }
    }
}

pub fn follow_npc_waypoint_paths(
    mut commands: Commands,
    map_grid: Res<MapGridDimensions>,
    mut occupancy: ResMut<MoverOccupancy>,
    ancient_artifacts: Query<&BuildingFootprint, With<AncientArtifact>>,
    mut q: Query<
        (
            Entity,
            &MoveSpeed,
            &MapCell,
            &Transform,
            &mut LookDirection,
            &NpcNavTarget,
            &mut NpcWaypointPath,
        ),
        (With<Npc>, Without<NpcMotion>, Without<CanSwim>),
    >,
) {
    for (entity, move_speed, cell, tf, mut look, target, mut waypoint_path) in &mut q {
        if waypoint_path
            .goal_position
            .distance_squared(target.position)
            > NPC_NAV_PATH_GOAL_SLACK_SQ
        {
            commands
                .entity(entity)
                .remove::<NpcWaypointPath>()
                .remove::<NpcNavPathPolicy>();
            continue;
        }
        let Some(desired_end) = waypoint_path.waypoints.pop_front() else {
            commands
                .entity(entity)
                .remove::<NpcWaypointPath>()
                .remove::<NpcNavPathPolicy>();
            continue;
        };
        let Some((next, end, reached_desired)) = truncate_segment_for_dynamic_occupancy(
            cell.0,
            desired_end,
            &occupancy,
            &ancient_artifacts,
            &map_grid,
        ) else {
            waypoint_path.waypoints.push_front(desired_end);
            continue;
        };
        if !reached_desired {
            waypoint_path.waypoints.push_front(desired_end);
        }
        let Some(_) = world_pos_to_cell(end, &map_grid) else {
            commands
                .entity(entity)
                .remove::<NpcWaypointPath>()
                .remove::<NpcNavPathPolicy>();
            continue;
        };
        if next != cell.0 && !occupancy.move_occupant(cell.0, next) {
            waypoint_path.waypoints.push_front(desired_end);
            continue;
        }

        let start = tf.translation.truncate();
        let direction = (end - start).normalize_or_zero();
        if direction.length_squared() > 0.0001 {
            look.value = direction;
        }
        let distance = start.distance(end).max(1.0);
        let min_step = match target.goal {
            NpcMotionGoal::SleepHome => NPC_HOME_STEP_MIN_SECS,
            NpcMotionGoal::FreeTime
            | NpcMotionGoal::AcquireFood
            | NpcMotionGoal::Farm
            | NpcMotionGoal::Construction => {
                NPC_HOME_STEP_MIN_SECS
            }
            NpcMotionGoal::Raid | NpcMotionGoal::Tactical => NPC_RAID_STEP_MIN_SECS,
            NpcMotionGoal::ManualOrder => NPC_HOME_STEP_MIN_SECS,
        };
        commands.entity(entity).insert(NpcMotion {
            start,
            end,
            timer: Timer::from_seconds(
                (distance / move_speed.units_per_sec).max(min_step),
                TimerMode::Once,
            ),
            goal: target.goal,
        });
        if waypoint_path.waypoints.is_empty() {
            commands
                .entity(entity)
                .remove::<NpcWaypointPath>()
                .remove::<NpcNavPathPolicy>();
        }
    }
}

fn clear_tactical_navigation(
    commands: &mut Commands,
    entity: Entity,
    nav_target: Option<&NpcNavTarget>,
) {
    clear_navigation_goal(commands, entity, nav_target, NpcMotionGoal::Tactical);
}

fn clear_navigation_goal(
    commands: &mut Commands,
    entity: Entity,
    nav_target: Option<&NpcNavTarget>,
    goal: NpcMotionGoal,
) {
    if matches!(nav_target, Some(target) if target.goal == goal) {
        commands
            .entity(entity)
            .remove::<NpcWaypointPath>()
            .remove::<NpcNavPathPolicy>()
            .remove::<NpcNavTarget>()
            .remove::<Pathfind>()
            .remove::<NextPos>();
    }
}

pub(crate) fn nearest_owned_footprint_cell<F>(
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

fn nearest_owned_supply_cell<F>(
    owner: PlayerId,
    from: IVec2,
    tilemap: &TileMap,
    occupancy: &MoverOccupancy,
    q: &Query<(&PlayerId, &BuildingFootprint), F>,
) -> Option<IVec2>
where
    F: bevy::ecs::query::QueryFilter,
{
    q.iter()
        .filter(|(building_owner, _)| **building_owner == owner)
        .filter_map(|(_, footprint)| {
            nearest_accessible_adjacent_cell(tilemap, occupancy, from, footprint)
        })
        .min_by_key(|cell| {
            let delta = *cell - from;
            delta.x.abs() + delta.y.abs()
        })
}

fn swimmer_direct_step(
    from: IVec2,
    target: IVec2,
    tilemap: &TileMap,
    occupancy: &MoverOccupancy,
    ancient_artifacts: &Query<&BuildingFootprint, With<AncientArtifact>>,
) -> Option<IVec2> {
    [IVec2::X, -IVec2::X, IVec2::Y, -IVec2::Y]
        .into_iter()
        .map(|step| from + step)
        .filter(|candidate| {
            tilemap
                .get(*candidate)
                .is_some_and(|tile| tile_is_passable_for_npc(tile, true))
                && occupancy.is_free(*candidate)
                && ancient_artifacts.iter().all(|footprint| {
                    !footprint
                        .cells()
                        .any(|artifact_cell| artifact_cell == *candidate)
                })
        })
        .min_by_key(|candidate| {
            let delta = *candidate - target;
            delta.x.abs() + delta.y.abs()
        })
}

fn nearest_accessible_adjacent_cell(
    tilemap: &TileMap,
    occupancy: &MoverOccupancy,
    from: IVec2,
    footprint: &BuildingFootprint,
) -> Option<IVec2> {
    footprint
        .cells()
        .flat_map(tactical_neighbors)
        .filter(|candidate| !footprint.cells().any(|occupied| occupied == *candidate))
        .filter(|candidate| is_walkable_tactical_cell(tilemap, occupancy, from, *candidate))
        .min_by_key(|candidate| {
            let delta = *candidate - from;
            delta.x.abs() + delta.y.abs()
        })
}

fn nearest_matching_tile_cell(
    tilemap: &TileMap,
    from: IVec2,
    predicate: impl Fn(TileKind) -> bool,
) -> Option<IVec2> {
    let mut best = None;
    let mut best_dist = i32::MAX;
    for y in 0..tilemap.height as i32 {
        for x in 0..tilemap.width as i32 {
            let cell = IVec2::new(x, y);
            let Some(tile) = tilemap.get(cell) else {
                continue;
            };
            if !predicate(tile) {
                continue;
            }
            let delta = cell - from;
            let dist = delta.x.abs() + delta.y.abs();
            if dist < best_dist {
                best_dist = dist;
                best = Some(cell);
            }
        }
    }
    best
}

pub(crate) fn nearest_archer_enemy_cell(
    owner: PlayerId,
    from: IVec2,
    hostile_npcs: &Query<(Entity, &PlayerId, &MapCell), With<Npc>>,
    hostile_buildings: &Query<
        (&PlayerId, &BuildingFootprint),
        (With<Building>, Without<BuildingUpgrade>),
    >,
    animals_q: &Query<
        (Entity, Option<&sheep::SheepGridCell>, &Transform),
        (With<Animal>, Without<Npc>),
    >,
    faction_diplomacy: &Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: &Query<(&PlayerId, &FactionPower), With<Player>>,
    map_grid: &MapGridDimensions,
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
            .or_else(|| world_pos_to_cell(tf.translation.truncate(), map_grid))
        {
            let dist = (target_cell - from).as_vec2().length();
            if best.is_none_or(|(_, best_dist)| dist < best_dist) {
                best = Some((target_cell, dist));
            }
        }
    }

    best
}

pub(crate) fn choose_archer_retreat_cell(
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
        let away_dot = candidate_dir
            .normalize_or_zero()
            .dot(away.normalize_or_zero());
        let score = enemy_dist + away_dot * 10.0;
        if best.is_none_or(|(_, best_score): (IVec2, f32)| score > best_score) {
            best = Some((candidate, score));
        }
    }
    best.map(|(cell, _)| cell)
}

pub(crate) fn choose_archer_support_cell(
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
        if ally_enemy_dist > self_enemy_dist
            || (ally_cell.0 - from).as_vec2().length() > ARCHER_SUPPORT_RADIUS_CELLS
        {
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

pub(crate) fn threatening_enemy_near_archer(
    owner: PlayerId,
    from: IVec2,
    allied_npcs: &Query<(Entity, &PlayerId, &MapCell, &NpcKind, &Sleep), With<Npc>>,
    hostile_npcs: &Query<(Entity, &PlayerId, &MapCell), With<Npc>>,
    hostile_buildings: &Query<
        (&PlayerId, &BuildingFootprint),
        (With<Building>, Without<BuildingUpgrade>),
    >,
    animals_q: &Query<
        (Entity, Option<&sheep::SheepGridCell>, &Transform),
        (With<Animal>, Without<Npc>),
    >,
    faction_diplomacy: &Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: &Query<(&PlayerId, &FactionPower), With<Player>>,
    map_grid: &MapGridDimensions,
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
            map_grid,
        ) {
            let dist = (enemy_cell - from).as_vec2().length();
            if best.is_none_or(|(_, best_dist)| dist < best_dist) {
                best = Some((enemy_cell, dist));
            }
        }
    }
    best
}

pub(crate) fn choose_lancer_engage_cell(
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
    tilemap
        .get(candidate)
        .is_some_and(|tile| tile_is_passable_for_npc(tile, false))
}

pub(crate) fn nearest_footprint_cell(footprint: &BuildingFootprint, from: IVec2) -> IVec2 {
    footprint
        .cells()
        .min_by_key(|cell| {
            let delta = *cell - from;
            delta.x.abs() + delta.y.abs()
        })
        .unwrap_or(from)
}

/// Доходим до клетки, проигрываем фазу броска, спавним предмет на земле.
pub fn advance_npc_world_item_drop(
    mut commands: Commands,
    time: Res<Time>,
    map_root: Res<MapRootEntity>,
    mut q: Query<
        (
            Entity,
            &MapCell,
            &mut NpcWorldItemDrop,
            Option<&ManualMoveOrder>,
            Option<&NpcWaypointPath>,
            Option<&Pathfind>,
            Option<&NextPos>,
            Option<&NpcMotion>,
        ),
        With<Npc>,
    >,
) {
    for (entity, cell, mut drop, manual, wp, pf, np, motion) in &mut q {
        match drop.phase {
            NpcWorldItemDropPhase::Walking => {
                if cell.0 == drop.drop_cell
                    && manual.is_none()
                    && wp.is_none()
                    && pf.is_none()
                    && np.is_none()
                    && motion.is_none()
                {
                    drop.phase = NpcWorldItemDropPhase::Throwing;
                    drop.throw_timer = Some(Timer::from_seconds(
                        NPC_WORLD_DROP_THROW_SECS,
                        TimerMode::Once,
                    ));
                    commands
                        .entity(entity)
                        .remove::<ManualMoveOrder>()
                        .remove::<NpcNavTarget>()
                        .remove::<NpcWaypointPath>()
                        .remove::<NpcNavPathPolicy>()
                        .remove::<Pathfind>()
                        .remove::<NextPos>();
                }
            }
            NpcWorldItemDropPhase::Throwing => {
                let Some(timer) = drop.throw_timer.as_mut() else {
                    drop.throw_timer = Some(Timer::from_seconds(
                        NPC_WORLD_DROP_THROW_SECS,
                        TimerMode::Once,
                    ));
                    continue;
                };
                timer.tick(time.delta());
                if timer.just_finished() {
                    let stack = drop.stack;
                    let pos = drop.drop_position;
                    spawn_world_item(
                        &mut commands,
                        map_root.0,
                        stack.kind,
                        stack.amount,
                        Vec3::new(pos.x, pos.y, 0.0),
                    );
                    commands.entity(entity).remove::<NpcWorldItemDrop>();
                }
            }
        }
    }
}
