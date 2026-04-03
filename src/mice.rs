use bevy::prelude::*;
use game_types::{Hp, LookDirection, MoveSpeed, RelationClass, Relations, Vision};
use rand::Rng;

use crate::{
    animals::{Animal, AnimalKind},
    asset_loading::{AppState, in_playing_state},
    buildings::{Building, BuildingFootprint, BuildingKind},
    map::{CELL_SIZE, MapGridDimensions, MapRootEntity},
    time_of_day::GameClock,
};

const MOUSE_FRAME_PX: u32 = 32;
const MOUSE_IDLE_FRAMES: u32 = 4;
const MOUSE_WALK_FRAMES: u32 = 4;
const MOUSE_HURT_FRAMES: u32 = 2;
const MOUSE_DEAD_FRAMES: u32 = 2;
const MOUSE_WORLD_SCALE: f32 = 0.76;
const MOUSE_BASE_Z: f32 = 1.64;
const MOUSE_IDLE_MIN_SECS: f32 = 0.8;
const MOUSE_IDLE_MAX_SECS: f32 = 2.2;
const MOUSE_WANDER_RADIUS: f32 = CELL_SIZE.x * 2.2;
const MOUSE_BUILDING_RADIUS: f32 = CELL_SIZE.x * 4.8;
const MOUSE_MOVE_EPSILON: f32 = 4.0;
const MOUSE_RESPAWN_DELAY_SECS: f32 = 1.0;
const MOUSE_HURT_FLASH_SECS: f32 = 0.32;
const MOUSE_HP: u32 = 3;
const MOUSE_SPEED: f32 = 38.0;

pub struct MousePlugin;

impl Plugin for MousePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MouseAssets>()
            .init_resource::<MouseColonyState>()
            .add_systems(
                Update,
                (prepare_mouse_assets, maintain_mouse_colony)
                    .chain()
                    .run_if(in_playing_state),
            )
            .add_systems(
                Update,
                (update_mice, move_mice, animate_mice, sync_mouse_sprite_clip)
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

#[derive(Component)]
pub struct Mouse;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseClip {
    Idle,
    Walk,
    Hurt,
    Dead,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseState {
    Waiting,
    Walking,
    Hurt,
    Dead,
}

#[derive(Component, Clone, Debug)]
pub struct MouseBrain {
    pub state: MouseState,
    pub clip: MouseClip,
    pub frame: usize,
    pub colony_anchor: Vec2,
    pub target: Vec2,
    pub idle_timer: Timer,
    pub hurt_timer: Timer,
    pub anim_timer: Timer,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct MouseDeathDay {
    pub day: u32,
}

#[derive(Resource, Default)]
struct MouseAssets {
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
struct MouseColonyState {
    desired_count: usize,
    respawn_timer: Timer,
}

impl Default for MouseColonyState {
    fn default() -> Self {
        Self {
            desired_count: rand::rng().random_range(3..=6),
            respawn_timer: Timer::from_seconds(MOUSE_RESPAWN_DELAY_SECS, TimerMode::Repeating),
        }
    }
}

fn prepare_mouse_assets(
    mut assets: ResMut<MouseAssets>,
    asset_server: Res<AssetServer>,
    images: Res<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    if assets.ready {
        return;
    }
    if !assets.started_load {
        assets.idle_img = asset_server.load("mouse/Mouse_Idle.png");
        assets.walk_img = asset_server.load("mouse/Mouse_Walk.png");
        assets.hurt_img = asset_server.load("mouse/Mouse_Hurt.png");
        assets.dead_img = asset_server.load("mouse/Mouse_Death.png");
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
            UVec2::splat(MOUSE_FRAME_PX),
            MOUSE_IDLE_FRAMES,
            1,
            None,
            None,
        ));
        assets.walk_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(MOUSE_FRAME_PX),
            MOUSE_WALK_FRAMES,
            1,
            None,
            None,
        ));
        assets.hurt_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(MOUSE_FRAME_PX),
            MOUSE_HURT_FRAMES,
            1,
            None,
            None,
        ));
        assets.dead_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(MOUSE_FRAME_PX),
            MOUSE_DEAD_FRAMES,
            1,
            None,
            None,
        ));
        assets.layouts_done = true;
    }
    assets.ready = true;
}

fn maintain_mouse_colony(
    mut commands: Commands,
    time: Res<Time>,
    clock: Res<GameClock>,
    assets: Res<MouseAssets>,
    map_root: Res<MapRootEntity>,
    grid: Res<MapGridDimensions>,
    mut colony: ResMut<MouseColonyState>,
    buildings: Query<(&Building, &BuildingFootprint), With<Building>>,
    mice: Query<(Entity, &MouseBrain, Option<&MouseDeathDay>), With<Mouse>>,
) {
    if !assets.ready {
        return;
    }

    for (entity, _, death_day) in &mice {
        if let Some(death_day) = death_day
            && clock.day > death_day.day
        {
            commands.entity(entity).despawn();
        }
    }

    let live_count = mice
        .iter()
        .filter(|(_, brain, death_day)| brain.state != MouseState::Dead && death_day.is_none())
        .count();
    if live_count >= colony.desired_count {
        colony.respawn_timer.reset();
        return;
    }

    colony.respawn_timer.tick(time.delta());
    if !colony.respawn_timer.just_finished() {
        return;
    }

    let Some(anchor) = choose_mouse_anchor(&buildings, &grid) else {
        return;
    };
    let to_spawn = colony.desired_count.saturating_sub(live_count);
    for _ in 0..to_spawn {
        spawn_mouse(&mut commands, map_root.0, &assets, anchor);
    }
}

fn update_mice(
    time: Res<Time>,
    clock: Res<GameClock>,
    grid: Res<MapGridDimensions>,
    buildings: Query<(&Building, &BuildingFootprint), With<Building>>,
    mut mice: Query<(&Transform, &mut MouseBrain, &Hp, Option<&MouseDeathDay>), With<Mouse>>,
) {
    for (_tf, mut brain, hp, death_day) in &mut mice {
        if death_day.is_some() || brain.state == MouseState::Dead || hp.current == 0 {
            brain.state = MouseState::Dead;
            brain.clip = MouseClip::Dead;
            continue;
        }

        if brain.state == MouseState::Hurt {
            brain.hurt_timer.tick(time.delta());
            if !brain.hurt_timer.just_finished() {
                continue;
            }
            brain.state = MouseState::Waiting;
            brain.clip = MouseClip::Idle;
            brain.idle_timer = Timer::from_seconds(random_idle_secs(), TimerMode::Once);
        }

        if let Some(anchor) = choose_mouse_anchor(&buildings, &grid) {
            let current_anchor = brain.colony_anchor;
            brain.colony_anchor += (anchor - current_anchor)
                * (time.delta_secs() * 0.4 * clock.work_multiplier()).clamp(0.0, 1.0);
        }

        if brain.state == MouseState::Walking {
            continue;
        }

        brain.idle_timer.tick(time.delta());
        if !brain.idle_timer.just_finished() {
            continue;
        }
        brain.state = MouseState::Walking;
        brain.clip = MouseClip::Walk;
        brain.target = random_mouse_target(brain.colony_anchor);
    }
}

fn move_mice(
    time: Res<Time>,
    mut mice: Query<
        (
            &MoveSpeed,
            &mut LookDirection,
            &mut Transform,
            &mut MouseBrain,
        ),
        With<Mouse>,
    >,
) {
    for (speed, mut look, mut tf, mut brain) in &mut mice {
        if brain.state != MouseState::Walking {
            continue;
        }
        let pos = tf.translation.truncate();
        let delta = brain.target - pos;
        let dist = delta.length();
        if dist <= MOUSE_MOVE_EPSILON {
            brain.state = MouseState::Waiting;
            brain.clip = MouseClip::Idle;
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

fn animate_mice(
    time: Res<Time>,
    mut commands: Commands,
    clock: Res<GameClock>,
    mut mice: Query<
        (
            Entity,
            &mut MouseBrain,
            &mut Sprite,
            &Hp,
            Option<&MouseDeathDay>,
        ),
        With<Mouse>,
    >,
) {
    for (entity, mut brain, mut sprite, hp, death_day) in &mut mice {
        if hp.current == 0 && death_day.is_none() {
            brain.state = MouseState::Dead;
            brain.clip = MouseClip::Dead;
            commands
                .entity(entity)
                .insert(MouseDeathDay { day: clock.day });
        } else if hp.current > 0 && matches!(brain.state, MouseState::Walking | MouseState::Waiting)
        {
            // no-op
        } else if hp.current > 0
            && brain.state != MouseState::Dead
            && brain.state != MouseState::Hurt
        {
            brain.state = MouseState::Hurt;
            brain.clip = MouseClip::Hurt;
            brain.hurt_timer = Timer::from_seconds(MOUSE_HURT_FLASH_SECS, TimerMode::Once);
        }

        brain.anim_timer.tick(time.delta());
        if !brain.anim_timer.just_finished() {
            continue;
        }
        let frames = match brain.clip {
            MouseClip::Idle => MOUSE_IDLE_FRAMES as usize,
            MouseClip::Walk => MOUSE_WALK_FRAMES as usize,
            MouseClip::Hurt => MOUSE_HURT_FRAMES as usize,
            MouseClip::Dead => MOUSE_DEAD_FRAMES as usize,
        };
        brain.frame = if matches!(brain.clip, MouseClip::Dead) {
            (brain.frame + 1).min(frames.saturating_sub(1))
        } else {
            (brain.frame + 1) % frames.max(1)
        };
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = brain.frame;
        }
    }
}

fn sync_mouse_sprite_clip(
    assets: Res<MouseAssets>,
    mut mice: Query<(&MouseBrain, &mut Sprite), (With<Mouse>, Changed<MouseBrain>)>,
) {
    if !assets.ready {
        return;
    }
    for (brain, mut sprite) in &mut mice {
        let (image, layout) = match brain.clip {
            MouseClip::Idle => (assets.idle_img.clone(), assets.idle_layout.clone()),
            MouseClip::Walk => (assets.walk_img.clone(), assets.walk_layout.clone()),
            MouseClip::Hurt => (assets.hurt_img.clone(), assets.hurt_layout.clone()),
            MouseClip::Dead => (assets.dead_img.clone(), assets.dead_layout.clone()),
        };
        sprite.image = image;
        sprite.texture_atlas = Some(TextureAtlas {
            layout,
            index: brain.frame,
        });
        sprite.custom_size = Some(Vec2::splat(CELL_SIZE.x * 0.56));
    }
}

fn spawn_mouse(commands: &mut Commands, map_root: Entity, assets: &MouseAssets, anchor: Vec2) {
    let pos = anchor
        + Vec2::new(
            rand::rng().random_range(-CELL_SIZE.x..=CELL_SIZE.x),
            rand::rng().random_range(-CELL_SIZE.y * 0.8..=CELL_SIZE.y * 0.8),
        );
    let mouse = commands
        .spawn((
            Name::new("House Mouse"),
            Mouse,
            Animal,
            AnimalKind::Mouse,
            MouseBrain {
                state: MouseState::Waiting,
                clip: MouseClip::Idle,
                frame: 0,
                colony_anchor: anchor,
                target: pos,
                idle_timer: Timer::from_seconds(random_idle_secs(), TimerMode::Once),
                hurt_timer: Timer::from_seconds(MOUSE_HURT_FLASH_SECS, TimerMode::Once),
                anim_timer: Timer::from_seconds(1.0 / 8.0, TimerMode::Repeating),
            },
            Hp::full(MOUSE_HP),
            RelationClass::Animal,
            Relations::neutral(),
            MoveSpeed::new(MOUSE_SPEED),
            Vision::new(MOUSE_BUILDING_RADIUS * 1.35, 240.0),
            LookDirection::new(Vec2::X),
            Sprite::from_atlas_image(
                assets.idle_img.clone(),
                TextureAtlas {
                    layout: assets.idle_layout.clone(),
                    index: 0,
                },
            ),
            Transform::from_translation(pos.extend(MOUSE_BASE_Z)).with_scale(Vec3::splat(
                CELL_SIZE.x / MOUSE_FRAME_PX as f32 * MOUSE_WORLD_SCALE,
            )),
        ))
        .id();
    commands.entity(map_root).add_child(mouse);
}

fn choose_mouse_anchor(
    buildings: &Query<(&Building, &BuildingFootprint), With<Building>>,
    grid: &MapGridDimensions,
) -> Option<Vec2> {
    let mut anchors = buildings
        .iter()
        .filter_map(|(building, footprint)| {
            matches!(
                building.kind,
                BuildingKind::House
                    | BuildingKind::OrcHouse
                    | BuildingKind::Castle
                    | BuildingKind::Tower
                    | BuildingKind::OrcTower
            )
            .then_some(footprint.center_world(grid))
        })
        .collect::<Vec<_>>();
    if anchors.is_empty() {
        return None;
    }
    Some(anchors.swap_remove(rand::rng().random_range(0..anchors.len())))
}

fn random_idle_secs() -> f32 {
    rand::rng().random_range(MOUSE_IDLE_MIN_SECS..=MOUSE_IDLE_MAX_SECS)
}

fn random_mouse_target(anchor: Vec2) -> Vec2 {
    anchor
        + Vec2::new(
            rand::rng().random_range(-MOUSE_WANDER_RADIUS..=MOUSE_WANDER_RADIUS),
            rand::rng().random_range(-MOUSE_WANDER_RADIUS..=MOUSE_WANDER_RADIUS),
        )
}
