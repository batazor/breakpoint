use bevy::prelude::*;
use game_types::{Hp, LookDirection, MoveSpeed, RelationClass, Relations, Vision};
use rand::Rng;

use crate::{
    animals::{Animal, AnimalKind},
    asset_loading::{AppState, in_playing_state},
    gold::{GoldMine, GoldMineState},
    map::{CELL_SIZE, MapRootEntity},
    time_of_day::GameClock,
};

const RAT_FRAME_PX: u32 = 32;
const RAT_IDLE_FRAMES: u32 = 4;
const RAT_WALK_FRAMES: u32 = 4;
const RAT_HURT_FRAMES: u32 = 2;
const RAT_DEAD_FRAMES: u32 = 4;
const RAT_WORLD_SCALE: f32 = 0.82;
const RAT_BASE_Z: f32 = 1.66;
const RAT_IDLE_MIN_SECS: f32 = 0.9;
const RAT_IDLE_MAX_SECS: f32 = 2.4;
const RAT_WANDER_RADIUS: f32 = CELL_SIZE.x * 2.5;
const RAT_MINE_RADIUS: f32 = CELL_SIZE.x * 4.0;
const RAT_MOVE_EPSILON: f32 = 4.0;
const RAT_RESPAWN_DELAY_SECS: f32 = 1.0;
const RAT_HURT_FLASH_SECS: f32 = 0.35;
const RAT_HP: u32 = 4;
const RAT_SPEED: f32 = 36.0;

pub struct RatPlugin;

impl Plugin for RatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RatAssets>()
            .init_resource::<RatColonyState>()
            .add_systems(
                Update,
                (prepare_rat_assets, maintain_rat_colony)
                    .chain()
                    .run_if(in_playing_state),
            )
            .add_systems(
                Update,
                (update_rats, move_rats, animate_rats, sync_rat_sprite_clip)
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

#[derive(Component)]
pub struct Rat;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum RatClip {
    Idle,
    Walk,
    Hurt,
    Dead,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum RatState {
    Waiting,
    Walking,
    Hurt,
    Dead,
}

#[derive(Component, Clone, Debug)]
pub struct RatBrain {
    pub state: RatState,
    pub clip: RatClip,
    pub frame: usize,
    pub colony_anchor: Vec2,
    pub target: Vec2,
    pub idle_timer: Timer,
    pub hurt_timer: Timer,
    pub anim_timer: Timer,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct RatDeathDay {
    pub day: u32,
}

#[derive(Resource, Default)]
pub(crate) struct RatAssets {
    idle_img: Handle<Image>,
    walk_img: Handle<Image>,
    hurt_img: Handle<Image>,
    dead_img: Handle<Image>,
    idle_layout: Handle<TextureAtlasLayout>,
    walk_layout: Handle<TextureAtlasLayout>,
    hurt_layout: Handle<TextureAtlasLayout>,
    dead_layout: Handle<TextureAtlasLayout>,
    started_load: bool,
    layouts_done: bool,
    ready: bool,
}

#[derive(Resource)]
struct RatColonyState {
    desired_count: usize,
    respawn_timer: Timer,
}

impl Default for RatColonyState {
    fn default() -> Self {
        Self {
            desired_count: rand::rng().random_range(2..=4),
            respawn_timer: Timer::from_seconds(RAT_RESPAWN_DELAY_SECS, TimerMode::Repeating),
        }
    }
}

fn prepare_rat_assets(
    mut assets: ResMut<RatAssets>,
    asset_server: Res<AssetServer>,
    images: Res<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    if assets.ready {
        return;
    }
    if !assets.started_load {
        assets.idle_img = asset_server.load("rat/Rat_Idle.png");
        assets.walk_img = asset_server.load("rat/Rat_Walk.png");
        assets.hurt_img = asset_server.load("rat/Rat_Hurt.png");
        assets.dead_img = asset_server.load("rat/Rat_Death.png");
        assets.started_load = true;
    }
    let loaded = images.get(&assets.idle_img).is_some()
        && images.get(&assets.walk_img).is_some()
        && images.get(&assets.hurt_img).is_some()
        && images.get(&assets.dead_img).is_some();
    if !loaded {
        return;
    }
    if !assets.layouts_done {
        assets.idle_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(RAT_FRAME_PX),
            RAT_IDLE_FRAMES,
            1,
            None,
            None,
        ));
        assets.walk_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(RAT_FRAME_PX),
            RAT_WALK_FRAMES,
            1,
            None,
            None,
        ));
        assets.hurt_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(RAT_FRAME_PX),
            RAT_HURT_FRAMES,
            1,
            None,
            None,
        ));
        assets.dead_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(RAT_FRAME_PX),
            RAT_DEAD_FRAMES,
            1,
            None,
            None,
        ));
        assets.layouts_done = true;
    }
    assets.ready = true;
}

fn maintain_rat_colony(
    mut commands: Commands,
    time: Res<Time>,
    clock: Res<GameClock>,
    assets: Res<RatAssets>,
    map_root: Res<MapRootEntity>,
    mut colony: ResMut<RatColonyState>,
    mines: Query<(&Transform, &GoldMine)>,
    rats: Query<(Entity, &RatBrain, Option<&RatDeathDay>), With<Rat>>,
) {
    if !assets.ready {
        return;
    }

    for (entity, _, death_day) in &rats {
        if let Some(death_day) = death_day
            && clock.day > death_day.day
        {
            commands.entity(entity).despawn();
        }
    }

    let live_count = rats
        .iter()
        .filter(|(_, brain, death_day)| brain.state != RatState::Dead && death_day.is_none())
        .count();
    if live_count >= colony.desired_count {
        colony.respawn_timer.reset();
        return;
    }

    colony.respawn_timer.tick(time.delta());
    if !colony.respawn_timer.just_finished() {
        return;
    }

    let Some(anchor) = choose_rat_anchor(&mines) else {
        return;
    };
    let to_spawn = colony.desired_count.saturating_sub(live_count);
    for _ in 0..to_spawn {
        spawn_rat(&mut commands, map_root.0, &assets, anchor);
    }
}

fn update_rats(
    time: Res<Time>,
    clock: Res<GameClock>,
    mines: Query<(&Transform, &GoldMine)>,
    mut rats: Query<(&Transform, &mut RatBrain, &Hp, Option<&RatDeathDay>), With<Rat>>,
) {
    for (_tf, mut brain, hp, death_day) in &mut rats {
        if death_day.is_some() || brain.state == RatState::Dead || hp.current == 0 {
            brain.state = RatState::Dead;
            brain.clip = RatClip::Dead;
            continue;
        }

        if brain.state == RatState::Hurt {
            brain.hurt_timer.tick(time.delta());
            if !brain.hurt_timer.just_finished() {
                continue;
            }
            brain.state = RatState::Waiting;
            brain.clip = RatClip::Idle;
            brain.idle_timer = Timer::from_seconds(random_idle_secs(), TimerMode::Once);
        }

        if let Some(anchor) = choose_rat_anchor(&mines) {
            let current_anchor = brain.colony_anchor;
            brain.colony_anchor += (anchor - current_anchor)
                * (time.delta_secs() * 0.45 * clock.work_multiplier()).clamp(0.0, 1.0);
        }

        if brain.state == RatState::Walking {
            continue;
        }

        brain.idle_timer.tick(time.delta());
        if !brain.idle_timer.just_finished() {
            continue;
        }
        brain.state = RatState::Walking;
        brain.clip = RatClip::Walk;
        brain.target = random_rat_target(brain.colony_anchor);
    }
}

fn move_rats(
    time: Res<Time>,
    mut rats: Query<
        (
            &MoveSpeed,
            &mut LookDirection,
            &mut Transform,
            &mut RatBrain,
        ),
        With<Rat>,
    >,
) {
    for (speed, mut look, mut tf, mut brain) in &mut rats {
        if brain.state != RatState::Walking {
            continue;
        }
        let pos = tf.translation.truncate();
        let delta = brain.target - pos;
        let dist = delta.length();
        if dist <= RAT_MOVE_EPSILON {
            brain.state = RatState::Waiting;
            brain.clip = RatClip::Idle;
            brain.idle_timer = Timer::from_seconds(random_idle_secs(), TimerMode::Once);
            continue;
        }
        let dir = delta.normalize_or_zero();
        let next = if speed.units_per_sec * time.delta_secs() >= dist {
            brain.target
        } else {
            pos + dir * speed.units_per_sec * time.delta_secs()
        };
        tf.translation.x = next.x;
        tf.translation.y = next.y;
        look.value = dir;
    }
}

fn animate_rats(
    time: Res<Time>,
    mut commands: Commands,
    clock: Res<GameClock>,
    mut rats: Query<
        (
            Entity,
            &mut RatBrain,
            &mut Sprite,
            &Hp,
            Option<&RatDeathDay>,
        ),
        With<Rat>,
    >,
) {
    for (entity, mut brain, mut sprite, hp, death_day) in &mut rats {
        if hp.current == 0 && death_day.is_none() {
            brain.state = RatState::Dead;
            brain.clip = RatClip::Dead;
            commands
                .entity(entity)
                .insert(RatDeathDay { day: clock.day });
        } else if hp.current > 0 && matches!(brain.state, RatState::Walking | RatState::Waiting) {
            // no-op
        } else if hp.current > 0 && brain.state != RatState::Dead && brain.state != RatState::Hurt {
            brain.state = RatState::Hurt;
            brain.clip = RatClip::Hurt;
            brain.hurt_timer = Timer::from_seconds(RAT_HURT_FLASH_SECS, TimerMode::Once);
        }

        brain.anim_timer.tick(time.delta());
        if !brain.anim_timer.just_finished() {
            continue;
        }
        let frames = match brain.clip {
            RatClip::Idle => RAT_IDLE_FRAMES as usize,
            RatClip::Walk => RAT_WALK_FRAMES as usize,
            RatClip::Hurt => RAT_HURT_FRAMES as usize,
            RatClip::Dead => RAT_DEAD_FRAMES as usize,
        };
        brain.frame = if matches!(brain.clip, RatClip::Dead) {
            (brain.frame + 1).min(frames.saturating_sub(1))
        } else {
            (brain.frame + 1) % frames.max(1)
        };
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = brain.frame;
        }
    }
}

fn sync_rat_sprite_clip(
    assets: Res<RatAssets>,
    mut rats: Query<(&RatBrain, &mut Sprite), (With<Rat>, Changed<RatBrain>)>,
) {
    if !assets.ready {
        return;
    }
    for (brain, mut sprite) in &mut rats {
        let (image, layout) = match brain.clip {
            RatClip::Idle => (assets.idle_img.clone(), assets.idle_layout.clone()),
            RatClip::Walk => (assets.walk_img.clone(), assets.walk_layout.clone()),
            RatClip::Hurt => (assets.hurt_img.clone(), assets.hurt_layout.clone()),
            RatClip::Dead => (assets.dead_img.clone(), assets.dead_layout.clone()),
        };
        sprite.image = image;
        sprite.texture_atlas = Some(TextureAtlas {
            layout,
            index: brain.frame,
        });
        sprite.custom_size = Some(Vec2::splat(CELL_SIZE.x * 0.62));
    }
}

pub(crate) fn spawn_rat(
    commands: &mut Commands,
    map_root: Entity,
    assets: &RatAssets,
    anchor: Vec2,
) {
    let pos = anchor
        + Vec2::new(
            rand::rng().random_range(-CELL_SIZE.x..=CELL_SIZE.x),
            rand::rng().random_range(-CELL_SIZE.y * 0.8..=CELL_SIZE.y * 0.8),
        );
    let rat = commands
        .spawn((
            Name::new("Mine Rat"),
            Rat,
            Animal,
            AnimalKind::Rat,
            RatBrain {
                state: RatState::Waiting,
                clip: RatClip::Idle,
                frame: 0,
                colony_anchor: anchor,
                target: pos,
                idle_timer: Timer::from_seconds(random_idle_secs(), TimerMode::Once),
                hurt_timer: Timer::from_seconds(RAT_HURT_FLASH_SECS, TimerMode::Once),
                anim_timer: Timer::from_seconds(1.0 / 8.0, TimerMode::Repeating),
            },
            Hp::full(RAT_HP),
            RelationClass::Animal,
            Relations::neutral(),
            MoveSpeed::new(RAT_SPEED),
            Vision::new(RAT_MINE_RADIUS * 1.4, 240.0),
            LookDirection::new(Vec2::X),
            Sprite::from_atlas_image(
                assets.idle_img.clone(),
                TextureAtlas {
                    layout: assets.idle_layout.clone(),
                    index: 0,
                },
            ),
            Transform::from_translation(pos.extend(RAT_BASE_Z)).with_scale(Vec3::splat(
                CELL_SIZE.x / RAT_FRAME_PX as f32 * RAT_WORLD_SCALE,
            )),
        ))
        .id();
    commands.entity(map_root).add_child(rat);
}

fn choose_rat_anchor(mines: &Query<(&Transform, &GoldMine)>) -> Option<Vec2> {
    let mut active = mines
        .iter()
        .filter(|(_, mine)| !matches!(mine.state, GoldMineState::Destroyed))
        .map(|(tf, _)| tf.translation.truncate())
        .collect::<Vec<_>>();
    if active.is_empty() {
        return None;
    }
    Some(active.swap_remove(rand::rng().random_range(0..active.len())))
}

fn random_idle_secs() -> f32 {
    rand::rng().random_range(RAT_IDLE_MIN_SECS..=RAT_IDLE_MAX_SECS)
}

fn random_rat_target(anchor: Vec2) -> Vec2 {
    anchor
        + Vec2::new(
            rand::rng().random_range(-RAT_WANDER_RADIUS..=RAT_WANDER_RADIUS),
            rand::rng().random_range(-RAT_WANDER_RADIUS..=RAT_WANDER_RADIUS),
        )
}
