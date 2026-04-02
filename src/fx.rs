use bevy::prelude::*;

use crate::{
    combat::{
        FIRE_01_FRAMES, FIRE_02_FRAMES, FIRE_03_FRAMES, FireImpactVariant, WATER_SPLASH_FRAMES,
    },
    npcs::monk,
};

const IMPACT_FX_SECS: f32 = 0.16;
const IMPACT_FX_GROWTH_START: f32 = 0.65;
const IMPACT_FX_GROWTH_DELTA: f32 = 1.3;
const WATER_SPLASH_FX_SECS: f32 = 0.34;
const WATER_SPLASH_GROWTH_START: f32 = 0.82;
const WATER_SPLASH_GROWTH_DELTA: f32 = 0.7;
const FIRE_IMPACT_FX_SECS: f32 = 0.42;
const FIRE_IMPACT_GROWTH_START: f32 = 0.9;
const FIRE_IMPACT_GROWTH_DELTA: f32 = 0.45;
const GROUNDED_ARROW_SECS_MIN: f32 = 1.0;
const GROUNDED_ARROW_SECS_MAX: f32 = 2.0;
const DAMAGE_FLASH_SECS: f32 = 0.18;

#[derive(Component, Debug)]
pub struct SpriteFlash {
    pub timer: Timer,
    pub base_color: Color,
}

#[derive(Component, Debug)]
pub struct SpriteFx {
    pub timer: Timer,
    pub kind: SpriteFxKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpriteFxKind {
    GroundImpact,
    WaterSplash,
    FireImpact(FireImpactVariant),
    MonkHeal,
    GroundedArrow,
}

impl SpriteFx {
    pub fn impact(kind: SpriteFxKind) -> Self {
        Self {
            timer: Timer::from_seconds(
                match kind {
                    SpriteFxKind::GroundImpact => IMPACT_FX_SECS,
                    SpriteFxKind::WaterSplash => WATER_SPLASH_FX_SECS,
                    SpriteFxKind::FireImpact(_) => FIRE_IMPACT_FX_SECS,
                    SpriteFxKind::MonkHeal => monk::effect_duration_secs(),
                    SpriteFxKind::GroundedArrow => GROUNDED_ARROW_SECS_MAX,
                },
                TimerMode::Once,
            ),
            kind,
        }
    }

    pub fn grounded_arrow(stuck_secs: f32) -> Self {
        Self {
            timer: Timer::from_seconds(
                stuck_secs.clamp(GROUNDED_ARROW_SECS_MIN, GROUNDED_ARROW_SECS_MAX),
                TimerMode::Once,
            ),
            kind: SpriteFxKind::GroundedArrow,
        }
    }

    pub fn monk_heal() -> Self {
        Self {
            timer: Timer::from_seconds(monk::effect_duration_secs(), TimerMode::Once),
            kind: SpriteFxKind::MonkHeal,
        }
    }
}

impl SpriteFlash {
    pub fn damage(base_color: Color) -> Self {
        Self {
            timer: Timer::from_seconds(DAMAGE_FLASH_SECS, TimerMode::Once),
            base_color,
        }
    }
}

pub fn animate_sprite_fx(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut SpriteFx, &mut Sprite, Option<&mut Transform>)>,
) {
    for (entity, mut fx, mut sprite, transform) in &mut q {
        fx.timer.tick(time.delta());
        let duration = fx.timer.duration().as_secs_f32().max(f32::EPSILON);
        let t = (fx.timer.elapsed_secs() / duration).clamp(0.0, 1.0);

        match fx.kind {
            SpriteFxKind::GroundedArrow => {
                sprite.color = sprite.color.with_alpha((1.0 - t).max(0.0));
            }
            SpriteFxKind::GroundImpact => {
                if let Some(mut tf) = transform {
                    tf.scale = Vec3::splat(IMPACT_FX_GROWTH_START + t * IMPACT_FX_GROWTH_DELTA);
                }
                sprite.color = sprite.color.with_alpha((1.0 - t) * 0.9);
            }
            SpriteFxKind::WaterSplash => {
                if let Some(mut tf) = transform {
                    tf.scale =
                        Vec3::splat(WATER_SPLASH_GROWTH_START + t * WATER_SPLASH_GROWTH_DELTA);
                }
                if let Some(atlas) = sprite.texture_atlas.as_mut() {
                    atlas.index = ((WATER_SPLASH_FRAMES - 1) as f32 * t).round() as usize;
                }
                sprite.color = sprite.color.with_alpha((1.0 - t * 0.45).max(0.0));
            }
            SpriteFxKind::FireImpact(variant) => {
                if let Some(mut tf) = transform {
                    tf.scale = Vec3::splat(FIRE_IMPACT_GROWTH_START + t * FIRE_IMPACT_GROWTH_DELTA);
                }
                let frames = match variant {
                    FireImpactVariant::Fire01 => FIRE_01_FRAMES,
                    FireImpactVariant::Fire02 => FIRE_02_FRAMES,
                    FireImpactVariant::Fire03 => FIRE_03_FRAMES,
                };
                if let Some(atlas) = sprite.texture_atlas.as_mut() {
                    atlas.index = ((frames - 1) as f32 * t).round() as usize;
                }
                sprite.color = sprite.color.with_alpha((1.0 - t * 0.3).max(0.0));
            }
            SpriteFxKind::MonkHeal => {
                if let Some(atlas) = sprite.texture_atlas.as_mut() {
                    atlas.index = ((monk::effect_frames() - 1) as f32 * t).round() as usize;
                }
                sprite.color = sprite.color.with_alpha((1.0 - t * 0.35).max(0.0));
            }
        }

        if fx.timer.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

pub fn animate_sprite_flash(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut SpriteFlash, &mut Sprite)>,
) {
    for (entity, mut flash, mut sprite) in &mut q {
        flash.timer.tick(time.delta());
        if flash.timer.is_finished() {
            sprite.color = flash.base_color;
            commands.entity(entity).remove::<SpriteFlash>();
            continue;
        }

        let t = 1.0
            - (flash.timer.elapsed_secs() / flash.timer.duration().as_secs_f32().max(f32::EPSILON))
                .clamp(0.0, 1.0);
        let pulse = 0.55 + 0.45 * (t * std::f32::consts::PI * 3.0).sin().abs();
        sprite.color = Color::srgb(1.0, 0.25 + pulse * 0.35, 0.25 + pulse * 0.25);
    }
}
