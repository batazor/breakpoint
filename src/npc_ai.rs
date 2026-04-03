use bevy::prelude::*;
use big_brain::actions::StepsBuilder;
use big_brain::prelude::*;
use big_brain::BigBrainSet;
use big_brain_derive::{ActionBuilder, ScorerBuilder};
use game_types::{Hp, LookDirection, RelationClass, Relations, TamedBy, Vision};

mod actions;
mod combat_role;
mod core;
mod filters;
mod score_smoothing;
mod support;
mod targeting;
mod worker;

use avian2d::prelude::SpatialQuery;
use crate::{
    UpdatePhase,
    ai_decision_log::{AiDecisionLog, AiDecisionLogConfig, log_npc_intent_change},
    animals::{Animal, AnimalKind},
    asset_loading::{AppState, in_playing_state},
    buildings::{
        AssignedBarracks, BarracksTraining, Building, BuildingFootprint, BuildingUpgrade,
        CastleCore, StationedAt, TowerWatchpost,
    },
    combat::{ArrowProjectileKind, ally_needs_help},
    farming::NpcFarmingTask,
    inventory::{Inventory, ItemKind},
    map::{CELL_SIZE, MapGridDimensions, TileMap, cell_center_local},
    navigation::{
        choose_archer_retreat_cell, choose_archer_support_cell, choose_lancer_engage_cell,
        nearest_archer_enemy_cell, nearest_footprint_cell, nearest_owned_footprint_cell,
        threatening_enemy_near_archer,
    },
    npc_balance::{
        COMBAT_INTENT_THRESHOLD, COMBAT_WAIT_TIMEOUT_SECS, ECONOMY_WAIT_TIMEOUT_SECS,
        FARM_WAIT_TIMEOUT_SECS, FOOD_WAIT_TIMEOUT_SECS, HUNGER_SEEK_THRESHOLD,
        INTENT_SWITCH_COOLDOWN_SECS, REST_CRITICAL_THRESHOLD, WORKER_INTENT_THRESHOLD,
        scaled_threshold,
    },
    npcs::{
        Hunger, MapCell, Npc, NpcFireArrowSkill, NpcHealAbility, NpcKind, NpcMeleeAttack,
        NpcMeleeFxVariant, NpcMotionGoal, NpcNeedTuning, NpcRangedAttack, NpcSkills,
        ScheduleActivity, Sleep, WorkSchedule,
    },
    resources::{FactionDiplomacy, FactionPower, Player, PlayerId},
    time_of_day::GameClock,
    vision::can_see_target,
};
use sheep::MoverOccupancy;

use self::score_smoothing::{init_utility_score_ema, smooth_utility_scorer_scores};
use self::{
    actions::{
        apply_npc_intent_system, maintain_npc_intent_system,
        wait_for_combat_intent_interruption_system, wait_for_farm_interruption_system,
        wait_for_food_resolved_system, wait_for_heal_support_resolved_system,
        wait_for_heal_target_plan_ready_system, wait_for_work_economy_interruption_system,
    },
    combat_role::{
        CombatDefendDirectiveScorer, CombatIdleNeedScorer, CombatRaidDirectiveScorer,
        CombatRetreatNeedScorer, CombatTacticalNeedScorer, combat_defend_directive_scorer_system,
        combat_idle_need_scorer_system, combat_raid_directive_scorer_system,
        combat_retreat_need_scorer_system, combat_tactical_need_scorer_system,
    },
    core::{
        NpcBreakNeedScorer, NpcFoodNeedScorer, NpcIdleNeedScorer, NpcRestNeedScorer,
        npc_break_need_scorer_system, npc_food_need_scorer_system, npc_idle_need_scorer_system,
        npc_rest_need_scorer_system,
    },
    filters::{is_combat_kind, is_worker_kind},
    support::{MonkSupportNeedScorer, monk_support_need_scorer_system},
    targeting::{
        select_archer_tactical_targets, select_combat_raid_targets, select_melee_attack_targets,
        select_melee_tactical_targets, select_monk_heal_targets, select_ranged_attack_targets,
    },
    worker::{
        GoblinEconomyNeedScorer, WorkerFarmNeedScorer, goblin_economy_need_scorer_system,
        worker_farm_need_scorer_system,
    },
};

pub struct NpcAiPlugin;

impl Plugin for NpcAiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                attach_worker_thinkers,
                attach_goblin_thinkers,
                attach_monk_support_thinkers,
                attach_combat_thinkers,
            )
                .before(crate::navigation::sync_npc_navigation_agents)
                .in_set(UpdatePhase::Build)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            (
                select_combat_raid_targets,
                select_archer_tactical_targets,
                select_melee_tactical_targets,
            )
                .chain()
                .before(crate::navigation::sync_npc_raid_navigation_targets)
                .before(crate::navigation::sync_archer_tactical_navigation_targets)
                .before(crate::navigation::sync_lancer_tactical_navigation_targets)
                .in_set(UpdatePhase::Build)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            (
                select_monk_heal_targets,
                select_melee_attack_targets,
                select_ranged_attack_targets,
            )
                .chain()
                .before(crate::combat::npcs_attack_animals)
                .before(crate::combat::npc_ranged_attack_targets)
                .before(crate::npcs::monks_heal_allies)
                .in_set(UpdatePhase::Combat)
                .run_if(in_playing_state),
        )
        .add_systems(
            PreUpdate,
            (
                npc_rest_need_scorer_system,
                npc_food_need_scorer_system,
                goblin_food_need_scorer_system,
                npc_break_need_scorer_system,
                worker_farm_need_scorer_system,
                goblin_economy_need_scorer_system,
                npc_idle_need_scorer_system,
                monk_support_need_scorer_system,
                combat_raid_directive_scorer_system,
                combat_defend_directive_scorer_system,
                combat_retreat_need_scorer_system,
                combat_tactical_need_scorer_system,
                combat_idle_need_scorer_system,
            )
                .in_set(BigBrainSet::Scorers),
        )
        .add_systems(
            PreUpdate,
            (
                init_utility_score_ema,
                smooth_utility_scorer_scores,
            )
                .chain()
                .after(BigBrainSet::Scorers)
                .before(BigBrainSet::Thinkers)
                .run_if(in_playing_state),
        )
        .add_systems(
            PreUpdate,
            (
                apply_npc_intent_system,
                maintain_npc_intent_system,
                wait_for_food_resolved_system,
                wait_for_farm_interruption_system,
                wait_for_work_economy_interruption_system,
                wait_for_heal_target_plan_ready_system,
                wait_for_heal_support_resolved_system,
                wait_for_combat_intent_interruption_system,
            )
                .in_set(BigBrainSet::Actions),
        )
        .add_systems(
            PostUpdate,
            log_npc_utility_intent_for_debug
                .run_if(|s: Res<State<AppState>>| matches!(*s.get(), AppState::Playing)),
        );
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcUtilityIntentKind {
    Sleep,
    AcquireFood,
    ForageFood,
    Break,
    Farm,
    WorkEconomy,
    Support,
    Retreat,
    Defend,
    Tactical,
    Raid,
    Idle,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkerUtilityThinker;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct GoblinUtilityThinker;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CombatUtilityThinker;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonkSupportThinker;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct NpcUtilityIntent {
    pub kind: NpcUtilityIntentKind,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct NpcIntentHistory {
    pub last_kind: NpcUtilityIntentKind,
    pub last_changed_at: f64,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct NpcCombatNavPlan {
    pub goal: NpcMotionGoal,
    pub position: Vec2,
}

/// Защёлки дистанции для лучника: меньше дёрганья на границах retreat / hold.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct ArcherTacticalHysteresis {
    pub retreat_latched: bool,
    pub hold_latched: bool,
}

/// Защёлка «в бою с угрозой у лучника» для копейщика, бочки, факела и гоблина.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct LancerTacticalHysteresis {
    pub engage_latched: bool,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct NpcMeleeAttackPlan {
    pub target: Entity,
    pub variant: NpcMeleeFxVariant,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct NpcRangedAttackPlan {
    pub target: Entity,
    pub projectile_kind: ArrowProjectileKind,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct NpcMeleePosturePlan {
    pub defend: bool,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct NpcHealTargetPlan {
    pub target: Entity,
    pub is_animal: bool,
}

#[derive(Clone, Component, Debug, ActionBuilder)]
pub struct SetNpcIntent {
    pub kind: NpcUtilityIntentKind,
}

#[derive(Clone, Component, Debug, ActionBuilder)]
pub struct MaintainNpcIntent {
    pub kind: NpcUtilityIntentKind,
}

#[derive(Clone, Component, Debug, ActionBuilder)]
pub struct WaitForFoodResolved {
    pub expected_intent: NpcUtilityIntentKind,
    pub timeout_secs: f32,
    pub started_at: Option<f64>,
}

#[derive(Clone, Component, Debug, ActionBuilder)]
pub struct WaitForFarmInterruption {
    pub expected_intent: NpcUtilityIntentKind,
    pub timeout_secs: f32,
    pub started_at: Option<f64>,
}

#[derive(Clone, Component, Debug, ScorerBuilder)]
pub struct GoblinFoodNeedScorer;

#[derive(Clone, Component, Debug, ActionBuilder)]
pub struct WaitForWorkEconomyInterruption {
    pub expected_intent: NpcUtilityIntentKind,
    pub timeout_secs: f32,
    pub started_at: Option<f64>,
}

#[derive(Clone, Component, Debug, ActionBuilder)]
pub struct WaitForHealTargetPlanReady;

#[derive(Clone, Component, Debug, ActionBuilder)]
pub struct WaitForHealSupportResolved;

#[derive(Clone, Component, Debug, ActionBuilder)]
pub struct WaitForCombatIntentInterruption {
    pub expected_intent: NpcUtilityIntentKind,
    pub timeout_secs: f32,
    pub started_at: Option<f64>,
}

const COMBAT_RETREAT_HP_RATIO: f32 = 1.0 / 3.0;

fn tuned_threshold(need_tuning: Option<&NpcNeedTuning>, base: f32) -> f32 {
    need_tuning.map_or(base, |tuning| {
        scaled_threshold(base, tuning.threshold_scale)
    })
}

fn is_critical_combat_hp(hp: &Hp) -> bool {
    hp.current > 0 && (hp.current as f32 / hp.max.max(1) as f32) <= COMBAT_RETREAT_HP_RATIO
}

fn should_delay_intent_switch(
    current_intent: Option<&NpcUtilityIntent>,
    history: Option<&NpcIntentHistory>,
    next_intent: NpcUtilityIntentKind,
    now_secs: f64,
    need_tuning: Option<&NpcNeedTuning>,
) -> bool {
    let Some(current_intent) = current_intent else {
        return false;
    };
    if current_intent.kind == next_intent || current_intent.kind == NpcUtilityIntentKind::Idle {
        return false;
    }
    let Some(history) = history else {
        return false;
    };
    let cooldown_secs = INTENT_SWITCH_COOLDOWN_SECS as f64
        * need_tuning
            .map(|t| t.intent_cooldown_scale as f64)
            .unwrap_or(1.0);
    now_secs - history.last_changed_at < cooldown_secs
}

fn record_intent_change(
    commands: &mut Commands,
    actor: Entity,
    kind: NpcUtilityIntentKind,
    now_secs: f64,
) {
    commands.entity(actor).insert((
        NpcUtilityIntent { kind },
        NpcIntentHistory {
            last_kind: kind,
            last_changed_at: now_secs,
        },
    ));
}

fn action_timed_out(started_at: Option<f64>, now_secs: f64, timeout_secs: f32) -> bool {
    started_at.is_some_and(|started_at| now_secs - started_at >= timeout_secs as f64)
}

fn clear_combat_nav_plan(commands: &mut Commands, entity: Entity) {
    commands.entity(entity).remove::<NpcCombatNavPlan>();
}

fn clear_melee_attack_plan(commands: &mut Commands, entity: Entity) {
    commands.entity(entity).remove::<NpcMeleeAttackPlan>();
}

fn clear_ranged_attack_plan(commands: &mut Commands, entity: Entity) {
    commands.entity(entity).remove::<NpcRangedAttackPlan>();
}

fn clear_heal_target_plan(commands: &mut Commands, entity: Entity) {
    commands.entity(entity).remove::<NpcHealTargetPlan>();
}

fn clear_melee_posture_plan(commands: &mut Commands, entity: Entity) {
    commands.entity(entity).remove::<NpcMeleePosturePlan>();
}

fn idle_intent_state() -> (NpcUtilityIntent, NpcIntentHistory) {
    (
        NpcUtilityIntent {
            kind: NpcUtilityIntentKind::Idle,
        },
        NpcIntentHistory {
            last_kind: NpcUtilityIntentKind::Idle,
            last_changed_at: f64::NEG_INFINITY,
        },
    )
}

fn set_intent(kind: NpcUtilityIntentKind) -> SetNpcIntent {
    SetNpcIntent { kind }
}

fn food_intent_steps(label: &'static str, kind: NpcUtilityIntentKind) -> StepsBuilder {
    Steps::build()
        .label(label)
        .step(set_intent(kind))
        .step(WaitForFoodResolved {
            expected_intent: kind,
            timeout_secs: FOOD_WAIT_TIMEOUT_SECS,
            started_at: None,
        })
}

fn farm_intent_steps() -> StepsBuilder {
    Steps::build()
        .label("FarmUntilInterrupted")
        .step(set_intent(NpcUtilityIntentKind::Farm))
        .step(WaitForFarmInterruption {
            expected_intent: NpcUtilityIntentKind::Farm,
            timeout_secs: FARM_WAIT_TIMEOUT_SECS,
            started_at: None,
        })
}

fn goblin_work_economy_steps() -> StepsBuilder {
    Steps::build()
        .label("GoblinWorkEconomy")
        .step(set_intent(NpcUtilityIntentKind::WorkEconomy))
        .step(WaitForWorkEconomyInterruption {
            expected_intent: NpcUtilityIntentKind::WorkEconomy,
            timeout_secs: ECONOMY_WAIT_TIMEOUT_SECS,
            started_at: None,
        })
}

fn monk_support_steps() -> StepsBuilder {
    Steps::build()
        .label("MonkSupport")
        .step(set_intent(NpcUtilityIntentKind::Support))
        .step(WaitForHealTargetPlanReady)
        .step(WaitForHealSupportResolved)
}

fn combat_tactical_steps() -> StepsBuilder {
    Steps::build()
        .label("CombatTactical")
        .step(set_intent(NpcUtilityIntentKind::Tactical))
        .step(WaitForCombatIntentInterruption {
            expected_intent: NpcUtilityIntentKind::Tactical,
            timeout_secs: COMBAT_WAIT_TIMEOUT_SECS,
            started_at: None,
        })
}

fn combat_retreat_steps() -> StepsBuilder {
    Steps::build()
        .label("CombatRetreat")
        .step(set_intent(NpcUtilityIntentKind::Retreat))
        .step(WaitForCombatIntentInterruption {
            expected_intent: NpcUtilityIntentKind::Retreat,
            timeout_secs: COMBAT_WAIT_TIMEOUT_SECS,
            started_at: None,
        })
}

fn build_civilian_core_thinker(label: &'static str) -> ThinkerBuilder {
    Thinker::build()
        .label(label)
        .picker(FirstToScore::new(WORKER_INTENT_THRESHOLD))
        .when(NpcRestNeedScorer, set_intent(NpcUtilityIntentKind::Sleep))
        .when(NpcBreakNeedScorer, set_intent(NpcUtilityIntentKind::Break))
}

fn build_combat_core_thinker() -> ThinkerBuilder {
    Thinker::build()
        .label("CombatThinker")
        .picker(FirstToScore::new(COMBAT_INTENT_THRESHOLD))
        .when(NpcRestNeedScorer, set_intent(NpcUtilityIntentKind::Sleep))
        .when(
            NpcFoodNeedScorer,
            food_intent_steps("CombatAcquireFood", NpcUtilityIntentKind::AcquireFood),
        )
}

fn build_worker_thinker() -> ThinkerBuilder {
    build_civilian_core_thinker("WorkerThinker")
        .when(
            NpcFoodNeedScorer,
            food_intent_steps("AcquireFoodByAnyMeans", NpcUtilityIntentKind::AcquireFood),
        )
        .when(WorkerFarmNeedScorer, farm_intent_steps())
        .when(NpcIdleNeedScorer, set_intent(NpcUtilityIntentKind::Idle))
}

fn build_goblin_thinker() -> ThinkerBuilder {
    build_civilian_core_thinker("GoblinThinker")
        .when(
            GoblinFoodNeedScorer,
            food_intent_steps("GoblinFindFoodFast", NpcUtilityIntentKind::ForageFood),
        )
        .when(GoblinEconomyNeedScorer, goblin_work_economy_steps())
        .when(NpcIdleNeedScorer, set_intent(NpcUtilityIntentKind::Idle))
}

fn build_monk_thinker() -> ThinkerBuilder {
    build_civilian_core_thinker("MonkSupportThinker")
        .when(
            NpcFoodNeedScorer,
            food_intent_steps("MonkAcquireFood", NpcUtilityIntentKind::AcquireFood),
        )
        .when(MonkSupportNeedScorer, monk_support_steps())
        .when(NpcIdleNeedScorer, set_intent(NpcUtilityIntentKind::Idle))
}

fn build_combat_thinker() -> ThinkerBuilder {
    build_combat_core_thinker()
        .when(CombatRetreatNeedScorer, combat_retreat_steps())
        .when(
            CombatRaidDirectiveScorer,
            set_intent(NpcUtilityIntentKind::Raid),
        )
        .when(
            CombatDefendDirectiveScorer,
            set_intent(NpcUtilityIntentKind::Defend),
        )
        .when(CombatTacticalNeedScorer, combat_tactical_steps())
        .when(CombatIdleNeedScorer, set_intent(NpcUtilityIntentKind::Idle))
}

fn attach_worker_thinkers(
    mut commands: Commands,
    workers: Query<
        (Entity, &NpcKind),
        (
            With<Npc>,
            Added<Npc>,
            Without<WorkerUtilityThinker>,
            Without<GoblinUtilityThinker>,
        ),
    >,
) {
    for (entity, kind) in &workers {
        if !matches!(kind, NpcKind::Settler) {
            continue;
        }

        commands.entity(entity).insert((
            WorkerUtilityThinker,
            idle_intent_state(),
            build_worker_thinker(),
        ));
    }
}

fn attach_goblin_thinkers(
    mut commands: Commands,
    goblins: Query<
        (Entity, &NpcKind),
        (
            With<Npc>,
            Added<Npc>,
            Without<GoblinUtilityThinker>,
            Without<WorkerUtilityThinker>,
        ),
    >,
) {
    for (entity, kind) in &goblins {
        if !matches!(kind, NpcKind::Goblin) {
            continue;
        }

        commands.entity(entity).insert((
            GoblinUtilityThinker,
            idle_intent_state(),
            build_goblin_thinker(),
        ));
    }
}

fn attach_monk_support_thinkers(
    mut commands: Commands,
    monks: Query<
        (Entity, &NpcKind),
        (
            With<Npc>,
            Added<Npc>,
            Without<MonkSupportThinker>,
            Without<CombatUtilityThinker>,
            Without<WorkerUtilityThinker>,
            Without<GoblinUtilityThinker>,
        ),
    >,
) {
    for (entity, kind) in &monks {
        if !matches!(kind, NpcKind::Monk) {
            continue;
        }

        commands.entity(entity).insert((
            MonkSupportThinker,
            idle_intent_state(),
            build_monk_thinker(),
        ));
    }
}

fn attach_combat_thinkers(
    mut commands: Commands,
    units: Query<(Entity, &NpcKind), (With<Npc>, Added<Npc>, Without<CombatUtilityThinker>)>,
) {
    for (entity, kind) in &units {
        if !is_combat_kind(*kind) {
            continue;
        }

        commands.entity(entity).insert((
            CombatUtilityThinker,
            idle_intent_state(),
            build_combat_thinker(),
        ));
    }
}

fn reset_npc_intent_if_matches(
    commands: &mut Commands,
    npc_intents: &Query<&NpcUtilityIntent>,
    actor: Entity,
    expected_intent: NpcUtilityIntentKind,
    now_secs: f64,
) {
    if npc_intents
        .get(actor)
        .ok()
        .is_some_and(|intent| intent.kind == expected_intent)
    {
        record_intent_change(commands, actor, NpcUtilityIntentKind::Idle, now_secs);
    }
}

fn worker_has_local_threat(
    self_entity: Entity,
    owner: PlayerId,
    actor_cell: IVec2,
    relations: &Relations,
    animals: &Query<
        (
            Entity,
            Option<&MapCell>,
            Option<&Transform>,
            Option<&TamedBy>,
        ),
        (With<Animal>, Without<Npc>),
    >,
    hostile_npcs: &Query<(Entity, &Transform, &PlayerId), With<Npc>>,
    hostile_buildings: &Query<(&Transform, &PlayerId), With<Building>>,
    faction_diplomacy: &Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: &Query<(&PlayerId, &FactionPower), With<Player>>,
    grid: &MapGridDimensions,
) -> bool {
    let self_pos = cell_center_local(actor_cell, grid);

    animals
        .iter()
        .any(|(animal_entity, animal_cell, animal_tf, tamed_by)| {
            tamed_by.is_none_or(|tamed| tamed.0 != self_entity)
                && relations
                    .tier_to_entity(animal_entity, RelationClass::Animal)
                    .is_hostile()
                && animal_cell
                    .map(|map_cell| (map_cell.0 - actor_cell).as_vec2().length() <= 3.0)
                    .or_else(|| {
                        animal_tf.map(|tf| {
                            tf.translation.truncate().distance(self_pos) <= CELL_SIZE.x * 3.0
                        })
                    })
                    .unwrap_or(false)
        })
        || hostile_npcs
            .iter()
            .any(|(other_entity, other_tf, other_owner)| {
                other_entity != self_entity
                    && matches!(
                        crate::resources::effective_ai_status_between(
                            owner,
                            *other_owner,
                            faction_diplomacy,
                            faction_power,
                        ),
                        crate::resources::FactionDiplomacyStatus::Enemy
                    )
                    && other_tf.translation.truncate().distance(self_pos) <= CELL_SIZE.x * 4.0
            })
        || hostile_buildings
            .iter()
            .any(|(building_tf, building_owner)| {
                matches!(
                    crate::resources::effective_ai_status_between(
                        owner,
                        *building_owner,
                        faction_diplomacy,
                        faction_power,
                    ),
                    crate::resources::FactionDiplomacyStatus::Enemy
                ) && building_tf.translation.truncate().distance(self_pos) <= CELL_SIZE.x * 4.0
            })
}

fn goblin_food_need_scorer_system(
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
    mut query: Query<(&Actor, &mut Score), With<GoblinFoodNeedScorer>>,
) {
    for (Actor(actor), mut score) in &mut query {
        let Ok((kind, sleep, hunger, inventory, need_tuning)) = workers.get(*actor) else {
            score.set(0.0);
            continue;
        };
        if !matches!(kind, NpcKind::Goblin) || sleep.sleeping {
            score.set(0.0);
            continue;
        }

        let has_food_in_inventory = inventory.count(ItemKind::Food) > 0;
        let hunger_seek_threshold = tuned_threshold(need_tuning, HUNGER_SEEK_THRESHOLD);
        let value = if hunger.food > hunger_seek_threshold {
            0.0
        } else if has_food_in_inventory {
            0.93
        } else {
            ((hunger_seek_threshold - hunger.food) / hunger_seek_threshold).clamp(0.0, 1.0) * 0.76
                + 0.22
        };
        score.set(value);
    }
}

fn best_monk_heal_target(
    spatial: &SpatialQuery,
    monk_entity: Entity,
    monk_tf: &Transform,
    vision: &Vision,
    look: &LookDirection,
    owner: PlayerId,
    heal: &NpcHealAbility,
    clock: &GameClock,
    ally_targets: &Query<(Entity, &Transform, &Hp, &PlayerId, &Sleep), With<Npc>>,
    animals: &Query<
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
) -> Option<(Entity, bool)> {
    let monk_pos = monk_tf.translation.truncate();
    let effective_vision = Vision::new(vision.radius * clock.vision_multiplier(), vision.fov_deg);
    let mut best_target: Option<(Entity, f32, bool)> = None;

    for (ally_entity, ally_tf, ally_hp, ally_owner, ally_sleep) in ally_targets {
        if ally_entity == monk_entity
            || *ally_owner != owner
            || ally_sleep.sleeping
            || ally_hp.current >= ally_hp.max
        {
            continue;
        }
        let ally_pos = ally_tf.translation.truncate();
        let distance = monk_pos.distance(ally_pos);
        if distance > heal.range
            || !can_see_target(
                spatial,
                monk_pos,
                &effective_vision,
                look,
                ally_pos,
                monk_entity,
                ally_entity,
            )
        {
            continue;
        }
        let missing = (ally_hp.max - ally_hp.current) as f32;
        let score = missing * 3.0 - distance;
        if best_target.is_none_or(|(_, best_score, _)| score > best_score) {
            best_target = Some((ally_entity, score, false));
        }
    }

    for (animal_entity, animal_kind, animal_tf, animal_hp, animal_relations, tamed_by) in animals {
        if animal_hp.current >= animal_hp.max {
            continue;
        }
        if matches!(animal_kind, AnimalKind::Sheep)
            && tamed_by.is_some_and(|tamed| tamed.0 != monk_entity)
        {
            continue;
        }
        let animal_pos = animal_tf.translation.truncate();
        let distance = monk_pos.distance(animal_pos);
        if distance > heal.range
            || !can_see_target(
                spatial,
                monk_pos,
                &effective_vision,
                look,
                animal_pos,
                monk_entity,
                animal_entity,
            )
        {
            continue;
        }
        if animal_relations
            .tier_to_entity(monk_entity, RelationClass::Npc)
            .is_hostile()
        {
            continue;
        }
        let missing = (animal_hp.max - animal_hp.current) as f32;
        let score = missing
            * match animal_kind {
                AnimalKind::Duck => 2.4,
                AnimalKind::Sheep => 2.6,
                AnimalKind::Cat => 2.2,
                AnimalKind::Rat => 1.8,
                AnimalKind::Mouse => 1.6,
                AnimalKind::Bird => 1.5,
            }
            - distance;
        if best_target.is_none_or(|(_, best_score, _)| score > best_score) {
            best_target = Some((animal_entity, score, true));
        }
    }

    best_target.map(|(target, _, is_animal)| (target, is_animal))
}

fn log_npc_utility_intent_for_debug(
    q: Query<
        (Entity, &NpcUtilityIntent, &NpcKind, &PlayerId),
        (With<Npc>, Changed<NpcUtilityIntent>),
    >,
    log_cfg: Res<AiDecisionLogConfig>,
    log: Res<AiDecisionLog>,
    app_time: Res<Time<Real>>,
    clock: Res<GameClock>,
) {
    for (entity, intent, kind, owner) in &q {
        log_npc_intent_change(
            &log_cfg,
            &log,
            &app_time,
            &clock,
            entity.to_bits(),
            owner.0,
            &format!("{kind:?}"),
            &format!("{:?}", intent.kind),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::npcs::{Hunger, NpcHealAbility, WorkSchedule};

    #[derive(Clone, Component, Debug, ScorerBuilder)]
    struct NeedsFoodUntilInventoryFilled;

    fn needs_food_until_inventory_filled_system(
        inventories: Query<&Inventory, With<Npc>>,
        mut query: Query<(&Actor, &mut Score), With<NeedsFoodUntilInventoryFilled>>,
    ) {
        for (Actor(actor), mut score) in &mut query {
            let value = inventories
                .get(*actor)
                .map(|inventory| {
                    if inventory.count(ItemKind::Food) == 0 {
                        1.0
                    } else {
                        0.0
                    }
                })
                .unwrap_or(0.0);
            score.set(value);
        }
    }

    fn tick_updates(app: &mut App, count: usize) {
        for _ in 0..count {
            app.update();
        }
    }

    #[test]
    fn worker_acquire_food_sequence_sets_intent_and_resets_when_food_appears() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, BigBrainPlugin::new(PreUpdate)));
        app.add_systems(
            PreUpdate,
            (
                needs_food_until_inventory_filled_system.in_set(BigBrainSet::Scorers),
                apply_npc_intent_system.in_set(BigBrainSet::Actions),
                wait_for_food_resolved_system.in_set(BigBrainSet::Actions),
            ),
        );

        let worker = app
            .world_mut()
            .spawn((
                Npc,
                NpcKind::Settler,
                NpcUtilityIntent {
                    kind: NpcUtilityIntentKind::Idle,
                },
                NpcIntentHistory {
                    last_kind: NpcUtilityIntentKind::Idle,
                    last_changed_at: f64::NEG_INFINITY,
                },
                Thinker::build().picker(FirstToScore::new(0.1)).when(
                    NeedsFoodUntilInventoryFilled,
                    Steps::build()
                        .step(SetNpcIntent {
                            kind: NpcUtilityIntentKind::AcquireFood,
                        })
                        .step(WaitForFoodResolved {
                            expected_intent: NpcUtilityIntentKind::AcquireFood,
                            timeout_secs: FOOD_WAIT_TIMEOUT_SECS,
                            started_at: None,
                        }),
                ),
                Sleep {
                    sleeping: false,
                    rest: 100.0,
                    ..Default::default()
                },
                Hunger {
                    food: 12.0,
                    damage_bank: 0.0,
                },
                Inventory::default(),
            ))
            .id();

        tick_updates(&mut app, 6);

        let intent = app
            .world()
            .get::<NpcUtilityIntent>(worker)
            .expect("worker thinker should assign an intent");
        assert_eq!(intent.kind, NpcUtilityIntentKind::AcquireFood);

        {
            let mut inventory = app
                .world_mut()
                .get_mut::<Inventory>(worker)
                .expect("worker should still have inventory");
            let leftover = inventory.add_item(ItemKind::Food, 1);
            assert_eq!(leftover, 0);
        }

        tick_updates(&mut app, 6);

        let intent = app
            .world()
            .get::<NpcUtilityIntent>(worker)
            .expect("worker intent should remain present after resolving food");
        assert_eq!(intent.kind, NpcUtilityIntentKind::Idle);
    }

    #[test]
    fn monk_support_sequence_waits_for_plan_and_resets_after_target_is_healthy() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, BigBrainPlugin::new(PreUpdate)));
        app.insert_resource(GameClock::default());
        app.add_systems(Update, select_monk_heal_targets);
        app.add_systems(
            PreUpdate,
            (
                monk_support_need_scorer_system.in_set(BigBrainSet::Scorers),
                apply_npc_intent_system.in_set(BigBrainSet::Actions),
                wait_for_heal_target_plan_ready_system.in_set(BigBrainSet::Actions),
                wait_for_heal_support_resolved_system.in_set(BigBrainSet::Actions),
            ),
        );

        let monk = app
            .world_mut()
            .spawn((
                Npc,
                NpcKind::Monk,
                Transform::from_translation(Vec3::ZERO),
                Vision::new(160.0, 360.0),
                LookDirection::new(Vec2::X),
                PlayerId(1),
                NpcUtilityIntent {
                    kind: NpcUtilityIntentKind::Idle,
                },
                NpcIntentHistory {
                    last_kind: NpcUtilityIntentKind::Idle,
                    last_changed_at: f64::NEG_INFINITY,
                },
                Thinker::build().picker(FirstToScore::new(0.1)).when(
                    MonkSupportNeedScorer,
                    Steps::build()
                        .step(SetNpcIntent {
                            kind: NpcUtilityIntentKind::Support,
                        })
                        .step(WaitForHealTargetPlanReady)
                        .step(WaitForHealSupportResolved),
                ),
                Sleep {
                    sleeping: false,
                    rest: 100.0,
                    ..Default::default()
                },
                WorkSchedule::default(),
                NpcHealAbility::new(10, 0.1, 160.0),
            ))
            .id();
        let ally = app
            .world_mut()
            .spawn((
                Npc,
                NpcKind::Settler,
                Transform::from_translation(Vec3::new(24.0, 0.0, 0.0)),
                Hp {
                    current: 40,
                    max: 100,
                },
                PlayerId(1),
                Sleep {
                    sleeping: false,
                    rest: 100.0,
                    ..Default::default()
                },
            ))
            .id();

        tick_updates(&mut app, 8);

        let intent = app
            .world()
            .get::<NpcUtilityIntent>(monk)
            .expect("monk thinker should assign support intent");
        assert_eq!(intent.kind, NpcUtilityIntentKind::Support);

        let heal_plan = app
            .world()
            .get::<NpcHealTargetPlan>(monk)
            .expect("support sequence should wait for a selected heal target");
        assert_eq!(heal_plan.target, ally);
        assert!(!heal_plan.is_animal);

        {
            let mut hp = app
                .world_mut()
                .get_mut::<Hp>(ally)
                .expect("ally should still have hp");
            hp.current = hp.max;
        }

        tick_updates(&mut app, 6);

        assert!(
            app.world().get::<NpcHealTargetPlan>(monk).is_none(),
            "heal target plan should clear once there is no wounded ally"
        );
        let intent = app
            .world()
            .get::<NpcUtilityIntent>(monk)
            .expect("monk intent should still exist after support resolves");
        assert_eq!(intent.kind, NpcUtilityIntentKind::Idle);
    }
}
