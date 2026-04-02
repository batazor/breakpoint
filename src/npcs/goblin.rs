use bevy::prelude::*;

use crate::{
    inventory::{Inventory, ItemKind},
    map::CELL_SIZE,
};

use super::{GoblinDeathFx, NpcAnimationState, NpcAssets, NpcMeleeFxVariant, NpcWorkFxVariant};

const FRAME_WIDE_PX: u32 = 96;
const FRAME_NARROW_PX: u32 = 32;
const FRAME_HIGH_PX: u32 = 64;
const WORLD_SIZE: f32 = CELL_SIZE.x * 1.55;

const IDLE_FRAMES: usize = 8;
const WALK_FRAMES: usize = 8;
const RUN_FRAMES: usize = 8;
const ROLL_FRAMES: usize = 10;
const SWIM_FRAMES: usize = 12;
const CARRY_FRAMES: usize = 8;
const ATTACK_FRAMES: usize = 9;
const AXE_FRAMES: usize = 10;
const CASTING_FRAMES: usize = 15;
const WAITING_FRAMES: usize = 8;
const DIG_FRAMES: usize = 13;
const HAMMER_FRAMES: usize = 23;
const MINING_FRAMES: usize = 10;
const WATERING_FRAMES: usize = 5;
const HURT_FRAMES: usize = 8;
const JUMP_FRAMES: usize = 9;
const DEATH_FRAMES: usize = 9;

const IDLE_FPS: f32 = 5.0;
const WALK_FPS: f32 = 8.0;
const RUN_FPS: f32 = 9.5;
const ROLL_FPS: f32 = 11.0;
const SWIM_FPS: f32 = 8.5;
const CARRY_FPS: f32 = 7.5;
const ATTACK_FPS: f32 = 10.0;
const CASTING_FPS: f32 = 10.0;
const WAITING_FPS: f32 = 5.0;
const DIG_FPS: f32 = 10.0;
const HAMMER_FPS: f32 = 12.0;
const MINING_FPS: f32 = 10.0;
const WATERING_FPS: f32 = 8.0;
const HURT_FPS: f32 = 11.0;
const JUMP_FPS: f32 = 10.0;
const DEATH_FPS: f32 = 8.0;

#[derive(Clone)]
pub struct GoblinAssets {
    pub idle_image: Handle<Image>,
    pub idle_layout: Handle<TextureAtlasLayout>,
    pub walk_image: Handle<Image>,
    pub walk_layout: Handle<TextureAtlasLayout>,
    pub run_image: Handle<Image>,
    pub run_layout: Handle<TextureAtlasLayout>,
    pub roll_image: Handle<Image>,
    pub roll_layout: Handle<TextureAtlasLayout>,
    pub swim_image: Handle<Image>,
    pub swim_layout: Handle<TextureAtlasLayout>,
    pub carry_image: Handle<Image>,
    pub carry_layout: Handle<TextureAtlasLayout>,
    pub attack_image: Handle<Image>,
    pub attack_layout: Handle<TextureAtlasLayout>,
    pub axe_image: Handle<Image>,
    pub axe_layout: Handle<TextureAtlasLayout>,
    pub casting_image: Handle<Image>,
    pub casting_layout: Handle<TextureAtlasLayout>,
    pub waiting_image: Handle<Image>,
    pub waiting_layout: Handle<TextureAtlasLayout>,
    pub dig_image: Handle<Image>,
    pub dig_layout: Handle<TextureAtlasLayout>,
    pub hammer_image: Handle<Image>,
    pub hammer_layout: Handle<TextureAtlasLayout>,
    pub mining_image: Handle<Image>,
    pub mining_layout: Handle<TextureAtlasLayout>,
    pub watering_image: Handle<Image>,
    pub watering_layout: Handle<TextureAtlasLayout>,
    pub hurt_image: Handle<Image>,
    pub hurt_layout: Handle<TextureAtlasLayout>,
    pub jump_image: Handle<Image>,
    pub jump_layout: Handle<TextureAtlasLayout>,
    pub death_image: Handle<Image>,
    pub death_layout: Handle<TextureAtlasLayout>,
}

pub fn idle_fps() -> f32 {
    IDLE_FPS
}

pub fn death_fps() -> f32 {
    DEATH_FPS
}

pub fn hurt_duration_secs() -> f32 {
    HURT_FRAMES as f32 / HURT_FPS
}

pub fn casting_duration_secs() -> f32 {
    CASTING_FRAMES as f32 / CASTING_FPS
}

pub fn dig_duration_secs() -> f32 {
    DIG_FRAMES as f32 / DIG_FPS
}

pub fn hammer_duration_secs() -> f32 {
    HAMMER_FRAMES as f32 / HAMMER_FPS
}

pub fn mining_duration_secs() -> f32 {
    MINING_FRAMES as f32 / MINING_FPS
}

pub fn watering_duration_secs() -> f32 {
    WATERING_FRAMES as f32 / WATERING_FPS
}

pub fn melee_fx_duration_secs(variant: NpcMeleeFxVariant) -> f32 {
    match variant {
        NpcMeleeFxVariant::GoblinHammer => hammer_duration_secs(),
        NpcMeleeFxVariant::GoblinAxe => AXE_FRAMES as f32 / ATTACK_FPS,
        _ => ATTACK_FRAMES as f32 / ATTACK_FPS,
    }
}

pub fn sprite(assets: &NpcAssets) -> Sprite {
    Sprite {
        image: assets.goblin.idle_image.clone(),
        texture_atlas: Some(TextureAtlas {
            layout: assets.goblin.idle_layout.clone(),
            index: 0,
        }),
        custom_size: Some(Vec2::splat(WORLD_SIZE)),
        ..default()
    }
}

pub fn death_fx_sprite(assets: &NpcAssets) -> Sprite {
    Sprite {
        image: assets.goblin.death_image.clone(),
        texture_atlas: Some(TextureAtlas {
            layout: assets.goblin.death_layout.clone(),
            index: 0,
        }),
        custom_size: Some(Vec2::splat(WORLD_SIZE)),
        ..default()
    }
}

pub fn animation_fps(state: NpcAnimationState, work: Option<NpcWorkFxVariant>) -> f32 {
    match state {
        NpcAnimationState::Idle => IDLE_FPS,
        NpcAnimationState::Walk => WALK_FPS,
        NpcAnimationState::Run => RUN_FPS,
        NpcAnimationState::Roll => ROLL_FPS,
        NpcAnimationState::Swim => SWIM_FPS,
        NpcAnimationState::Carry => CARRY_FPS,
        NpcAnimationState::Attack => ATTACK_FPS,
        NpcAnimationState::Work => match work {
            Some(NpcWorkFxVariant::GoblinFishCast) => CASTING_FPS,
            Some(NpcWorkFxVariant::GoblinWater) => WATERING_FPS,
            Some(NpcWorkFxVariant::GoblinMine) => MINING_FPS,
            Some(NpcWorkFxVariant::GoblinHammer) => HAMMER_FPS,
            _ => DIG_FPS,
        },
        NpcAnimationState::FishWait => WAITING_FPS,
        NpcAnimationState::Hurt => HURT_FPS,
        NpcAnimationState::Sleep => IDLE_FPS,
        NpcAnimationState::Death => DEATH_FPS,
        NpcAnimationState::Jump => JUMP_FPS,
        NpcAnimationState::Shoot | NpcAnimationState::Defend | NpcAnimationState::Heal => IDLE_FPS,
    }
}

pub fn animation_frames(
    state: NpcAnimationState,
    work: Option<NpcWorkFxVariant>,
    melee: Option<NpcMeleeFxVariant>,
) -> usize {
    match state {
        NpcAnimationState::Idle => IDLE_FRAMES,
        NpcAnimationState::Walk => WALK_FRAMES,
        NpcAnimationState::Run => RUN_FRAMES,
        NpcAnimationState::Roll => ROLL_FRAMES,
        NpcAnimationState::Swim => SWIM_FRAMES,
        NpcAnimationState::Carry => CARRY_FRAMES,
        NpcAnimationState::Attack => match melee {
            Some(NpcMeleeFxVariant::GoblinAxe) => AXE_FRAMES,
            Some(NpcMeleeFxVariant::GoblinHammer) => HAMMER_FRAMES,
            _ => ATTACK_FRAMES,
        },
        NpcAnimationState::Work => match work {
            Some(NpcWorkFxVariant::GoblinFishCast) => CASTING_FRAMES,
            Some(NpcWorkFxVariant::GoblinWater) => WATERING_FRAMES,
            Some(NpcWorkFxVariant::GoblinMine) => MINING_FRAMES,
            Some(NpcWorkFxVariant::GoblinHammer) => HAMMER_FRAMES,
            _ => DIG_FRAMES,
        },
        NpcAnimationState::FishWait => WAITING_FRAMES,
        NpcAnimationState::Hurt => HURT_FRAMES,
        NpcAnimationState::Sleep => 1,
        NpcAnimationState::Death => DEATH_FRAMES,
        NpcAnimationState::Jump => JUMP_FRAMES,
        NpcAnimationState::Shoot | NpcAnimationState::Defend | NpcAnimationState::Heal => {
            IDLE_FRAMES
        }
    }
}

pub fn apply_animation_frame(
    assets: &NpcAssets,
    sprite: &mut Sprite,
    state: NpcAnimationState,
    frame: usize,
    inventory: &Inventory,
    work: Option<NpcWorkFxVariant>,
    melee: Option<NpcMeleeFxVariant>,
) {
    let (image, layout, index) = match state {
        NpcAnimationState::Idle => (&assets.goblin.idle_image, &assets.goblin.idle_layout, frame),
        NpcAnimationState::Walk => (&assets.goblin.walk_image, &assets.goblin.walk_layout, frame),
        NpcAnimationState::Run => (&assets.goblin.run_image, &assets.goblin.run_layout, frame),
        NpcAnimationState::Roll => (&assets.goblin.roll_image, &assets.goblin.roll_layout, frame),
        NpcAnimationState::Swim => (&assets.goblin.swim_image, &assets.goblin.swim_layout, frame),
        NpcAnimationState::Carry => (
            &assets.goblin.carry_image,
            &assets.goblin.carry_layout,
            frame,
        ),
        NpcAnimationState::Attack => match melee {
            Some(NpcMeleeFxVariant::GoblinAxe) => {
                (&assets.goblin.axe_image, &assets.goblin.axe_layout, frame)
            }
            Some(NpcMeleeFxVariant::GoblinHammer) => (
                &assets.goblin.hammer_image,
                &assets.goblin.hammer_layout,
                frame,
            ),
            _ => (
                &assets.goblin.attack_image,
                &assets.goblin.attack_layout,
                frame,
            ),
        },
        NpcAnimationState::Work => match work {
            Some(NpcWorkFxVariant::GoblinFishCast) => (
                &assets.goblin.casting_image,
                &assets.goblin.casting_layout,
                frame,
            ),
            Some(NpcWorkFxVariant::GoblinWater) => (
                &assets.goblin.watering_image,
                &assets.goblin.watering_layout,
                frame,
            ),
            Some(NpcWorkFxVariant::GoblinMine) => (
                &assets.goblin.mining_image,
                &assets.goblin.mining_layout,
                frame,
            ),
            Some(NpcWorkFxVariant::GoblinHammer) => (
                &assets.goblin.hammer_image,
                &assets.goblin.hammer_layout,
                frame,
            ),
            _ => (&assets.goblin.dig_image, &assets.goblin.dig_layout, frame),
        },
        NpcAnimationState::FishWait => (
            &assets.goblin.waiting_image,
            &assets.goblin.waiting_layout,
            frame,
        ),
        NpcAnimationState::Hurt => (&assets.goblin.hurt_image, &assets.goblin.hurt_layout, frame),
        NpcAnimationState::Sleep => (&assets.goblin.roll_image, &assets.goblin.roll_layout, 3),
        NpcAnimationState::Death => (
            &assets.goblin.death_image,
            &assets.goblin.death_layout,
            frame,
        ),
        NpcAnimationState::Jump => (&assets.goblin.jump_image, &assets.goblin.jump_layout, frame),
        NpcAnimationState::Shoot | NpcAnimationState::Defend | NpcAnimationState::Heal => {
            if is_carrying_resource(inventory) {
                (&assets.goblin.carry_image, &assets.goblin.carry_layout, 0)
            } else {
                (&assets.goblin.idle_image, &assets.goblin.idle_layout, 0)
            }
        }
    };

    sprite.image = image.clone();
    sprite.texture_atlas = Some(TextureAtlas {
        layout: layout.clone(),
        index,
    });
}

pub fn apply_death_fx_frame(assets: &NpcAssets, sprite: &mut Sprite, death_fx: &GoblinDeathFx) {
    sprite.image = assets.goblin.death_image.clone();
    sprite.texture_atlas = Some(TextureAtlas {
        layout: assets.goblin.death_layout.clone(),
        index: death_fx.frame.min(DEATH_FRAMES - 1),
    });
}

pub fn is_carrying_resource(inventory: &Inventory) -> bool {
    inventory.count(ItemKind::Food) > 0
        || inventory.count(ItemKind::Wood) > 0
        || inventory.count(ItemKind::Stone) > 0
        || inventory.count(ItemKind::Gold) > 0
        || inventory.count(ItemKind::Skull) > 0
}

pub fn load_assets(
    asset_server: &AssetServer,
    atlas_layouts: &mut Assets<TextureAtlasLayout>,
) -> GoblinAssets {
    GoblinAssets {
        idle_image: asset_server.load("units_goblin_idle.png"),
        idle_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(FRAME_WIDE_PX, FRAME_HIGH_PX),
            8,
            1,
            None,
            None,
        )),
        walk_image: asset_server.load("units_goblin_walk.png"),
        walk_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(FRAME_WIDE_PX, FRAME_HIGH_PX),
            8,
            1,
            None,
            None,
        )),
        run_image: asset_server.load("units_goblin_run.png"),
        run_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(FRAME_WIDE_PX, FRAME_HIGH_PX),
            8,
            1,
            None,
            None,
        )),
        roll_image: asset_server.load("units_goblin_roll.png"),
        roll_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(FRAME_WIDE_PX, FRAME_HIGH_PX),
            10,
            1,
            None,
            None,
        )),
        swim_image: asset_server.load("units_goblin_swimming.png"),
        swim_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(FRAME_NARROW_PX, FRAME_HIGH_PX),
            12,
            1,
            None,
            None,
        )),
        carry_image: asset_server.load("units_goblin_carry.png"),
        carry_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(FRAME_WIDE_PX, FRAME_HIGH_PX),
            8,
            1,
            None,
            None,
        )),
        attack_image: asset_server.load("units_goblin_attack.png"),
        attack_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(FRAME_WIDE_PX, FRAME_HIGH_PX),
            9,
            1,
            None,
            None,
        )),
        axe_image: asset_server.load("units_goblin_axe.png"),
        axe_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(FRAME_WIDE_PX, FRAME_HIGH_PX),
            10,
            1,
            None,
            None,
        )),
        casting_image: asset_server.load("units_goblin_casting.png"),
        casting_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(FRAME_WIDE_PX, FRAME_HIGH_PX),
            10,
            2,
            None,
            None,
        )),
        waiting_image: asset_server.load("units_goblin_waiting.png"),
        waiting_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(FRAME_WIDE_PX, FRAME_HIGH_PX),
            8,
            1,
            None,
            None,
        )),
        dig_image: asset_server.load("units_goblin_dig.png"),
        dig_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(FRAME_WIDE_PX, FRAME_HIGH_PX),
            10,
            2,
            None,
            None,
        )),
        hammer_image: asset_server.load("units_goblin_hammer.png"),
        hammer_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(FRAME_WIDE_PX, FRAME_HIGH_PX),
            10,
            3,
            None,
            None,
        )),
        mining_image: asset_server.load("units_goblin_mining.png"),
        mining_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(FRAME_WIDE_PX, FRAME_HIGH_PX),
            10,
            1,
            None,
            None,
        )),
        watering_image: asset_server.load("units_goblin_watering.png"),
        watering_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(FRAME_WIDE_PX, FRAME_HIGH_PX),
            5,
            1,
            None,
            None,
        )),
        hurt_image: asset_server.load("units_goblin_hurt.png"),
        hurt_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(FRAME_WIDE_PX, FRAME_HIGH_PX),
            8,
            1,
            None,
            None,
        )),
        jump_image: asset_server.load("units_goblin_jump.png"),
        jump_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(FRAME_WIDE_PX, FRAME_HIGH_PX),
            9,
            1,
            None,
            None,
        )),
        death_image: asset_server.load("units_goblin_death.png"),
        death_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(FRAME_WIDE_PX, FRAME_HIGH_PX),
            9,
            1,
            None,
            None,
        )),
    }
}
