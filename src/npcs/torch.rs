use bevy::prelude::*;

use crate::map::CELL_SIZE;

use super::{NpcAnimationState, NpcAssets, NpcFacingDirection};

pub const BASE_ATTACK_DAMAGE: u32 = 11;
pub const BASE_ATTACK_COOLDOWN: f32 = 1.0;
pub const ATTACK_RANGE: f32 = CELL_SIZE.x * 1.0;
pub const BUILDING_BONUS_DAMAGE: u32 = 10;

const FRAME_PX: u32 = 192;
const IDLE_FRAMES: usize = 7;
const RUN_FRAMES: usize = 6;
const ATTACK_FRAMES: usize = 6;
const IDLE_FPS: f32 = 5.0;
const RUN_FPS: f32 = 7.0;
const ATTACK_FPS: f32 = 10.0;
const WORLD_SIZE: f32 = CELL_SIZE.x * 1.4;

#[derive(Clone)]
pub struct TorchAssets {
    pub idle_image: Handle<Image>,
    pub idle_layout: Handle<TextureAtlasLayout>,
    pub run_image: Handle<Image>,
    pub run_layout: Handle<TextureAtlasLayout>,
    pub right_attack_image: Handle<Image>,
    pub right_attack_layout: Handle<TextureAtlasLayout>,
    pub down_attack_image: Handle<Image>,
    pub down_attack_layout: Handle<TextureAtlasLayout>,
    pub up_attack_image: Handle<Image>,
    pub up_attack_layout: Handle<TextureAtlasLayout>,
}

pub fn idle_fps() -> f32 {
    IDLE_FPS
}

pub fn attack_duration_secs() -> f32 {
    ATTACK_FRAMES as f32 / ATTACK_FPS
}

pub fn sprite(assets: &NpcAssets) -> Sprite {
    Sprite {
        image: assets.torch.idle_image.clone(),
        texture_atlas: Some(TextureAtlas {
            layout: assets.torch.idle_layout.clone(),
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
        _ => IDLE_FPS,
    }
}

pub fn animation_frames(state: NpcAnimationState) -> usize {
    match state {
        NpcAnimationState::Idle => IDLE_FRAMES,
        NpcAnimationState::Run => RUN_FRAMES,
        NpcAnimationState::Attack => ATTACK_FRAMES,
        _ => IDLE_FRAMES,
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
        NpcAnimationState::Idle => (&assets.torch.idle_image, &assets.torch.idle_layout),
        NpcAnimationState::Run => (&assets.torch.run_image, &assets.torch.run_layout),
        NpcAnimationState::Attack => match facing {
            NpcFacingDirection::Down | NpcFacingDirection::DownRight => (
                &assets.torch.down_attack_image,
                &assets.torch.down_attack_layout,
            ),
            NpcFacingDirection::Right => (
                &assets.torch.right_attack_image,
                &assets.torch.right_attack_layout,
            ),
            NpcFacingDirection::Up | NpcFacingDirection::UpRight => (
                &assets.torch.up_attack_image,
                &assets.torch.up_attack_layout,
            ),
        },
        _ => (&assets.torch.idle_image, &assets.torch.idle_layout),
    };
    sprite.image = image.clone();
    sprite.texture_atlas = Some(TextureAtlas {
        layout: layout.clone(),
        index: frame,
    });
    sprite.flip_x = match state {
        NpcAnimationState::Attack => flip_x && matches!(facing, NpcFacingDirection::Right),
        _ => flip_x,
    };
}

pub fn load_assets(
    asset_server: &AssetServer,
    atlas_layouts: &mut Assets<TextureAtlasLayout>,
) -> TorchAssets {
    let image = asset_server.load("units_torch_blue.png");
    TorchAssets {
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
        right_attack_image: image.clone(),
        right_attack_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            ATTACK_FRAMES as u32,
            1,
            None,
            Some(UVec2::new(0, FRAME_PX * 2)),
        )),
        down_attack_image: image.clone(),
        down_attack_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            ATTACK_FRAMES as u32,
            1,
            None,
            Some(UVec2::new(0, FRAME_PX * 3)),
        )),
        up_attack_image: image,
        up_attack_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            ATTACK_FRAMES as u32,
            1,
            None,
            Some(UVec2::new(0, FRAME_PX * 4)),
        )),
    }
}
