use bevy::prelude::*;

use crate::{
    inventory::{EquippedTool, Inventory, ItemKind},
    map::CELL_SIZE,
};

use super::{NpcAnimationState, NpcAssets};

const FRAME_PX: u32 = 192;
const IDLE_FRAMES: usize = 8;
const RUN_FRAMES: usize = 6;
const WORK_FRAMES: usize = 6;
const IDLE_FPS: f32 = 5.0;
const RUN_FPS: f32 = 8.0;
const WORK_FPS: f32 = 10.0;
const WORLD_SIZE: f32 = CELL_SIZE.x * 1.45;

#[derive(Clone)]
pub struct PawnAssets {
    pub idle_image: Handle<Image>,
    pub idle_layout: Handle<TextureAtlasLayout>,
    pub run_image: Handle<Image>,
    pub run_layout: Handle<TextureAtlasLayout>,
    pub idle_axe_image: Handle<Image>,
    pub idle_pickaxe_image: Handle<Image>,
    pub idle_hammer_image: Handle<Image>,
    pub idle_wood_image: Handle<Image>,
    pub idle_gold_image: Handle<Image>,
    pub idle_meat_image: Handle<Image>,
    pub run_axe_image: Handle<Image>,
    pub run_pickaxe_image: Handle<Image>,
    pub run_hammer_image: Handle<Image>,
    pub run_wood_image: Handle<Image>,
    pub run_gold_image: Handle<Image>,
    pub run_meat_image: Handle<Image>,
    pub interact_axe_image: Handle<Image>,
    pub interact_pickaxe_image: Handle<Image>,
    pub interact_hammer_image: Handle<Image>,
    pub interact_layout: Handle<TextureAtlasLayout>,
}

pub fn idle_fps() -> f32 {
    IDLE_FPS
}

pub fn work_duration_secs() -> f32 {
    WORK_FRAMES as f32 / WORK_FPS
}

pub fn sprite(assets: &NpcAssets) -> Sprite {
    Sprite {
        image: assets.pawn.idle_image.clone(),
        texture_atlas: Some(TextureAtlas {
            layout: assets.pawn.idle_layout.clone(),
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
        NpcAnimationState::Work => WORK_FPS,
        NpcAnimationState::Shoot
        | NpcAnimationState::Attack
        | NpcAnimationState::Defend
        | NpcAnimationState::Heal => IDLE_FPS,
    }
}

pub fn animation_frames(state: NpcAnimationState) -> usize {
    match state {
        NpcAnimationState::Idle => IDLE_FRAMES,
        NpcAnimationState::Run => RUN_FRAMES,
        NpcAnimationState::Work => WORK_FRAMES,
        NpcAnimationState::Shoot
        | NpcAnimationState::Attack
        | NpcAnimationState::Defend
        | NpcAnimationState::Heal => IDLE_FRAMES,
    }
}

pub fn apply_animation_frame(
    assets: &NpcAssets,
    sprite: &mut Sprite,
    state: NpcAnimationState,
    frame: usize,
    inventory: &Inventory,
    equipped: Option<EquippedTool>,
) {
    let (image, layout) = match state {
        NpcAnimationState::Idle => (
            idle_image_for_context(assets, inventory, equipped),
            &assets.pawn.idle_layout,
        ),
        NpcAnimationState::Run => (
            run_image_for_context(assets, inventory, equipped),
            &assets.pawn.run_layout,
        ),
        NpcAnimationState::Work => (
            work_image_for_tool(assets, equipped),
            &assets.pawn.interact_layout,
        ),
        NpcAnimationState::Shoot
        | NpcAnimationState::Attack
        | NpcAnimationState::Defend
        | NpcAnimationState::Heal => (&assets.pawn.idle_image, &assets.pawn.idle_layout),
    };
    sprite.image = image.clone();
    sprite.texture_atlas = Some(TextureAtlas {
        layout: layout.clone(),
        index: frame,
    });
}

fn idle_image_for_context<'a>(
    assets: &'a NpcAssets,
    inventory: &Inventory,
    equipped: Option<EquippedTool>,
) -> &'a Handle<Image> {
    if inventory.count(ItemKind::Gold) > 0 {
        return &assets.pawn.idle_gold_image;
    }
    if inventory.count(ItemKind::Wood) > 0 {
        return &assets.pawn.idle_wood_image;
    }
    if inventory.count(ItemKind::Food) > 0 {
        return &assets.pawn.idle_meat_image;
    }
    match equipped.map(|tool| tool.kind) {
        Some(ItemKind::Axe) => &assets.pawn.idle_axe_image,
        Some(ItemKind::Pickaxe) => &assets.pawn.idle_pickaxe_image,
        Some(ItemKind::Hammer) => &assets.pawn.idle_hammer_image,
        _ => &assets.pawn.idle_image,
    }
}

fn run_image_for_context<'a>(
    assets: &'a NpcAssets,
    inventory: &Inventory,
    equipped: Option<EquippedTool>,
) -> &'a Handle<Image> {
    if inventory.count(ItemKind::Gold) > 0 {
        return &assets.pawn.run_gold_image;
    }
    if inventory.count(ItemKind::Wood) > 0 {
        return &assets.pawn.run_wood_image;
    }
    if inventory.count(ItemKind::Food) > 0 {
        return &assets.pawn.run_meat_image;
    }
    match equipped.map(|tool| tool.kind) {
        Some(ItemKind::Axe) => &assets.pawn.run_axe_image,
        Some(ItemKind::Pickaxe) => &assets.pawn.run_pickaxe_image,
        Some(ItemKind::Hammer) => &assets.pawn.run_hammer_image,
        _ => &assets.pawn.run_image,
    }
}

fn work_image_for_tool(assets: &NpcAssets, equipped: Option<EquippedTool>) -> &Handle<Image> {
    match equipped.map(|tool| tool.kind) {
        Some(ItemKind::Pickaxe) => &assets.pawn.interact_pickaxe_image,
        Some(ItemKind::Hammer) => &assets.pawn.interact_hammer_image,
        _ => &assets.pawn.interact_axe_image,
    }
}

pub fn load_assets(
    asset_server: &AssetServer,
    atlas_layouts: &mut Assets<TextureAtlasLayout>,
) -> PawnAssets {
    PawnAssets {
        idle_image: asset_server.load("units_pawn_idle.png"),
        idle_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            IDLE_FRAMES as u32,
            1,
            None,
            None,
        )),
        run_image: asset_server.load("units_pawn_run.png"),
        run_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            RUN_FRAMES as u32,
            1,
            None,
            None,
        )),
        idle_axe_image: asset_server.load("units_pawn_idle_axe.png"),
        idle_pickaxe_image: asset_server.load("units_pawn_idle_pickaxe.png"),
        idle_hammer_image: asset_server.load("units_pawn_idle_hammer.png"),
        idle_wood_image: asset_server.load("units_pawn_idle_wood.png"),
        idle_gold_image: asset_server.load("units_pawn_idle_gold.png"),
        idle_meat_image: asset_server.load("units_pawn_idle_meat.png"),
        run_axe_image: asset_server.load("units_pawn_run_axe.png"),
        run_pickaxe_image: asset_server.load("units_pawn_run_pickaxe.png"),
        run_hammer_image: asset_server.load("units_pawn_run_hammer.png"),
        run_wood_image: asset_server.load("units_pawn_run_wood.png"),
        run_gold_image: asset_server.load("units_pawn_run_gold.png"),
        run_meat_image: asset_server.load("units_pawn_run_meat.png"),
        interact_axe_image: asset_server.load("units_pawn_interact_axe.png"),
        interact_pickaxe_image: asset_server.load("units_pawn_interact_pickaxe.png"),
        interact_hammer_image: asset_server.load("units_pawn_interact_hammer.png"),
        interact_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            WORK_FRAMES as u32,
            1,
            None,
            None,
        )),
    }
}
