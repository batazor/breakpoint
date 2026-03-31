use bevy::prelude::*;

use crate::{
    UpdatePhase,
    inventory::sync_equipped_tools_with_inventory,
    navigation::sync_npc_navigation_agents,
};

use super::*;

pub struct NpcBehaviorPlugin;

impl Plugin for NpcBehaviorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                auto_equip_npc_tools,
                assign_npc_housing,
                sync_npc_build_power,
                update_npc_sleep,
            )
                .chain()
                .before(sync_equipped_tools_with_inventory)
                .before(sync_npc_navigation_agents)
                .in_set(UpdatePhase::Build),
        );
    }
}

fn auto_equip_npc_tools(
    mut commands: Commands,
    faction_diplomacy: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: Query<(&PlayerId, &FactionPower), With<Player>>,
    npcs: Query<
        (
            Entity,
            &MapCell,
            &NpcRole,
            &Inventory,
            Option<&EquippedTool>,
            &Relations,
            &Sleep,
            &PlayerId,
        ),
        With<Npc>,
    >,
    animals_q: Query<
        (
            Entity,
            &Relations,
            Option<&MapCell>,
            Option<&Transform>,
            Option<&TamedBy>,
        ),
        (With<Animal>, Without<Npc>),
    >,
    hostile_npc_q: Query<(Entity, &Transform, &PlayerId), With<Npc>>,
    hostile_building_q: Query<(&Transform, &PlayerId), With<Building>>,
    rock_q: Query<&Transform, With<StoneSource>>,
    gold_q: Query<&Transform, With<GoldSource>>,
) {
    for (entity, npc_cell, role, inventory, equipped, relations, sleep, owner) in &npcs {
        if sleep.sleeping {
            continue;
        }
        let enemy_nearby = animals_q.iter().any(
            |(animal_entity, _, animal_cell, animal_tf, tamed_by)| {
                tamed_by.is_none_or(|tamed| tamed.0 != entity)
                    && relations
                        .tier_to_entity(animal_entity, RelationClass::Animal)
                        .is_hostile()
                    && animal_cell
                        .map(|cell| (cell.0 - npc_cell.0).as_vec2().length() <= 3.0)
                        .or_else(|| {
                            animal_tf.map(|tf| {
                                tf.translation
                                    .truncate()
                                    .distance(cell_center_local(npc_cell.0))
                                    <= CELL_SIZE.x * 3.0
                            })
                        })
                        .unwrap_or(false)
            },
        ) || hostile_npc_q.iter().any(
            |(other_entity, other_tf, other_owner)| {
                other_entity != entity
                    && matches!(
                        effective_ai_status_between(
                            *owner,
                            *other_owner,
                            &faction_diplomacy,
                            &faction_power,
                        ),
                        FactionDiplomacyStatus::Enemy
                    )
                    && other_tf
                        .translation
                        .truncate()
                        .distance(cell_center_local(npc_cell.0))
                        <= CELL_SIZE.x * 4.0
            },
        ) || hostile_building_q
            .iter()
            .any(|(building_tf, building_owner)| {
                matches!(
                    effective_ai_status_between(
                        *owner,
                        *building_owner,
                        &faction_diplomacy,
                        &faction_power,
                    ),
                    FactionDiplomacyStatus::Enemy
                ) && building_tf
                    .translation
                    .truncate()
                    .distance(cell_center_local(npc_cell.0))
                    <= CELL_SIZE.x * 4.0
            });
        let npc_pos = cell_center_local(npc_cell.0);
        let mineable_nearby = rock_q
            .iter()
            .any(|tf| tf.translation.truncate().distance(npc_pos) <= CELL_SIZE.x * 2.2)
            || gold_q
                .iter()
                .any(|tf| tf.translation.truncate().distance(npc_pos) <= CELL_SIZE.x * 2.2);

        let desired = if enemy_nearby {
            if inventory.has_tool(ItemKind::Axe) {
                Some(ItemKind::Axe)
            } else if inventory.has_tool(ItemKind::Sword) {
                Some(ItemKind::Sword)
            } else if inventory.has_tool(ItemKind::Pickaxe) {
                Some(ItemKind::Pickaxe)
            } else if inventory.has_tool(ItemKind::Hammer) {
                Some(ItemKind::Hammer)
            } else {
                None
            }
        } else if mineable_nearby && inventory.has_tool(ItemKind::Pickaxe) {
            Some(ItemKind::Pickaxe)
        } else {
            match role {
                NpcRole::Builder if inventory.has_tool(ItemKind::Hammer) => Some(ItemKind::Hammer),
                NpcRole::Miner if inventory.has_tool(ItemKind::Pickaxe) => Some(ItemKind::Pickaxe),
                NpcRole::Lancer => None,
                NpcRole::Monk => None,
                NpcRole::Pawn if inventory.has_tool(ItemKind::Axe) => Some(ItemKind::Axe),
                NpcRole::Warrior if inventory.has_tool(ItemKind::Sword) => Some(ItemKind::Sword),
                NpcRole::Soldier if inventory.has_tool(ItemKind::Axe) => Some(ItemKind::Axe),
                NpcRole::Archer => None,
                NpcRole::Noble if inventory.has_tool(ItemKind::Sword) => Some(ItemKind::Sword),
                NpcRole::Farmer | NpcRole::AnimalKeeper => None,
                _ if inventory.has_tool(ItemKind::Hammer) => Some(ItemKind::Hammer),
                _ if inventory.has_tool(ItemKind::Pickaxe) => Some(ItemKind::Pickaxe),
                _ if inventory.has_tool(ItemKind::Sword) => Some(ItemKind::Sword),
                _ if inventory.has_tool(ItemKind::Axe) => Some(ItemKind::Axe),
                _ => None,
            }
        };

        match (equipped.map(|tool| tool.kind), desired) {
            (Some(current), Some(desired)) if current == desired => {}
            (_, Some(desired)) => {
                commands.entity(entity).insert(EquippedTool { kind: desired });
            }
            (Some(_), None) => {
                commands.entity(entity).remove::<EquippedTool>();
            }
            (None, None) => {}
        }

        if matches!(role, NpcRole::Lancer) {
            if enemy_nearby {
                commands.entity(entity).insert(NpcCombatAlert);
            } else {
                commands.entity(entity).remove::<NpcCombatAlert>();
            }
        }
    }
}

fn assign_npc_housing(
    houses: Query<(Entity, &PlayerId, &HouseResidence), (With<Building>, Without<BuildingUpgrade>)>,
    monasteries: Query<
        (Entity, &PlayerId, &MonasteryResidence),
        (With<Building>, Without<BuildingUpgrade>),
    >,
    npcs: Query<(Entity, &PlayerId, &NpcKind, Option<&ResidentOf>), With<Npc>>,
    mut commands: Commands,
) {
    let mut house_slots: HashMap<Entity, (PlayerId, usize, usize)> = houses
        .iter()
        .map(|(entity, owner, house)| (entity, (*owner, house.capacity as usize, 0)))
        .collect();
    let mut monastery_slots: HashMap<Entity, (PlayerId, usize, usize)> = monasteries
        .iter()
        .map(|(entity, owner, monastery)| (entity, (*owner, monastery.capacity as usize, 0)))
        .collect();

    let mut desired_assignments = Vec::new();
    for (npc_entity, owner, kind, resident_of) in &npcs {
        let assigned = resident_of.and_then(|resident| {
            if matches!(kind, NpcKind::Monk) {
                let (monastery_owner, capacity, used) = monastery_slots.get_mut(&resident.0)?;
                if *monastery_owner != *owner || *used >= *capacity {
                    return None;
                }
                *used += 1;
                Some(resident.0)
            } else {
                let (house_owner, capacity, used) = house_slots.get_mut(&resident.0)?;
                if *house_owner != *owner || *used >= *capacity {
                    return None;
                }
                *used += 1;
                Some(resident.0)
            }
        });
        desired_assignments.push((npc_entity, *owner, *kind, assigned));
    }

    for (_, owner, kind, assigned) in &mut desired_assignments {
        if assigned.is_some() {
            continue;
        }
        if matches!(kind, NpcKind::Monk) {
            if let Some((&monastery_entity, (_, _capacity, used))) = monastery_slots
                .iter_mut()
                .find(|(_, (monastery_owner, capacity, used))| {
                    *monastery_owner == *owner && *used < *capacity
                })
            {
                *used += 1;
                *assigned = Some(monastery_entity);
            }
        } else if let Some((&house_entity, (_, _capacity, used))) = house_slots
            .iter_mut()
            .find(|(_, (house_owner, capacity, used))| *house_owner == *owner && *used < *capacity)
        {
            *used += 1;
            *assigned = Some(house_entity);
        }
    }

    for (npc_entity, _, _, assigned) in desired_assignments {
        if let Some(house_entity) = assigned {
            commands.entity(npc_entity).insert(ResidentOf(house_entity));
        } else {
            commands.entity(npc_entity).remove::<ResidentOf>();
        }
    }
}

fn update_npc_sleep(
    time: Res<Time>,
    clock: Res<GameClock>,
    residences: Query<
        &crate::buildings::BuildingFootprint,
        (
            With<Building>,
            Or<(With<HouseResidence>, With<MonasteryResidence>)>,
            Without<BuildingUpgrade>,
        ),
    >,
    mut npcs: Query<
        (
            &MapCell,
            &WorkSchedule,
            &mut Sleep,
            &mut Hp,
            Option<&ResidentOf>,
        ),
        With<Npc>,
    >,
) {
    let current_hour = clock.current_hour_slot();

    for (cell, schedule, mut sleep, mut hp, resident_of) in &mut npcs {
        let scheduled_sleep = schedule.sleep_hours[current_hour];
        let sheltered = resident_of
            .and_then(|resident| residences.get(resident.0).ok())
            .is_some_and(|footprint| footprint.cells().any(|occupied| occupied == cell.0));
        if sleep.sleeping {
            let rest_gain = if sheltered {
                SLEEP_RECOVERY_HOUSE_PER_SEC
            } else {
                SLEEP_RECOVERY_ROUGH_PER_SEC
            };
            sleep.rest = (sleep.rest + time.delta_secs() * rest_gain).min(SLEEP_MAX);
            sleep.heal_bank += time.delta_secs()
                * if sheltered {
                    SLEEP_HEAL_HOUSE_PER_SEC
                } else {
                    SLEEP_HEAL_ROUGH_PER_SEC
                };
            while sleep.heal_bank >= 1.0 {
                sleep.heal_bank -= 1.0;
                hp.current = (hp.current + 1).min(hp.max);
            }
            if !scheduled_sleep && sleep.rest >= SLEEP_WAKE_THRESHOLD {
                sleep.sleeping = false;
            }
        } else {
            sleep.rest = (sleep.rest - time.delta_secs() * SLEEP_DECAY_PER_SEC).max(0.0);
            if scheduled_sleep || sleep.rest <= SLEEP_START_THRESHOLD {
                sleep.sleeping = true;
            }
        }
    }
}

fn sync_npc_build_power(
    mut q: Query<(&NpcSkills, &mut NpcBuildPower, Option<&EquippedTool>), With<Npc>>,
) {
    for (skills, mut build_power, equipped) in &mut q {
        let tool_multiplier = equipped
            .and_then(|tool| tool.kind.tool_spec())
            .map(|spec| spec.build_speed_multiplier)
            .unwrap_or(1.0);
        build_power.speed_multiplier = tool_multiplier * skills.construction_speed_multiplier();
    }
}
