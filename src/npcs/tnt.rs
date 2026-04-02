use bevy::prelude::*;

use crate::inventory::ItemKind;
use crate::map::CELL_SIZE;

use super::{NpcAnimationState, NpcAssets};

pub const BASE_ATTACK_DAMAGE: u32 = 18;
pub const BASE_ATTACK_COOLDOWN: f32 = 1.8;
pub const ATTACK_RANGE: f32 = CELL_SIZE.x * 4.8;
pub const AMMO_KIND: ItemKind = ItemKind::Dynamite;
pub const STARTING_DYNAMITE: u32 = 6;
pub const SPLASH_RADIUS: f32 = CELL_SIZE.x * 1.45;

const FRAME_PX: u32 = 192;
const IDLE_FRAMES: usize = 6;
const RUN_FRAMES: usize = 6;
const SHOOT_FRAMES: usize = 7;
const IDLE_FPS: f32 = 5.0;
const RUN_FPS: f32 = 7.0;
const SHOOT_FPS: f32 = 10.0;
const WORLD_SIZE: f32 = CELL_SIZE.x * 1.45;

#[derive(Clone)]
pub struct TntAssets {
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

pub fn throw_release_secs() -> f32 {
    2.0 / SHOOT_FPS
}

pub fn sprite(assets: &NpcAssets) -> Sprite {
    Sprite {
        image: assets.tnt.idle_image.clone(),
        texture_atlas: Some(TextureAtlas {
            layout: assets.tnt.idle_layout.clone(),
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
        _ => IDLE_FPS,
    }
}

pub fn animation_frames(state: NpcAnimationState) -> usize {
    match state {
        NpcAnimationState::Idle => IDLE_FRAMES,
        NpcAnimationState::Run => RUN_FRAMES,
        NpcAnimationState::Shoot => SHOOT_FRAMES,
        _ => IDLE_FRAMES,
    }
}

pub fn apply_animation_frame(
    assets: &NpcAssets,
    sprite: &mut Sprite,
    state: NpcAnimationState,
    frame: usize,
) {
    let (image, layout) = match state {
        NpcAnimationState::Idle => (&assets.tnt.idle_image, &assets.tnt.idle_layout),
        NpcAnimationState::Run => (&assets.tnt.run_image, &assets.tnt.run_layout),
        NpcAnimationState::Shoot => (&assets.tnt.shoot_image, &assets.tnt.shoot_layout),
        _ => (&assets.tnt.idle_image, &assets.tnt.idle_layout),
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
) -> TntAssets {
    let image = asset_server.load("units_tnt_blue.png");
    TntAssets {
        idle_image: image.clone(),
        idle_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            IDLE_FRAMES as u32,
            1,
            None,
            None,
        )),
        run_image: image.clone(),
        run_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            RUN_FRAMES as u32,
            1,
            None,
            Some(UVec2::new(0, FRAME_PX)),
        )),
        shoot_image: image,
        shoot_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            SHOOT_FRAMES as u32,
            1,
            None,
            Some(UVec2::new(0, FRAME_PX * 2)),
        )),
    }
}
