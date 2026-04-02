use bevy::prelude::*;

use crate::map::CELL_SIZE;

use super::{NpcAnimationState, NpcAssets, NpcMeleeFxVariant};

pub const BASE_ATTACK_DAMAGE: u32 = 16;
pub const BASE_ATTACK_COOLDOWN: f32 = 1.25;
pub const ATTACK_RANGE: f32 = CELL_SIZE.x * 0.95;
pub const EXPLOSION_DAMAGE: u32 = 22;
pub const EXPLOSION_RADIUS: f32 = CELL_SIZE.x * 1.45;

const FRAME_PX: u32 = 128;
const SHEET_COLS: usize = 6;
const SHEET_ROWS: usize = 6;
const IDLE_FPS: f32 = 1.0;
const OPEN_FPS: f32 = 10.0;
const CLOSE_FPS: f32 = 10.0;
const RUN_FPS: f32 = 7.0;
const EXPLOSION_FPS: f32 = 12.0;
const WORLD_SIZE: f32 = CELL_SIZE.x * 1.12;

#[derive(Clone)]
pub struct BarrelAssets {
    pub image: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
}

#[derive(Component, Clone, Debug)]
pub struct NpcBarrelCloseFx {
    pub timer: Timer,
}

impl NpcBarrelCloseFx {
    pub fn new() -> Self {
        Self {
            timer: Timer::from_seconds(close_duration_secs(), TimerMode::Once),
        }
    }
}

#[derive(Component, Clone, Debug)]
pub struct NpcBarrelExploding {
    pub timer: Timer,
    pub damage_applied: bool,
}

impl NpcBarrelExploding {
    pub fn new() -> Self {
        Self {
            timer: Timer::from_seconds(explosion_duration_secs(), TimerMode::Once),
            damage_applied: false,
        }
    }
}

pub fn idle_fps() -> f32 {
    IDLE_FPS
}

pub fn melee_fx_duration_secs() -> f32 {
    animation_frames(
        NpcAnimationState::Attack,
        Some(NpcMeleeFxVariant::BarrelOpen),
    ) as f32
        / OPEN_FPS
}

pub fn close_duration_secs() -> f32 {
    animation_frames(NpcAnimationState::Defend, None) as f32 / CLOSE_FPS
}

pub fn explosion_duration_secs() -> f32 {
    explosion_frames() as f32 / EXPLOSION_FPS
}

pub fn explosion_frames() -> usize {
    3
}

pub fn sprite(assets: &NpcAssets) -> Sprite {
    Sprite {
        image: assets.barrel.image.clone(),
        texture_atlas: Some(TextureAtlas {
            layout: assets.barrel.layout.clone(),
            index: 0,
        }),
        custom_size: Some(Vec2::splat(WORLD_SIZE)),
        ..default()
    }
}

pub fn animation_fps(state: NpcAnimationState) -> f32 {
    match state {
        NpcAnimationState::Idle | NpcAnimationState::Heal => IDLE_FPS,
        NpcAnimationState::Attack => OPEN_FPS,
        NpcAnimationState::Defend => CLOSE_FPS,
        NpcAnimationState::Run => RUN_FPS,
        _ => IDLE_FPS,
    }
}

pub fn animation_frames(
    state: NpcAnimationState,
    _melee_variant: Option<NpcMeleeFxVariant>,
) -> usize {
    match state {
        NpcAnimationState::Idle | NpcAnimationState::Heal => 1,
        NpcAnimationState::Attack | NpcAnimationState::Defend => 6,
        NpcAnimationState::Run => 3,
        _ => 1,
    }
}

pub fn apply_animation_frame(
    assets: &NpcAssets,
    sprite: &mut Sprite,
    state: NpcAnimationState,
    frame: usize,
) {
    let atlas_index = match state {
        NpcAnimationState::Idle => atlas_index(0, 0),
        NpcAnimationState::Attack => atlas_index(1, frame.min(5)),
        NpcAnimationState::Heal => atlas_index(2, 0),
        NpcAnimationState::Defend => atlas_index(3, frame.min(5)),
        NpcAnimationState::Run => atlas_index(4, frame.min(2)),
        _ => atlas_index(0, 0),
    };
    sprite.image = assets.barrel.image.clone();
    sprite.texture_atlas = Some(TextureAtlas {
        layout: assets.barrel.layout.clone(),
        index: atlas_index,
    });
}

pub fn apply_explosion_frame(assets: &NpcAssets, sprite: &mut Sprite, frame: usize) {
    sprite.image = assets.barrel.image.clone();
    sprite.texture_atlas = Some(TextureAtlas {
        layout: assets.barrel.layout.clone(),
        index: atlas_index(5, frame.min(2)),
    });
}

pub fn load_assets(
    asset_server: &AssetServer,
    atlas_layouts: &mut Assets<TextureAtlasLayout>,
) -> BarrelAssets {
    BarrelAssets {
        image: asset_server.load("units_barrel_blue.png"),
        layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            SHEET_COLS as u32,
            SHEET_ROWS as u32,
            None,
            None,
        )),
    }
}

const fn atlas_index(row: usize, col: usize) -> usize {
    row * SHEET_COLS + col
}
