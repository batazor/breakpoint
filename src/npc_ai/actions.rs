use super::*;

use crate::map::MapGridDimensions;

pub(super) fn apply_npc_intent_system(
    mut commands: Commands,
    time: Res<Time>,
    npc_intents: Query<&NpcUtilityIntent>,
    intent_history: Query<&NpcIntentHistory>,
    need_tuning: Query<Option<&NpcNeedTuning>>,
    mut query: Query<(&Actor, &mut ActionState, &SetNpcIntent)>,
) {
    let now_secs = time.elapsed_secs_f64();

    for (Actor(actor), mut state, action) in &mut query {
        let tuning = need_tuning.get(*actor).ok().flatten();
        match *state {
            ActionState::Requested => {
                if should_delay_intent_switch(
                    npc_intents.get(*actor).ok(),
                    intent_history.get(*actor).ok(),
                    action.kind,
                    now_secs,
                    tuning,
                ) {
                    *state = ActionState::Executing;
                } else {
                    record_intent_change(&mut commands, *actor, action.kind, now_secs);
                    *state = ActionState::Success;
                }
            }
            ActionState::Executing => {
                if !should_delay_intent_switch(
                    npc_intents.get(*actor).ok(),
                    intent_history.get(*actor).ok(),
                    action.kind,
                    now_secs,
                    tuning,
                ) {
                    record_intent_change(&mut commands, *actor, action.kind, now_secs);
                    *state = ActionState::Success;
                }
            }
            ActionState::Cancelled => {
                *state = ActionState::Failure;
            }
            _ => {}
        }
    }
}

pub(super) fn maintain_npc_intent_system(
    mut commands: Commands,
    time: Res<Time>,
    npc_intents: Query<&NpcUtilityIntent>,
    intent_history: Query<&NpcIntentHistory>,
    need_tuning: Query<Option<&NpcNeedTuning>>,
    mut query: Query<(&Actor, &mut ActionState, &MaintainNpcIntent)>,
) {
    let now_secs = time.elapsed_secs_f64();

    for (Actor(actor), mut state, action) in &mut query {
        let tuning = need_tuning.get(*actor).ok().flatten();
        match *state {
            ActionState::Requested => {
                record_intent_change(&mut commands, *actor, action.kind, now_secs);
                *state = ActionState::Executing;
            }
            ActionState::Executing => {
                if npc_intents
                    .get(*actor)
                    .ok()
                    .is_none_or(|intent| intent.kind != action.kind)
                {
                    if !should_delay_intent_switch(
                        npc_intents.get(*actor).ok(),
                        intent_history.get(*actor).ok(),
                        action.kind,
                        now_secs,
                        tuning,
                    ) {
                        record_intent_change(&mut commands, *actor, action.kind, now_secs);
                    }
                }
            }
            ActionState::Cancelled => {
                if npc_intents
                    .get(*actor)
                    .ok()
                    .is_some_and(|intent| intent.kind == action.kind)
                {
                    record_intent_change(
                        &mut commands,
                        *actor,
                        NpcUtilityIntentKind::Idle,
                        now_secs,
                    );
                }
                *state = ActionState::Failure;
            }
            _ => {}
        }
    }
}

pub(super) fn wait_for_food_resolved_system(
    mut commands: Commands,
    time: Res<Time>,
    npcs: Query<(&NpcKind, &Hunger, &Inventory, Option<&NpcNeedTuning>), With<Npc>>,
    npc_intents: Query<&NpcUtilityIntent>,
    mut query: Query<(&Actor, &mut ActionState, &mut WaitForFoodResolved)>,
) {
    let now_secs = time.elapsed_secs_f64();

    for (Actor(actor), mut state, mut action) in &mut query {
        let Ok((kind, hunger, inventory, need_tuning)) = npcs.get(*actor) else {
            *state = ActionState::Failure;
            continue;
        };
        let hunger_seek_threshold = tuned_threshold(need_tuning, HUNGER_SEEK_THRESHOLD);

        match *state {
            ActionState::Requested => {
                action.started_at = Some(now_secs);
                *state = ActionState::Executing;
            }
            ActionState::Executing => {
                if !is_worker_kind(*kind)
                    && !matches!(kind, NpcKind::Monk)
                    && !is_combat_kind(*kind)
                {
                    reset_npc_intent_if_matches(
                        &mut commands,
                        &npc_intents,
                        *actor,
                        action.expected_intent,
                        now_secs,
                    );
                    *state = ActionState::Failure;
                } else if inventory.count(ItemKind::Food) > 0 || hunger.food > hunger_seek_threshold
                {
                    reset_npc_intent_if_matches(
                        &mut commands,
                        &npc_intents,
                        *actor,
                        action.expected_intent,
                        now_secs,
                    );
                    action.started_at = None;
                    *state = ActionState::Success;
                } else if action_timed_out(action.started_at, now_secs, action.timeout_secs) {
                    reset_npc_intent_if_matches(
                        &mut commands,
                        &npc_intents,
                        *actor,
                        action.expected_intent,
                        now_secs,
                    );
                    action.started_at = None;
                    *state = ActionState::Success;
                }
            }
            ActionState::Cancelled => {
                reset_npc_intent_if_matches(
                    &mut commands,
                    &npc_intents,
                    *actor,
                    action.expected_intent,
                    now_secs,
                );
                action.started_at = None;
                *state = ActionState::Failure;
            }
            _ => {}
        }
    }
}

pub(super) fn wait_for_farm_interruption_system(
    mut commands: Commands,
    time: Res<Time>,
    clock: Res<GameClock>,
    map_grid: Res<MapGridDimensions>,
    faction_diplomacy: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: Query<(&PlayerId, &FactionPower), With<Player>>,
    npc_intents: Query<&NpcUtilityIntent>,
    workers: Query<
        (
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
    mut query: Query<(&Actor, &mut ActionState, &mut WaitForFarmInterruption)>,
) {
    let current_hour = clock.current_hour_slot();
    let now_secs = time.elapsed_secs_f64();

    for (Actor(actor), mut state, mut action) in &mut query {
        let Ok((kind, cell, relations, owner, sleep, hunger, schedule, farming_task, need_tuning)) =
            workers.get(*actor)
        else {
            *state = ActionState::Failure;
            continue;
        };
        let rest_critical_threshold = tuned_threshold(need_tuning, REST_CRITICAL_THRESHOLD);
        let hunger_seek_threshold = tuned_threshold(need_tuning, HUNGER_SEEK_THRESHOLD);

        match *state {
            ActionState::Requested => {
                action.started_at = Some(now_secs);
                *state = ActionState::Executing;
            }
            ActionState::Executing => {
                let should_interrupt = !is_worker_kind(*kind)
                    || sleep.sleeping
                    || sleep.rest <= rest_critical_threshold
                    || hunger.food <= hunger_seek_threshold
                    || !matches!(schedule.activity_at(current_hour), ScheduleActivity::Work)
                    || farming_task.is_none()
                    || worker_has_local_threat(
                        *actor,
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

                if should_interrupt {
                    reset_npc_intent_if_matches(
                        &mut commands,
                        &npc_intents,
                        *actor,
                        action.expected_intent,
                        now_secs,
                    );
                    action.started_at = None;
                    *state = ActionState::Success;
                } else if action_timed_out(action.started_at, now_secs, action.timeout_secs) {
                    reset_npc_intent_if_matches(
                        &mut commands,
                        &npc_intents,
                        *actor,
                        action.expected_intent,
                        now_secs,
                    );
                    action.started_at = None;
                    *state = ActionState::Success;
                }
            }
            ActionState::Cancelled => {
                reset_npc_intent_if_matches(
                    &mut commands,
                    &npc_intents,
                    *actor,
                    action.expected_intent,
                    now_secs,
                );
                action.started_at = None;
                *state = ActionState::Failure;
            }
            _ => {}
        }
    }
}

pub(super) fn wait_for_work_economy_interruption_system(
    mut commands: Commands,
    time: Res<Time>,
    clock: Res<GameClock>,
    map_grid: Res<MapGridDimensions>,
    faction_diplomacy: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: Query<(&PlayerId, &FactionPower), With<Player>>,
    npc_intents: Query<&NpcUtilityIntent>,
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
    mut query: Query<(
        &Actor,
        &mut ActionState,
        &mut WaitForWorkEconomyInterruption,
    )>,
) {
    let current_hour = clock.current_hour_slot();
    let now_secs = time.elapsed_secs_f64();

    for (Actor(actor), mut state, mut action) in &mut query {
        let Ok((entity, kind, cell, relations, owner, sleep, hunger, schedule, need_tuning)) =
            workers.get(*actor)
        else {
            *state = ActionState::Failure;
            continue;
        };
        let rest_critical_threshold = tuned_threshold(need_tuning, REST_CRITICAL_THRESHOLD);
        let hunger_seek_threshold = tuned_threshold(need_tuning, HUNGER_SEEK_THRESHOLD);

        match *state {
            ActionState::Requested => {
                action.started_at = Some(now_secs);
                *state = ActionState::Executing;
            }
            ActionState::Executing => {
                let should_interrupt = !matches!(kind, NpcKind::Goblin)
                    || sleep.sleeping
                    || sleep.rest <= rest_critical_threshold
                    || hunger.food <= hunger_seek_threshold
                    || !matches!(schedule.activity_at(current_hour), ScheduleActivity::Work)
                    || worker_has_local_threat(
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

                if should_interrupt {
                    reset_npc_intent_if_matches(
                        &mut commands,
                        &npc_intents,
                        *actor,
                        action.expected_intent,
                        now_secs,
                    );
                    action.started_at = None;
                    *state = ActionState::Success;
                } else if action_timed_out(action.started_at, now_secs, action.timeout_secs) {
                    reset_npc_intent_if_matches(
                        &mut commands,
                        &npc_intents,
                        *actor,
                        action.expected_intent,
                        now_secs,
                    );
                    action.started_at = None;
                    *state = ActionState::Success;
                }
            }
            ActionState::Cancelled => {
                reset_npc_intent_if_matches(
                    &mut commands,
                    &npc_intents,
                    *actor,
                    action.expected_intent,
                    now_secs,
                );
                action.started_at = None;
                *state = ActionState::Failure;
            }
            _ => {}
        }
    }
}

pub(super) fn wait_for_heal_target_plan_ready_system(
    mut commands: Commands,
    time: Res<Time>,
    npc_intents: Query<&NpcUtilityIntent>,
    monks: Query<(&NpcKind, &Sleep, Option<&NpcHealTargetPlan>), With<Npc>>,
    mut query: Query<(&Actor, &mut ActionState), With<WaitForHealTargetPlanReady>>,
) {
    let now_secs = time.elapsed_secs_f64();

    for (Actor(actor), mut state) in &mut query {
        let Ok((kind, sleep, heal_plan)) = monks.get(*actor) else {
            *state = ActionState::Failure;
            continue;
        };

        match *state {
            ActionState::Requested => *state = ActionState::Executing,
            ActionState::Executing => {
                if !matches!(kind, NpcKind::Monk) || sleep.sleeping {
                    reset_npc_intent_if_matches(
                        &mut commands,
                        &npc_intents,
                        *actor,
                        NpcUtilityIntentKind::Support,
                        now_secs,
                    );
                    *state = ActionState::Failure;
                } else if heal_plan.is_some() {
                    *state = ActionState::Success;
                }
            }
            ActionState::Cancelled => {
                reset_npc_intent_if_matches(
                    &mut commands,
                    &npc_intents,
                    *actor,
                    NpcUtilityIntentKind::Support,
                    now_secs,
                );
                *state = ActionState::Failure;
            }
            _ => {}
        }
    }
}

pub(super) fn wait_for_heal_support_resolved_system(
    mut commands: Commands,
    time: Res<Time>,
    npc_intents: Query<&NpcUtilityIntent>,
    monks: Query<(&NpcKind, &Sleep, Option<&NpcHealTargetPlan>), With<Npc>>,
    mut query: Query<(&Actor, &mut ActionState), With<WaitForHealSupportResolved>>,
) {
    let now_secs = time.elapsed_secs_f64();

    for (Actor(actor), mut state) in &mut query {
        let Ok((kind, sleep, heal_plan)) = monks.get(*actor) else {
            *state = ActionState::Failure;
            continue;
        };

        match *state {
            ActionState::Requested => *state = ActionState::Executing,
            ActionState::Executing => {
                if !matches!(kind, NpcKind::Monk) || sleep.sleeping || heal_plan.is_none() {
                    reset_npc_intent_if_matches(
                        &mut commands,
                        &npc_intents,
                        *actor,
                        NpcUtilityIntentKind::Support,
                        now_secs,
                    );
                    *state = ActionState::Success;
                }
            }
            ActionState::Cancelled => {
                reset_npc_intent_if_matches(
                    &mut commands,
                    &npc_intents,
                    *actor,
                    NpcUtilityIntentKind::Support,
                    now_secs,
                );
                *state = ActionState::Failure;
            }
            _ => {}
        }
    }
}

pub(super) fn wait_for_combat_intent_interruption_system(
    mut commands: Commands,
    time: Res<Time>,
    npc_intents: Query<&NpcUtilityIntent>,
    units: Query<(&NpcKind, &Sleep), With<Npc>>,
    mut query: Query<(
        &Actor,
        &mut ActionState,
        &mut WaitForCombatIntentInterruption,
    )>,
) {
    let now_secs = time.elapsed_secs_f64();

    for (Actor(actor), mut state, mut action) in &mut query {
        let Ok((kind, sleep)) = units.get(*actor) else {
            *state = ActionState::Failure;
            continue;
        };

        match *state {
            ActionState::Requested => {
                action.started_at = Some(now_secs);
                *state = ActionState::Executing;
            }
            ActionState::Executing => {
                if !is_combat_kind(*kind) || sleep.sleeping {
                    reset_npc_intent_if_matches(
                        &mut commands,
                        &npc_intents,
                        *actor,
                        action.expected_intent,
                        now_secs,
                    );
                    action.started_at = None;
                    *state = ActionState::Success;
                } else if action_timed_out(action.started_at, now_secs, action.timeout_secs) {
                    reset_npc_intent_if_matches(
                        &mut commands,
                        &npc_intents,
                        *actor,
                        action.expected_intent,
                        now_secs,
                    );
                    action.started_at = None;
                    *state = ActionState::Success;
                }
            }
            ActionState::Cancelled => {
                reset_npc_intent_if_matches(
                    &mut commands,
                    &npc_intents,
                    *actor,
                    action.expected_intent,
                    now_secs,
                );
                action.started_at = None;
                *state = ActionState::Failure;
            }
            _ => {}
        }
    }
}
