//! Процедурная генерация карты на `ghx_proc_gen`.

use bevy::prelude::*;
use bevy_ghx_proc_gen::proc_gen::{
    generator::{
        RngMode,
        builder::GeneratorBuilder,
        model::{ModelCollection, ModelRotation},
        rules::RulesBuilder,
        socket::{SocketCollection, SocketsCartesian2D},
    },
    ghx_grid::cartesian::{coordinates::Cartesian2D, grid::CartesianGrid},
};
use rand::{Rng, SeedableRng, rngs::StdRng};

use crate::map::TileKind;

#[derive(Resource, Clone, Debug)]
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
    pub anchor_spacing: u32,
    pub anchor_jitter: u32,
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
            water_weight: 0.92,
            grass_weight: 0.92,
            sand_weight: 0.10,
            shore_straight_weight: 0.42,
            shore_corner_weight: 0.34,
            mountain_core_weight: 0.08,
            mountain_ridge_weight: 0.12,
            mountain_corner_weight: 0.10,
            anchor_spacing: 5,
            anchor_jitter: 2,
            water_region_count: 18,
            mountain_region_count: 11,
            water_radius_min: 0.12,
            water_radius_max: 0.26,
            mountain_radius_min: 0.07,
            mountain_radius_max: 0.16,
            biome_noise_frequency: 3.9,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BiomeModel {
    Water,
    Shore,
    Sand,
    Grass,
    Mountains,
}

impl BiomeModel {
    fn to_tile(self) -> TileKind {
        match self {
            BiomeModel::Water => TileKind::Water,
            BiomeModel::Shore => TileKind::Shore,
            BiomeModel::Sand => TileKind::Sand,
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
        BiomeModel::Sand,
        SocketsCartesian2D::Mono(coast)
            .to_template()
            .with_weight(config.sand_weight),
    );
    register_model(
        &mut models,
        &mut palette,
        BiomeModel::Shore,
        SocketsCartesian2D::Simple {
            x_pos: coast,
            x_neg: coast,
            y_pos: land,
            y_neg: land,
        }
        .to_template()
        .with_all_rotations()
        .with_weight(config.shore_straight_weight),
    );
    register_model(
        &mut models,
        &mut palette,
        BiomeModel::Shore,
        SocketsCartesian2D::Simple {
            x_pos: coast,
            x_neg: land,
            y_pos: coast,
            y_neg: land,
        }
        .to_template()
        .with_all_rotations()
        .with_weight(config.shore_corner_weight),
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
    let initial_nodes = build_initial_nodes(grid_cells, &palette, config, &field);

    let mut generator = GeneratorBuilder::new()
        .with_rules(rules)
        .with_grid(grid)
        .with_rng(RngMode::Seeded(seed))
        .with_max_retry_count(config.retry_count)
        .with_initial_nodes(initial_nodes)
        .map_err(|err| format!("failed to seed generator: {err}"))?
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

    Ok(tiles)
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

    tiles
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

fn build_initial_nodes(
    grid_cells: UVec2,
    palette: &[BiomeModel],
    config: &MapGenConfig,
    field: &BiomeField,
) -> Vec<((u32, u32), (usize, ModelRotation))> {
    let grass = first_model_index(palette, BiomeModel::Grass);
    let water = first_model_index(palette, BiomeModel::Water);
    let mountain = first_model_index(palette, BiomeModel::Mountains);

    let mut initial_nodes = Vec::new();
    let spacing = config.anchor_spacing.max(2);
    let jitter = config.anchor_jitter.min(spacing.saturating_sub(1));

    for y0 in (0..grid_cells.y).step_by(spacing as usize) {
        for x0 in (0..grid_cells.x).step_by(spacing as usize) {
            let jittered = field.jittered_anchor(grid_cells, UVec2::new(x0, y0), jitter);
            let model = match field.sample_base(grid_cells, jittered) {
                BaseBiome::Water => water,
                BaseBiome::Grass => grass,
                BaseBiome::Mountains => mountain,
            };
            initial_nodes.push(((jittered.x, jittered.y), (model, ModelRotation::Rot0)));
        }
    }

    for source in &field.water_regions {
        for cell in source_anchor_cells(source, grid_cells, water) {
            initial_nodes.push(cell);
        }
    }
    for source in &field.mountain_regions {
        for cell in source_anchor_cells(source, grid_cells, mountain) {
            initial_nodes.push(cell);
        }
    }

    initial_nodes.sort_unstable_by_key(|((x, y), _)| (*y, *x));
    initial_nodes.dedup_by_key(|entry| entry.0);
    initial_nodes
}

fn source_anchor_cells(
    source: &RegionSource,
    grid_cells: UVec2,
    model_index: usize,
) -> Vec<((u32, u32), (usize, ModelRotation))> {
    let center = normalized_to_cell(source.center, grid_cells);
    let mut cells = vec![(center, (model_index, ModelRotation::Rot0))];
    let radius_cells = (source.radius * grid_cells.x.min(grid_cells.y) as f32 * 0.35)
        .round()
        .clamp(1.0, 3.0) as i32;

    for dy in -radius_cells..=radius_cells {
        for dx in -radius_cells..=radius_cells {
            if dx * dx + dy * dy > radius_cells * radius_cells {
                continue;
            }

            let x = center.0 as i32 + dx;
            let y = center.1 as i32 + dy;
            if x < 0 || y < 0 || x as u32 >= grid_cells.x || y as u32 >= grid_cells.y {
                continue;
            }
            cells.push(((x as u32, y as u32), (model_index, ModelRotation::Rot0)));
        }
    }

    cells
}

fn normalized_to_cell(position: Vec2, grid_cells: UVec2) -> (u32, u32) {
    let x = (position.x.clamp(0.0, 0.9999) * grid_cells.x as f32).floor() as u32;
    let y = (position.y.clamp(0.0, 0.9999) * grid_cells.y as f32).floor() as u32;
    (
        x.min(grid_cells.x.saturating_sub(1)),
        y.min(grid_cells.y.saturating_sub(1)),
    )
}

fn first_model_index(palette: &[BiomeModel], kind: BiomeModel) -> usize {
    palette
        .iter()
        .position(|candidate| *candidate == kind)
        .expect("procgen palette must contain required biome model")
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

    fn jittered_anchor(&self, grid_cells: UVec2, base: UVec2, jitter: u32) -> UVec2 {
        if jitter == 0 {
            return base.min(grid_cells.saturating_sub(UVec2::ONE));
        }

        let jx = hash_range(
            self.fertility_noise_seed,
            base.x,
            base.y,
            jitter.saturating_mul(2).saturating_add(1),
        ) as i32
            - jitter as i32;
        let jy = hash_range(
            self.fertility_noise_seed ^ 0x55AA_00FFu64,
            base.x,
            base.y,
            jitter.saturating_mul(2).saturating_add(1),
        ) as i32
            - jitter as i32;

        let x = (base.x as i32 + jx).clamp(0, grid_cells.x.saturating_sub(1) as i32) as u32;
        let y = (base.y as i32 + jy).clamp(0, grid_cells.y.saturating_sub(1) as i32) as u32;
        UVec2::new(x, y)
    }

    fn sample_base(&self, grid_cells: UVec2, cell: UVec2) -> BaseBiome {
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

        if water_signal > 0.68 && water_signal > mountain_signal + 0.08 {
            BaseBiome::Water
        } else if mountain_signal + fertility * 0.18 > 0.88 {
            BaseBiome::Mountains
        } else {
            BaseBiome::Grass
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

fn hash_range(seed: u64, x: u32, y: u32, limit: u32) -> u32 {
    if limit <= 1 {
        return 0;
    }
    (splitmix64(seed ^ ((x as u64) << 32) ^ y as u64) % limit as u64) as u32
}

fn splitmix64(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}
