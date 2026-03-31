use bevy::prelude::*;

use crate::{
    inventory::ItemKind,
    map::CELL_SIZE,
};

use super::{NpcAnimationState, NpcAssets};

pub const BASE_ATTACK_DAMAGE: u32 = 8;
pub const BASE_ATTACK_COOLDOWN: f32 = 1.35;
pub const ATTACK_RANGE: f32 = CELL_SIZE.x * 4.8;
pub const STARTING_ARROWS: u32 = 16;
pub const AMMO_KIND: ItemKind = ItemKind::Arrow;

const FRAME_PX: u32 = 192;
const IDLE_FRAMES: usize = 6;
const RUN_FRAMES: usize = 4;
const SHOOT_FRAMES: usize = 8;
const IDLE_FPS: f32 = 5.0;
const RUN_FPS: f32 = 8.0;
const SHOOT_FPS: f32 = 10.0;
const WORLD_SIZE: f32 = CELL_SIZE.x * 1.45;

#[derive(Clone)]
pub struct ArcherAssets {
    pub idle_image: Handle<Image>,
    pub idle_layout: Handle<TextureAtlasLayout>,
    pub run_image: Handle<Image>,
    pub run_layout: Handle<TextureAtlasLayout>,
    pub shoot_image: Handle<Image>,
    pub shoot_layout: Handle<TextureAtlasLayout>,
}

pub fn idle_fps() -> f32 {
    IDLE_FPS
}

pub fn shoot_duration_secs() -> f32 {
    SHOOT_FRAMES as f32 / SHOOT_FPS
}

pub fn sprite(assets: &NpcAssets) -> Sprite {
    Sprite {
        image: assets.archer.idle_image.clone(),
        texture_atlas: Some(TextureAtlas {
            layout: assets.archer.idle_layout.clone(),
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
        NpcAnimationState::Shoot => SHOOT_FPS,
        NpcAnimationState::Attack
        | NpcAnimationState::Defend
        | NpcAnimationState::Heal
        | NpcAnimationState::Work => IDLE_FPS,
    }
}

pub fn animation_frames(state: NpcAnimationState) -> usize {
    match state {
        NpcAnimationState::Idle => IDLE_FRAMES,
        NpcAnimationState::Run => RUN_FRAMES,
        NpcAnimationState::Shoot => SHOOT_FRAMES,
        NpcAnimationState::Attack
        | NpcAnimationState::Defend
        | NpcAnimationState::Heal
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
        NpcAnimationState::Idle => (&assets.archer.idle_image, &assets.archer.idle_layout),
        NpcAnimationState::Run => (&assets.archer.run_image, &assets.archer.run_layout),
        NpcAnimationState::Shoot => (&assets.archer.shoot_image, &assets.archer.shoot_layout),
        NpcAnimationState::Attack
        | NpcAnimationState::Defend
        | NpcAnimationState::Heal
        | NpcAnimationState::Work => (&assets.archer.idle_image, &assets.archer.idle_layout),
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
) -> ArcherAssets {
    ArcherAssets {
        idle_image: asset_server.load("units_archer_idle.png"),
        idle_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            IDLE_FRAMES as u32,
            1,
            None,
            None,
        )),
        run_image: asset_server.load("units_archer_run.png"),
        run_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            RUN_FRAMES as u32,
            1,
            None,
            None,
        )),
        shoot_image: asset_server.load("units_archer_shoot.png"),
        shoot_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            SHOOT_FRAMES as u32,
            1,
            None,
            None,
        )),
    }
}
