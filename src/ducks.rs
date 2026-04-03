//! Анимированные утки на воде.

use bevy::prelude::*;
use game_types::{
    DeathDrops, GameBalance, GeneratedNameKind, Hp, LookDirection, MoveSpeed, RelationClass,
    Relations, Vision, generated_display_name,
};
use rand::{Rng, SeedableRng, rngs::StdRng};

use crate::{
    gatherables::{FoodSource, FoodSourceKind},
    map::{
        CELL_SIZE, MapGridDimensions, MapRootEntity, TileKind, TileMap, WorldSeedCandidates,
        cell_center_local,
    },
    map_procgen::MapGenConfig,
    save_game::PlayingFromSave,
};

const DUCK_FRAME_PX: u32 = 32;
const DUCK_FRAMES: usize = 3;
const DUCK_DENSITY: f32 = 0.0045;
const DUCK_MIN_COUNT: usize = 6;
const DUCK_SCALE_MULTIPLIER: f32 = 0.5;
const DUCK_WORLD_WIDTH: f32 = CELL_SIZE.x * 0.9 * DUCK_SCALE_MULTIPLIER;
const DUCK_ANIM_FPS_MIN: f32 = 2.6;
const DUCK_ANIM_FPS_MAX: f32 = 4.4;
const DUCK_IDLE_MIN_SECS: f32 = 2.6;
const DUCK_IDLE_MAX_SECS: f32 = 5.8;
const DUCK_MOVE_MIN_SECS: f32 = 2.8;
const DUCK_MOVE_MAX_SECS: f32 = 5.2;
const DUCK_TURN_LERP: f32 = 4.2;

#[derive(Component, Clone, Copy, Debug)]
pub struct Duck {
    pub(crate) frame: usize,
}

#[derive(Component)]
pub struct DuckPeck {
    pub damage: u32,
    pub range: f32,
    pub cooldown: Timer,
}

#[derive(Component)]
pub struct DuckAnimation {
    timer: Timer,
}

#[derive(Component)]
pub struct DuckDrift {
    pub(crate) cell: IVec2,
    anchor: Vec2,
    start: Vec2,
    end: Vec2,
    target_cell: IVec2,
    move_timer: Timer,
    idle_timer: Timer,
    phase: f32,
    bob_speed: f32,
    amplitude: Vec2,
    heading: f32,
    target_heading: f32,
}

#[derive(Resource)]
pub(crate) struct DuckAssets {
    image: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
}

pub fn setup_ducks(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
    tilemap: Res<TileMap>,
    world_seed_candidates: Res<WorldSeedCandidates>,
    map_root: Res<MapRootEntity>,
    map_gen: Res<MapGenConfig>,
    balance: Res<GameBalance>,
    from_save: Res<PlayingFromSave>,
    grid: Res<MapGridDimensions>,
) {
    commands.insert_resource(DuckAssets {
        image: asset_server.load("ducks/Rubber duck.png"),
        layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(DUCK_FRAME_PX),
            DUCK_FRAMES as u32,
            1,
            None,
            None,
        )),
    });

    if from_save.0 {
        return;
    }

    let seed = map_gen.seed.unwrap_or(0xD3ADB33Fu64) ^ 0xD0C0_0001u64;
    let mut rng = StdRng::seed_from_u64(seed);
    let mut candidates = Vec::new();

    for &cell in &world_seed_candidates.duck_cells {
        let score = duck_water_score(&tilemap, cell) * local_noise(seed, cell);
        if score <= 0.0 {
            continue;
        }
        candidates.push((score, cell));
    }

    candidates.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
    let desired = ((candidates.len() as f32) * DUCK_DENSITY).round() as usize;
    let duck_count = desired.max(DUCK_MIN_COUNT).min(candidates.len());

    for (_, cell) in candidates.into_iter().take(duck_count) {
        spawn_duck(&mut commands, map_root.0, &balance, &mut rng, cell, &grid);
    }
}

pub(crate) fn spawn_duck(
    commands: &mut Commands,
    map_root: Entity,
    balance: &GameBalance,
    rng: &mut StdRng,
    cell: IVec2,
    grid: &MapGridDimensions,
) {
    let food_left = rng.random_range(balance.duck.food_min..=balance.duck.food_max);
    let display_name = generated_display_name(
        GeneratedNameKind::Duck,
        ((cell.x as u64) << 32) ^ ((cell.y as u64) << 16) ^ (food_left as u64) ^ 0xD0C0_0001,
    );
    let anchor = cell_center_local(cell, grid)
        + Vec2::new(
            rng.random_range(-CELL_SIZE.x * 0.16..=CELL_SIZE.x * 0.16),
            rng.random_range(-CELL_SIZE.y * 0.12..=CELL_SIZE.y * 0.12),
        );

    let duck = commands
        .spawn((
            Name::new(display_name),
            Duck {
                frame: rng.random_range(0..DUCK_FRAMES),
            },
            DuckAnimation {
                timer: Timer::from_seconds(
                    1.0 / rng.random_range(DUCK_ANIM_FPS_MIN..=DUCK_ANIM_FPS_MAX),
                    TimerMode::Repeating,
                ),
            },
            DuckPeck {
                damage: balance.duck.peck_damage,
                range: balance.duck.peck_range,
                cooldown: Timer::from_seconds(balance.duck.peck_cooldown, TimerMode::Repeating),
            },
            DuckDrift {
                cell,
                anchor,
                start: anchor,
                end: anchor,
                target_cell: cell,
                move_timer: Timer::from_seconds(1.0, TimerMode::Once),
                idle_timer: Timer::from_seconds(
                    rng.random_range(DUCK_IDLE_MIN_SECS..=DUCK_IDLE_MAX_SECS),
                    TimerMode::Once,
                ),
                phase: rng.random_range(0.0..=std::f32::consts::TAU),
                bob_speed: rng.random_range(0.55..=1.05),
                amplitude: Vec2::new(
                    rng.random_range(CELL_SIZE.x * 0.05..=CELL_SIZE.x * 0.12),
                    rng.random_range(CELL_SIZE.y * 0.03..=CELL_SIZE.y * 0.08),
                ),
                heading: rng.random_range(-0.35..=0.35),
                target_heading: rng.random_range(-0.35..=0.35),
            },
            FoodSource::new(FoodSourceKind::Duck, food_left),
            DeathDrops { food: food_left },
            Hp::full(balance.duck.hp),
            RelationClass::Animal,
            Relations::neutral(),
            MoveSpeed::new(balance.duck.move_speed),
            Vision::new(
                balance.duck.vision_radius * DUCK_SCALE_MULTIPLIER,
                balance.duck.vision_fov_deg,
            ),
            LookDirection::new(Vec2::Y),
            Transform::from_translation(anchor.extend(1.18)),
        ))
        .id();
    commands.entity(map_root).add_child(duck);
}

pub(crate) fn spawn_saved_duck(
    commands: &mut Commands,
    map_root: Entity,
    balance: &GameBalance,
    cell: IVec2,
    food_left: u32,
    hp_current: u32,
    grid: &MapGridDimensions,
) -> Entity {
    let mut rng = StdRng::seed_from_u64(
        ((cell.x as u64) << 32) ^ ((cell.y as u64) << 16) ^ (food_left as u64) ^ 0xD0C0_0001,
    );
    let display_name = generated_display_name(
        GeneratedNameKind::Duck,
        ((cell.x as u64) << 32) ^ ((cell.y as u64) << 16) ^ (food_left as u64) ^ 0xD0C0_0001,
    );
    let anchor = cell_center_local(cell, grid);
    let duck = commands
        .spawn((
            Name::new(display_name),
            Duck {
                frame: rng.random_range(0..DUCK_FRAMES),
            },
            DuckAnimation {
                timer: Timer::from_seconds(
                    1.0 / DUCK_ANIM_FPS_MIN.max(f32::EPSILON),
                    TimerMode::Repeating,
                ),
            },
            DuckPeck {
                damage: balance.duck.peck_damage,
                range: balance.duck.peck_range,
                cooldown: Timer::from_seconds(balance.duck.peck_cooldown, TimerMode::Repeating),
            },
            DuckDrift {
                cell,
                anchor,
                start: anchor,
                end: anchor,
                target_cell: cell,
                move_timer: Timer::from_seconds(1.0, TimerMode::Once),
                idle_timer: Timer::from_seconds(DUCK_IDLE_MIN_SECS, TimerMode::Once),
                phase: 0.0,
                bob_speed: 0.8,
                amplitude: Vec2::new(CELL_SIZE.x * 0.08, CELL_SIZE.y * 0.05),
                heading: 0.0,
                target_heading: 0.0,
            },
            FoodSource::new(FoodSourceKind::Duck, food_left),
            DeathDrops { food: food_left },
            Hp::new(hp_current, balance.duck.hp),
            RelationClass::Animal,
            Relations::neutral(),
            Vision::new(balance.duck.vision_radius, 200.0),
            MoveSpeed::new(balance.duck.move_speed),
            LookDirection::new(Vec2::X),
            Transform::from_translation(anchor.extend(1.04)),
        ))
        .id();
    commands.entity(map_root).add_child(duck);
    duck
}

pub fn sync_duck_visuals(
    assets: Option<Res<DuckAssets>>,
    mut commands: Commands,
    q: Query<(Entity, &Duck), Or<(Added<Duck>, Changed<Duck>)>>,
) {
    let Some(assets) = assets else {
        return;
    };

    for (entity, duck) in &q {
        commands.entity(entity).insert(Sprite {
            image: assets.image.clone(),
            texture_atlas: Some(TextureAtlas {
                layout: assets.layout.clone(),
                index: duck.frame,
            }),
            custom_size: Some(Vec2::splat(DUCK_WORLD_WIDTH)),
            ..default()
        });
    }
}

pub fn animate_ducks(time: Res<Time>, mut q: Query<(&mut Duck, &mut DuckAnimation, &mut Sprite)>) {
    for (mut duck, mut anim, mut sprite) in &mut q {
        anim.timer.tick(time.delta());
        if anim.timer.just_finished() {
            duck.frame = (duck.frame + 1) % DUCK_FRAMES;
            if let Some(atlas) = sprite.texture_atlas.as_mut() {
                atlas.index = duck.frame;
            }
        }
    }
}

pub fn float_ducks(
    time: Res<Time>,
    tilemap: Res<TileMap>,
    grid: Res<MapGridDimensions>,
    mut q: Query<(
        &MoveSpeed,
        &mut DuckDrift,
        &mut LookDirection,
        &mut Transform,
    )>,
) {
    let mut rng = rand::rng();

    for (move_speed, mut drift, mut look, mut tf) in &mut q {
        drift.idle_timer.tick(time.delta());

        if drift.start.distance_squared(drift.end) <= 0.01 && drift.idle_timer.just_finished() {
            if let Some(next_cell) = pick_duck_neighbor(&tilemap, drift.cell, &mut rng) {
                drift.target_cell = next_cell;
                drift.start = drift.anchor;
                drift.end = random_anchor_in_cell(next_cell, &mut rng, &grid);
                let distance = drift.start.distance(drift.end).max(1.0);
                drift.move_timer = Timer::from_seconds(
                    (distance / move_speed.units_per_sec)
                        .clamp(DUCK_MOVE_MIN_SECS, DUCK_MOVE_MAX_SECS),
                    TimerMode::Once,
                );
                let delta = drift.end - drift.start;
                if delta.length_squared() > 0.0001 {
                    drift.target_heading = delta.y.atan2(delta.x) - std::f32::consts::FRAC_PI_2;
                    look.value = delta.normalize_or_zero();
                }
            } else {
                drift.idle_timer = Timer::from_seconds(
                    rng.random_range(DUCK_IDLE_MIN_SECS..=DUCK_IDLE_MAX_SECS),
                    TimerMode::Once,
                );
            }
        }

        let mut base = drift.anchor;
        if drift.start.distance_squared(drift.end) > 0.01 {
            drift.move_timer.tick(time.delta());
            let duration = drift.move_timer.duration().as_secs_f32().max(f32::EPSILON);
            let t = (drift.move_timer.elapsed_secs() / duration).clamp(0.0, 1.0);
            let eased = t * t * (3.0 - 2.0 * t);
            base = drift.start.lerp(drift.end, eased);
            drift.anchor = base;

            if drift.move_timer.just_finished() {
                drift.cell = drift.target_cell;
                drift.start = drift.end;
                drift.anchor = drift.end;
                drift.idle_timer = Timer::from_seconds(
                    rng.random_range(DUCK_IDLE_MIN_SECS..=DUCK_IDLE_MAX_SECS),
                    TimerMode::Once,
                );
            }
        }

        let bob_t = time.elapsed_secs() * drift.bob_speed + drift.phase;
        tf.translation.x = base.x + bob_t.sin() * drift.amplitude.x;
        tf.translation.y = base.y + (bob_t * 0.7).cos() * drift.amplitude.y;

        let angle_delta = shortest_angle_delta(drift.heading, drift.target_heading);
        drift.heading += angle_delta * (DUCK_TURN_LERP * time.delta_secs()).clamp(0.0, 1.0);
        tf.rotation = Quat::from_rotation_z(drift.heading);
        look.value = Vec2::new(drift.heading.sin(), drift.heading.cos()).normalize_or_zero();
    }
}

fn duck_water_score(tilemap: &TileMap, center: IVec2) -> f32 {
    let mut shore_neighbors = 0.0;
    let mut water_neighbors = 0.0;

    for dy in -1..=1 {
        for dx in -1..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }
            match tilemap.get(center + IVec2::new(dx, dy)) {
                Some(TileKind::Water) => water_neighbors += 1.0,
                Some(TileKind::Shore | TileKind::Sand) => shore_neighbors += 1.0,
                Some(TileKind::Grass | TileKind::Mountains) | None => {}
            }
        }
    }

    if water_neighbors < 3.0 {
        return 0.0;
    }

    0.45 + water_neighbors * 0.08 + shore_neighbors * 0.1
}

fn pick_duck_neighbor(tilemap: &TileMap, from: IVec2, rng: &mut impl Rng) -> Option<IVec2> {
    let mut candidates = [
        IVec2::X,
        IVec2::NEG_X,
        IVec2::Y,
        IVec2::NEG_Y,
        IVec2::new(1, 1),
        IVec2::new(1, -1),
        IVec2::new(-1, 1),
        IVec2::new(-1, -1),
    ]
    .into_iter()
    .map(|delta| from + delta)
    .filter(|cell| tilemap.get(*cell) == Some(TileKind::Water))
    .collect::<Vec<_>>();

    if candidates.is_empty() {
        None
    } else {
        Some(candidates.swap_remove(rng.random_range(0..candidates.len())))
    }
}

fn random_anchor_in_cell(
    cell: IVec2,
    rng: &mut impl Rng,
    grid: &MapGridDimensions,
) -> Vec2 {
    cell_center_local(cell, grid)
        + Vec2::new(
            rng.random_range(-CELL_SIZE.x * 0.16..=CELL_SIZE.x * 0.16),
            rng.random_range(-CELL_SIZE.y * 0.12..=CELL_SIZE.y * 0.12),
        )
}

fn shortest_angle_delta(from: f32, to: f32) -> f32 {
    let mut delta = to - from;
    while delta > std::f32::consts::PI {
        delta -= std::f32::consts::TAU;
    }
    while delta < -std::f32::consts::PI {
        delta += std::f32::consts::TAU;
    }
    delta
}

fn local_noise(seed: u64, cell: IVec2) -> f32 {
    let mixed = splitmix64(seed ^ ((cell.x as u64) << 32) ^ cell.y as u64);
    0.82 + ((mixed >> 40) as f32 / (1u64 << 24) as f32) * 0.42
}

fn splitmix64(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}
