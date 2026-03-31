//! Золото в горах: базовый спрайт + анимированное мерцание.

use bevy::prelude::*;
use game_types::GameBalance;
use rand::{Rng, SeedableRng, rngs::StdRng};

use crate::{
    gatherables::{GoldSource, GoldSourceKind},
    map::{CELL_SIZE, MapRootEntity, TileKind, TileMap, YSort, cell_center_local},
    map_procgen::MapGenConfig,
};

const GOLD_FRAME_PX: u32 = 128;
const GOLD_HIGHLIGHT_FRAMES: usize = 6;
const GOLD_DENSITY: f32 = 0.08;
const GOLD_MIN_COUNT: usize = 10;
const GOLD_WORLD_WIDTH: f32 = CELL_SIZE.x * 1.05;
const GOLD_ANIM_FPS_MIN: f32 = 2.0;
const GOLD_ANIM_FPS_MAX: f32 = 3.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GoldVariant {
    Gold1,
    Gold2,
    Gold3,
    Gold4,
}

impl GoldVariant {
    fn base_path(self) -> &'static str {
        match self {
            GoldVariant::Gold1 => "gold/Gold Stone 1.png",
            GoldVariant::Gold2 => "gold/Gold Stone 2.png",
            GoldVariant::Gold3 => "gold/Gold Stone 3.png",
            GoldVariant::Gold4 => "gold/Gold Stone 4.png",
        }
    }

    fn highlight_path(self) -> &'static str {
        match self {
            GoldVariant::Gold1 => "gold/Gold Stone 1_Highlight.png",
            GoldVariant::Gold2 => "gold/Gold Stone 2_Highlight.png",
            GoldVariant::Gold3 => "gold/Gold Stone 3_Highlight.png",
            GoldVariant::Gold4 => "gold/Gold Stone 4_Highlight.png",
        }
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct GoldNode {
    variant: GoldVariant,
    frame: usize,
}

#[derive(Component)]
pub struct GoldAnimation {
    timer: Timer,
}

#[derive(Component)]
pub struct GoldHighlight;

#[derive(Resource)]
pub(crate) struct GoldAssets {
    base_images: [Handle<Image>; 4],
    highlight_images: [Handle<Image>; 4],
    highlight_layout: Handle<TextureAtlasLayout>,
}

impl GoldAssets {
    fn base_image(&self, variant: GoldVariant) -> Handle<Image> {
        match variant {
            GoldVariant::Gold1 => self.base_images[0].clone(),
            GoldVariant::Gold2 => self.base_images[1].clone(),
            GoldVariant::Gold3 => self.base_images[2].clone(),
            GoldVariant::Gold4 => self.base_images[3].clone(),
        }
    }

    fn highlight_image(&self, variant: GoldVariant) -> Handle<Image> {
        match variant {
            GoldVariant::Gold1 => self.highlight_images[0].clone(),
            GoldVariant::Gold2 => self.highlight_images[1].clone(),
            GoldVariant::Gold3 => self.highlight_images[2].clone(),
            GoldVariant::Gold4 => self.highlight_images[3].clone(),
        }
    }
}

pub fn setup_gold(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
    tilemap: Res<TileMap>,
    map_root: Res<MapRootEntity>,
    map_gen: Res<MapGenConfig>,
    balance: Res<GameBalance>,
) {
    commands.insert_resource(GoldAssets {
        base_images: [
            asset_server.load(GoldVariant::Gold1.base_path()),
            asset_server.load(GoldVariant::Gold2.base_path()),
            asset_server.load(GoldVariant::Gold3.base_path()),
            asset_server.load(GoldVariant::Gold4.base_path()),
        ],
        highlight_images: [
            asset_server.load(GoldVariant::Gold1.highlight_path()),
            asset_server.load(GoldVariant::Gold2.highlight_path()),
            asset_server.load(GoldVariant::Gold3.highlight_path()),
            asset_server.load(GoldVariant::Gold4.highlight_path()),
        ],
        highlight_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(GOLD_FRAME_PX),
            GOLD_HIGHLIGHT_FRAMES as u32,
            1,
            None,
            None,
        )),
    });

    let seed = map_gen.seed.unwrap_or(0xD3ADB33Fu64) ^ 0x601D_CAFEu64;
    let mut rng = StdRng::seed_from_u64(seed);
    let mut candidates = Vec::new();

    for y in 0..tilemap.height as i32 {
        for x in 0..tilemap.width as i32 {
            let cell = IVec2::new(x, y);
            if tilemap.get(cell) != Some(TileKind::Mountains) {
                continue;
            }

            let score = mountain_gold_score(&tilemap, cell) * local_noise(seed, cell);
            if score <= 0.0 {
                continue;
            }
            candidates.push((score, cell));
        }
    }

    candidates.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
    let desired = ((candidates.len() as f32) * GOLD_DENSITY).round() as usize;
    let gold_count = desired.max(GOLD_MIN_COUNT).min(candidates.len());

    for (_, cell) in candidates.into_iter().take(gold_count) {
        spawn_gold(&mut commands, map_root.0, &balance, &mut rng, cell);
    }
}

fn spawn_gold(
    commands: &mut Commands,
    map_root: Entity,
    balance: &GameBalance,
    rng: &mut StdRng,
    cell: IVec2,
) {
    let variant = match rng.random_range(0..4) {
        0 => GoldVariant::Gold1,
        1 => GoldVariant::Gold2,
        2 => GoldVariant::Gold3,
        _ => GoldVariant::Gold4,
    };
    let gold_left = rng.random_range(balance.gold.amount_min..=balance.gold.amount_max);
    let frame = rng.random_range(0..GOLD_HIGHLIGHT_FRAMES);
    let translation = cell_center_local(cell)
        + Vec2::new(
            rng.random_range(-CELL_SIZE.x * 0.12..=CELL_SIZE.x * 0.12),
            rng.random_range(-CELL_SIZE.y * 0.10..=CELL_SIZE.y * 0.08),
        );

    let node = commands
        .spawn((
            Name::new(format!("Gold {cell:?}")),
            GoldNode { variant, frame },
            GoldAnimation {
                timer: Timer::from_seconds(
                    1.0 / rng.random_range(GOLD_ANIM_FPS_MIN..=GOLD_ANIM_FPS_MAX),
                    TimerMode::Repeating,
                ),
            },
            GoldSource::new(GoldSourceKind::GoldStone, gold_left),
            YSort { base_z: 1.68 },
            Transform::from_translation(translation.extend(1.04)),
        ))
        .id();
    commands.entity(map_root).add_child(node);
}

pub fn sync_gold_visuals(
    assets: Option<Res<GoldAssets>>,
    mut commands: Commands,
    q: Query<(Entity, &GoldNode), Added<GoldNode>>,
) {
    let Some(assets) = assets else {
        return;
    };

    for (entity, gold) in &q {
        commands.entity(entity).insert(Sprite {
            image: assets.base_image(gold.variant),
            custom_size: Some(Vec2::splat(GOLD_WORLD_WIDTH)),
            ..default()
        });

        let highlight = commands
            .spawn((
                Name::new("GoldHighlight"),
                GoldHighlight,
                Sprite {
                    image: assets.highlight_image(gold.variant),
                    texture_atlas: Some(TextureAtlas {
                        layout: assets.highlight_layout.clone(),
                        index: gold.frame,
                    }),
                    color: Color::srgba(1.0, 1.0, 1.0, 0.9),
                    custom_size: Some(Vec2::splat(GOLD_WORLD_WIDTH)),
                    ..default()
                },
                Transform::from_translation(Vec3::new(0.0, 0.0, 0.01)),
            ))
            .id();
        commands.entity(entity).add_child(highlight);
    }
}

pub fn animate_gold(
    time: Res<Time>,
    mut q: Query<(&mut GoldNode, &mut GoldAnimation, &Children)>,
    mut highlight_q: Query<&mut Sprite, With<GoldHighlight>>,
) {
    for (mut gold, mut anim, children) in &mut q {
        anim.timer.tick(time.delta());
        if !anim.timer.just_finished() {
            continue;
        }

        gold.frame = (gold.frame + 1) % GOLD_HIGHLIGHT_FRAMES;
        for child in children.iter() {
            let Ok(mut sprite) = highlight_q.get_mut(child) else {
                continue;
            };
            if let Some(atlas) = sprite.texture_atlas.as_mut() {
                atlas.index = gold.frame;
            }
        }
    }
}

fn mountain_gold_score(tilemap: &TileMap, center: IVec2) -> f32 {
    let mut mountain_neighbors = 0.0;
    for dy in -1..=1 {
        for dx in -1..=1 {
            if let Some(TileKind::Mountains) = tilemap.get(center + IVec2::new(dx, dy)) {
                mountain_neighbors += 1.0;
            }
        }
    }
    mountain_neighbors / 9.0
}

fn local_noise(seed: u64, cell: IVec2) -> f32 {
    let mixed = splitmix64(seed ^ ((cell.x as u64) << 32) ^ cell.y as u64);
    0.82 + ((mixed >> 40) as f32 / (1u64 << 24) as f32) * 0.44
}

fn splitmix64(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}
