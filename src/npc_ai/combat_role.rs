use bevy::prelude::*;
use big_brain::prelude::*;
use big_brain_derive::ScorerBuilder;

use crate::{
    faction_ai::{FactionAiDirective, FactionAiRuntime, faction_ai_directive_for},
    npcs::{Npc, NpcKind, ScheduleActivity, Sleep, WorkSchedule},
    resources::PlayerId,
    time_of_day::GameClock,
};
use game_types::Hp;

use super::filters::is_combat_kind;

const COMBAT_RETREAT_HP_RATIO: f32 = 1.0 / 3.0;

#[derive(Clone, Component, Debug, ScorerBuilder)]
pub struct CombatRaidDirectiveScorer;

#[derive(Clone, Component, Debug, ScorerBuilder)]
pub struct CombatDefendDirectiveScorer;

#[derive(Clone, Component, Debug, ScorerBuilder)]
pub struct CombatTacticalNeedScorer;

#[derive(Clone, Component, Debug, ScorerBuilder)]
pub struct CombatIdleNeedScorer;

#[derive(Clone, Component, Debug, ScorerBuilder)]
pub struct CombatRetreatNeedScorer;

fn combat_context(
    actor: Entity,
    faction_ai: &FactionAiRuntime,
    units: &Query<(&NpcKind, &PlayerId, &Sleep, &WorkSchedule), With<Npc>>,
    hour: usize,
) -> Option<(NpcKind, Option<FactionAiDirective>, bool)> {
    let (kind, owner, sleep, schedule) = units.get(actor).ok()?;
    if !is_combat_kind(*kind)
        || sleep.sleeping
        || matches!(schedule.activity_at(hour), ScheduleActivity::Free)
    {
        return None;
    }
    Some((*kind, faction_ai_directive_for(*owner, faction_ai), true))
}

pub(super) fn combat_raid_directive_scorer_system(
    clock: Res<GameClock>,
    faction_ai: Res<FactionAiRuntime>,
    units: Query<(&NpcKind, &PlayerId, &Sleep, &WorkSchedule), With<Npc>>,
    mut query: Query<(&Actor, &mut Score), With<CombatRaidDirectiveScorer>>,
) {
    let hour = clock.current_hour_slot();
    for (Actor(actor), mut score) in &mut query {
        let value = match combat_context(*actor, &faction_ai, &units, hour) {
            Some((_kind, Some(FactionAiDirective::Raid), _)) => 0.92,
            _ => 0.0,
        };
        score.set(value);
    }
}

pub(super) fn combat_defend_directive_scorer_system(
    clock: Res<GameClock>,
    faction_ai: Res<FactionAiRuntime>,
    units: Query<(&NpcKind, &PlayerId, &Sleep, &WorkSchedule), With<Npc>>,
    mut query: Query<(&Actor, &mut Score), With<CombatDefendDirectiveScorer>>,
) {
    let hour = clock.current_hour_slot();
    for (Actor(actor), mut score) in &mut query {
        let value = match combat_context(*actor, &faction_ai, &units, hour) {
            Some((
                _kind,
                Some(
                    FactionAiDirective::Defend
                    | FactionAiDirective::GarrisonTowers
                    | FactionAiDirective::Recover,
                ),
                _,
            )) => 0.88,
            _ => 0.0,
        };
        score.set(value);
    }
}

pub(super) fn combat_tactical_need_scorer_system(
    clock: Res<GameClock>,
    faction_ai: Res<FactionAiRuntime>,
    units: Query<(&NpcKind, &PlayerId, &Sleep, &WorkSchedule), With<Npc>>,
    mut query: Query<(&Actor, &mut Score), With<CombatTacticalNeedScorer>>,
) {
    let hour = clock.current_hour_slot();
    for (Actor(actor), mut score) in &mut query {
        let value = match combat_context(*actor, &faction_ai, &units, hour) {
            Some((_kind, Some(FactionAiDirective::Raid), _)) => 0.0,
            Some((
                _kind,
                Some(
                    FactionAiDirective::Defend
                    | FactionAiDirective::GarrisonTowers
                    | FactionAiDirective::Recover,
                ),
                _,
            )) => 0.3,
            Some(_) => 0.54,
            None => 0.0,
        };
        score.set(value);
    }
}

pub(super) fn combat_retreat_need_scorer_system(
    clock: Res<GameClock>,
    faction_ai: Res<FactionAiRuntime>,
    units: Query<(&NpcKind, &PlayerId, &Sleep, &WorkSchedule, &Hp), With<Npc>>,
    mut query: Query<(&Actor, &mut Score), With<CombatRetreatNeedScorer>>,
) {
    let hour = clock.current_hour_slot();
    for (Actor(actor), mut score) in &mut query {
        let value = match units.get(*actor) {
            Ok((kind, owner, sleep, schedule, hp))
                if is_combat_kind(*kind)
                    && !sleep.sleeping
                    && !matches!(schedule.activity_at(hour), ScheduleActivity::Free)
                    && hp.current > 0
                    && (hp.current as f32 / hp.max.max(1) as f32) <= COMBAT_RETREAT_HP_RATIO =>
            {
                match faction_ai_directive_for(*owner, &faction_ai) {
                    Some(FactionAiDirective::Raid) => 0.98,
                    Some(
                        FactionAiDirective::Defend
                        | FactionAiDirective::GarrisonTowers
                        | FactionAiDirective::Recover,
                    ) => 0.97,
                    _ => 0.96,
                }
            }
            _ => 0.0,
        };
        score.set(value);
    }
}

pub(super) fn combat_idle_need_scorer_system(
    units: Query<&NpcKind, With<Npc>>,
    mut query: Query<(&Actor, &mut Score), With<CombatIdleNeedScorer>>,
) {
    for (Actor(actor), mut score) in &mut query {
        let value = match units.get(*actor) {
            Ok(kind) if is_combat_kind(*kind) => 0.21,
            _ => 0.0,
        };
        score.set(value);
    }
}
