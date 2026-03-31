use bevy::prelude::*;

use crate::map::CELL_SIZE;

use super::{NpcAnimationState, NpcAssets, NpcMeleeFxVariant};

pub const BASE_ATTACK_DAMAGE: u32 = 18;
pub const BASE_ATTACK_COOLDOWN: f32 = 0.95;
pub const ATTACK_RANGE: f32 = CELL_SIZE.x * 1.0;

const FRAME_PX: u32 = 192;
const IDLE_FRAMES: usize = 8;
const RUN_FRAMES: usize = 6;
const GUARD_FRAMES: usize = 6;
const ATTACK1_FRAMES: usize = 4;
const ATTACK2_FRAMES: usize = 4;
const IDLE_FPS: f32 = 5.0;
const RUN_FPS: f32 = 8.0;
const GUARD_FPS: f32 = 7.0;
const ATTACK_FPS: f32 = 10.0;
const WORLD_SIZE: f32 = CELL_SIZE.x * 1.5;

#[derive(Clone)]
pub struct WarriorAssets {
    pub idle_image: Handle<Image>,
    pub idle_layout: Handle<TextureAtlasLayout>,
    pub run_image: Handle<Image>,
    pub run_layout: Handle<TextureAtlasLayout>,
    pub guard_image: Handle<Image>,
    pub guard_layout: Handle<TextureAtlasLayout>,
    pub attack1_image: Handle<Image>,
    pub attack1_layout: Handle<TextureAtlasLayout>,
    pub attack2_image: Handle<Image>,
    pub attack2_layout: Handle<TextureAtlasLayout>,
}

pub fn idle_fps() -> f32 {
    IDLE_FPS
}

pub fn melee_fx_duration_secs(variant: NpcMeleeFxVariant) -> f32 {
    animation_frames(NpcAnimationState::Attack, Some(variant)) as f32 / ATTACK_FPS
}

pub fn sprite(assets: &NpcAssets) -> Sprite {
    Sprite {
        image: assets.warrior.idle_image.clone(),
        texture_atlas: Some(TextureAtlas {
            layout: assets.warrior.idle_layout.clone(),
            index: 0,
        }),
        custom_size: Some(Vec2::splat(WORLD_SIZE)),
        ..default()
    }
}

pub fn animation_fps(state: NpcAnimationState) -> f32 {
    match state {
        NpcAnimationState::Idle => IDLE_FPS,
        NpcAnimationState::Run => RUN_FPS,
        NpcAnimationState::Defend => GUARD_FPS,
        NpcAnimationState::Attack => ATTACK_FPS,
        NpcAnimationState::Shoot | NpcAnimationState::Heal | NpcAnimationState::Work => IDLE_FPS,
    }
}

pub fn animation_frames(
    state: NpcAnimationState,
    melee_variant: Option<NpcMeleeFxVariant>,
) -> usize {
    match state {
        NpcAnimationState::Idle => IDLE_FRAMES,
        NpcAnimationState::Run => RUN_FRAMES,
        NpcAnimationState::Defend => GUARD_FRAMES,
        NpcAnimationState::Attack => match melee_variant.unwrap_or(NpcMeleeFxVariant::WarriorAttack1)
        {
            NpcMeleeFxVariant::WarriorAttack2 => ATTACK2_FRAMES,
            _ => ATTACK1_FRAMES,
        },
        NpcAnimationState::Shoot | NpcAnimationState::Heal | NpcAnimationState::Work => {
            IDLE_FRAMES
        }
    }
}

pub fn apply_animation_frame(
    assets: &NpcAssets,
    sprite: &mut Sprite,
    state: NpcAnimationState,
    melee_variant: Option<NpcMeleeFxVariant>,
    frame: usize,
) {
    let (image, layout) = match state {
        NpcAnimationState::Idle => (&assets.warrior.idle_image, &assets.warrior.idle_layout),
        NpcAnimationState::Run => (&assets.warrior.run_image, &assets.warrior.run_layout),
        NpcAnimationState::Defend => (&assets.warrior.guard_image, &assets.warrior.guard_layout),
        NpcAnimationState::Attack => {
            match melee_variant.unwrap_or(NpcMeleeFxVariant::WarriorAttack1) {
                NpcMeleeFxVariant::WarriorAttack2 => {
                    (&assets.warrior.attack2_image, &assets.warrior.attack2_layout)
                }
                _ => (&assets.warrior.attack1_image, &assets.warrior.attack1_layout),
            }
        }
        NpcAnimationState::Shoot | NpcAnimationState::Heal | NpcAnimationState::Work => {
            (&assets.warrior.idle_image, &assets.warrior.idle_layout)
        }
    };
    sprite.image = image.clone();
    sprite.texture_atlas = Some(TextureAtlas {
        layout: layout.clone(),
        index: frame,
    });
}

pub fn load_assets(
    asset_server: &AssetServer,
    atlas_layouts: &mut Assets<TextureAtlasLayout>,
) -> WarriorAssets {
    WarriorAssets {
        idle_image: asset_server.load("units_warrior_idle.png"),
        idle_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            IDLE_FRAMES as u32,
            1,
            None,
            None,
        )),
        run_image: asset_server.load("units_warrior_run.png"),
        run_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            RUN_FRAMES as u32,
            1,
            None,
            None,
        )),
        guard_image: asset_server.load("units_warrior_guard.png"),
        guard_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            GUARD_FRAMES as u32,
            1,
            None,
            None,
        )),
        attack1_image: asset_server.load("units_warrior_attack1.png"),
        attack1_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            ATTACK1_FRAMES as u32,
            1,
            None,
            None,
        )),
        attack2_image: asset_server.load("units_warrior_attack2.png"),
        attack2_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            ATTACK2_FRAMES as u32,
            1,
            None,
            None,
        )),
    }
}
