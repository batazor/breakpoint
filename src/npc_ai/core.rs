use bevy::prelude::*;
use big_brain::prelude::*;
use big_brain_derive::ScorerBuilder;

use crate::{
    animals::Animal,
    buildings::Building,
    map::MapGridDimensions,
    inventory::{Inventory, ItemKind},
    npc_balance::{
        HUNGER_SEEK_THRESHOLD, MOOD_BREAK_THRESHOLD, MOOD_SOCIAL_THRESHOLD,
        REST_CRITICAL_THRESHOLD, REST_LOW_THRESHOLD,
    },
    npcs::{
        Hunger, MapCell, Npc, NpcKind, NpcMood, NpcNeedTuning, ScheduleActivity, Sleep,
        WorkSchedule,
    },
    resources::{FactionDiplomacy, FactionPower, Player, PlayerId},
    time_of_day::GameClock,
};
use game_types::{Relations, TamedBy};

use super::{
    filters::{uses_civilian_needs_profile, uses_shared_food_profile, uses_shared_rest_profile},
    tuned_threshold, worker_has_local_threat,
};

#[derive(Clone, Component, Debug, ScorerBuilder)]
pub struct NpcRestNeedScorer;

#[derive(Clone, Component, Debug, ScorerBuilder)]
pub struct NpcFoodNeedScorer;

#[derive(Clone, Component, Debug, ScorerBuilder)]
pub struct NpcBreakNeedScorer;

#[derive(Clone, Component, Debug, ScorerBuilder)]
pub struct NpcIdleNeedScorer;

pub(super) fn npc_rest_need_scorer_system(
    map_grid: Res<MapGridDimensions>,
    faction_diplomacy: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: Query<(&PlayerId, &FactionPower), With<Player>>,
    workers: Query<
        (
            Entity,
            &NpcKind,
            &MapCell,
            &Relations,
            &PlayerId,
            &Sleep,
            Option<&NpcNeedTuning>,
        ),
        With<Npc>,
    >,
    animals: Query<
        (
            Entity,
            Option<&MapCell>,
            Option<&Transform>,
            Option<&TamedBy>,
        ),
        (With<Animal>, Without<Npc>),
    >,
    hostile_npcs: Query<(Entity, &Transform, &PlayerId), With<Npc>>,
    hostile_buildings: Query<(&Transform, &PlayerId), With<Building>>,
    mut query: Query<(&Actor, &mut Score), With<NpcRestNeedScorer>>,
) {
    for (Actor(actor), mut score) in &mut query {
        let Ok((entity, kind, cell, relations, owner, sleep, need_tuning)) = workers.get(*actor)
        else {
            score.set(0.0);
            continue;
        };
        if !matches!(kind, NpcKind::Goblin) && !uses_shared_rest_profile(*kind) {
            score.set(0.0);
            continue;
        }
        let threatened = worker_has_local_threat(
            entity,
            *owner,
            cell.0,
            relations,
            &animals,
            &hostile_npcs,
            &hostile_buildings,
            &faction_diplomacy,
            &faction_power,
            &map_grid,
        );
        let rest_critical_threshold = tuned_threshold(need_tuning, REST_CRITICAL_THRESHOLD);
        let rest_low_threshold = tuned_threshold(need_tuning, REST_LOW_THRESHOLD);

        let value = if threatened {
            0.0
        } else if sleep.sleeping {
            0.98
        } else if sleep.rest <= rest_critical_threshold {
            0.96
        } else if sleep.rest <= rest_low_threshold {
            ((rest_low_threshold - sleep.rest) / (rest_low_threshold - rest_critical_threshold))
                .clamp(0.0, 1.0)
                * 0.7
                + 0.22
        } else {
            0.0
        };
        score.set(value);
    }
}

pub(super) fn npc_food_need_scorer_system(
    workers: Query<
        (
            &NpcKind,
            &Sleep,
            &Hunger,
            &Inventory,
            Option<&NpcNeedTuning>,
        ),
        With<Npc>,
    >,
    mut query: Query<(&Actor, &mut Score), With<NpcFoodNeedScorer>>,
) {
    for (Actor(actor), mut score) in &mut query {
        let Ok((kind, sleep, hunger, inventory, need_tuning)) = workers.get(*actor) else {
            score.set(0.0);
            continue;
        };
        if !uses_shared_food_profile(*kind) || sleep.sleeping {
            score.set(0.0);
            continue;
        }

        let has_food_in_inventory = inventory.count(ItemKind::Food) > 0;
        let hunger_seek_threshold = tuned_threshold(need_tuning, HUNGER_SEEK_THRESHOLD);
        let value = if hunger.food > hunger_seek_threshold {
            0.0
        } else if has_food_in_inventory {
            0.9
        } else {
            ((hunger_seek_threshold - hunger.food) / hunger_seek_threshold).clamp(0.0, 1.0) * 0.7
                + 0.2
        };
        score.set(value);
    }
}

pub(super) fn npc_break_need_scorer_system(
    clock: Res<GameClock>,
    map_grid: Res<MapGridDimensions>,
    faction_diplomacy: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: Query<(&PlayerId, &FactionPower), With<Player>>,
    workers: Query<
        (
            Entity,
            &NpcKind,
            &MapCell,
            &Relations,
            &PlayerId,
            &Sleep,
            &NpcMood,
            &WorkSchedule,
            Option<&NpcNeedTuning>,
        ),
        With<Npc>,
    >,
    animals: Query<
        (
            Entity,
            Option<&MapCell>,
            Option<&Transform>,
            Option<&TamedBy>,
        ),
        (With<Animal>, Without<Npc>),
    >,
    hostile_npcs: Query<(Entity, &Transform, &PlayerId), With<Npc>>,
    hostile_buildings: Query<(&Transform, &PlayerId), With<Building>>,
    mut query: Query<(&Actor, &mut Score), With<NpcBreakNeedScorer>>,
) {
    let current_hour = clock.current_hour_slot();

    for (Actor(actor), mut score) in &mut query {
        let Ok((entity, kind, cell, relations, owner, sleep, mood, schedule, need_tuning)) =
            workers.get(*actor)
        else {
            score.set(0.0);
            continue;
        };
        if (!matches!(kind, NpcKind::Goblin) && !uses_civilian_needs_profile(*kind))
            || sleep.sleeping
        {
            score.set(0.0);
            continue;
        }

        let threatened = worker_has_local_threat(
            entity,
            *owner,
            cell.0,
            relations,
            &animals,
            &hostile_npcs,
            &hostile_buildings,
            &faction_diplomacy,
            &faction_power,
            &map_grid,
        );
        let scheduled_free = matches!(schedule.activity_at(current_hour), ScheduleActivity::Free);
        let mood_break_threshold = tuned_threshold(need_tuning, MOOD_BREAK_THRESHOLD);
        let mood_social_threshold = tuned_threshold(need_tuning, MOOD_SOCIAL_THRESHOLD);
        let value = if threatened {
            0.0
        } else if mood.current <= mood_break_threshold {
            0.86
        } else if scheduled_free {
            0.68
        } else if mood.current <= mood_social_threshold {
            0.34
        } else {
            0.0
        };
        score.set(value);
    }
}

pub(super) fn npc_idle_need_scorer_system(
    map_grid: Res<MapGridDimensions>,
    faction_diplomacy: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: Query<(&PlayerId, &FactionPower), With<Player>>,
    workers: Query<(Entity, &NpcKind, &MapCell, &Relations, &PlayerId), With<Npc>>,
    animals: Query<
        (
            Entity,
            Option<&MapCell>,
            Option<&Transform>,
            Option<&TamedBy>,
        ),
        (With<Animal>, Without<Npc>),
    >,
    hostile_npcs: Query<(Entity, &Transform, &PlayerId), With<Npc>>,
    hostile_buildings: Query<(&Transform, &PlayerId), With<Building>>,
    mut query: Query<(&Actor, &mut Score), With<NpcIdleNeedScorer>>,
) {
    for (Actor(actor), mut score) in &mut query {
        let Ok((entity, kind, cell, relations, owner)) = workers.get(*actor) else {
            score.set(0.0);
            continue;
        };
        let threatened = worker_has_local_threat(
            entity,
            *owner,
            cell.0,
            relations,
            &animals,
            &hostile_npcs,
            &hostile_buildings,
            &faction_diplomacy,
            &faction_power,
            &map_grid,
        );
        score.set(
            if (matches!(kind, NpcKind::Goblin) || uses_civilian_needs_profile(*kind))
                && !threatened
            {
                0.21
            } else {
                0.0
            },
        );
    }
}
