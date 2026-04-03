//! Наземные скалы и каменные ресурсы.

use bevy::prelude::*;
use game_types::GameBalance;
use rand::{Rng, SeedableRng, rngs::StdRng};

use crate::{
    gatherables::{StoneSource, StoneSourceKind},
    map::{
        CELL_SIZE, MapGridDimensions, MapRootEntity, TileKind, TileMap, WorldSeedCandidates, YSort,
        cell_center_local,
    },
    map_procgen::MapGenConfig,
    save_game::PlayingFromSave,
};

const ROCK_DENSITY: f32 = 0.018;
const ROCK_MIN_COUNT: usize = 18;
const ROCK_WORLD_WIDTH: f32 = CELL_SIZE.x * 1.15;
const ROCK_MAX_PER_CELL: usize = 2;
const ROCK_SEARCH_RADIUS: i32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum RockVariant {
    Rock1,
    Rock2,
    Rock3,
    Rock4,
}

impl RockVariant {
    fn path(self) -> &'static str {
        match self {
            RockVariant::Rock1 => "rocks/Rock1.png",
            RockVariant::Rock2 => "rocks/Rock2.png",
            RockVariant::Rock3 => "rocks/Rock3.png",
            RockVariant::Rock4 => "rocks/Rock4.png",
        }
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct Rock {
    pub cell: IVec2,
    pub(crate) variant: RockVariant,
}

#[derive(Resource)]
pub(crate) struct RockAssets {
    images: [Handle<Image>; 4],
}

impl RockAssets {
    fn image(&self, variant: RockVariant) -> Handle<Image> {
        match variant {
            RockVariant::Rock1 => self.images[0].clone(),
            RockVariant::Rock2 => self.images[1].clone(),
            RockVariant::Rock3 => self.images[2].clone(),
            RockVariant::Rock4 => self.images[3].clone(),
        }
    }
}

pub fn setup_rocks(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    tilemap: Res<TileMap>,
    world_seed_candidates: Res<WorldSeedCandidates>,
    map_root: Res<MapRootEntity>,
    map_gen: Res<MapGenConfig>,
    balance: Res<GameBalance>,
    from_save: Res<PlayingFromSave>,
    grid: Res<MapGridDimensions>,
) {
    let assets = RockAssets {
        images: [
            asset_server.load(RockVariant::Rock1.path()),
            asset_server.load(RockVariant::Rock2.path()),
            asset_server.load(RockVariant::Rock3.path()),
            asset_server.load(RockVariant::Rock4.path()),
        ],
    };
    commands.insert_resource(assets);

    if from_save.0 {
        return;
    }

    let seed = map_gen.seed.unwrap_or(0xD3ADB33Fu64) ^ 0x50AA_11E5u64;
    let mut rng = StdRng::seed_from_u64(seed);
    let mut candidates: Vec<(f32, IVec2, usize)> = Vec::new();

    for &cell in &world_seed_candidates.rock_cells {
        let Some(kind) = tilemap.get(cell) else {
            continue;
        };

        let terrain_score = terrain_rock_score(&tilemap, cell, ROCK_SEARCH_RADIUS);
        if terrain_score <= 0.0 {
            continue;
        }

        let base_score = terrain_score
            * base_tile_weight(kind)
            * rng.random_range(0.75..=1.25)
            * local_noise(seed, cell);

        candidates.push((base_score, cell, 0));

        let secondary_score =
            base_score * rng.random_range(0.42..=0.68) * (0.75 + terrain_score * 0.35);
        candidates.push((secondary_score, cell, 1));
    }

    candidates.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
    let land_cells = candidates.len() / ROCK_MAX_PER_CELL;
    let desired = ((land_cells as f32) * ROCK_DENSITY).round() as usize;
    let rock_count = desired.max(ROCK_MIN_COUNT).min(candidates.len());

    for (selected, (_, cell, slot)) in candidates.into_iter().enumerate() {
        if selected >= rock_count {
            break;
        }
        spawn_rock(&mut commands, map_root.0, &balance, &mut rng, cell, slot, &grid);
    }
}

pub(crate) fn spawn_saved_rock(
    commands: &mut Commands,
    map_root: Entity,
    cell: IVec2,
    variant: RockVariant,
    stone_left: u32,
    translation: Vec3,
) -> Entity {
    let rock = commands
        .spawn((
            Name::new(format!("Rock {cell:?}")),
            Rock { cell, variant },
            StoneSource::new(StoneSourceKind::Rock, stone_left),
            YSort { base_z: 1.66 },
            Transform::from_translation(translation),
        ))
        .id();
    commands.entity(map_root).add_child(rock);
    rock
}

fn spawn_rock(
    commands: &mut Commands,
    map_root: Entity,
    balance: &GameBalance,
    rng: &mut StdRng,
    cell: IVec2,
    slot: usize,
    grid: &MapGridDimensions,
) {
    let variant = match rng.random_range(0..4) {
        0 => RockVariant::Rock1,
        1 => RockVariant::Rock2,
        2 => RockVariant::Rock3,
        _ => RockVariant::Rock4,
    };
    let stone_left = rng.random_range(balance.rock.stone_min..=balance.rock.stone_max);
    let slot_offset = match slot {
        0 => Vec2::new(-CELL_SIZE.x * 0.14, -CELL_SIZE.y * 0.06),
        _ => Vec2::new(CELL_SIZE.x * 0.15, CELL_SIZE.y * 0.07),
    };
    let translation = cell_center_local(cell, grid)
        + slot_offset
        + Vec2::new(
            rng.random_range(-CELL_SIZE.x * 0.08..=CELL_SIZE.x * 0.08),
            rng.random_range(-CELL_SIZE.y * 0.08..=CELL_SIZE.y * 0.08),
        );

    let rock = commands
        .spawn((
            Name::new(format!("Rock {cell:?}")),
            Rock { cell, variant },
            StoneSource::new(StoneSourceKind::Rock, stone_left),
            YSort { base_z: 1.66 },
            Transform::from_translation(translation.extend(1.0)),
        ))
        .id();
    commands.entity(map_root).add_child(rock);
}

pub fn sync_rock_visuals(
    assets: Option<Res<RockAssets>>,
    mut commands: Commands,
    q: Query<(Entity, &Rock), Added<Rock>>,
) {
    let Some(assets) = assets else {
        return;
    };

    for (entity, rock) in &q {
        commands.entity(entity).insert(Sprite {
            image: assets.image(rock.variant),
            custom_size: Some(Vec2::splat(ROCK_WORLD_WIDTH)),
            ..default()
        });
    }
}

fn is_land_tile(kind: TileKind) -> bool {
    !matches!(kind, TileKind::Water)
}

fn base_tile_weight(kind: TileKind) -> f32 {
    match kind {
        TileKind::Mountains => 1.22,
        TileKind::Sand => 0.92,
        TileKind::Shore => 0.84,
        TileKind::Grass => 0.62,
        TileKind::Water => 0.0,
    }
}

fn terrain_rock_score(tilemap: &TileMap, center: IVec2, max_radius: i32) -> f32 {
    let mut score = 0.0;
    let mut weight_sum = 0.0;

    for radius in 0..=max_radius {
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                let cell = center + IVec2::new(dx, dy);
                let Some(kind) = tilemap.get(cell) else {
                    continue;
                };
                if !is_land_tile(kind) {
                    continue;
                }

                let dist = dx.abs().max(dy.abs()) as f32;
                let proximity = 1.0 - dist / (max_radius.max(1) as f32 + 1.0);
                let terrain_weight = match kind {
                    TileKind::Mountains => 1.25,
                    TileKind::Sand => 0.95,
                    TileKind::Shore => 0.9,
                    TileKind::Grass => 0.7,
                    TileKind::Water => 0.0,
                };
                score += proximity * terrain_weight;
                weight_sum += proximity;
            }
        }
    }

    if weight_sum <= f32::EPSILON {
        0.0
    } else {
        score / weight_sum
    }
}

fn local_noise(seed: u64, cell: IVec2) -> f32 {
    let mixed = splitmix64(seed ^ ((cell.x as u64) << 32) ^ cell.y as u64);
    0.85 + ((mixed >> 40) as f32 / (1u64 << 24) as f32) * 0.35
}

fn splitmix64(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}
