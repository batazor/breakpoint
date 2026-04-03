//! EMA-сглаживание utility-scorers перед `Thinker`, чтобы `FirstToScore` реже
//! перескакивал между ветками на границе порога.

use bevy::ecs::query::Or;
use bevy::prelude::*;
use big_brain::prelude::*;
use big_brain::scorers::Score;

use crate::npc_balance::UTILITY_SCORE_SMOOTHING_HZ;
use crate::npcs::NpcNeedTuning;

use super::combat_role::{
    CombatDefendDirectiveScorer, CombatIdleNeedScorer, CombatRaidDirectiveScorer,
    CombatRetreatNeedScorer, CombatTacticalNeedScorer,
};
use super::core::{
    NpcBreakNeedScorer, NpcFoodNeedScorer, NpcIdleNeedScorer, NpcRestNeedScorer,
};
use super::support::MonkSupportNeedScorer;
use super::worker::{GoblinEconomyNeedScorer, WorkerFarmNeedScorer};
use super::GoblinFoodNeedScorer;

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct UtilityScoreEma(pub Option<f32>);

macro_rules! init_ema_for_scorer {
    ($commands:expr, $q:expr) => {
        for entity in $q.iter() {
            $commands.entity(entity).insert(UtilityScoreEma::default());
        }
    };
}

pub fn init_utility_score_ema(
    mut commands: Commands,
    q_rest: Query<Entity, (With<NpcRestNeedScorer>, Without<UtilityScoreEma>)>,
    q_food: Query<Entity, (With<NpcFoodNeedScorer>, Without<UtilityScoreEma>)>,
    q_break: Query<Entity, (With<NpcBreakNeedScorer>, Without<UtilityScoreEma>)>,
    q_idle: Query<Entity, (With<NpcIdleNeedScorer>, Without<UtilityScoreEma>)>,
    q_farm: Query<Entity, (With<WorkerFarmNeedScorer>, Without<UtilityScoreEma>)>,
    q_gob_eco: Query<Entity, (With<GoblinEconomyNeedScorer>, Without<UtilityScoreEma>)>,
    q_gob_food: Query<Entity, (With<GoblinFoodNeedScorer>, Without<UtilityScoreEma>)>,
    q_monk: Query<Entity, (With<MonkSupportNeedScorer>, Without<UtilityScoreEma>)>,
    q_cr_raid: Query<Entity, (With<CombatRaidDirectiveScorer>, Without<UtilityScoreEma>)>,
    q_cr_def: Query<Entity, (With<CombatDefendDirectiveScorer>, Without<UtilityScoreEma>)>,
    q_cr_tac: Query<Entity, (With<CombatTacticalNeedScorer>, Without<UtilityScoreEma>)>,
    q_cr_idle: Query<Entity, (With<CombatIdleNeedScorer>, Without<UtilityScoreEma>)>,
    q_cr_ret: Query<Entity, (With<CombatRetreatNeedScorer>, Without<UtilityScoreEma>)>,
) {
    init_ema_for_scorer!(commands, q_rest);
    init_ema_for_scorer!(commands, q_food);
    init_ema_for_scorer!(commands, q_break);
    init_ema_for_scorer!(commands, q_idle);
    init_ema_for_scorer!(commands, q_farm);
    init_ema_for_scorer!(commands, q_gob_eco);
    init_ema_for_scorer!(commands, q_gob_food);
    init_ema_for_scorer!(commands, q_monk);
    init_ema_for_scorer!(commands, q_cr_raid);
    init_ema_for_scorer!(commands, q_cr_def);
    init_ema_for_scorer!(commands, q_cr_tac);
    init_ema_for_scorer!(commands, q_cr_idle);
    init_ema_for_scorer!(commands, q_cr_ret);
}

fn smooth_one(
    npc_tuning: &Query<Option<&NpcNeedTuning>>,
    dt: f32,
    hz: f32,
    actor: &Actor,
    score: &mut Score,
    ema: &mut UtilityScoreEma,
) {
    let scale = npc_tuning
        .get(actor.0)
        .ok()
        .flatten()
        .map(|t| t.utility_smoothing_scale)
        .unwrap_or(1.0);
    let raw = score.get();
    let alpha = 1.0 - (-dt * hz * scale).exp();
    let next = match ema.0 {
        None => raw,
        Some(prev) => prev + alpha * (raw - prev),
    };
    ema.0 = Some(next);
    score.set(next);
}

macro_rules! smooth_scorer_query {
    ($npc_tuning:expr, $dt:expr, $hz:expr, $q:expr) => {
        for (actor, mut score, mut ema) in &mut $q {
            smooth_one(&$npc_tuning, $dt, $hz, &actor, &mut score, &mut ema);
        }
    };
}

pub fn smooth_utility_scorer_scores(
    time: Res<Time>,
    npc_tuning: Query<Option<&NpcNeedTuning>>,
    mut q_scorers: Query<
        (&Actor, &mut Score, &mut UtilityScoreEma),
        Or<(
            With<NpcRestNeedScorer>,
            With<NpcFoodNeedScorer>,
            With<NpcBreakNeedScorer>,
            With<NpcIdleNeedScorer>,
            With<WorkerFarmNeedScorer>,
            With<GoblinEconomyNeedScorer>,
            With<GoblinFoodNeedScorer>,
            With<MonkSupportNeedScorer>,
            With<CombatRaidDirectiveScorer>,
            With<CombatDefendDirectiveScorer>,
            With<CombatTacticalNeedScorer>,
            With<CombatIdleNeedScorer>,
            With<CombatRetreatNeedScorer>,
        )>,
    >,
) {
    let dt = time.delta_secs();
    let hz = UTILITY_SCORE_SMOOTHING_HZ;
    smooth_scorer_query!(npc_tuning, dt, hz, q_scorers);
}
