use bevy::prelude::*;
use game_types::Hp;

use crate::{
    birds::{Bird, BirdBrain, BirdClip, BirdDeathDay, BirdState},
    mice::{Mouse, MouseBrain, MouseClip, MouseDeathDay, MouseState},
    rats::{Rat, RatBrain, RatClip, RatDeathDay, RatState},
};

use super::{
    CAT_ATTACK_ANIM_SECS, CAT_ATTACK_RANGE, CAT_DISTANCE_HYSTERESIS_EXTRA, CAT_HUNGER_RESTORE_FOOD,
    Cat, CatBrain, CatClip, CatState, range_hysteresis_in_range, set_cat_pose,
};

pub(super) fn cats_hunt_prey(
    mut commands: Commands,
    mut cats: Query<
        (&Transform, &mut CatBrain, &mut Hp),
        (With<Cat>, Without<Rat>, Without<Mouse>, Without<Bird>),
    >,
    mut prey: ParamSet<(
        Query<
            (
                Entity,
                &Transform,
                &mut Hp,
                &mut RatBrain,
                Option<&RatDeathDay>,
            ),
            (With<Rat>, Without<Cat>, Without<Mouse>, Without<Bird>),
        >,
        Query<
            (
                Entity,
                &Transform,
                &mut Hp,
                &mut MouseBrain,
                Option<&MouseDeathDay>,
            ),
            (With<Mouse>, Without<Cat>, Without<Rat>, Without<Bird>),
        >,
        Query<
            (
                Entity,
                &Transform,
                &mut Hp,
                &mut BirdBrain,
                Option<&BirdDeathDay>,
            ),
            (With<Bird>, Without<Cat>, Without<Rat>, Without<Mouse>),
        >,
    )>,
) {
    for (cat_tf, mut brain, mut cat_hp) in &mut cats {
        let Some(target) = brain.prey_target else {
            continue;
        };

        let mut rats_q = prey.p0();
        if let Ok((_, prey_tf, mut prey_hp, mut prey_brain, death_day)) = rats_q.get_mut(target) {
            handle_prey_interaction(
                &mut commands,
                cat_tf,
                &mut brain,
                &mut cat_hp,
                target,
                prey_tf.translation.truncate(),
                &mut prey_hp,
                death_day.is_some(),
                |dead| {
                    prey_brain.state = if dead { RatState::Dead } else { RatState::Hurt };
                    prey_brain.clip = if dead { RatClip::Dead } else { RatClip::Hurt };
                },
            );
            continue;
        }

        let mut mice = prey.p1();
        if let Ok((_, prey_tf, mut prey_hp, mut prey_brain, death_day)) = mice.get_mut(target) {
            handle_prey_interaction(
                &mut commands,
                cat_tf,
                &mut brain,
                &mut cat_hp,
                target,
                prey_tf.translation.truncate(),
                &mut prey_hp,
                death_day.is_some(),
                |dead| {
                    prey_brain.state = if dead {
                        MouseState::Dead
                    } else {
                        MouseState::Hurt
                    };
                    prey_brain.clip = if dead {
                        MouseClip::Dead
                    } else {
                        MouseClip::Hurt
                    };
                },
            );
            continue;
        }

        let mut birds = prey.p2();
        let Ok((_, prey_tf, mut prey_hp, mut prey_brain, death_day)) = birds.get_mut(target) else {
            brain.prey_target = None;
            brain.prey_strike_latched = false;
            continue;
        };
        handle_prey_interaction(
            &mut commands,
            cat_tf,
            &mut brain,
            &mut cat_hp,
            target,
            prey_tf.translation.truncate(),
            &mut prey_hp,
            death_day.is_some(),
            |dead| {
                prey_brain.state = if dead {
                    BirdState::Dead
                } else {
                    BirdState::Hurt
                };
                prey_brain.clip = if dead { BirdClip::Dead } else { BirdClip::Hurt };
                prey_brain.on_ground = true;
            },
        );
    }
}

pub(super) fn nearest_live_prey(
    origin: Vec2,
    radius: f32,
    rats: &Query<(Entity, &Transform, &Hp, Option<&RatDeathDay>), With<Rat>>,
    mice: &Query<(Entity, &Transform, &Hp, Option<&MouseDeathDay>), With<Mouse>>,
    birds: &Query<(Entity, &Transform, &Hp, &BirdBrain, Option<&BirdDeathDay>), With<Bird>>,
) -> Option<(Entity, Vec2)> {
    let mut best = None;
    let mut best_dist_sq = radius * radius;

    for (entity, tf, hp, death_day) in rats {
        if hp.current == 0 || death_day.is_some() {
            continue;
        }
        let pos = tf.translation.truncate();
        let dist_sq = origin.distance_squared(pos);
        if dist_sq <= best_dist_sq {
            best_dist_sq = dist_sq;
            best = Some((entity, pos));
        }
    }

    for (entity, tf, hp, death_day) in mice {
        if hp.current == 0 || death_day.is_some() {
            continue;
        }
        let pos = tf.translation.truncate();
        let dist_sq = origin.distance_squared(pos);
        if dist_sq <= best_dist_sq {
            best_dist_sq = dist_sq;
            best = Some((entity, pos));
        }
    }

    for (entity, tf, hp, brain, death_day) in birds {
        if hp.current == 0 || death_day.is_some() || !brain.on_ground {
            continue;
        }
        let pos = tf.translation.truncate();
        let dist_sq = origin.distance_squared(pos);
        if dist_sq <= best_dist_sq {
            best_dist_sq = dist_sq;
            best = Some((entity, pos));
        }
    }

    best
}

pub(super) fn live_prey_position(
    entity: Entity,
    rats: &Query<(Entity, &Transform, &Hp, Option<&RatDeathDay>), With<Rat>>,
    mice: &Query<(Entity, &Transform, &Hp, Option<&MouseDeathDay>), With<Mouse>>,
    birds: &Query<(Entity, &Transform, &Hp, &BirdBrain, Option<&BirdDeathDay>), With<Bird>>,
) -> Option<Vec2> {
    if let Ok((_, tf, hp, death_day)) = rats.get(entity)
        && hp.current > 0
        && death_day.is_none()
    {
        return Some(tf.translation.truncate());
    }
    if let Ok((_, tf, hp, death_day)) = mice.get(entity)
        && hp.current > 0
        && death_day.is_none()
    {
        return Some(tf.translation.truncate());
    }
    if let Ok((_, tf, hp, brain, death_day)) = birds.get(entity)
        && hp.current > 0
        && death_day.is_none()
        && brain.on_ground
    {
        return Some(tf.translation.truncate());
    }
    None
}

fn handle_prey_interaction(
    commands: &mut Commands,
    cat_tf: &Transform,
    brain: &mut CatBrain,
    cat_hp: &mut Hp,
    target: Entity,
    prey_pos: Vec2,
    prey_hp: &mut Hp,
    already_dead: bool,
    mut apply_hit_state: impl FnMut(bool),
) -> bool {
    let dist = cat_tf.translation.truncate().distance(prey_pos);
    let in_range = range_hysteresis_in_range(
        &mut brain.prey_strike_latched,
        dist,
        CAT_ATTACK_RANGE,
        CAT_ATTACK_RANGE + CAT_DISTANCE_HYSTERESIS_EXTRA,
    );
    if already_dead || prey_hp.current == 0 {
        if in_range {
            brain.hunger = (brain.hunger + CAT_HUNGER_RESTORE_FOOD).min(100.0);
            cat_hp.current = (cat_hp.current + 1).min(cat_hp.max);
            commands.entity(target).despawn();
        }
        brain.prey_target = None;
        brain.prey_strike_latched = false;
        return true;
    }
    if !in_range || !brain.attack_cooldown.just_finished() {
        return false;
    }
    set_cat_pose(brain, CatState::Attack, CatClip::Attack);
    brain.attack_timer = Timer::from_seconds(CAT_ATTACK_ANIM_SECS, TimerMode::Once);
    prey_hp.current = prey_hp.current.saturating_sub(1);
    apply_hit_state(prey_hp.current == 0);
    true
}
