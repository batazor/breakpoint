use super::*;

use avian2d::prelude::SpatialQuery;
use crate::map::MapGridDimensions;
use crate::vision::can_see_target;

fn target_hp_ratio(hp: &Hp) -> f32 {
    hp.current as f32 / hp.max.max(1) as f32
}

fn weakened_target_bonus(hp: &Hp, projected_damage: u32) -> f32 {
    let execute_bonus = if hp.current <= projected_damage {
        2.5
    } else {
        0.0
    };
    let injured_bonus = (1.0 - target_hp_ratio(hp)) * 3.5;
    execute_bonus + injured_bonus
}

pub(super) fn select_combat_raid_targets(
    mut commands: Commands,
    clock: Res<GameClock>,
    map_grid: Res<MapGridDimensions>,
    faction_diplomacy: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: Query<(&PlayerId, &FactionPower), With<Player>>,
    mut npcs: ParamSet<(
        Query<
            (
                Entity,
                &PlayerId,
                &MapCell,
                &Sleep,
                &WorkSchedule,
                &NpcKind,
                Option<&NpcUtilityIntent>,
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
    let current_hour = clock.current_hour_slot();
    let raid_target_npcs = npcs
        .p1()
        .iter()
        .map(|(entity, owner, cell)| (entity, *owner, cell.0))
        .collect::<Vec<_>>();

    for (entity, owner, cell, sleep, schedule, kind, utility_intent) in &mut npcs.p0() {
        if !is_combat_kind(*kind)
            || sleep.sleeping
            || matches!(schedule.activity_at(current_hour), ScheduleActivity::Free)
        {
            clear_combat_nav_plan(&mut commands, entity);
            continue;
        }
        if utility_intent.is_none_or(|intent| intent.kind != NpcUtilityIntentKind::Raid) {
            clear_combat_nav_plan(&mut commands, entity);
            continue;
        }

        let mut target_cell = None;
        let mut best_score = i32::MAX;

        for (target_entity, target_owner, target_npc_cell) in &raid_target_npcs {
            if *target_entity == entity {
                continue;
            }
            if crate::resources::faction_raid_aggression_between(
                *owner,
                *target_owner,
                &faction_diplomacy,
                &faction_power,
            ) < 0.42
            {
                continue;
            }
            if !matches!(
                crate::resources::effective_ai_status_between(
                    *owner,
                    *target_owner,
                    &faction_diplomacy,
                    &faction_power,
                ),
                crate::resources::FactionDiplomacyStatus::Enemy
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
            if crate::resources::faction_raid_aggression_between(
                *owner,
                *target_owner,
                &faction_diplomacy,
                &faction_power,
            ) < 0.42
            {
                continue;
            }
            if !matches!(
                crate::resources::effective_ai_status_between(
                    *owner,
                    *target_owner,
                    &faction_diplomacy,
                    &faction_power,
                ),
                crate::resources::FactionDiplomacyStatus::Enemy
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
            clear_combat_nav_plan(&mut commands, entity);
            continue;
        };
        let delta = target_cell - cell.0;
        if delta.x.abs() <= 1 && delta.y.abs() <= 1 {
            clear_combat_nav_plan(&mut commands, entity);
            continue;
        }

        commands.entity(entity).insert(NpcCombatNavPlan {
            goal: NpcMotionGoal::Raid,
            position: cell_center_local(target_cell, &map_grid),
        });
    }
}

pub(super) fn select_archer_tactical_targets(
    mut commands: Commands,
    tilemap: Res<TileMap>,
    map_grid: Res<MapGridDimensions>,
    occupancy: Res<MoverOccupancy>,
    faction_diplomacy: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: Query<(&PlayerId, &FactionPower), With<Player>>,
    archers: Query<
        (
            Entity,
            &PlayerId,
            &MapCell,
            &Hp,
            &Sleep,
            &Inventory,
            Option<&StationedAt>,
            Option<&NpcUtilityIntent>,
            &NpcKind,
            Option<&super::ArcherTacticalHysteresis>,
        ),
        With<Npc>,
    >,
    allied_npcs: Query<(Entity, &PlayerId, &MapCell, &NpcKind, &Sleep), With<Npc>>,
    hostile_npcs: Query<(Entity, &PlayerId, &MapCell), With<Npc>>,
    hostile_buildings: Query<
        (&PlayerId, &BuildingFootprint),
        (With<Building>, Without<BuildingUpgrade>),
    >,
    towers: Query<
        (Entity, &PlayerId, &BuildingFootprint),
        (
            With<Building>,
            With<TowerWatchpost>,
            Without<BuildingUpgrade>,
        ),
    >,
    castles: Query<
        (&PlayerId, &BuildingFootprint),
        (With<Building>, With<CastleCore>, Without<BuildingUpgrade>),
    >,
    animals_q: Query<
        (Entity, Option<&sheep::SheepGridCell>, &Transform),
        (With<Animal>, Without<Npc>),
    >,
) {
    for (entity, owner, cell, hp, sleep, inventory, stationed_at, utility_intent, kind, hysteresis) in
        &archers
    {
        if !matches!(kind, NpcKind::Archer) || sleep.sleeping {
            clear_combat_nav_plan(&mut commands, entity);
            commands.entity(entity).remove::<super::ArcherTacticalHysteresis>();
            continue;
        }
        if utility_intent.is_none_or(|intent| {
            !matches!(
                intent.kind,
                NpcUtilityIntentKind::Defend
                    | NpcUtilityIntentKind::Tactical
                    | NpcUtilityIntentKind::Retreat
            )
        }) {
            clear_combat_nav_plan(&mut commands, entity);
            commands.entity(entity).remove::<super::ArcherTacticalHysteresis>();
            continue;
        }

        let low_ammo =
            inventory.count(ItemKind::Arrow) <= crate::npcs::NPC_ARCHER_LOW_AMMO_THRESHOLD;
        let nearest_enemy = nearest_archer_enemy_cell(
            *owner,
            cell.0,
            &hostile_npcs,
            &hostile_buildings,
            &animals_q,
            &faction_diplomacy,
            &faction_power,
            &map_grid,
        );
        let assigned_tower_cell = stationed_at.and_then(|stationed| {
            towers
                .get(stationed.0)
                .ok()
                .filter(|(_, tower_owner, _)| *tower_owner == owner)
                .map(|(_, _, footprint)| nearest_footprint_cell(footprint, cell.0))
        });

        let retreat_mode = utility_intent
            .is_some_and(|intent| intent.kind == NpcUtilityIntentKind::Retreat)
            || is_critical_combat_hp(hp);

        let (retreat_latch, hold_latch) = match nearest_enemy {
            Some((_, enemy_dist)) => {
                let mut retreat_latch = hysteresis.map(|h| h.retreat_latched).unwrap_or(false);
                let mut hold_latch = hysteresis.map(|h| h.hold_latched).unwrap_or(false);

                if retreat_latch {
                    if enemy_dist >= crate::navigation::ARCHER_RETREAT_RELEASE_CELLS {
                        retreat_latch = false;
                    }
                } else if enemy_dist <= crate::navigation::ARCHER_RETREAT_ENTER_CELLS {
                    retreat_latch = true;
                }

                let hold_min_expanded = crate::navigation::ARCHER_HOLD_RANGE_MIN_CELLS
                    - crate::navigation::ARCHER_HOLD_HYSTERESIS_CELLS;
                let hold_max_expanded = crate::navigation::ARCHER_HOLD_RANGE_MAX_CELLS
                    + crate::navigation::ARCHER_HOLD_HYSTERESIS_CELLS;

                if hold_latch {
                    if enemy_dist < hold_min_expanded || enemy_dist > hold_max_expanded {
                        hold_latch = false;
                    }
                } else if enemy_dist >= crate::navigation::ARCHER_HOLD_RANGE_MIN_CELLS
                    && enemy_dist <= crate::navigation::ARCHER_HOLD_RANGE_MAX_CELLS
                {
                    hold_latch = true;
                }

                commands.entity(entity).insert(super::ArcherTacticalHysteresis {
                    retreat_latched: retreat_latch,
                    hold_latched: hold_latch,
                });
                (retreat_latch, hold_latch)
            }
            None => {
                commands.entity(entity).remove::<super::ArcherTacticalHysteresis>();
                (false, false)
            }
        };

        let desired_target = if retreat_mode {
            nearest_enemy
                .and_then(|(enemy_cell, _)| {
                    choose_archer_retreat_cell(&tilemap, &occupancy, cell.0, enemy_cell)
                })
                .or(assigned_tower_cell)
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
        } else if low_ammo {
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
            if assigned_tower_cell.is_some()
                && enemy_dist <= crate::navigation::ARCHER_ALERT_RANGE_CELLS
            {
                assigned_tower_cell
            } else if retreat_latch {
                choose_archer_retreat_cell(&tilemap, &occupancy, cell.0, enemy_cell).or_else(|| {
                    choose_archer_support_cell(
                        &tilemap,
                        &occupancy,
                        *owner,
                        cell.0,
                        enemy_cell,
                        &allied_npcs,
                    )
                })
            } else if hold_latch {
                None
            } else {
                choose_archer_support_cell(
                    &tilemap,
                    &occupancy,
                    *owner,
                    cell.0,
                    enemy_cell,
                    &allied_npcs,
                )
                .or(assigned_tower_cell)
            }
        } else if low_ammo {
            assigned_tower_cell
        } else {
            assigned_tower_cell.filter(|target| *target != cell.0)
        };

        match desired_target {
            Some(target_cell) if target_cell != cell.0 => {
                commands.entity(entity).insert(NpcCombatNavPlan {
                    goal: NpcMotionGoal::Tactical,
                    position: cell_center_local(target_cell, &map_grid),
                });
            }
            _ => clear_combat_nav_plan(&mut commands, entity),
        }
    }
}

pub(super) fn select_melee_tactical_targets(
    mut commands: Commands,
    tilemap: Res<TileMap>,
    map_grid: Res<MapGridDimensions>,
    occupancy: Res<MoverOccupancy>,
    faction_diplomacy: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: Query<(&PlayerId, &FactionPower), With<Player>>,
    lancers: Query<
        (
            Entity,
            &PlayerId,
            &MapCell,
            &Hp,
            &Sleep,
            Option<&AssignedBarracks>,
            Option<&NpcUtilityIntent>,
            &NpcKind,
            Option<&super::LancerTacticalHysteresis>,
        ),
        With<Npc>,
    >,
    barracks_q: Query<
        (Entity, &PlayerId, &BuildingFootprint),
        (
            With<Building>,
            With<BarracksTraining>,
            Without<BuildingUpgrade>,
        ),
    >,
    castles: Query<
        (&PlayerId, &BuildingFootprint),
        (With<Building>, With<CastleCore>, Without<BuildingUpgrade>),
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
    for (entity, owner, cell, hp, sleep, assigned_barracks, utility_intent, kind, hysteresis) in
        &lancers
    {
        if !matches!(
            kind,
            NpcKind::Lancer
                | NpcKind::Warrior
                | NpcKind::Barrel
                | NpcKind::Torch
                | NpcKind::Goblin
        ) || sleep.sleeping
        {
            clear_combat_nav_plan(&mut commands, entity);
            commands.entity(entity).remove::<super::LancerTacticalHysteresis>();
            continue;
        }
        if utility_intent.is_none_or(|intent| {
            !matches!(
                intent.kind,
                NpcUtilityIntentKind::Defend
                    | NpcUtilityIntentKind::Tactical
                    | NpcUtilityIntentKind::Retreat
            )
        }) {
            clear_combat_nav_plan(&mut commands, entity);
            commands.entity(entity).remove::<super::LancerTacticalHysteresis>();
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
            &map_grid,
        );
        let nearest_enemy = nearest_archer_enemy_cell(
            *owner,
            cell.0,
            &hostile_npcs,
            &hostile_buildings,
            &animals_q,
            &faction_diplomacy,
            &faction_power,
            &map_grid,
        );

        let latch_dist = archer_enemy
            .map(|(_, d)| d)
            .or_else(|| nearest_enemy.map(|(_, d)| d));

        let engage_latched = match latch_dist {
            Some(d) => {
                let mut latched = hysteresis.map(|h| h.engage_latched).unwrap_or(false);
                if latched {
                    if d >= crate::navigation::LANCER_ENGAGE_RELEASE_CELLS {
                        latched = false;
                    }
                } else if d <= crate::navigation::LANCER_ENGAGE_ENTER_CELLS {
                    latched = true;
                }
                commands.entity(entity).insert(super::LancerTacticalHysteresis {
                    engage_latched: latched,
                });
                latched
            }
            None => {
                commands.entity(entity).remove::<super::LancerTacticalHysteresis>();
                false
            }
        };

        let retreat_mode = utility_intent
            .is_some_and(|intent| intent.kind == NpcUtilityIntentKind::Retreat)
            || is_critical_combat_hp(hp);

        let desired_target = if retreat_mode {
            nearest_enemy
                .and_then(|(enemy_cell, _)| {
                    choose_archer_retreat_cell(&tilemap, &occupancy, cell.0, enemy_cell)
                })
                .or(barracks_cell)
                .or_else(|| nearest_owned_footprint_cell(*owner, cell.0, &castles))
        } else if let Some((enemy_cell, _)) = archer_enemy {
            if engage_latched {
                choose_lancer_engage_cell(&tilemap, &occupancy, cell.0, enemy_cell)
            } else {
                barracks_cell
            }
        } else if let Some((enemy_cell, _)) = nearest_enemy {
            if engage_latched {
                choose_lancer_engage_cell(&tilemap, &occupancy, cell.0, enemy_cell)
            } else {
                barracks_cell
            }
        } else {
            barracks_cell.filter(|target| *target != cell.0)
        };

        match desired_target {
            Some(target_cell) if target_cell != cell.0 => {
                commands.entity(entity).insert(NpcCombatNavPlan {
                    goal: NpcMotionGoal::Tactical,
                    position: cell_center_local(target_cell, &map_grid),
                });
            }
            _ => clear_combat_nav_plan(&mut commands, entity),
        }
    }
}

pub(super) fn select_monk_heal_targets(
    mut commands: Commands,
    clock: Res<GameClock>,
    spatial: SpatialQuery,
    monks: Query<
        (
            Entity,
            &Transform,
            &Vision,
            &LookDirection,
            &PlayerId,
            &Sleep,
            &WorkSchedule,
            Option<&NpcUtilityIntent>,
            Option<&crate::npcs::NpcMotion>,
            &NpcHealAbility,
            &NpcKind,
        ),
        With<Npc>,
    >,
    ally_targets: Query<(Entity, &Transform, &Hp, &PlayerId, &Sleep), With<Npc>>,
    animals: Query<
        (
            Entity,
            &AnimalKind,
            &Transform,
            &Hp,
            &Relations,
            Option<&TamedBy>,
        ),
        (With<Animal>, Without<Npc>),
    >,
) {
    let current_hour = clock.current_hour_slot();
    for (
        monk_entity,
        monk_tf,
        vision,
        look,
        owner,
        sleep,
        schedule,
        utility_intent,
        motion,
        heal,
        kind,
    ) in &monks
    {
        if !matches!(kind, NpcKind::Monk)
            || sleep.sleeping
            || matches!(schedule.activity_at(current_hour), ScheduleActivity::Free)
            || !utility_intent.is_some_and(|intent| intent.kind == NpcUtilityIntentKind::Support)
            || motion.is_some_and(|motion| motion.goal == NpcMotionGoal::Raid)
        {
            clear_heal_target_plan(&mut commands, monk_entity);
            continue;
        }

        if let Some((target, is_animal)) = best_monk_heal_target(
            &spatial,
            monk_entity,
            monk_tf,
            vision,
            look,
            *owner,
            heal,
            &clock,
            &ally_targets,
            &animals,
        ) {
            commands
                .entity(monk_entity)
                .insert(NpcHealTargetPlan { target, is_animal });
        } else {
            clear_heal_target_plan(&mut commands, monk_entity);
        }
    }
}

pub(super) fn select_melee_attack_targets(
    mut commands: Commands,
    clock: Res<GameClock>,
    spatial: SpatialQuery,
    npcs: Query<
        (
            Entity,
            &Transform,
            &Vision,
            &NpcKind,
            &LookDirection,
            &PlayerId,
            &Relations,
            &NpcSkills,
            Option<&Hunger>,
            &Sleep,
            &NpcMeleeAttack,
            Option<&crate::inventory::EquippedTool>,
            Option<&crate::npcs::NpcBarrelExploding>,
            Option<&NpcUtilityIntent>,
        ),
        With<Npc>,
    >,
    npc_support_q: Query<(Entity, &Transform, &Relations, &PlayerId), With<Npc>>,
    other_npcs: Query<(Entity, &Transform, &PlayerId, &Hp), With<Npc>>,
    buildings_q: Query<(Entity, &Transform, &PlayerId, &Hp), With<Building>>,
    animals_q: Query<
        (
            Entity,
            &AnimalKind,
            &Transform,
            &Hp,
            &Relations,
            Option<&TamedBy>,
        ),
        (With<Animal>, Without<Npc>),
    >,
    faction_diplomacy: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: Query<(&PlayerId, &FactionPower), With<Player>>,
) {
    let _ = clock;
    for (
        npc_entity,
        npc_tf,
        npc_vision,
        npc_kind,
        npc_look,
        npc_owner,
        npc_relations,
        _skills,
        hunger,
        sleep,
        attack,
        _equipped,
        exploding,
        utility_intent,
    ) in &npcs
    {
        if sleep.sleeping
            || exploding.is_some()
            || matches!(npc_kind, NpcKind::Archer | NpcKind::Monk | NpcKind::Tnt)
        {
            clear_melee_attack_plan(&mut commands, npc_entity);
            clear_melee_posture_plan(&mut commands, npc_entity);
            continue;
        }

        if utility_intent.is_some_and(|intent| intent.kind == NpcUtilityIntentKind::Retreat) {
            clear_melee_attack_plan(&mut commands, npc_entity);
            clear_melee_posture_plan(&mut commands, npc_entity);
            continue;
        }

        let defend_posture = matches!(
            utility_intent.map(|intent| intent.kind),
            Some(NpcUtilityIntentKind::Defend | NpcUtilityIntentKind::Tactical)
        ) && matches!(npc_kind, NpcKind::Lancer | NpcKind::Warrior);

        if defend_posture {
            commands
                .entity(npc_entity)
                .insert(NpcMeleePosturePlan { defend: true });
        } else {
            clear_melee_posture_plan(&mut commands, npc_entity);
        }

        let npc_pos = npc_tf.translation.truncate();
        let effective_vision = Vision::new(
            npc_vision.radius * clock.vision_multiplier(),
            npc_vision.fov_deg,
        );
        let mut best_target = None;
        let mut best_score = f32::MIN;

        for (entity, animal_kind, tf, hp, animal_relations, tamed_by) in &animals_q {
            if entity == npc_entity || tamed_by.is_some_and(|tamed| tamed.0 == npc_entity) {
                continue;
            }
            if matches!(animal_kind, AnimalKind::Sheep) && tamed_by.is_some() {
                continue;
            }
            let animal_pos = tf.translation.truncate();
            if !can_see_target(
                &spatial,
                npc_pos,
                &effective_vision,
                npc_look,
                animal_pos,
                npc_entity,
                entity,
            ) {
                continue;
            }
            let directly_hostile = npc_relations
                .tier_to_entity(entity, RelationClass::Animal)
                .is_hostile();
            let supports_ally = ally_needs_help(
                npc_entity,
                *npc_owner,
                npc_pos,
                animal_pos,
                animal_relations,
                &npc_support_q,
                &faction_diplomacy,
                &faction_power,
            );
            let hunting_food = matches!(animal_kind, AnimalKind::Sheep)
                && tamed_by.is_none()
                && hunger.is_some_and(|hunger| hunger.food <= HUNGER_SEEK_THRESHOLD);
            let hunting_duck = matches!(animal_kind, AnimalKind::Duck)
                && matches!(npc_kind, NpcKind::Goblin)
                && hunger.is_some_and(|hunger| hunger.food <= 72.0);
            let hunting_bird = matches!(animal_kind, AnimalKind::Bird)
                && matches!(npc_kind, NpcKind::Archer)
                && hunger.is_some_and(|hunger| hunger.food <= 72.0);
            if !directly_hostile
                && !supports_ally
                && !hunting_food
                && !hunting_duck
                && !hunting_bird
            {
                continue;
            }
            let dist_sq = npc_pos.distance_squared(animal_pos);
            if dist_sq > attack.range * attack.range {
                continue;
            }
            let dist_cells = dist_sq.sqrt() / CELL_SIZE.x.max(1.0);
            let weakened_bonus = weakened_target_bonus(hp, attack.base_damage);
            let score = if hunting_food || hunting_duck || hunting_bird {
                250.0 + weakened_bonus - dist_cells
            } else {
                weakened_bonus - dist_cells
            };
            if score > best_score {
                best_score = score;
                best_target = Some(entity);
            }
        }

        for (entity, tf, target_owner, hp) in &other_npcs {
            if entity == npc_entity || target_owner == npc_owner {
                continue;
            }
            if !matches!(
                crate::resources::effective_ai_status_between(
                    *npc_owner,
                    *target_owner,
                    &faction_diplomacy,
                    &faction_power
                ),
                crate::resources::FactionDiplomacyStatus::Enemy
            ) {
                continue;
            }
            let target_pos = tf.translation.truncate();
            if !can_see_target(
                &spatial,
                npc_pos,
                &effective_vision,
                npc_look,
                target_pos,
                npc_entity,
                entity,
            ) {
                continue;
            }
            let dist_sq = npc_pos.distance_squared(target_pos);
            if dist_sq > attack.range * attack.range {
                continue;
            }
            let dist_cells = dist_sq.sqrt() / CELL_SIZE.x.max(1.0);
            let score = weakened_target_bonus(hp, attack.base_damage) - dist_cells;
            if score > best_score {
                best_score = score;
                best_target = Some(entity);
            }
        }

        for (entity, tf, target_owner, hp) in &buildings_q {
            if target_owner == npc_owner {
                continue;
            }
            if !matches!(
                crate::resources::effective_ai_status_between(
                    *npc_owner,
                    *target_owner,
                    &faction_diplomacy,
                    &faction_power
                ),
                crate::resources::FactionDiplomacyStatus::Enemy
            ) {
                continue;
            }
            let target_pos = tf.translation.truncate();
            if !can_see_target(
                &spatial,
                npc_pos,
                &effective_vision,
                npc_look,
                target_pos,
                npc_entity,
                entity,
            ) {
                continue;
            }
            let dist_sq = npc_pos.distance_squared(target_pos);
            if dist_sq > attack.range * attack.range {
                continue;
            }
            let dist_cells = dist_sq.sqrt() / CELL_SIZE.x.max(1.0);
            let score = weakened_target_bonus(hp, attack.base_damage) - dist_cells - 0.5;
            if score > best_score {
                best_score = score;
                best_target = Some(entity);
            }
        }

        if let Some(target) = best_target {
            let variant = match npc_kind {
                NpcKind::Goblin => match _equipped.map(|tool| tool.kind) {
                    Some(ItemKind::Axe) => NpcMeleeFxVariant::GoblinAxe,
                    Some(ItemKind::Hammer) => NpcMeleeFxVariant::GoblinHammer,
                    _ => NpcMeleeFxVariant::GoblinSword,
                },
                NpcKind::Lancer => NpcMeleeFxVariant::Lancer,
                NpcKind::Barrel => NpcMeleeFxVariant::BarrelOpen,
                NpcKind::Torch => NpcMeleeFxVariant::Torch,
                NpcKind::Warrior => {
                    if (npc_entity.to_bits() & 1) == 0 {
                        NpcMeleeFxVariant::WarriorAttack1
                    } else {
                        NpcMeleeFxVariant::WarriorAttack2
                    }
                }
                _ => NpcMeleeFxVariant::Lancer,
            };
            commands
                .entity(npc_entity)
                .insert(NpcMeleeAttackPlan { target, variant });
        } else {
            clear_melee_attack_plan(&mut commands, npc_entity);
        }
    }
}

pub(super) fn select_ranged_attack_targets(
    mut commands: Commands,
    clock: Res<GameClock>,
    spatial: SpatialQuery,
    npcs: Query<
        (
            Entity,
            &Transform,
            &Vision,
            &LookDirection,
            &PlayerId,
            &NpcKind,
            &Relations,
            &Sleep,
            &Inventory,
            &NpcRangedAttack,
            Option<&NpcFireArrowSkill>,
            Option<&NpcUtilityIntent>,
        ),
        With<Npc>,
    >,
    npc_support_q: Query<(Entity, &Transform, &Relations, &PlayerId), With<Npc>>,
    other_npcs: Query<(Entity, &Transform, &PlayerId, &NpcKind, &Hp), With<Npc>>,
    buildings_q: Query<(Entity, &Transform, &PlayerId, &Hp), With<Building>>,
    animals_q: Query<
        (
            Entity,
            &AnimalKind,
            &Transform,
            &Hp,
            &Relations,
            Option<&TamedBy>,
        ),
        (With<Animal>, Without<Npc>),
    >,
    faction_diplomacy: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: Query<(&PlayerId, &FactionPower), With<Player>>,
) {
    for (
        npc_entity,
        npc_tf,
        npc_vision,
        npc_look,
        npc_owner,
        _npc_kind,
        npc_relations,
        sleep,
        inventory,
        attack,
        fire_arrow_skill,
        utility_intent,
    ) in &npcs
    {
        if sleep.sleeping || inventory.count(attack.ammo_kind) < attack.ammo_per_shot {
            clear_ranged_attack_plan(&mut commands, npc_entity);
            continue;
        }
        if utility_intent.is_some_and(|intent| intent.kind == NpcUtilityIntentKind::Retreat) {
            clear_ranged_attack_plan(&mut commands, npc_entity);
            continue;
        }

        let low_ammo =
            inventory.count(attack.ammo_kind) <= crate::npcs::NPC_ARCHER_LOW_AMMO_THRESHOLD;
        let npc_pos = npc_tf.translation.truncate();
        let effective_vision = Vision::new(
            npc_vision.radius * clock.vision_multiplier(),
            npc_vision.fov_deg,
        );
        let mut best_target = None;
        let mut best_projectile_kind = ArrowProjectileKind::Normal;
        let mut best_score: Option<(u8, u8, u32, u8, i32)> = None;

        for (entity, animal_kind, tf, hp, animal_relations, tamed_by) in &animals_q {
            if entity == npc_entity || tamed_by.is_some_and(|tamed| tamed.0 == npc_entity) {
                continue;
            }
            let animal_pos = tf.translation.truncate();
            if !can_see_target(
                &spatial,
                npc_pos,
                &effective_vision,
                npc_look,
                animal_pos,
                npc_entity,
                entity,
            ) {
                continue;
            }
            let directly_hostile = npc_relations
                .tier_to_entity(entity, RelationClass::Animal)
                .is_hostile();
            let supports_ally = ally_needs_help(
                npc_entity,
                *npc_owner,
                npc_pos,
                animal_pos,
                animal_relations,
                &npc_support_q,
                &faction_diplomacy,
                &faction_power,
            );
            if !directly_hostile && !supports_ally {
                continue;
            }
            let dist_sq = npc_pos.distance_squared(animal_pos);
            let hp_priority = (target_hp_ratio(hp) * 100.0).round() as u32;
            let score = (
                2,
                if hp.current <= attack.base_damage {
                    0
                } else {
                    1
                },
                hp_priority,
                match animal_kind {
                    AnimalKind::Sheep => 0,
                    AnimalKind::Duck => 1,
                    AnimalKind::Cat => 2,
                    AnimalKind::Rat => 3,
                    AnimalKind::Mouse => 4,
                    AnimalKind::Bird => 5,
                },
                dist_sq.round() as i32,
            );
            if dist_sq <= attack.range * attack.range
                && best_score.map_or(true, |best| score < best)
            {
                best_score = Some(score);
                best_target = Some(entity);
                best_projectile_kind = ArrowProjectileKind::Normal;
            }
        }

        for (entity, tf, target_owner, target_kind, hp) in &other_npcs {
            if entity == npc_entity || target_owner == npc_owner {
                continue;
            }
            if !matches!(
                crate::resources::effective_ai_status_between(
                    *npc_owner,
                    *target_owner,
                    &faction_diplomacy,
                    &faction_power
                ),
                crate::resources::FactionDiplomacyStatus::Enemy
            ) {
                continue;
            }
            let target_pos = tf.translation.truncate();
            if !can_see_target(
                &spatial,
                npc_pos,
                &effective_vision,
                npc_look,
                target_pos,
                npc_entity,
                entity,
            ) {
                continue;
            }
            let dist_sq = npc_pos.distance_squared(target_pos);
            let priority = if matches!(target_kind, NpcKind::Archer) {
                1
            } else {
                0
            };
            let hp_priority = (target_hp_ratio(hp) * 100.0).round() as u32;
            let close_bonus = if dist_sq <= (crate::map::CELL_SIZE.x * 2.4).powi(2) {
                0
            } else {
                1
            };
            let score = (
                priority,
                if hp.current <= attack.base_damage {
                    0
                } else {
                    1
                },
                hp_priority,
                close_bonus,
                dist_sq.round() as i32,
            );
            if dist_sq <= attack.range * attack.range
                && best_score.map_or(true, |best| score < best)
            {
                best_score = Some(score);
                best_target = Some(entity);
                best_projectile_kind =
                    if matches!(attack.projectile_kind, ArrowProjectileKind::Dynamite) {
                        ArrowProjectileKind::Dynamite
                    } else {
                        ArrowProjectileKind::Normal
                    };
            }
        }

        if !low_ammo {
            for (entity, tf, target_owner, hp) in &buildings_q {
                if target_owner == npc_owner {
                    continue;
                }
                if !matches!(
                    crate::resources::effective_ai_status_between(
                        *npc_owner,
                        *target_owner,
                        &faction_diplomacy,
                        &faction_power
                    ),
                    crate::resources::FactionDiplomacyStatus::Enemy
                ) {
                    continue;
                }
                let target_pos = tf.translation.truncate();
                if !can_see_target(
                    &spatial,
                    npc_pos,
                    &effective_vision,
                    npc_look,
                    target_pos,
                    npc_entity,
                    entity,
                ) {
                    continue;
                }
                let dist_sq = npc_pos.distance_squared(target_pos);
                let hp_priority = (target_hp_ratio(hp) * 100.0).round() as u32;
                let score = (
                    4,
                    if hp.current <= attack.base_damage {
                        0
                    } else {
                        1
                    },
                    hp_priority,
                    0,
                    dist_sq.round() as i32,
                );
                if dist_sq <= attack.range * attack.range
                    && best_score.map_or(true, |best| score < best)
                {
                    best_score = Some(score);
                    best_target = Some(entity);
                    best_projectile_kind = if fire_arrow_skill.is_some()
                        && matches!(attack.projectile_kind, ArrowProjectileKind::Fire)
                    {
                        ArrowProjectileKind::Fire
                    } else {
                        ArrowProjectileKind::Normal
                    };
                }
            }
        }

        if let Some(target) = best_target {
            commands.entity(npc_entity).insert(NpcRangedAttackPlan {
                target,
                projectile_kind: best_projectile_kind,
            });
        } else {
            clear_ranged_attack_plan(&mut commands, npc_entity);
        }
    }
}
