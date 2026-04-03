use bevy::prelude::*;
use big_brain::prelude::*;
use big_brain_derive::ScorerBuilder;
use game_types::{Relations, TamedBy};

use crate::{
    animals::Animal,
    buildings::Building,
    map::MapGridDimensions,
    farming::NpcFarmingTask,
    npc_balance::HUNGER_SEEK_THRESHOLD,
    npcs::{Hunger, MapCell, Npc, NpcKind, NpcNeedTuning, ScheduleActivity, Sleep, WorkSchedule},
    resources::{FactionDiplomacy, FactionPower, Player, PlayerId},
    time_of_day::GameClock,
};

use super::{tuned_threshold, worker_has_local_threat};

#[derive(Clone, Component, Debug, ScorerBuilder)]
pub struct WorkerFarmNeedScorer;

#[derive(Clone, Component, Debug, ScorerBuilder)]
pub struct GoblinEconomyNeedScorer;

pub(super) fn worker_farm_need_scorer_system(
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
            &Hunger,
            &WorkSchedule,
            Option<&NpcFarmingTask>,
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
    mut query: Query<(&Actor, &mut Score), With<WorkerFarmNeedScorer>>,
) {
    let current_hour = clock.current_hour_slot();

    for (Actor(actor), mut score) in &mut query {
        let Ok((
            entity,
            kind,
            cell,
            relations,
            owner,
            sleep,
            hunger,
            schedule,
            farming_task,
            need_tuning,
        )) = workers.get(*actor)
        else {
            score.set(0.0);
            continue;
        };
        if !matches!(kind, NpcKind::Settler | NpcKind::Goblin) || sleep.sleeping {
            score.set(0.0);
            continue;
        }

        let scheduled_work = matches!(schedule.activity_at(current_hour), ScheduleActivity::Work);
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
        let hunger_seek_threshold = tuned_threshold(need_tuning, HUNGER_SEEK_THRESHOLD);
        let value = if threatened {
            0.0
        } else if scheduled_work && farming_task.is_some() && hunger.food > hunger_seek_threshold {
            0.79
        } else if scheduled_work && farming_task.is_some() {
            0.55
        } else {
            0.0
        };
        score.set(value);
    }
}

pub(super) fn goblin_economy_need_scorer_system(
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
            &Hunger,
            &WorkSchedule,
            Option<&NpcFarmingTask>,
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
    mut query: Query<(&Actor, &mut Score), With<GoblinEconomyNeedScorer>>,
) {
    let current_hour = clock.current_hour_slot();

    for (Actor(actor), mut score) in &mut query {
        let Ok((
            entity,
            kind,
            cell,
            relations,
            owner,
            sleep,
            hunger,
            schedule,
            farming_task,
            need_tuning,
        )) = workers.get(*actor)
        else {
            score.set(0.0);
            continue;
        };
        if !matches!(kind, NpcKind::Goblin) || sleep.sleeping {
            score.set(0.0);
            continue;
        }

        let scheduled_work = matches!(schedule.activity_at(current_hour), ScheduleActivity::Work);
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
        let hunger_seek_threshold = tuned_threshold(need_tuning, HUNGER_SEEK_THRESHOLD);
        let value = if threatened || !scheduled_work {
            0.0
        } else if farming_task.is_some() && hunger.food > hunger_seek_threshold {
            0.84
        } else if hunger.food > hunger_seek_threshold {
            0.66
        } else {
            0.38
        };
        score.set(value);
    }
}
