//! Экономика запасов и торговля между фракциями.

use bevy::prelude::*;
use game_types::{GameBalance, RelationClass, Relations, TamedBy};

use crate::buildings::{
    Building, BuildingLevel, castle_storage_capacity, highest_castle_level_for_owner,
};
use crate::{animals::Animal, npcs::Npc};
pub use crate::factions::{
    Faction, FactionDiplomacy, FactionDiplomacyStatus, FactionKind, FactionPower, Player, PlayerId,
    effective_ai_relation_score_between, effective_ai_status_between,
    faction_raid_aggression_between, generated_faction_relation_score, refresh_faction_power,
};
pub use crate::match_setup::{MatchSetup, setup_faction_starts, setup_players};

pub(crate) fn queue_despawn_if_exists(commands: &mut Commands, entity: Entity) {
    commands.queue(move |world: &mut World| {
        if world.entities().contains(entity) {
            let _ = world.despawn(entity);
        }
    });
}

/// Запасы: еда, древесина («дерево»), камень, золото.
#[derive(
    Component,
    Clone,
    Copy,
    Debug,
    Default,
    serde::Serialize,
    serde::Deserialize,
)]
pub struct Stockpile {
    pub food: u32,
    pub wood: u32,
    pub stone: u32,
    pub gold: u32,
}

impl Stockpile {
    pub fn clamp_each_to(&mut self, cap: u32) {
        self.food = self.food.min(cap);
        self.wood = self.wood.min(cap);
        self.stone = self.stone.min(cap);
        self.gold = self.gold.min(cap);
    }
}

pub fn clamp_stockpiles_to_castle_capacity(
    castles: Query<(&PlayerId, &Building, &BuildingLevel), With<Building>>,
    mut players: Query<(&PlayerId, &mut Stockpile), With<Player>>,
) {
    for (owner, mut stockpile) in &mut players {
        let castle_level = highest_castle_level_for_owner(*owner, &castles);
        if castle_level == 0 {
            continue;
        }
        stockpile.clamp_each_to(castle_storage_capacity(castle_level));
    }
}

pub fn trade_between_factions(
    time: Res<Time>,
    diplomacy_q: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    power_q: Query<(&PlayerId, &FactionPower), With<Player>>,
    mut players: ParamSet<(
        Query<(Entity, &PlayerId, &Stockpile), With<Player>>,
        Query<&mut Stockpile, With<Player>>,
    )>,
    mut timer: Local<Option<Timer>>,
) {
    let timer = timer.get_or_insert_with(|| Timer::from_seconds(3.5, TimerMode::Repeating));
    timer.tick(time.delta());
    if !timer.just_finished() {
        return;
    }

    let snapshot = players
        .p0()
        .iter()
        .map(|(entity, id, stockpile)| (entity, *id, stockpile.clone()))
        .collect::<Vec<_>>();

    for i in 0..snapshot.len() {
        for j in (i + 1)..snapshot.len() {
            let (entity_a, id_a, stock_a) = &snapshot[i];
            let (entity_b, id_b, stock_b) = &snapshot[j];
            let status = effective_ai_status_between(*id_a, *id_b, &diplomacy_q, &power_q);
            if matches!(status, FactionDiplomacyStatus::Enemy) {
                continue;
            }

            let trade_unit = if matches!(status, FactionDiplomacyStatus::Ally) {
                10
            } else {
                4
            };

            let mut player_stocks = players.p1();
            let Ok([mut left, mut right]) = player_stocks.get_many_mut([*entity_a, *entity_b])
            else {
                continue;
            };

            balance_resource(&mut left.food, &mut right.food, trade_unit);
            balance_resource(&mut left.wood, &mut right.wood, trade_unit);
            balance_resource(&mut left.stone, &mut right.stone, trade_unit);
            balance_resource(&mut left.gold, &mut right.gold, trade_unit / 2);

            let _ = (stock_a, stock_b);
        }
    }
}

pub fn drift_relationships_toward_baselines(
    balance: Res<GameBalance>,
    clock: Res<crate::time_of_day::GameClock>,
    mut last_processed_day: Local<Option<u32>>,
    mut diplomacy_q: Query<(&PlayerId, &mut FactionDiplomacy), With<Player>>,
    mut relations_q: Query<(Entity, &mut Relations)>,
    target_classes: Query<&RelationClass>,
    npc_owners: Query<&PlayerId, With<Npc>>,
    animal_tamed_by: Query<&TamedBy, With<Animal>>,
) {
    let Some(previous_day) = *last_processed_day else {
        *last_processed_day = Some(clock.day);
        return;
    };

    if clock.day <= previous_day {
        return;
    }

    let drift = balance.relationship_drift;
    for _ in previous_day..clock.day {
        drift_faction_diplomacy_once(&mut diplomacy_q, &balance, drift.faction_daily_step);
        drift_entity_relations_once(
            &mut relations_q,
            &target_classes,
            &npc_owners,
            &animal_tamed_by,
            &diplomacy_q,
            drift,
        );
    }

    *last_processed_day = Some(clock.day);
}

fn drift_faction_diplomacy_once(
    diplomacy_q: &mut Query<(&PlayerId, &mut FactionDiplomacy), With<Player>>,
    balance: &GameBalance,
    daily_step: i16,
) {
    for (owner, mut diplomacy) in diplomacy_q.iter_mut() {
        for (&other, score) in &mut diplomacy.scores {
            let baseline = generated_faction_relation_score(*owner, other, balance);
            *score = step_relation_toward(*score, baseline, daily_step);
        }
    }
}

fn drift_entity_relations_once(
    relations_q: &mut Query<(Entity, &mut Relations)>,
    target_classes: &Query<&RelationClass>,
    npc_owners: &Query<&PlayerId, With<Npc>>,
    animal_tamed_by: &Query<&TamedBy, With<Animal>>,
    diplomacy_q: &Query<(&PlayerId, &mut FactionDiplomacy), With<Player>>,
    drift: game_types::RelationshipDriftBalance,
) {
    for (owner_entity, mut relations) in relations_q.iter_mut() {
        relations.npc_default =
            step_relation_toward(relations.npc_default, 0, drift.default_daily_step);
        relations.animal_default =
            step_relation_toward(relations.animal_default, 0, drift.default_daily_step);

        let npc_default = relations.npc_default;
        let animal_default = relations.animal_default;
        let source_owner = resolve_entity_owner(owner_entity, npc_owners, animal_tamed_by);
        let mut stale_targets = Vec::new();

        for (&target, score) in &mut relations.explicit {
            let Ok(class) = target_classes.get(target) else {
                stale_targets.push(target);
                continue;
            };
            let baseline = relation_baseline_for_target(
                *class,
                npc_default,
                animal_default,
                source_owner,
                resolve_entity_owner(target, npc_owners, animal_tamed_by),
                diplomacy_q,
                drift,
            );
            *score = step_relation_toward(*score, baseline, drift.explicit_daily_step);
        }

        for target in stale_targets {
            relations.explicit.remove(&target);
        }
    }
}

fn relation_baseline_for_target(
    class: RelationClass,
    npc_default: i16,
    animal_default: i16,
    source_owner: Option<PlayerId>,
    target_owner: Option<PlayerId>,
    diplomacy_q: &Query<(&PlayerId, &mut FactionDiplomacy), With<Player>>,
    drift: game_types::RelationshipDriftBalance,
) -> i16 {
    let class_default = match class {
        RelationClass::Npc => npc_default,
        RelationClass::Animal => animal_default,
    };

    let Some(source_owner) = source_owner else {
        return class_default;
    };
    let Some(target_owner) = target_owner else {
        return class_default;
    };

    if source_owner == target_owner {
        return class_default.max(drift.same_faction_baseline);
    }

    match diplomacy_q
        .iter()
        .find(|(id, _)| **id == source_owner)
        .map(|(_, diplomacy)| diplomacy.score_to(target_owner))
        .map(FactionDiplomacyStatus::from_score)
    {
        Some(FactionDiplomacyStatus::Ally) => class_default.max(drift.ally_faction_baseline),
        Some(FactionDiplomacyStatus::Enemy) => class_default.min(drift.enemy_faction_baseline),
        _ => class_default,
    }
}

fn resolve_entity_owner(
    entity: Entity,
    npc_owners: &Query<&PlayerId, With<Npc>>,
    animal_tamed_by: &Query<&TamedBy, With<Animal>>,
) -> Option<PlayerId> {
    if let Ok(owner) = npc_owners.get(entity) {
        return Some(*owner);
    }

    let tamed_by = animal_tamed_by.get(entity).ok()?;
    npc_owners.get(tamed_by.0).ok().copied()
}

fn step_relation_toward(current: i16, target: i16, step: i16) -> i16 {
    if current < target {
        (current + step).min(target)
    } else if current > target {
        (current - step).max(target)
    } else {
        current
    }
}

fn balance_resource(a: &mut u32, b: &mut u32, unit: u32) {
    if *a > *b + unit * 3 {
        let transfer = ((*a - *b) / 4).min(unit).min(*a);
        *a -= transfer;
        *b += transfer;
    } else if *b > *a + unit * 3 {
        let transfer = ((*b - *a) / 4).min(unit).min(*b);
        *b -= transfer;
        *a += transfer;
    }
}
