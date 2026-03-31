use bevy::prelude::*;

use crate::map::CELL_SIZE;

use super::{NpcAnimationState, NpcAssets};

pub const BASE_HEAL_AMOUNT: u32 = 10;
pub const BASE_HEAL_COOLDOWN: f32 = 2.2;
pub const HEAL_RANGE: f32 = CELL_SIZE.x * 3.8;

const FRAME_PX: u32 = 192;
const IDLE_FRAMES: usize = 6;
const RUN_FRAMES: usize = 4;
const HEAL_FRAMES: usize = 11;
const HEAL_EFFECT_FRAMES: usize = 11;
const IDLE_FPS: f32 = 5.0;
const RUN_FPS: f32 = 8.0;
const HEAL_FPS: f32 = 10.0;
const HEAL_EFFECT_FPS: f32 = 12.0;
const WORLD_SIZE: f32 = CELL_SIZE.x * 1.45;
const HEAL_EFFECT_WORLD_SIZE: f32 = CELL_SIZE.x * 1.4;

#[derive(Clone)]
pub struct MonkAssets {
    pub idle_image: Handle<Image>,
    pub idle_layout: Handle<TextureAtlasLayout>,
    pub run_image: Handle<Image>,
    pub run_layout: Handle<TextureAtlasLayout>,
    pub heal_image: Handle<Image>,
    pub heal_layout: Handle<TextureAtlasLayout>,
    pub heal_effect_image: Handle<Image>,
    pub heal_effect_layout: Handle<TextureAtlasLayout>,
}

pub fn idle_fps() -> f32 {
    IDLE_FPS
}

pub fn heal_duration_secs() -> f32 {
    HEAL_FRAMES as f32 / HEAL_FPS
}

pub fn effect_duration_secs() -> f32 {
    HEAL_EFFECT_FRAMES as f32 / HEAL_EFFECT_FPS
}

pub fn effect_frames() -> usize {
    HEAL_EFFECT_FRAMES
}

pub fn effect_world_size() -> f32 {
    HEAL_EFFECT_WORLD_SIZE
}

pub fn sprite(assets: &NpcAssets) -> Sprite {
    Sprite {
        image: assets.monk.idle_image.clone(),
        texture_atlas: Some(TextureAtlas {
            layout: assets.monk.idle_layout.clone(),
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
        NpcAnimationState::Heal => HEAL_FPS,
        NpcAnimationState::Shoot
        | NpcAnimationState::Attack
        | NpcAnimationState::Defend
        | NpcAnimationState::Work => IDLE_FPS,
    }
}

pub fn animation_frames(state: NpcAnimationState) -> usize {
    match state {
        NpcAnimationState::Idle => IDLE_FRAMES,
        NpcAnimationState::Run => RUN_FRAMES,
        NpcAnimationState::Heal => HEAL_FRAMES,
        NpcAnimationState::Shoot
        | NpcAnimationState::Attack
        | NpcAnimationState::Defend
        | NpcAnimationState::Work => IDLE_FRAMES,
    }
}

pub fn apply_animation_frame(
    assets: &NpcAssets,
    sprite: &mut Sprite,
    state: NpcAnimationState,
    frame: usize,
) {
    let (image, layout) = match state {
        NpcAnimationState::Idle => (&assets.monk.idle_image, &assets.monk.idle_layout),
        NpcAnimationState::Run => (&assets.monk.run_image, &assets.monk.run_layout),
        NpcAnimationState::Heal => (&assets.monk.heal_image, &assets.monk.heal_layout),
        NpcAnimationState::Shoot
        | NpcAnimationState::Attack
        | NpcAnimationState::Defend
        | NpcAnimationState::Work => (&assets.monk.idle_image, &assets.monk.idle_layout),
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
) -> MonkAssets {
    MonkAssets {
        idle_image: asset_server.load("units_monk_idle.png"),
        idle_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            IDLE_FRAMES as u32,
            1,
            None,
            None,
        )),
        run_image: asset_server.load("units_monk_run.png"),
        run_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            RUN_FRAMES as u32,
            1,
            None,
            None,
        )),
        heal_image: asset_server.load("units_monk_heal.png"),
        heal_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            HEAL_FRAMES as u32,
            1,
            None,
            None,
        )),
        heal_effect_image: asset_server.load("units_monk_heal_effect.png"),
        heal_effect_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            HEAL_EFFECT_FRAMES as u32,
            1,
            None,
            None,
        )),
    }
}
