use bevy::prelude::*;

use crate::UpdatePhase;
use crate::animals::Animal;
use crate::asset_loading::in_playing_state;
use crate::buildings::Building;
use crate::farming::{NpcFarmingTask, NpcFarmingTaskKind};
use crate::map::{TileKind, TileMap, world_pos_to_cell};
use crate::navigation::NpcNavTarget;
use crate::npc_ai::{NpcMeleePosturePlan, NpcUtilityIntent, NpcUtilityIntentKind};
use crate::resources::{
    FactionDiplomacy, FactionDiplomacyStatus, FactionPower, Player, PlayerId,
    effective_ai_status_between,
};
use game_types::TamedBy;

use super::{NpcWorldItemDrop, NpcWorldItemDropPhase, *};

pub struct NpcAnimationPlugin;

impl Plugin for NpcAnimationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                update_npc_look_direction,
                tick_barrel_close_fx,
                animate_barrel_explosions,
                trigger_barrel_close_fx,
                tick_npc_heal_fx,
                tick_npc_hurt_fx,
                tick_npc_melee_fx,
                tick_npc_shoot_fx,
                animate_goblin_death_fx,
                animate_npc_visuals,
            )
                .in_set(UpdatePhase::Animate)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            tick_npc_work_fx
                .in_set(UpdatePhase::Animate)
                .run_if(in_playing_state),
        );
    }
}

fn update_npc_look_direction(
    target_positions: Query<&Transform>,
    mut q: Query<
        (
            &Transform,
            &mut LookDirection,
            Option<&NpcMotion>,
            Option<&NpcNavTarget>,
            Option<&crate::npc_ai::NpcMeleeAttackPlan>,
            Option<&crate::npc_ai::NpcRangedAttackPlan>,
            Option<&crate::npc_ai::NpcHealTargetPlan>,
            Option<&NpcWorldItemDrop>,
        ),
        With<Npc>,
    >,
) {
    for (tf, mut look, motion, nav_target, melee_plan, ranged_plan, heal_plan, world_drop) in &mut q
    {
        let self_pos = tf.translation.truncate();
        let desired = melee_plan
            .and_then(|plan| target_positions.get(plan.target).ok())
            .map(|target_tf| target_tf.translation.truncate() - self_pos)
            .or_else(|| {
                ranged_plan
                    .and_then(|plan| target_positions.get(plan.target).ok())
                    .map(|target_tf| target_tf.translation.truncate() - self_pos)
            })
            .or_else(|| {
                heal_plan
                    .and_then(|plan| target_positions.get(plan.target).ok())
                    .map(|target_tf| target_tf.translation.truncate() - self_pos)
            })
            .or_else(|| {
                world_drop
                    .filter(|d| d.phase == NpcWorldItemDropPhase::Throwing)
                    .map(|d| d.drop_position - self_pos)
            })
            .or_else(|| motion.map(|motion| motion.end - self_pos))
            .or_else(|| nav_target.map(|target| target.position - self_pos));

        let Some(direction) = desired.and_then(|delta| delta.try_normalize()) else {
            continue;
        };
        if direction.length_squared() > 0.0001 {
            look.value = direction;
        }
    }
}

fn tick_barrel_close_fx(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut NpcBarrelCloseFx)>,
) {
    for (entity, mut close_fx) in &mut q {
        close_fx.timer.tick(time.delta());
        if close_fx.timer.is_finished() {
            commands.entity(entity).remove::<NpcBarrelCloseFx>();
        }
    }
}

fn tick_npc_work_fx(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut NpcWorkFx)>,
) {
    for (entity, mut work_fx) in &mut q {
        work_fx.timer.tick(time.delta());
        if work_fx.timer.is_finished() {
            commands.entity(entity).remove::<NpcWorkFx>();
        }
    }
}

fn tick_npc_heal_fx(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut NpcHealFx)>,
) {
    for (entity, mut heal_fx) in &mut q {
        heal_fx.timer.tick(time.delta());
        if heal_fx.timer.is_finished() {
            commands.entity(entity).remove::<NpcHealFx>();
        }
    }
}

fn tick_npc_hurt_fx(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut NpcHurtFx)>,
) {
    for (entity, mut hurt_fx) in &mut q {
        hurt_fx.timer.tick(time.delta());
        if hurt_fx.timer.is_finished() {
            commands.entity(entity).remove::<NpcHurtFx>();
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

fn animate_goblin_death_fx(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<NpcAssets>,
    mut q: Query<(Entity, &mut GoblinDeathFx, &mut Sprite)>,
) {
    for (entity, mut death_fx, mut sprite) in &mut q {
        death_fx.timer.tick(time.delta());
        if !death_fx.timer.just_finished() {
            continue;
        }

        let frame_count = goblin::animation_frames(NpcAnimationState::Death, None, None);
        if death_fx.frame + 1 >= frame_count {
            commands.entity(entity).despawn();
            continue;
        }

        death_fx.frame += 1;
        goblin::apply_death_fx_frame(&assets, &mut sprite, &death_fx);
    }
}

fn animate_npc_visuals(
    time: Res<Time>,
    tilemap: Res<TileMap>,
    assets: Res<NpcAssets>,
    cells: Query<&MapCell, With<Npc>>,
    sleep_q: Query<&Sleep, With<Npc>>,
    hurt_q: Query<&NpcHurtFx, With<Npc>>,
    farming_q: Query<&NpcFarmingTask, With<Npc>>,
    utility_intent_q: Query<&NpcUtilityIntent, With<Npc>>,
    combat_alert_q: Query<&NpcCombatAlert, With<Npc>>,
    world_item_drops: Query<&NpcWorldItemDrop, With<Npc>>,
    mut q: Query<
        (
            Entity,
            &NpcKind,
            &mut NpcAnimation,
            &mut Sprite,
            &LookDirection,
            Option<&NpcMotion>,
            Option<&NpcShootFx>,
            Option<&NpcMeleeFx>,
            Option<&NpcHealFx>,
            Option<&NpcWorkFx>,
            Option<&NpcBarrelCloseFx>,
            Option<&NpcBarrelExploding>,
            &Inventory,
            Option<&EquippedTool>,
            Option<&NpcMeleePosturePlan>,
        ),
        With<Npc>,
    >,
) {
    for (
        entity,
        kind,
        mut animation,
        mut sprite,
        look,
        motion,
        shoot_fx,
        melee_fx,
        heal_fx,
        work_fx,
        close_fx,
        exploding,
        inventory,
        equipped,
        melee_posture,
    ) in &mut q
    {
        if exploding.is_some() {
            continue;
        }
        let tossing = world_item_drops
            .get(entity)
            .ok()
            .is_some_and(|d| d.phase == NpcWorldItemDropPhase::Throwing);
        let cell = cells.get(entity).ok();
        let sleep = sleep_q.get(entity).ok();
        let hurt_fx = hurt_q.get(entity).ok();
        let farming_task = farming_q.get(entity).ok();
        let utility_intent = utility_intent_q.get(entity).ok();
        let combat_alert = combat_alert_q.get(entity).ok();
        match kind {
            NpcKind::Archer => {
                let desired_state = if tossing {
                    NpcAnimationState::Shoot
                } else if shoot_fx.is_some() {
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
                    archer::apply_animation_frame(
                        &assets,
                        &mut sprite,
                        animation.state,
                        animation.frame,
                    );
                }

                sprite.flip_x = look.value.x < -0.1;
            }
            NpcKind::Lancer => {
                let desired_state = if tossing {
                    NpcAnimationState::Attack
                } else if melee_fx.is_some() {
                    NpcAnimationState::Attack
                } else if motion.is_some() {
                    NpcAnimationState::Run
                } else if melee_posture.is_some_and(|plan| plan.defend) {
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
                let desired_state = if tossing {
                    NpcAnimationState::Heal
                } else if heal_fx.is_some() {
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
                    monk::apply_animation_frame(
                        &assets,
                        &mut sprite,
                        animation.state,
                        animation.frame,
                    );
                }

                sprite.flip_x = look.value.x < -0.1;
            }
            NpcKind::Pawn => {
                let desired_state = if tossing {
                    NpcAnimationState::Work
                } else if work_fx.is_some() {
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
            NpcKind::Goblin => {
                let motion_progress = motion.map(|motion| {
                    let duration = motion.timer.duration().as_secs_f32().max(f32::EPSILON);
                    (motion.timer.elapsed_secs() / duration).clamp(0.0, 1.0)
                });
                let current_tile = cell.and_then(|cell| tilemap.get(cell.0));
                let target_tile = motion
                    .and_then(|motion| world_pos_to_cell(motion.end))
                    .and_then(|cell| tilemap.get(cell));
                let swimming = matches!(current_tile, Some(TileKind::Water))
                    || matches!(target_tile, Some(TileKind::Water));
                let fishing_wait = farming_task
                    .is_some_and(|task| matches!(task.kind, NpcFarmingTaskKind::Fish))
                    || (motion.is_none()
                        && matches!(current_tile, Some(TileKind::Shore))
                        && utility_intent
                            .is_some_and(|intent| intent.kind == NpcUtilityIntentKind::ForageFood));
                let carrying = goblin::is_carrying_resource(inventory);
                let desired_state = if tossing {
                    NpcAnimationState::Attack
                } else if hurt_fx.is_some() {
                    NpcAnimationState::Hurt
                } else if sleep.is_some_and(|sleep| sleep.sleeping) {
                    NpcAnimationState::Sleep
                } else if melee_fx.is_some() {
                    NpcAnimationState::Attack
                } else if work_fx.is_some() {
                    NpcAnimationState::Work
                } else if fishing_wait && motion.is_none() {
                    NpcAnimationState::FishWait
                } else if motion.is_some() {
                    if swimming {
                        NpcAnimationState::Swim
                    } else if motion_progress
                        .is_some_and(|progress| (0.34..=0.54).contains(&progress))
                    {
                        NpcAnimationState::Jump
                    } else if carrying {
                        NpcAnimationState::Carry
                    } else if combat_alert.is_some() {
                        NpcAnimationState::Run
                    } else if equipped.is_some() {
                        NpcAnimationState::Walk
                    } else {
                        NpcAnimationState::Roll
                    }
                } else if carrying {
                    NpcAnimationState::Carry
                } else {
                    NpcAnimationState::Idle
                };

                if animation.state != desired_state {
                    animation.state = desired_state;
                    animation.frame = 0;
                    animation.timer = Timer::from_seconds(
                        1.0 / goblin::animation_fps(desired_state, work_fx.map(|fx| fx.variant)),
                        TimerMode::Repeating,
                    );
                    goblin::apply_animation_frame(
                        &assets,
                        &mut sprite,
                        desired_state,
                        0,
                        inventory,
                        work_fx.map(|fx| fx.variant),
                        melee_fx.map(|fx| fx.variant),
                    );
                }

                animation.timer.tick(time.delta());
                if animation.timer.just_finished() {
                    let frame_count = goblin::animation_frames(
                        animation.state,
                        work_fx.map(|fx| fx.variant),
                        melee_fx.map(|fx| fx.variant),
                    );
                    animation.frame = match animation.state {
                        NpcAnimationState::Attack
                        | NpcAnimationState::Work
                        | NpcAnimationState::Hurt
                        | NpcAnimationState::Jump => (animation.frame + 1).min(frame_count - 1),
                        NpcAnimationState::Sleep => 0,
                        _ => (animation.frame + 1) % frame_count,
                    };
                    goblin::apply_animation_frame(
                        &assets,
                        &mut sprite,
                        animation.state,
                        animation.frame,
                        inventory,
                        work_fx.map(|fx| fx.variant),
                        melee_fx.map(|fx| fx.variant),
                    );
                }

                sprite.flip_x = look.value.x < -0.1;
            }
            NpcKind::Warrior => {
                let desired_state = if tossing {
                    NpcAnimationState::Attack
                } else if melee_fx.is_some() {
                    NpcAnimationState::Attack
                } else if motion.is_some() {
                    NpcAnimationState::Run
                } else if melee_posture.is_some_and(|plan| plan.defend) {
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
            NpcKind::Barrel => {
                let desired_state = if tossing {
                    NpcAnimationState::Attack
                } else if melee_fx.is_some() {
                    NpcAnimationState::Attack
                } else if close_fx.is_some() {
                    NpcAnimationState::Defend
                } else if motion.is_some() {
                    NpcAnimationState::Run
                } else if combat_alert.is_some() {
                    NpcAnimationState::Heal
                } else {
                    NpcAnimationState::Idle
                };

                if animation.state != desired_state {
                    animation.state = desired_state;
                    animation.frame = 0;
                    animation.timer = Timer::from_seconds(
                        1.0 / barrel::animation_fps(desired_state),
                        TimerMode::Repeating,
                    );
                    barrel::apply_animation_frame(&assets, &mut sprite, desired_state, 0);
                }

                animation.timer.tick(time.delta());
                if animation.timer.just_finished() {
                    let frame_count = barrel::animation_frames(animation.state, None);
                    animation.frame = match animation.state {
                        NpcAnimationState::Attack | NpcAnimationState::Defend => {
                            (animation.frame + 1).min(frame_count - 1)
                        }
                        _ => (animation.frame + 1) % frame_count,
                    };
                    barrel::apply_animation_frame(
                        &assets,
                        &mut sprite,
                        animation.state,
                        animation.frame,
                    );
                }

                sprite.flip_x = false;
            }
            NpcKind::Tnt => {
                let desired_state = if tossing {
                    NpcAnimationState::Shoot
                } else if shoot_fx.is_some() {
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
                        1.0 / tnt::animation_fps(desired_state),
                        TimerMode::Repeating,
                    );
                    tnt::apply_animation_frame(&assets, &mut sprite, desired_state, 0);
                }

                animation.timer.tick(time.delta());
                if animation.timer.just_finished() {
                    let frame_count = tnt::animation_frames(animation.state);
                    animation.frame = match animation.state {
                        NpcAnimationState::Shoot => (animation.frame + 1).min(frame_count - 1),
                        _ => (animation.frame + 1) % frame_count,
                    };
                    tnt::apply_animation_frame(
                        &assets,
                        &mut sprite,
                        animation.state,
                        animation.frame,
                    );
                }

                sprite.flip_x = look.value.x < -0.1;
            }
            NpcKind::Torch => {
                let desired_state = if tossing {
                    NpcAnimationState::Attack
                } else if melee_fx.is_some() {
                    NpcAnimationState::Attack
                } else if motion.is_some() {
                    NpcAnimationState::Run
                } else {
                    NpcAnimationState::Idle
                };
                let facing = facing_direction_for_look(look.value);
                if animation.state != desired_state {
                    animation.state = desired_state;
                    animation.frame = 0;
                    animation.timer = Timer::from_seconds(
                        1.0 / torch::animation_fps(desired_state),
                        TimerMode::Repeating,
                    );
                    torch::apply_animation_frame(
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
                    let frame_count = torch::animation_frames(animation.state);
                    animation.frame = match animation.state {
                        NpcAnimationState::Attack => (animation.frame + 1).min(frame_count - 1),
                        _ => (animation.frame + 1) % frame_count,
                    };
                    torch::apply_animation_frame(
                        &assets,
                        &mut sprite,
                        animation.state,
                        facing,
                        look.value.x < -0.1,
                        animation.frame,
                    );
                }
            }
            NpcKind::Settler => {
                let desired_state = if tossing {
                    NpcAnimationState::Work
                } else if melee_fx.is_some() {
                    NpcAnimationState::Attack
                } else if work_fx.is_some() {
                    NpcAnimationState::Work
                } else if motion.is_some() {
                    NpcAnimationState::Walk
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
                    animation.frame = match animation.state {
                        NpcAnimationState::Attack => (animation.frame + 1).min(frame_count - 1),
                        _ => (animation.frame + 1) % frame_count,
                    };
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
        }
    }
}

fn trigger_barrel_close_fx(
    mut commands: Commands,
    q: Query<
        (
            Entity,
            &NpcKind,
            &NpcAnimation,
            Option<&NpcCombatAlert>,
            Option<&NpcMotion>,
            Option<&NpcBarrelCloseFx>,
            Option<&NpcBarrelExploding>,
        ),
        With<Npc>,
    >,
) {
    for (entity, kind, animation, alert, motion, close_fx, exploding) in &q {
        if !matches!(kind, NpcKind::Barrel) || close_fx.is_some() || exploding.is_some() {
            continue;
        }
        if alert.is_none()
            && motion.is_none()
            && matches!(
                animation.state,
                NpcAnimationState::Attack | NpcAnimationState::Heal
            )
        {
            commands.entity(entity).insert(NpcBarrelCloseFx::new());
        }
    }
}

fn animate_barrel_explosions(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<NpcAssets>,
    faction_diplomacy: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: Query<(&PlayerId, &FactionPower), With<Player>>,
    mut damage: MessageWriter<crate::combat::DamageEvent>,
    mut q: Query<
        (
            Entity,
            &PlayerId,
            &Transform,
            &mut NpcBarrelExploding,
            &mut Sprite,
        ),
        With<Npc>,
    >,
    npcs: Query<(Entity, &PlayerId, &Transform), With<Npc>>,
    buildings: Query<(Entity, &PlayerId, &Transform), With<Building>>,
    animals: Query<(Entity, &Transform, Option<&TamedBy>), (With<Animal>, Without<Npc>)>,
) {
    for (entity, owner, tf, mut exploding, mut sprite) in &mut q {
        if !exploding.damage_applied {
            let center = tf.translation.truncate();
            for (target, target_owner, target_tf) in &npcs {
                if target == entity || target_owner == owner {
                    continue;
                }
                if !matches!(
                    effective_ai_status_between(
                        *owner,
                        *target_owner,
                        &faction_diplomacy,
                        &faction_power
                    ),
                    FactionDiplomacyStatus::Enemy
                ) {
                    continue;
                }
                if target_tf.translation.truncate().distance(center) <= barrel::EXPLOSION_RADIUS {
                    damage.write(crate::combat::DamageEvent {
                        source: Some(entity),
                        target,
                        amount: barrel::EXPLOSION_DAMAGE,
                    });
                }
            }
            for (target, target_owner, target_tf) in &buildings {
                if target_owner == owner {
                    continue;
                }
                if !matches!(
                    effective_ai_status_between(
                        *owner,
                        *target_owner,
                        &faction_diplomacy,
                        &faction_power
                    ),
                    FactionDiplomacyStatus::Enemy
                ) {
                    continue;
                }
                if target_tf.translation.truncate().distance(center) <= barrel::EXPLOSION_RADIUS {
                    damage.write(crate::combat::DamageEvent {
                        source: Some(entity),
                        target,
                        amount: barrel::EXPLOSION_DAMAGE,
                    });
                }
            }
            for (target, target_tf, tamed_by) in &animals {
                if tamed_by.is_some_and(|tamed| tamed.0 == entity) {
                    continue;
                }
                if target_tf.translation.truncate().distance(center) <= barrel::EXPLOSION_RADIUS {
                    damage.write(crate::combat::DamageEvent {
                        source: Some(entity),
                        target,
                        amount: barrel::EXPLOSION_DAMAGE,
                    });
                }
            }
            exploding.damage_applied = true;
        }

        exploding.timer.tick(time.delta());
        let duration = exploding.timer.duration().as_secs_f32().max(f32::EPSILON);
        let t = (exploding.timer.elapsed_secs() / duration).clamp(0.0, 1.0);
        let frame = ((barrel::explosion_frames() - 1) as f32 * t).round() as usize;
        barrel::apply_explosion_frame(&assets, &mut sprite, frame);
        sprite.color = Color::WHITE;
        sprite.flip_x = false;

        if exploding.timer.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}
