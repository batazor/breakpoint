use bevy::prelude::*;

use crate::map::CELL_SIZE;

use super::{NpcAnimationState, NpcAssets, NpcFacingDirection};

pub const BASE_ATTACK_DAMAGE: u32 = 15;
pub const BASE_ATTACK_COOLDOWN: f32 = 1.05;
pub const ATTACK_RANGE: f32 = CELL_SIZE.x * 1.15;

const FRAME_PX: u32 = 320;
const IDLE_FRAMES: usize = 12;
const RUN_FRAMES: usize = 6;
const ATTACK_FRAMES: usize = 3;
const DEFEND_FRAMES: usize = 6;
const IDLE_FPS: f32 = 5.0;
const RUN_FPS: f32 = 8.0;
const ATTACK_FPS: f32 = 10.0;
const DEFEND_FPS: f32 = 7.0;
const WORLD_SIZE: f32 = CELL_SIZE.x * 1.62;

#[derive(Clone)]
pub struct LancerAssets {
    pub idle_image: Handle<Image>,
    pub idle_layout: Handle<TextureAtlasLayout>,
    pub run_image: Handle<Image>,
    pub run_layout: Handle<TextureAtlasLayout>,
    pub down_attack_image: Handle<Image>,
    pub down_attack_layout: Handle<TextureAtlasLayout>,
    pub downright_attack_image: Handle<Image>,
    pub downright_attack_layout: Handle<TextureAtlasLayout>,
    pub right_attack_image: Handle<Image>,
    pub right_attack_layout: Handle<TextureAtlasLayout>,
    pub upright_attack_image: Handle<Image>,
    pub upright_attack_layout: Handle<TextureAtlasLayout>,
    pub up_attack_image: Handle<Image>,
    pub up_attack_layout: Handle<TextureAtlasLayout>,
    pub down_defence_image: Handle<Image>,
    pub down_defence_layout: Handle<TextureAtlasLayout>,
    pub downright_defence_image: Handle<Image>,
    pub downright_defence_layout: Handle<TextureAtlasLayout>,
    pub right_defence_image: Handle<Image>,
    pub right_defence_layout: Handle<TextureAtlasLayout>,
    pub upright_defence_image: Handle<Image>,
    pub upright_defence_layout: Handle<TextureAtlasLayout>,
    pub up_defence_image: Handle<Image>,
    pub up_defence_layout: Handle<TextureAtlasLayout>,
}

pub fn idle_fps() -> f32 {
    IDLE_FPS
}

pub fn attack_duration_secs() -> f32 {
    ATTACK_FRAMES as f32 / ATTACK_FPS
}

pub fn world_size() -> f32 {
    WORLD_SIZE
}

pub fn sprite(assets: &NpcAssets) -> Sprite {
    Sprite {
        image: assets.lancer.idle_image.clone(),
        texture_atlas: Some(TextureAtlas {
            layout: assets.lancer.idle_layout.clone(),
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
        NpcAnimationState::Attack => ATTACK_FPS,
        NpcAnimationState::Defend => DEFEND_FPS,
        NpcAnimationState::Shoot | NpcAnimationState::Heal | NpcAnimationState::Work => IDLE_FPS,
    }
}

pub fn animation_frames(state: NpcAnimationState) -> usize {
    match state {
        NpcAnimationState::Idle => IDLE_FRAMES,
        NpcAnimationState::Run => RUN_FRAMES,
        NpcAnimationState::Attack => ATTACK_FRAMES,
        NpcAnimationState::Defend => DEFEND_FRAMES,
        NpcAnimationState::Shoot | NpcAnimationState::Heal | NpcAnimationState::Work => {
            IDLE_FRAMES
        }
    }
}

pub fn apply_animation_frame(
    assets: &NpcAssets,
    sprite: &mut Sprite,
    state: NpcAnimationState,
    facing: NpcFacingDirection,
    flip_x: bool,
    frame: usize,
) {
    let (image, layout) = match state {
        NpcAnimationState::Idle => (&assets.lancer.idle_image, &assets.lancer.idle_layout),
        NpcAnimationState::Run => (&assets.lancer.run_image, &assets.lancer.run_layout),
        NpcAnimationState::Attack => match facing {
            NpcFacingDirection::Down => {
                (&assets.lancer.down_attack_image, &assets.lancer.down_attack_layout)
            }
            NpcFacingDirection::DownRight => (
                &assets.lancer.downright_attack_image,
                &assets.lancer.downright_attack_layout,
            ),
            NpcFacingDirection::Right => {
                (&assets.lancer.right_attack_image, &assets.lancer.right_attack_layout)
            }
            NpcFacingDirection::UpRight => (
                &assets.lancer.upright_attack_image,
                &assets.lancer.upright_attack_layout,
            ),
            NpcFacingDirection::Up => {
                (&assets.lancer.up_attack_image, &assets.lancer.up_attack_layout)
            }
        },
        NpcAnimationState::Defend => match facing {
            NpcFacingDirection::Down => (
                &assets.lancer.down_defence_image,
                &assets.lancer.down_defence_layout,
            ),
            NpcFacingDirection::DownRight => (
                &assets.lancer.downright_defence_image,
                &assets.lancer.downright_defence_layout,
            ),
            NpcFacingDirection::Right => (
                &assets.lancer.right_defence_image,
                &assets.lancer.right_defence_layout,
            ),
            NpcFacingDirection::UpRight => (
                &assets.lancer.upright_defence_image,
                &assets.lancer.upright_defence_layout,
            ),
            NpcFacingDirection::Up => (&assets.lancer.up_defence_image, &assets.lancer.up_defence_layout),
        },
        NpcAnimationState::Shoot | NpcAnimationState::Heal | NpcAnimationState::Work => {
            (&assets.lancer.idle_image, &assets.lancer.idle_layout)
        }
    };
    sprite.image = image.clone();
    sprite.texture_atlas = Some(TextureAtlas {
        layout: layout.clone(),
        index: frame,
    });
    sprite.flip_x = match state {
        NpcAnimationState::Idle
        | NpcAnimationState::Run
        | NpcAnimationState::Shoot
        | NpcAnimationState::Heal
        | NpcAnimationState::Work => flip_x,
        NpcAnimationState::Attack | NpcAnimationState::Defend => {
            flip_x
                && matches!(
                    facing,
                    NpcFacingDirection::DownRight
                        | NpcFacingDirection::Right
                        | NpcFacingDirection::UpRight
                )
        }
    };
}

pub fn load_assets(
    asset_server: &AssetServer,
    atlas_layouts: &mut Assets<TextureAtlasLayout>,
) -> LancerAssets {
    LancerAssets {
        idle_image: asset_server.load("units_lancer_idle.png"),
        idle_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            IDLE_FRAMES as u32,
            1,
            None,
            None,
        )),
        run_image: asset_server.load("units_lancer_run.png"),
        run_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            RUN_FRAMES as u32,
            1,
            None,
            None,
        )),
        down_attack_image: asset_server.load("units_lancer_down_attack.png"),
        down_attack_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            ATTACK_FRAMES as u32,
            1,
            None,
            None,
        )),
        downright_attack_image: asset_server.load("units_lancer_downright_attack.png"),
        downright_attack_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            ATTACK_FRAMES as u32,
            1,
            None,
            None,
        )),
        right_attack_image: asset_server.load("units_lancer_right_attack.png"),
        right_attack_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            ATTACK_FRAMES as u32,
            1,
            None,
            None,
        )),
        upright_attack_image: asset_server.load("units_lancer_upright_attack.png"),
        upright_attack_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            ATTACK_FRAMES as u32,
            1,
            None,
            None,
        )),
        up_attack_image: asset_server.load("units_lancer_up_attack.png"),
        up_attack_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            ATTACK_FRAMES as u32,
            1,
            None,
            None,
        )),
        down_defence_image: asset_server.load("units_lancer_down_defence.png"),
        down_defence_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            DEFEND_FRAMES as u32,
            1,
            None,
            None,
        )),
        downright_defence_image: asset_server.load("units_lancer_downright_defence.png"),
        downright_defence_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            DEFEND_FRAMES as u32,
            1,
            None,
            None,
        )),
        right_defence_image: asset_server.load("units_lancer_right_defence.png"),
        right_defence_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            DEFEND_FRAMES as u32,
            1,
            None,
            None,
        )),
        upright_defence_image: asset_server.load("units_lancer_upright_defence.png"),
        upright_defence_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            DEFEND_FRAMES as u32,
            1,
            None,
            None,
        )),
        up_defence_image: asset_server.load("units_lancer_up_defence.png"),
        up_defence_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            DEFEND_FRAMES as u32,
            1,
            None,
            None,
        )),
    }
}
