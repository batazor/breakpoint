//! Анимированные скалы на воде.

use bevy::prelude::*;
use game_types::GameBalance;
use rand::{Rng, SeedableRng, rngs::StdRng};

use crate::{
    gatherables::{StoneSource, StoneSourceKind},
    map::{CELL_SIZE, MapRootEntity, TileKind, TileMap, cell_center_local},
    map_procgen::MapGenConfig,
};

const WATER_ROCK_FRAME_PX: u32 = 64;
const WATER_ROCK_FRAMES: usize = 16;
const WATER_ROCK_DENSITY: f32 = 0.024;
const WATER_ROCK_MIN_COUNT: usize = 20;
const WATER_ROCK_WORLD_WIDTH: f32 = CELL_SIZE.x * 1.05;
const WATER_ROCK_ANIM_FPS_MIN: f32 = 3.2;
const WATER_ROCK_ANIM_FPS_MAX: f32 = 5.2;
const WATER_ROCK_SEARCH_RADIUS: i32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WaterRockVariant {
    Rock1,
    Rock2,
    Rock3,
    Rock4,
}

impl WaterRockVariant {
    fn path(self) -> &'static str {
        match self {
            WaterRockVariant::Rock1 => "water_rocks/Water Rocks_01.png",
            WaterRockVariant::Rock2 => "water_rocks/Water Rocks_02.png",
            WaterRockVariant::Rock3 => "water_rocks/Water Rocks_03.png",
            WaterRockVariant::Rock4 => "water_rocks/Water Rocks_04.png",
        }
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct WaterRock {
    variant: WaterRockVariant,
    frame: usize,
}

#[derive(Component)]
pub struct WaterRockAnimation {
    timer: Timer,
}

#[derive(Resource)]
pub(crate) struct WaterRockAssets {
    images: [Handle<Image>; 4],
    layout: Handle<TextureAtlasLayout>,
}

impl WaterRockAssets {
    fn image(&self, variant: WaterRockVariant) -> Handle<Image> {
        match variant {
            WaterRockVariant::Rock1 => self.images[0].clone(),
            WaterRockVariant::Rock2 => self.images[1].clone(),
            WaterRockVariant::Rock3 => self.images[2].clone(),
            WaterRockVariant::Rock4 => self.images[3].clone(),
        }
    }
}

pub fn setup_water_rocks(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
    tilemap: Res<TileMap>,
    map_root: Res<MapRootEntity>,
    map_gen: Res<MapGenConfig>,
    balance: Res<GameBalance>,
) {
    commands.insert_resource(WaterRockAssets {
        images: [
            asset_server.load(WaterRockVariant::Rock1.path()),
            asset_server.load(WaterRockVariant::Rock2.path()),
            asset_server.load(WaterRockVariant::Rock3.path()),
            asset_server.load(WaterRockVariant::Rock4.path()),
        ],
        layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(WATER_ROCK_FRAME_PX),
            WATER_ROCK_FRAMES as u32,
            1,
            None,
            None,
        )),
    });

    let seed = map_gen.seed.unwrap_or(0xD3ADB33Fu64) ^ 0x700C_A11Eu64;
    let mut rng = StdRng::seed_from_u64(seed);
    let mut candidates = Vec::new();

    for y in 0..tilemap.height as i32 {
        for x in 0..tilemap.width as i32 {
            let cell = IVec2::new(x, y);
            if tilemap.get(cell) != Some(TileKind::Water) {
                continue;
            }

            let shore_score = water_rock_score(&tilemap, cell, WATER_ROCK_SEARCH_RADIUS);
            if shore_score <= 0.0 {
                continue;
            }

            let placement_score =
                shore_score * rng.random_range(0.8..=1.2) * local_noise(seed, cell);
            candidates.push((placement_score, cell));
        }
    }

    candidates.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
    let desired = ((candidates.len() as f32) * WATER_ROCK_DENSITY).round() as usize;
    let count = desired.max(WATER_ROCK_MIN_COUNT).min(candidates.len());

    for (_, cell) in candidates.into_iter().take(count) {
        spawn_water_rock(&mut commands, map_root.0, &balance, &mut rng, cell);
    }
}

fn spawn_water_rock(
    commands: &mut Commands,
    map_root: Entity,
    balance: &GameBalance,
    rng: &mut StdRng,
    cell: IVec2,
) {
    let variant = match rng.random_range(0..4) {
        0 => WaterRockVariant::Rock1,
        1 => WaterRockVariant::Rock2,
        2 => WaterRockVariant::Rock3,
        _ => WaterRockVariant::Rock4,
    };
    let frame = rng.random_range(0..WATER_ROCK_FRAMES);
    let stone_left = rng.random_range(balance.water_rock.stone_min..=balance.water_rock.stone_max);
    let translation = cell_center_local(cell)
        + Vec2::new(
            rng.random_range(-CELL_SIZE.x * 0.16..=CELL_SIZE.x * 0.16),
            rng.random_range(-CELL_SIZE.y * 0.12..=CELL_SIZE.y * 0.08),
        );

    let rock = commands
        .spawn((
            Name::new(format!("WaterRock {cell:?}")),
            WaterRock { variant, frame },
            WaterRockAnimation {
                timer: Timer::from_seconds(
                    1.0 / rng.random_range(WATER_ROCK_ANIM_FPS_MIN..=WATER_ROCK_ANIM_FPS_MAX),
                    TimerMode::Repeating,
                ),
            },
            StoneSource::new(StoneSourceKind::Rock, stone_left),
            Transform::from_translation(translation.extend(0.92)),
        ))
        .id();
    commands.entity(map_root).add_child(rock);
}

pub fn sync_water_rock_visuals(
    assets: Option<Res<WaterRockAssets>>,
    mut commands: Commands,
    q: Query<(Entity, &WaterRock), Or<(Added<WaterRock>, Changed<WaterRock>)>>,
) {
    let Some(assets) = assets else {
        return;
    };

    for (entity, rock) in &q {
        commands.entity(entity).insert(Sprite {
            image: assets.image(rock.variant),
            texture_atlas: Some(TextureAtlas {
                layout: assets.layout.clone(),
                index: rock.frame,
            }),
            custom_size: Some(Vec2::splat(WATER_ROCK_WORLD_WIDTH)),
            ..default()
        });
    }
}

pub fn animate_water_rocks(
    time: Res<Time>,
    mut q: Query<(&mut WaterRock, &mut WaterRockAnimation, &mut Sprite)>,
) {
    for (mut rock, mut anim, mut sprite) in &mut q {
        anim.timer.tick(time.delta());
        if anim.timer.just_finished() {
            rock.frame = (rock.frame + 1) % WATER_ROCK_FRAMES;
            if let Some(atlas) = sprite.texture_atlas.as_mut() {
                atlas.index = rock.frame;
            }
        }
    }
}

fn water_rock_score(tilemap: &TileMap, center: IVec2, max_radius: i32) -> f32 {
    let mut best: f32 = 0.0;

    for dy in -max_radius..=max_radius {
        for dx in -max_radius..=max_radius {
            let cell = center + IVec2::new(dx, dy);
            let Some(kind) = tilemap.get(cell) else {
                continue;
            };
            if !matches!(kind, TileKind::Shore | TileKind::Sand | TileKind::Grass) {
                continue;
            }

            let dist = dx.abs().max(dy.abs()) as f32;
            let proximity = 1.0 - dist / (max_radius.max(1) as f32 + 1.0);
            best = best.max(proximity);
        }
    }

    best
}

fn local_noise(seed: u64, cell: IVec2) -> f32 {
    let mixed = splitmix64(seed ^ ((cell.x as u64) << 32) ^ cell.y as u64);
    0.84 + ((mixed >> 40) as f32 / (1u64 << 24) as f32) * 0.38
}

fn splitmix64(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}
