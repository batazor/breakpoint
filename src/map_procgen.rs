//! Процедурная генерация карты на `ghx_proc_gen`.

use bevy::prelude::*;
use bevy_ghx_proc_gen::proc_gen::{
    generator::{
        RngMode,
        builder::GeneratorBuilder,
        model::ModelCollection,
        rules::RulesBuilder,
        socket::{SocketCollection, SocketsCartesian2D},
    },
    ghx_grid::cartesian::{coordinates::Cartesian2D, grid::CartesianGrid},
};
use rand::{Rng, SeedableRng, rngs::StdRng};

use crate::map::{TileKind, TileMap};

#[derive(Resource, Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct MapGenConfig {
    pub seed: Option<u64>,
    pub retry_count: u32,
    pub water_weight: f32,
    pub grass_weight: f32,
    pub sand_weight: f32,
    pub shore_straight_weight: f32,
    pub shore_corner_weight: f32,
    pub mountain_core_weight: f32,
    pub mountain_ridge_weight: f32,
    pub mountain_corner_weight: f32,
    pub water_region_count: u32,
    pub mountain_region_count: u32,
    pub water_radius_min: f32,
    pub water_radius_max: f32,
    pub mountain_radius_min: f32,
    pub mountain_radius_max: f32,
    pub biome_noise_frequency: f32,
}

impl Default for MapGenConfig {
    fn default() -> Self {
        Self {
            seed: None,
            retry_count: 256,
            water_weight: 1.08,
            grass_weight: 0.92,
            sand_weight: 0.10,
            shore_straight_weight: 0.42,
            shore_corner_weight: 0.34,
            mountain_core_weight: 0.08,
            mountain_ridge_weight: 0.12,
            mountain_corner_weight: 0.10,
            water_region_count: 27,
            mountain_region_count: 11,
            water_radius_min: 0.15,
            water_radius_max: 0.31,
            mountain_radius_min: 0.07,
            mountain_radius_max: 0.16,
            biome_noise_frequency: 3.9,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BiomeModel {
    Water,
    Grass,
    Mountains,
}

impl BiomeModel {
    fn to_tile(self) -> TileKind {
        match self {
            BiomeModel::Water => TileKind::Water,
            BiomeModel::Grass => TileKind::Grass,
            BiomeModel::Mountains => TileKind::Mountains,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BaseBiome {
    Water,
    Grass,
    Mountains,
}

#[derive(Clone, Copy, Debug)]
struct RegionSource {
    center: Vec2,
    radius: f32,
    amplitude: f32,
}

#[derive(Clone, Debug)]
struct BiomeField {
    water_regions: Vec<RegionSource>,
    mountain_regions: Vec<RegionSource>,
    water_noise_seed: u64,
    mountain_noise_seed: u64,
    fertility_noise_seed: u64,
    frequency: f32,
}

#[derive(Clone, Copy, Debug)]
struct BiomeSampleProfile {
    base: BaseBiome,
    water_signal: f32,
    mountain_signal: f32,
}

pub fn generate_tiles_procgen(
    grid_cells: UVec2,
    config: &MapGenConfig,
) -> Result<Vec<TileKind>, String> {
    let mut sockets = SocketCollection::new();
    let sea = sockets.create();
    let coast = sockets.create();
    let land = sockets.create();
    let peak = sockets.create();

    sockets.add_connections(vec![
        (sea, vec![sea, coast]),
        (coast, vec![sea, coast, land]),
        (land, vec![coast, land, peak]),
        (peak, vec![land, peak]),
    ]);

    let mut models = ModelCollection::<Cartesian2D>::new();
    let mut palette = Vec::new();

    register_model(
        &mut models,
        &mut palette,
        BiomeModel::Water,
        SocketsCartesian2D::Mono(sea)
            .to_template()
            .with_weight(config.water_weight),
    );
    register_model(
        &mut models,
        &mut palette,
        BiomeModel::Grass,
        SocketsCartesian2D::Mono(land)
            .to_template()
            .with_weight(config.grass_weight),
    );
    register_model(
        &mut models,
        &mut palette,
        BiomeModel::Mountains,
        SocketsCartesian2D::Mono(peak)
            .to_template()
            .with_weight(config.mountain_core_weight),
    );
    register_model(
        &mut models,
        &mut palette,
        BiomeModel::Mountains,
        SocketsCartesian2D::Simple {
            x_pos: peak,
            x_neg: peak,
            y_pos: land,
            y_neg: land,
        }
        .to_template()
        .with_all_rotations()
        .with_weight(config.mountain_ridge_weight),
    );
    register_model(
        &mut models,
        &mut palette,
        BiomeModel::Mountains,
        SocketsCartesian2D::Simple {
            x_pos: peak,
            x_neg: land,
            y_pos: peak,
            y_neg: land,
        }
        .to_template()
        .with_all_rotations()
        .with_weight(config.mountain_corner_weight),
    );

    let rules = RulesBuilder::new_cartesian_2d(models, sockets)
        .build()
        .map_err(|err| format!("failed to build rules: {err}"))?;

    let grid = CartesianGrid::new_cartesian_2d(grid_cells.x, grid_cells.y, false, false);
    let seed = config.seed.unwrap_or_else(rand::random::<u64>);
    let field = BiomeField::new(grid_cells, config, seed);

    let mut generator = GeneratorBuilder::new()
        .with_rules(rules)
        .with_grid(grid)
        .with_rng(RngMode::Seeded(seed))
        .with_max_retry_count(config.retry_count)
        .build()
        .map_err(|err| format!("failed to build generator: {err}"))?;

    let (_, generated) = generator.generate_grid().map_err(|err| {
        format!(
            "generation contradiction at node {} (seed {seed})",
            err.node_index
        )
    })?;

    let mut tiles = Vec::with_capacity((grid_cells.x * grid_cells.y) as usize);
    for y in 0..grid_cells.y {
        for x in 0..grid_cells.x {
            let model_index = generated.get_2d(x, y).model_index;
            let Some(kind) = palette.get(model_index).copied() else {
                return Err(format!(
                    "unexpected model index {model_index} for node ({x}, {y})"
                ));
            };
            tiles.push(kind.to_tile());
        }
    }

    let tiles = apply_biome_field_bias(grid_cells, tiles, &field);
    let tiles = smooth_water_bodies(grid_cells, tiles);
    Ok(apply_coastal_transitions(grid_cells, tiles, config))
}

pub fn generate_tiles_fallback(grid_cells: UVec2, config: &MapGenConfig) -> Vec<TileKind> {
    let seed = config.seed.unwrap_or_else(rand::random::<u64>);
    let field = BiomeField::new(grid_cells, config, seed);
    let mut tiles = Vec::with_capacity((grid_cells.x * grid_cells.y) as usize);

    for y in 0..grid_cells.y {
        for x in 0..grid_cells.x {
            let biome = field.sample_base(grid_cells, UVec2::new(x, y));
            tiles.push(match biome {
                BaseBiome::Water => TileKind::Water,
                BaseBiome::Grass => TileKind::Grass,
                BaseBiome::Mountains => TileKind::Mountains,
            });
        }
    }

    let tiles = smooth_water_bodies(grid_cells, tiles);
    apply_coastal_transitions(grid_cells, tiles, config)
}

fn register_model(
    models: &mut ModelCollection<Cartesian2D>,
    palette: &mut Vec<BiomeModel>,
    kind: BiomeModel,
    template: impl Into<bevy_ghx_proc_gen::proc_gen::generator::model::ModelTemplate<Cartesian2D>>,
) {
    let index = models.create(template).index();
    if palette.len() == index {
        palette.push(kind);
    } else if let Some(slot) = palette.get_mut(index) {
        *slot = kind;
    }
}

fn apply_biome_field_bias(
    grid_cells: UVec2,
    mut tiles: Vec<TileKind>,
    field: &BiomeField,
) -> Vec<TileKind> {
    for y in 0..grid_cells.y {
        for x in 0..grid_cells.x {
            let idx = (y * grid_cells.x + x) as usize;
            let profile = field.sample_profile(grid_cells, UVec2::new(x, y));
            let current = tiles[idx];
            let target = match profile.base {
                BaseBiome::Water => TileKind::Water,
                BaseBiome::Grass => TileKind::Grass,
                BaseBiome::Mountains => TileKind::Mountains,
            };

            if current == target {
                continue;
            }

            let noise = hash01(
                field.fertility_noise_seed ^ 0xB1A5_5EEDu64,
                x as i32,
                y as i32,
            );
            let next = match (current, target) {
                (_, TileKind::Water) if profile.water_signal > 0.95 => Some(TileKind::Water),
                (TileKind::Grass, TileKind::Water)
                    if profile.water_signal > 0.78 && noise < 0.68 =>
                {
                    Some(TileKind::Water)
                }
                (_, TileKind::Mountains) if profile.mountain_signal > 1.08 => {
                    Some(TileKind::Mountains)
                }
                (TileKind::Grass, TileKind::Mountains)
                    if profile.mountain_signal > 0.84 && noise < 0.62 =>
                {
                    Some(TileKind::Mountains)
                }
                (TileKind::Water, TileKind::Grass)
                    if profile.water_signal < 0.60 && noise < 0.40 =>
                {
                    Some(TileKind::Grass)
                }
                (TileKind::Mountains, TileKind::Grass)
                    if profile.mountain_signal < 0.72 && noise < 0.44 =>
                {
                    Some(TileKind::Grass)
                }
                _ => None,
            };

            if let Some(next) = next {
                tiles[idx] = next;
            }
        }
    }

    tiles
}

fn apply_coastal_transitions(
    grid_cells: UVec2,
    mut tiles: Vec<TileKind>,
    config: &MapGenConfig,
) -> Vec<TileKind> {
    let original = tiles.clone();
    let sand_noise_seed = config.seed.unwrap_or(0x51A0_D51Au64) ^ 0xA11C_E123_0004u64;

    for y in 0..grid_cells.y as i32 {
        for x in 0..grid_cells.x as i32 {
            let idx = (y as u32 * grid_cells.x + x as u32) as usize;
            let kind = original[idx];
            if kind != TileKind::Grass {
                continue;
            }

            let mut orthogonal_water = 0;
            let mut diagonal_water = 0;
            let mut nearby_water = 0;

            for dy in -1..=1 {
                for dx in -1..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }

                    let nx = x + dx;
                    let ny = y + dy;
                    if nx < 0 || ny < 0 || nx >= grid_cells.x as i32 || ny >= grid_cells.y as i32 {
                        continue;
                    }

                    let neighbor = original[(ny as u32 * grid_cells.x + nx as u32) as usize];
                    if neighbor != TileKind::Water {
                        continue;
                    }

                    nearby_water += 1;
                    if dx == 0 || dy == 0 {
                        orthogonal_water += 1;
                    } else {
                        diagonal_water += 1;
                    }
                }
            }

            let shore_bias = config.shore_straight_weight
                + orthogonal_water as f32 * 0.10
                + diagonal_water as f32 * 0.04;
            if orthogonal_water > 0
                && hash01(sand_noise_seed ^ 0x5A0E_1111u64, x, y) < shore_bias.clamp(0.0, 0.98)
            {
                tiles[idx] = TileKind::Shore;
                continue;
            }

            if diagonal_water == 0 {
                continue;
            }

            let sand_roll = hash01(sand_noise_seed, x, y);
            let sand_bias = config.sand_weight
                + config.shore_corner_weight * 0.35
                + diagonal_water as f32 * 0.08
                + nearby_water as f32 * 0.02;
            if sand_roll < sand_bias.clamp(0.0, 0.95) {
                tiles[idx] = TileKind::Sand;
            }
        }
    }

    tiles
}

/// Компактная арена 20×20 для dev-сценариев (Textures / Combat / Fight / Quests):
/// не меньше трети площади — вода, на суше — горы, у кромки воды — берег и песок.
pub fn build_dev_demo_arena_tilemap() -> TileMap {
    const W: u32 = 20;
    const H: u32 = 20;
    let area = (W * H) as usize;
    let mut tiles = vec![TileKind::Grass; area];

    // Правая полоса: 7×20 = 140 клеток ≈ 35% карты (≥ ⅓).
    let water_cols: u32 = 7;
    for y in 0..H {
        for x in (W - water_cols)..W {
            tiles[(y * W + x) as usize] = TileKind::Water;
        }
    }

    // Горы на «суше» (левый нижний квадрант), без пересечения с водой.
    for y in 14..18 {
        for x in 2..6 {
            tiles[(y * W + x) as usize] = TileKind::Mountains;
        }
    }

    let config = MapGenConfig {
        seed: Some(0xD0D3_005C_3E_u64),
        sand_weight: 0.34,
        shore_straight_weight: 0.52,
        shore_corner_weight: 0.36,
        ..Default::default()
    };
    let tiles = apply_coastal_transitions(UVec2::new(W, H), tiles, &config);

    TileMap {
        width: W,
        height: H,
        tiles,
    }
}

fn smooth_water_bodies(grid_cells: UVec2, tiles: Vec<TileKind>) -> Vec<TileKind> {
    let mut smoothed = tiles.clone();

    for y in 0..grid_cells.y as i32 {
        for x in 0..grid_cells.x as i32 {
            let idx = (y as u32 * grid_cells.x + x as u32) as usize;
            let kind = tiles[idx];
            let mut orthogonal_water = 0;
            let mut nearby_water = 0;

            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let nx = x + dx;
                let ny = y + dy;
                if nx < 0 || ny < 0 || nx >= grid_cells.x as i32 || ny >= grid_cells.y as i32 {
                    continue;
                }
                let neighbor = tiles[(ny as u32 * grid_cells.x + nx as u32) as usize];
                if neighbor == TileKind::Water {
                    orthogonal_water += 1;
                }
            }

            for dy in -1..=1 {
                for dx in -1..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let nx = x + dx;
                    let ny = y + dy;
                    if nx < 0 || ny < 0 || nx >= grid_cells.x as i32 || ny >= grid_cells.y as i32 {
                        continue;
                    }
                    let neighbor = tiles[(ny as u32 * grid_cells.x + nx as u32) as usize];
                    if neighbor == TileKind::Water {
                        nearby_water += 1;
                    }
                }
            }

            match kind {
                TileKind::Water if orthogonal_water <= 1 && nearby_water <= 2 => {
                    smoothed[idx] = TileKind::Grass;
                }
                TileKind::Grass if orthogonal_water >= 3 || nearby_water >= 5 => {
                    smoothed[idx] = TileKind::Water;
                }
                _ => {}
            }
        }
    }

    smoothed
}

impl BiomeField {
    fn new(grid_cells: UVec2, config: &MapGenConfig, seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed ^ 0x000B_10D3_F11D_5EED_u64);
        let aspect = grid_cells.y.max(1) as f32 / grid_cells.x.max(1) as f32;

        let water_regions = (0..config.water_region_count)
            .map(|_| RegionSource {
                center: Vec2::new(rng.random::<f32>(), rng.random::<f32>() * aspect)
                    / Vec2::new(1.0, aspect.max(f32::EPSILON)),
                radius: rng.random_range(config.water_radius_min..=config.water_radius_max),
                amplitude: rng.random_range(0.7..=1.2),
            })
            .collect();
        let mountain_regions = (0..config.mountain_region_count)
            .map(|_| RegionSource {
                center: Vec2::new(rng.random::<f32>(), rng.random::<f32>() * aspect)
                    / Vec2::new(1.0, aspect.max(f32::EPSILON)),
                radius: rng.random_range(config.mountain_radius_min..=config.mountain_radius_max),
                amplitude: rng.random_range(0.7..=1.25),
            })
            .collect();

        Self {
            water_regions,
            mountain_regions,
            water_noise_seed: seed ^ 0xA11C_E123_0001u64,
            mountain_noise_seed: seed ^ 0xA11C_E123_0002u64,
            fertility_noise_seed: seed ^ 0xA11C_E123_0003u64,
            frequency: config.biome_noise_frequency.max(0.25),
        }
    }

    fn sample_base(&self, grid_cells: UVec2, cell: UVec2) -> BaseBiome {
        self.sample_profile(grid_cells, cell).base
    }

    fn sample_profile(&self, grid_cells: UVec2, cell: UVec2) -> BiomeSampleProfile {
        let p = Vec2::new(
            (cell.x as f32 + 0.5) / grid_cells.x.max(1) as f32,
            (cell.y as f32 + 0.5) / grid_cells.y.max(1) as f32,
        );
        let water_signal = self.region_signal(&self.water_regions, p)
            + fbm_noise(self.water_noise_seed, p * self.frequency, 4) * 0.62
            + border_noise(p) * 0.14;
        let mountain_signal = self.region_signal(&self.mountain_regions, p)
            + fbm_noise(self.mountain_noise_seed, p * (self.frequency * 0.9), 4) * 0.58;
        let fertility = fbm_noise(self.fertility_noise_seed, p * (self.frequency * 0.7), 3);

        let base = if water_signal > 0.68 && water_signal > mountain_signal + 0.08 {
            BaseBiome::Water
        } else if mountain_signal + fertility * 0.18 > 0.88 {
            BaseBiome::Mountains
        } else {
            BaseBiome::Grass
        };

        BiomeSampleProfile {
            base,
            water_signal,
            mountain_signal,
        }
    }

    fn region_signal(&self, regions: &[RegionSource], p: Vec2) -> f32 {
        regions.iter().fold(0.0, |acc, region| {
            let delta = p - region.center;
            let dist = delta.length();
            let normalized = 1.0 - (dist / region.radius.max(0.001));
            if normalized <= 0.0 {
                acc
            } else {
                acc + normalized * normalized * region.amplitude
            }
        })
    }
}

fn border_noise(p: Vec2) -> f32 {
    let edge = p.x.min(1.0 - p.x).min(p.y.min(1.0 - p.y));
    (0.14 - edge).max(0.0) / 0.14
}

fn fbm_noise(seed: u64, p: Vec2, octaves: u32) -> f32 {
    let mut value = 0.0;
    let mut amplitude = 0.5;
    let mut frequency = 1.0;
    let mut total = 0.0;

    for octave in 0..octaves {
        value += value_noise(seed ^ octave as u64, p * frequency) * amplitude;
        total += amplitude;
        amplitude *= 0.5;
        frequency *= 2.0;
    }

    if total <= f32::EPSILON {
        0.0
    } else {
        value / total
    }
}

fn value_noise(seed: u64, p: Vec2) -> f32 {
    let cell = p.floor();
    let fx = fade(p.x - cell.x);
    let fy = fade(p.y - cell.y);

    let x0 = cell.x as i32;
    let y0 = cell.y as i32;
    let x1 = x0 + 1;
    let y1 = y0 + 1;

    let v00 = hash01(seed, x0, y0);
    let v10 = hash01(seed, x1, y0);
    let v01 = hash01(seed, x0, y1);
    let v11 = hash01(seed, x1, y1);

    let a = lerp(v00, v10, fx);
    let b = lerp(v01, v11, fx);
    lerp(a, b, fy)
}

fn fade(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn hash01(seed: u64, x: i32, y: i32) -> f32 {
    let x = x as u64;
    let y = y as u64;
    let mixed = splitmix64(
        seed ^ x.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ y.wrapping_mul(0xC2B2_AE3D_27D4_EB4F),
    );
    (mixed >> 40) as f32 / (1u64 << 24) as f32
}

fn splitmix64(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}
