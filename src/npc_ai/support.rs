use avian2d::prelude::SpatialQuery;
use bevy::prelude::*;
use big_brain::prelude::*;
use big_brain_derive::ScorerBuilder;

use crate::{
    animals::{Animal, AnimalKind},
    npcs::{Npc, NpcHealAbility, NpcKind, NpcMotionGoal, ScheduleActivity, Sleep, WorkSchedule},
    resources::PlayerId,
    time_of_day::GameClock,
};
use game_types::{Hp, LookDirection, Relations, TamedBy, Vision};

use super::{NpcUtilityIntent, best_monk_heal_target};

#[derive(Clone, Component, Debug, ScorerBuilder)]
pub struct MonkSupportNeedScorer;

pub(super) fn monk_support_need_scorer_system(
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
    mut query: Query<(&Actor, &mut Score), With<MonkSupportNeedScorer>>,
) {
    let current_hour = clock.current_hour_slot();

    for (Actor(actor), mut score) in &mut query {
        let Ok((
            monk_entity,
            monk_tf,
            vision,
            look,
            owner,
            sleep,
            schedule,
            _utility_intent,
            motion,
            heal,
            kind,
        )) = monks.get(*actor)
        else {
            score.set(0.0);
            continue;
        };

        let can_support = matches!(kind, NpcKind::Monk)
            && !sleep.sleeping
            && !matches!(schedule.activity_at(current_hour), ScheduleActivity::Free)
            && !motion.is_some_and(|motion| motion.goal == NpcMotionGoal::Raid)
            && best_monk_heal_target(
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
            )
            .is_some();
        score.set(if can_support { 0.9 } else { 0.0 });
    }
}
