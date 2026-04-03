use bevy::{ecs::system::SystemParam, prelude::*};

use crate::buildings::{CampfireAnimation, CastleCore};
use crate::{
    UpdatePhase,
    asset_loading::in_playing_state,
    cats::Cat,
    inventory::{ItemKind, sync_equipped_tools_with_inventory},
    map::{CELL_SIZE, MapGridDimensions, cell_center_local},
    navigation::sync_npc_navigation_agents,
    npc_balance::{HUNGER_SEEK_THRESHOLD, HUNGER_STARVING_THRESHOLD},
    resources::{Player, Stockpile},
};

use super::*;

pub struct NpcBehaviorPlugin;

type AutoEquipNpcQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static MapCell,
        &'static NpcRole,
        &'static Inventory,
        Option<&'static EquippedTool>,
        &'static Relations,
        &'static Sleep,
        &'static PlayerId,
    ),
    With<Npc>,
>;

#[derive(SystemParam)]
struct AutoEquipWorld<'w, 's> {
    map_grid: Res<'w, MapGridDimensions>,
    faction_diplomacy: Query<'w, 's, (&'static PlayerId, &'static FactionDiplomacy), With<Player>>,
    faction_power: Query<'w, 's, (&'static PlayerId, &'static FactionPower), With<Player>>,
    npcs: AutoEquipNpcQuery<'w, 's>,
    animals_q: Query<
        'w,
        's,
        (
            Entity,
            &'static Relations,
            Option<&'static MapCell>,
            Option<&'static Transform>,
            Option<&'static TamedBy>,
        ),
        (With<Animal>, Without<Npc>),
    >,
    hostile_npc_q: Query<'w, 's, (Entity, &'static Transform, &'static PlayerId), With<Npc>>,
    hostile_building_q: Query<'w, 's, (&'static Transform, &'static PlayerId), With<Building>>,
    rock_q: Query<'w, 's, &'static Transform, With<StoneSource>>,
    gold_q: Query<'w, 's, &'static Transform, With<GoldSource>>,
}

const HUNGER_DECAY_PER_SEC: f32 = 0.28;
const HUNGER_EAT_THRESHOLD: f32 = HUNGER_SEEK_THRESHOLD;
const HUNGER_RESTORE_PER_FOOD: f32 = 35.0;
const HUNGER_STARVATION_DAMAGE_PER_SEC: f32 = 1.25;
const NPC_SOCIALIZE_MOOD_THRESHOLD: f32 = -6.0;
const NPC_SOCIALIZE_RANGE_CELLS: i32 = 1;
const NPC_SOCIALIZE_REQUIRED_SECS: f32 = 2.8;
const NPC_SOCIALIZE_COOLDOWN_SECS: f32 = 14.0;
const NPC_NEAR_DEATH_THRESHOLD_RATIO: f32 = 1.0 / 3.0;

impl Plugin for NpcBehaviorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                age_npc_memories,
                auto_socialize_unhappy_npcs,
                auto_equip_npc_tools,
                assign_npc_housing,
                sync_npc_build_power,
                restock_hungry_npcs,
                update_npc_hunger,
                update_npc_sleep,
                update_npc_combat_stress,
                apply_npc_memory_events,
                recompute_npc_mood,
            )
                .chain()
                .before(sync_equipped_tools_with_inventory)
                .before(sync_npc_navigation_agents)
                .in_set(UpdatePhase::Build)
                .run_if(in_playing_state),
        );
    }
}

fn auto_socialize_unhappy_npcs(
    time: Res<Time>,
    map_grid: Res<MapGridDimensions>,
    mut memories: MessageWriter<NpcMemoryEvent>,
    npcs: Query<
        (
            Entity,
            &PlayerId,
            &MapCell,
            &NpcMood,
            &Sleep,
            Option<&NpcMotion>,
        ),
        With<Npc>,
    >,
    mut social_q: Query<(Entity, &mut NpcSocialState), With<Npc>>,
    npc_relations_q: Query<&Relations, With<Npc>>,
    cats: Query<(Entity, &Transform, &Relations), With<Cat>>,
) {
    let snapshot = npcs
        .iter()
        .map(|(entity, owner, cell, mood, sleep, motion)| {
            (
                entity,
                *owner,
                cell.0,
                mood.current,
                sleep.sleeping,
                motion.map(|m| m.goal),
            )
        })
        .collect::<Vec<_>>();
    let mut touched = std::collections::HashSet::new();

    for i in 0..snapshot.len() {
        let (left_entity, left_owner, left_cell, left_mood, left_sleeping, left_motion) =
            snapshot[i];
        if left_sleeping
            || left_mood > NPC_SOCIALIZE_MOOD_THRESHOLD
            || matches!(
                left_motion,
                Some(NpcMotionGoal::Raid | NpcMotionGoal::Tactical | NpcMotionGoal::AcquireFood)
            )
        {
            continue;
        }

        if let (Ok((_, mut left_social)), Ok(left_relations)) = (
            social_q.get_mut(left_entity),
            npc_relations_q.get(left_entity),
        ) {
            if left_social.talk_cooldown_secs <= 0.0 {
                let left_pos = cell_center_local(left_cell, &map_grid);
                let mut best_cat = None;
                let mut best_dist_sq = (CELL_SIZE.x * NPC_SOCIALIZE_RANGE_CELLS as f32 * 1.8)
                    * (CELL_SIZE.x * NPC_SOCIALIZE_RANGE_CELLS as f32 * 1.8);
                for (cat_entity, cat_tf, cat_relations) in &cats {
                    if left_relations
                        .tier_to_entity(cat_entity, RelationClass::Animal)
                        .is_hostile()
                        || cat_relations
                            .tier_to_entity(left_entity, RelationClass::Npc)
                            .is_hostile()
                    {
                        continue;
                    }
                    let dist_sq = left_pos.distance_squared(cat_tf.translation.truncate());
                    if dist_sq <= best_dist_sq {
                        best_dist_sq = dist_sq;
                        best_cat = Some(cat_entity);
                    }
                }
                if let Some(cat_entity) = best_cat {
                    left_social.talk_progress_secs += time.delta_secs();
                    left_social.talk_partner = Some(cat_entity);
                    touched.insert(left_entity);
                    if left_social.talk_progress_secs >= NPC_SOCIALIZE_REQUIRED_SECS {
                        memories.write(NpcMemoryEvent {
                            target: left_entity,
                            kind: NpcMemoryKind::PettedCat,
                            subject: Some(cat_entity),
                            intensity: 2.0,
                            duration_hours: 10.0,
                            source: NpcMemorySource::Social,
                        });
                        left_social.talk_progress_secs = 0.0;
                        left_social.talk_cooldown_secs = NPC_SOCIALIZE_COOLDOWN_SECS;
                    }
                    continue;
                }
            }
        }

        for &(right_entity, right_owner, right_cell, right_mood, right_sleeping, right_motion) in
            snapshot.iter().skip(i + 1)
        {
            if left_owner != right_owner
                || right_sleeping
                || right_mood > NPC_SOCIALIZE_MOOD_THRESHOLD
                || matches!(
                    right_motion,
                    Some(
                        NpcMotionGoal::Raid | NpcMotionGoal::Tactical | NpcMotionGoal::AcquireFood
                    )
                )
            {
                continue;
            }

            let delta = right_cell - left_cell;
            if delta.x.abs().max(delta.y.abs()) > NPC_SOCIALIZE_RANGE_CELLS {
                continue;
            }

            let Ok([(_, mut left_social), (_, mut right_social)]) =
                social_q.get_many_mut([left_entity, right_entity])
            else {
                continue;
            };
            if left_social.talk_cooldown_secs > 0.0 || right_social.talk_cooldown_secs > 0.0 {
                continue;
            }

            let progress = left_social
                .talk_progress_secs
                .min(right_social.talk_progress_secs)
                + time.delta_secs();
            left_social.talk_progress_secs = progress;
            right_social.talk_progress_secs = progress;
            left_social.talk_partner = Some(right_entity);
            right_social.talk_partner = Some(left_entity);
            touched.insert(left_entity);
            touched.insert(right_entity);

            if progress >= NPC_SOCIALIZE_REQUIRED_SECS {
                memories.write(NpcMemoryEvent {
                    target: left_entity,
                    kind: NpcMemoryKind::TalkedToNpc,
                    subject: Some(right_entity),
                    intensity: 1.0,
                    duration_hours: 8.0,
                    source: NpcMemorySource::Social,
                });
                memories.write(NpcMemoryEvent {
                    target: right_entity,
                    kind: NpcMemoryKind::TalkedToNpc,
                    subject: Some(left_entity),
                    intensity: 1.0,
                    duration_hours: 8.0,
                    source: NpcMemorySource::Social,
                });
                left_social.talk_progress_secs = 0.0;
                right_social.talk_progress_secs = 0.0;
                left_social.talk_cooldown_secs = NPC_SOCIALIZE_COOLDOWN_SECS;
                right_social.talk_cooldown_secs = NPC_SOCIALIZE_COOLDOWN_SECS;
            }
            break;
        }
    }

    for (entity, mut social) in &mut social_q {
        social.talk_cooldown_secs = (social.talk_cooldown_secs - time.delta_secs()).max(0.0);
        if touched.contains(&entity) {
            continue;
        }
        social.talk_progress_secs = (social.talk_progress_secs - time.delta_secs() * 1.5).max(0.0);
        if social.talk_progress_secs <= f32::EPSILON {
            social.talk_partner = None;
        }
    }
}

fn age_npc_memories(
    time: Res<Time>,
    clock: Res<GameClock>,
    mut q: Query<(&mut NpcMemoryLog, &mut NpcSocialMemory), With<Npc>>,
) {
    let delta_hours = time.delta_secs() * (24.0 / clock.day_length_secs.max(0.001));
    for (mut log, mut social) in &mut q {
        for entry in &mut log.entries {
            entry.age_hours += delta_hours;
        }
        log.entries.retain(NpcMemoryEntry::is_active);
        for entries in social.by_entity.values_mut() {
            for entry in entries.iter_mut() {
                entry.age_hours += delta_hours;
            }
            entries.retain(|entry| entry.age_hours < 48.0);
        }
        social.by_entity.retain(|_, entries| !entries.is_empty());
    }
}

fn apply_npc_memory_events(
    mut events: MessageReader<NpcMemoryEvent>,
    mut npcs: Query<(&mut NpcMemoryLog, &mut NpcSocialMemory, &NpcTraits, &PlayerId), With<Npc>>,
    mut cat_pet: ResMut<crate::quests::CatPetStatus>,
) {
    for event in events.read() {
        let Ok((mut log, mut social, traits, owner)) = npcs.get_mut(event.target) else {
            continue;
        };
        if event.kind == NpcMemoryKind::PettedCat {
            cat_pet.mark_cat_interaction(owner.0);
        }
        let scaled_intensity = match event.kind {
            NpcMemoryKind::TalkedToNpc | NpcMemoryKind::PettedCat => {
                event.intensity * traits.social_need
            }
            NpcMemoryKind::WasHungry => event.intensity * traits.appetite,
            NpcMemoryKind::SleptPoorly
            | NpcMemoryKind::WasAttacked
            | NpcMemoryKind::NearDeathPanic => event.intensity / traits.stress_resistance.max(0.25),
            _ => event.intensity,
        };
        log.entries.push(NpcMemoryEntry {
            kind: event.kind,
            subject: event.subject,
            age_hours: 0.0,
            duration_hours: event.duration_hours.max(0.1),
            intensity: scaled_intensity.max(0.1),
            source: event.source,
        });

        if let Some(subject) = event.subject {
            let social_entry = match event.kind {
                NpcMemoryKind::TalkedToNpc => Some(NpcSocialMemoryEntry {
                    kind: NpcSocialMemoryKind::PleasantTalk,
                    age_hours: 0.0,
                    impact: 4,
                }),
                NpcMemoryKind::PettedCat => Some(NpcSocialMemoryEntry {
                    kind: NpcSocialMemoryKind::PleasantTalk,
                    age_hours: 0.0,
                    impact: 8,
                }),
                NpcMemoryKind::WasAttacked => Some(NpcSocialMemoryEntry {
                    kind: NpcSocialMemoryKind::WasAttacked,
                    age_hours: 0.0,
                    impact: -28,
                }),
                _ => None,
            };
            if let Some(entry) = social_entry {
                social.by_entity.entry(subject).or_default().push(entry);
            }
        }
    }
}

fn recompute_npc_mood(
    time: Res<Time>,
    mut q: Query<(&Hunger, &Sleep, &Hp, &NpcMemoryLog, &mut NpcMood), With<Npc>>,
) {
    for (hunger, sleep, hp, log, mut mood) in &mut q {
        let hunger_penalty = -(1.0 - hunger.ratio()) * 12.0;
        let sleep_penalty = -(1.0 - (sleep.rest / 100.0).clamp(0.0, 1.0)) * 10.0;
        let health_penalty = -(1.0 - (hp.current as f32 / hp.max.max(1) as f32)) * 8.0;
        let memory_effect: f32 = log.entries.iter().map(NpcMemoryEntry::mood_effect).sum();
        mood.target = hunger_penalty + sleep_penalty + health_penalty + memory_effect;
        let smoothing = (time.delta_secs() * 1.8).clamp(0.0, 1.0);
        mood.current += (mood.target - mood.current) * smoothing;
    }
}

fn update_npc_combat_stress(
    mut memories: MessageWriter<NpcMemoryEvent>,
    mut npcs: Query<(Entity, &Hp, &mut NpcMemoryState), With<Npc>>,
) {
    for (entity, hp, mut memory_state) in &mut npcs {
        let hp_ratio = hp.current as f32 / hp.max.max(1) as f32;
        let near_death_now = hp.current > 0 && hp_ratio <= NPC_NEAR_DEATH_THRESHOLD_RATIO;

        if near_death_now && !memory_state.was_near_death {
            memories.write(NpcMemoryEvent {
                target: entity,
                kind: NpcMemoryKind::NearDeathPanic,
                subject: None,
                intensity: (1.0 + (NPC_NEAR_DEATH_THRESHOLD_RATIO - hp_ratio).max(0.0) * 2.0)
                    .clamp(1.0, 1.8),
                duration_hours: 16.0,
                source: NpcMemorySource::Combat,
            });
        }

        memory_state.was_near_death = near_death_now;
    }
}

fn restock_hungry_npcs(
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
    mut npcs: Query<(&PlayerId, &MapCell, &Hunger, &mut Inventory, &Sleep), With<Npc>>,
    mut players: Query<(&PlayerId, &mut Stockpile), With<Player>>,
) {
    for (owner, cell, hunger, mut inventory, sleep) in &mut npcs {
        if sleep.sleeping
            || hunger.food > HUNGER_SEEK_THRESHOLD
            || inventory.count(ItemKind::Food) > 0
        {
            continue;
        }

        let near_campfire = campfires.iter().any(|(building_owner, footprint)| {
            *building_owner == *owner && footprint_adjacent_to_cell(footprint, cell.0)
        });
        let near_castle = castles.iter().any(|(building_owner, footprint)| {
            *building_owner == *owner && footprint_adjacent_to_cell(footprint, cell.0)
        });
        if !near_campfire && !near_castle {
            continue;
        }

        let Some((_, mut stockpile)) = players.iter_mut().find(|(id, _)| *id == owner) else {
            continue;
        };
        if stockpile.food == 0 {
            continue;
        }

        if inventory.add_item(ItemKind::Food, 1) == 0 {
            stockpile.food -= 1;
        }
    }
}

fn auto_equip_npc_tools(mut commands: Commands, world: AutoEquipWorld) {
    for (entity, npc_cell, role, inventory, equipped, relations, sleep, owner) in &world.npcs {
        if sleep.sleeping {
            continue;
        }
        let enemy_nearby =
            world
                .animals_q
                .iter()
                .any(|(animal_entity, _, animal_cell, animal_tf, tamed_by)| {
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
                                        .distance(cell_center_local(npc_cell.0, &*world.map_grid))
                                        <= CELL_SIZE.x * 3.0
                                })
                            })
                            .unwrap_or(false)
                })
                || world
                    .hostile_npc_q
                    .iter()
                    .any(|(other_entity, other_tf, other_owner)| {
                        other_entity != entity
                            && matches!(
                                effective_ai_status_between(
                                    *owner,
                                    *other_owner,
                                    &world.faction_diplomacy,
                                    &world.faction_power,
                                ),
                                FactionDiplomacyStatus::Enemy
                            )
                            && other_tf
                                .translation
                                .truncate()
                                .distance(cell_center_local(npc_cell.0, &*world.map_grid))
                                <= CELL_SIZE.x * 4.0
                    })
                || world
                    .hostile_building_q
                    .iter()
                    .any(|(building_tf, building_owner)| {
                        matches!(
                            effective_ai_status_between(
                                *owner,
                                *building_owner,
                                &world.faction_diplomacy,
                                &world.faction_power,
                            ),
                            FactionDiplomacyStatus::Enemy
                        ) && building_tf
                            .translation
                            .truncate()
                            .distance(cell_center_local(npc_cell.0, &*world.map_grid))
                            <= CELL_SIZE.x * 4.0
                    });
        let npc_pos = cell_center_local(npc_cell.0, &*world.map_grid);
        let mineable_nearby = world
            .rock_q
            .iter()
            .any(|tf| tf.translation.truncate().distance(npc_pos) <= CELL_SIZE.x * 2.2)
            || world
                .gold_q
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
                NpcRole::Barrel => None,
                NpcRole::Tnt => None,
                NpcRole::Torch => None,
                NpcRole::Goblin if inventory.has_tool(ItemKind::Hammer) => Some(ItemKind::Hammer),
                NpcRole::Lancer => None,
                NpcRole::Monk => None,
                NpcRole::Settler if inventory.has_tool(ItemKind::Axe) => Some(ItemKind::Axe),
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
                commands
                    .entity(entity)
                    .insert(EquippedTool { kind: desired });
            }
            (Some(_), None) => {
                commands.entity(entity).remove::<EquippedTool>();
            }
            (None, None) => {}
        }

        if matches!(role, NpcRole::Lancer | NpcRole::Barrel | NpcRole::Torch) {
            if enemy_nearby {
                commands.entity(entity).insert(NpcCombatAlert);
            } else {
                commands.entity(entity).remove::<NpcCombatAlert>();
            }
        }
    }
}

fn update_npc_hunger(
    time: Res<Time>,
    mut memories: MessageWriter<NpcMemoryEvent>,
    mut npcs: Query<
        (
            Entity,
            &mut Hunger,
            &mut Hp,
            &mut Inventory,
            &mut NpcMemoryState,
        ),
        With<Npc>,
    >,
) {
    for (entity, mut hunger, mut hp, mut inventory, mut memory_state) in &mut npcs {
        hunger.food = (hunger.food - time.delta_secs() * HUNGER_DECAY_PER_SEC).max(0.0);

        let hungry_now = hunger.food <= HUNGER_STARVING_THRESHOLD;
        if hungry_now && !memory_state.was_hungry {
            memories.write(NpcMemoryEvent {
                target: entity,
                kind: NpcMemoryKind::WasHungry,
                subject: None,
                intensity: 1.0,
                duration_hours: 8.0,
                source: NpcMemorySource::Need,
            });
        }

        while hunger.food <= HUNGER_EAT_THRESHOLD {
            if inventory.remove_item(ItemKind::Food, 1) != 0 {
                break;
            }

            hunger.food = (hunger.food + HUNGER_RESTORE_PER_FOOD).min(Hunger::MAX);
            memories.write(NpcMemoryEvent {
                target: entity,
                kind: NpcMemoryKind::AteFood,
                subject: None,
                intensity: 1.0,
                duration_hours: 4.0,
                source: NpcMemorySource::Need,
            });
        }
        memory_state.was_hungry = hungry_now;

        if hunger.food > HUNGER_STARVING_THRESHOLD || hp.current == 0 {
            hunger.damage_bank = 0.0;
            continue;
        }

        hunger.damage_bank += time.delta_secs() * HUNGER_STARVATION_DAMAGE_PER_SEC;
        while hunger.damage_bank >= 1.0 && hp.current > 0 {
            hunger.damage_bank -= 1.0;
            hp.current -= 1;
        }
    }
}

fn footprint_adjacent_to_cell(footprint: &BuildingFootprint, cell: IVec2) -> bool {
    footprint.cells().any(|occupied| {
        let delta = occupied - cell;
        delta.x.abs() + delta.y.abs() <= 1
    })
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
    mut memories: MessageWriter<NpcMemoryEvent>,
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
            Entity,
            &MapCell,
            &WorkSchedule,
            &mut Sleep,
            &mut Hp,
            &mut NpcMemoryState,
            Option<&ResidentOf>,
        ),
        With<Npc>,
    >,
) {
    let current_hour = clock.current_hour_slot();

    for (entity, cell, schedule, mut sleep, mut hp, mut memory_state, resident_of) in &mut npcs {
        let scheduled_activity = schedule.activity_at(current_hour);
        let scheduled_sleep = matches!(scheduled_activity, ScheduleActivity::Sleep);
        let scheduled_free = matches!(scheduled_activity, ScheduleActivity::Free);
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
            if scheduled_free {
                let rest_delta = if sheltered {
                    FREE_REST_RECOVERY_HOUSE_PER_SEC
                } else {
                    FREE_REST_RECOVERY_ROUGH_PER_SEC
                };
                sleep.rest = (sleep.rest + time.delta_secs() * rest_delta
                    - time.delta_secs() * FREE_REST_DECAY_PER_SEC)
                    .clamp(0.0, SLEEP_MAX);
            } else {
                sleep.rest = (sleep.rest - time.delta_secs() * SLEEP_DECAY_PER_SEC).max(0.0);
            }
            if sleep.rest <= SLEEP_START_THRESHOLD {
                sleep.sleeping = true;
            } else if scheduled_sleep && sleep.rest < SLEEP_WAKE_THRESHOLD {
                // Night schedule: lie down only if rest is not already topped off.
                sleep.sleeping = true;
            }
        }

        let sleep_deprived_now = sleep.rest <= SLEEP_EXHAUSTED_THRESHOLD;
        if sleep_deprived_now && !memory_state.was_sleep_deprived {
            memories.write(NpcMemoryEvent {
                target: entity,
                kind: NpcMemoryKind::SleptPoorly,
                subject: None,
                intensity: 1.0,
                duration_hours: 12.0,
                source: NpcMemorySource::Need,
            });
        }
        if memory_state.was_sleeping && !sleep.sleeping && sleep.rest >= SLEEP_WAKE_THRESHOLD {
            memories.write(NpcMemoryEvent {
                target: entity,
                kind: NpcMemoryKind::SleptWell,
                subject: None,
                intensity: (sleep.rest / SLEEP_MAX).clamp(0.5, 1.0),
                duration_hours: 10.0,
                source: NpcMemorySource::Need,
            });
        }
        memory_state.was_sleep_deprived = sleep_deprived_now;
        memory_state.was_sleeping = sleep.sleeping;
    }
}

fn sync_npc_build_power(
    mut q: Query<
        (
            &NpcSkills,
            &NpcMood,
            &mut NpcBuildPower,
            Option<&EquippedTool>,
        ),
        With<Npc>,
    >,
) {
    for (skills, mood, mut build_power, equipped) in &mut q {
        let tool_multiplier = equipped
            .and_then(|tool| tool.kind.tool_spec())
            .map(|spec| spec.build_speed_multiplier)
            .unwrap_or(1.0);
        let mood_multiplier = if mood.current >= 0.0 {
            1.0
        } else {
            (1.0 + mood.current / 60.0).clamp(0.72, 1.0)
        };
        build_power.speed_multiplier =
            tool_multiplier * skills.construction_speed_multiplier() * mood_multiplier;
    }
}
