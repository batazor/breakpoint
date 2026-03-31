use bevy::prelude::*;

use crate::UpdatePhase;

use super::*;

pub struct NpcAnimationPlugin;

impl Plugin for NpcAnimationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                animate_monk_heal_effects,
                tick_npc_heal_fx,
                tick_npc_melee_fx,
                tick_npc_shoot_fx,
                animate_npc_visuals,
            )
                .in_set(UpdatePhase::Animate),
        )
        .add_systems(Update, tick_npc_work_fx.in_set(UpdatePhase::Animate));
    }
}

fn tick_npc_work_fx(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut NpcWorkFx)>) {
    for (entity, mut work_fx) in &mut q {
        work_fx.timer.tick(time.delta());
        if work_fx.timer.is_finished() {
            commands.entity(entity).remove::<NpcWorkFx>();
        }
    }
}

fn tick_npc_heal_fx(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut NpcHealFx)>) {
    for (entity, mut heal_fx) in &mut q {
        heal_fx.timer.tick(time.delta());
        if heal_fx.timer.is_finished() {
            commands.entity(entity).remove::<NpcHealFx>();
        }
    }
}

fn tick_npc_shoot_fx(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut NpcShootFx)>,
) {
    for (entity, mut shoot_fx) in &mut q {
        shoot_fx.timer.tick(time.delta());
        if shoot_fx.timer.is_finished() {
            commands.entity(entity).remove::<NpcShootFx>();
        }
    }
}

fn tick_npc_melee_fx(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut NpcMeleeFx)>,
) {
    for (entity, mut melee_fx) in &mut q {
        melee_fx.timer.tick(time.delta());
        if melee_fx.timer.is_finished() {
            commands.entity(entity).remove::<NpcMeleeFx>();
        }
    }
}

fn animate_npc_visuals(
    time: Res<Time>,
    assets: Res<NpcAssets>,
    mut q: Query<
        (
            &NpcKind,
            &mut NpcAnimation,
            &mut Sprite,
            &LookDirection,
            Option<&NpcMotion>,
            Option<&NpcShootFx>,
            Option<&NpcMeleeFx>,
            Option<&NpcHealFx>,
            Option<&NpcWorkFx>,
            &Inventory,
            Option<&EquippedTool>,
            Option<&NpcCombatAlert>,
        ),
        With<Npc>,
    >,
) {
    for (kind, mut animation, mut sprite, look, motion, shoot_fx, melee_fx, heal_fx, work_fx, inventory, equipped, combat_alert) in &mut q
    {
        match kind {
            NpcKind::Archer => {
                let desired_state = if shoot_fx.is_some() {
                    NpcAnimationState::Shoot
                } else if motion.is_some() {
                    NpcAnimationState::Run
                } else {
                    NpcAnimationState::Idle
                };

                if animation.state != desired_state {
                    animation.state = desired_state;
                    animation.frame = 0;
                    animation.timer = Timer::from_seconds(
                        1.0 / archer::animation_fps(desired_state),
                        TimerMode::Repeating,
                    );
                    archer::apply_animation_frame(&assets, &mut sprite, desired_state, 0);
                }

                animation.timer.tick(time.delta());
                if animation.timer.just_finished() {
                    let frame_count = archer::animation_frames(animation.state);
                    animation.frame = match animation.state {
                        NpcAnimationState::Shoot => (animation.frame + 1).min(frame_count - 1),
                        _ => (animation.frame + 1) % frame_count,
                    };
                    archer::apply_animation_frame(&assets, &mut sprite, animation.state, animation.frame);
                }

                sprite.flip_x = look.value.x < -0.1;
            }
            NpcKind::Lancer => {
                let desired_state = if melee_fx.is_some() {
                    NpcAnimationState::Attack
                } else if motion.is_some() {
                    NpcAnimationState::Run
                } else if combat_alert.is_some() {
                    NpcAnimationState::Defend
                } else {
                    NpcAnimationState::Idle
                };
                let facing = facing_direction_for_look(look.value);

                if animation.state != desired_state {
                    animation.state = desired_state;
                    animation.frame = 0;
                    animation.timer = Timer::from_seconds(
                        1.0 / lancer::animation_fps(desired_state),
                        TimerMode::Repeating,
                    );
                    lancer::apply_animation_frame(
                        &assets,
                        &mut sprite,
                        desired_state,
                        facing,
                        look.value.x < -0.1,
                        0,
                    );
                }

                animation.timer.tick(time.delta());
                if animation.timer.just_finished() {
                    let frame_count = lancer::animation_frames(animation.state);
                    animation.frame = match animation.state {
                        NpcAnimationState::Attack => (animation.frame + 1).min(frame_count - 1),
                        _ => (animation.frame + 1) % frame_count,
                    };
                    lancer::apply_animation_frame(
                        &assets,
                        &mut sprite,
                        animation.state,
                        facing,
                        look.value.x < -0.1,
                        animation.frame,
                    );
                }
            }
            NpcKind::Monk => {
                let desired_state = if heal_fx.is_some() {
                    NpcAnimationState::Heal
                } else if motion.is_some() {
                    NpcAnimationState::Run
                } else {
                    NpcAnimationState::Idle
                };

                if animation.state != desired_state {
                    animation.state = desired_state;
                    animation.frame = 0;
                    animation.timer = Timer::from_seconds(
                        1.0 / monk::animation_fps(desired_state),
                        TimerMode::Repeating,
                    );
                    monk::apply_animation_frame(&assets, &mut sprite, desired_state, 0);
                }

                animation.timer.tick(time.delta());
                if animation.timer.just_finished() {
                    let frame_count = monk::animation_frames(animation.state);
                    animation.frame = match animation.state {
                        NpcAnimationState::Heal => (animation.frame + 1).min(frame_count - 1),
                        _ => (animation.frame + 1) % frame_count,
                    };
                    monk::apply_animation_frame(&assets, &mut sprite, animation.state, animation.frame);
                }

                sprite.flip_x = look.value.x < -0.1;
            }
            NpcKind::Pawn => {
                let desired_state = if work_fx.is_some() {
                    NpcAnimationState::Work
                } else if motion.is_some() {
                    NpcAnimationState::Run
                } else {
                    NpcAnimationState::Idle
                };

                if animation.state != desired_state {
                    animation.state = desired_state;
                    animation.frame = 0;
                    animation.timer = Timer::from_seconds(
                        1.0 / pawn::animation_fps(desired_state),
                        TimerMode::Repeating,
                    );
                    pawn::apply_animation_frame(
                        &assets,
                        &mut sprite,
                        desired_state,
                        0,
                        inventory,
                        equipped.copied(),
                    );
                }

                animation.timer.tick(time.delta());
                if animation.timer.just_finished() {
                    let frame_count = pawn::animation_frames(animation.state);
                    animation.frame = (animation.frame + 1) % frame_count;
                    pawn::apply_animation_frame(
                        &assets,
                        &mut sprite,
                        animation.state,
                        animation.frame,
                        inventory,
                        equipped.copied(),
                    );
                }

                sprite.flip_x = look.value.x < -0.1;
            }
            NpcKind::Warrior => {
                let desired_state = if melee_fx.is_some() {
                    NpcAnimationState::Attack
                } else if motion.is_some() {
                    NpcAnimationState::Run
                } else if combat_alert.is_some() {
                    NpcAnimationState::Defend
                } else {
                    NpcAnimationState::Idle
                };

                if animation.state != desired_state {
                    animation.state = desired_state;
                    animation.frame = 0;
                    animation.timer = Timer::from_seconds(
                        1.0 / warrior::animation_fps(desired_state),
                        TimerMode::Repeating,
                    );
                    warrior::apply_animation_frame(
                        &assets,
                        &mut sprite,
                        desired_state,
                        melee_fx.map(|fx| fx.variant),
                        0,
                    );
                }

                animation.timer.tick(time.delta());
                if animation.timer.just_finished() {
                    let frame_count =
                        warrior::animation_frames(animation.state, melee_fx.map(|fx| fx.variant));
                    animation.frame = match animation.state {
                        NpcAnimationState::Attack => (animation.frame + 1).min(frame_count - 1),
                        _ => (animation.frame + 1) % frame_count,
                    };
                    warrior::apply_animation_frame(
                        &assets,
                        &mut sprite,
                        animation.state,
                        melee_fx.map(|fx| fx.variant),
                        animation.frame,
                    );
                }

                sprite.flip_x = look.value.x < -0.1;
            }
            NpcKind::Settler => {}
        }
    }
}

fn animate_monk_heal_effects(
    mut commands: Commands,
    time: Res<Time>,
    mut effects: Query<(Entity, &mut MonkHealEffectFx, &mut Sprite)>,
) {
    for (entity, mut effect, mut sprite) in &mut effects {
        effect.timer.tick(time.delta());
        let duration = effect.timer.duration().as_secs_f32().max(f32::EPSILON);
        let t = (effect.timer.elapsed_secs() / duration).clamp(0.0, 1.0);
        let frame = ((monk::effect_frames() - 1) as f32 * t).round() as usize;
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = frame.min(monk::effect_frames() - 1);
        }
        sprite.color = sprite.color.with_alpha((1.0 - t * 0.35).max(0.0));
        if effect.timer.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}
