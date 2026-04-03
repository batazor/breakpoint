//! Ресурсные деревья на карте.

use bevy::prelude::*;
use game_types::GameBalance;
use rand::{Rng, SeedableRng, rngs::StdRng, seq::SliceRandom};
use sheep::{MoverOccupancy, SheepTreeCanopyCells};

use crate::{
    gatherables::{WoodSource, WoodSourceKind},
    map::{
        CELL_SIZE, MapGridDimensions, MapRootEntity, TileMap, WorldSeedCandidates, YSort,
        cell_center_local,
    },
    map_procgen::MapGenConfig,
    save_game::PlayingFromSave,
};

const TREE_FRAME_WIDTH: f32 = 192.0;
const TREE1_HEIGHT: f32 = 256.0;
const TREE2_HEIGHT: f32 = 256.0;
const TREE3_HEIGHT: f32 = 192.0;
const TREE4_HEIGHT: f32 = 192.0;
const STUMP_HEIGHT: f32 = 256.0;
const TREE_DENSITY: f32 = 0.02;
const STUMP_THRESHOLD: u32 = 50;
const TREE_WORLD_WIDTH: f32 = CELL_SIZE.x * 2.6;
const STUMP_WORLD_WIDTH: f32 = CELL_SIZE.x * 1.2;
const TREE_ANIM_SEQUENCE: [usize; 14] = [0, 1, 2, 3, 4, 5, 6, 7, 6, 5, 4, 3, 2, 1];
const TREE_ANIM_FPS_MIN: f32 = 3.5;
const TREE_ANIM_FPS_MAX: f32 = 5.0;

/// Клетка сразу «сзади» дерева по +Y сетки: там же рисуется крона; овцы там получают полупрозрачность (см. `sheep::sheep_canopy_occlusion_visuals`).
pub fn register_tree_canopy_cell(
    canopy: &mut std::collections::HashSet<IVec2>,
    tree_cell: IVec2,
    grid: &MapGridDimensions,
) {
    let c = tree_cell + IVec2::new(0, 1);
    if c.x >= 0
        && c.y >= 0
        && c.x < grid.width as i32
        && c.y < grid.height as i32
    {
        canopy.insert(c);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum TreeVariant {
    Tree1,
    Tree2,
    Tree3,
    Tree4,
}

impl TreeVariant {
    fn tree_path(self) -> &'static str {
        match self {
            TreeVariant::Tree1 => "trees/Tree1.png",
            TreeVariant::Tree2 => "trees/Tree2.png",
            TreeVariant::Tree3 => "trees/Tree3.png",
            TreeVariant::Tree4 => "trees/Tree4.png",
        }
    }

    fn stump_path(self) -> &'static str {
        match self {
            TreeVariant::Tree1 => "trees/Stump 1.png",
            TreeVariant::Tree2 => "trees/Stump 2.png",
            TreeVariant::Tree3 => "trees/Stump 3.png",
            TreeVariant::Tree4 => "trees/Stump 4.png",
        }
    }

    fn tree_height_px(self) -> f32 {
        match self {
            TreeVariant::Tree1 => TREE1_HEIGHT,
            TreeVariant::Tree2 => TREE2_HEIGHT,
            TreeVariant::Tree3 => TREE3_HEIGHT,
            TreeVariant::Tree4 => TREE4_HEIGHT,
        }
    }

    fn tree_size(self) -> Vec2 {
        let aspect = self.tree_height_px() / TREE_FRAME_WIDTH;
        Vec2::new(TREE_WORLD_WIDTH, TREE_WORLD_WIDTH * aspect)
    }

    fn stump_size(self) -> Vec2 {
        let aspect = STUMP_HEIGHT / TREE_FRAME_WIDTH;
        Vec2::new(STUMP_WORLD_WIDTH, STUMP_WORLD_WIDTH * aspect)
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct Tree {
    pub cell: IVec2,
    pub(crate) variant: TreeVariant,
    pub(crate) frame: usize,
    pub(crate) anim_step: usize,
}

#[derive(Component)]
pub struct TreeAnimation {
    timer: Timer,
}

#[derive(Resource, Clone, Default)]
pub struct TreeCells(pub Vec<IVec2>);

#[derive(Resource)]
pub(crate) struct TreeAssets {
    tree_images: [Handle<Image>; 4],
    stump_images: [Handle<Image>; 4],
    tree_layout_256: Handle<TextureAtlasLayout>,
    tree_layout_192: Handle<TextureAtlasLayout>,
}

impl TreeAssets {
    fn tree_image(&self, variant: TreeVariant) -> Handle<Image> {
        match variant {
            TreeVariant::Tree1 => self.tree_images[0].clone(),
            TreeVariant::Tree2 => self.tree_images[1].clone(),
            TreeVariant::Tree3 => self.tree_images[2].clone(),
            TreeVariant::Tree4 => self.tree_images[3].clone(),
        }
    }

    fn stump_image(&self, variant: TreeVariant) -> Handle<Image> {
        match variant {
            TreeVariant::Tree1 => self.stump_images[0].clone(),
            TreeVariant::Tree2 => self.stump_images[1].clone(),
            TreeVariant::Tree3 => self.stump_images[2].clone(),
            TreeVariant::Tree4 => self.stump_images[3].clone(),
        }
    }

    fn tree_layout(&self, variant: TreeVariant) -> Handle<TextureAtlasLayout> {
        match variant {
            TreeVariant::Tree1 | TreeVariant::Tree2 => self.tree_layout_256.clone(),
            TreeVariant::Tree3 | TreeVariant::Tree4 => self.tree_layout_192.clone(),
        }
    }
}

pub fn setup_trees(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
    _tilemap: Res<TileMap>,
    world_seed_candidates: Res<WorldSeedCandidates>,
    map_root: Res<MapRootEntity>,
    map_gen: Res<MapGenConfig>,
    balance: Res<GameBalance>,
    mover_occupancy: Res<MoverOccupancy>,
    from_save: Res<PlayingFromSave>,
    grid: Res<MapGridDimensions>,
    mut sheep_canopy: ResMut<SheepTreeCanopyCells>,
) {
    let assets = TreeAssets {
        tree_images: [
            asset_server.load(TreeVariant::Tree1.tree_path()),
            asset_server.load(TreeVariant::Tree2.tree_path()),
            asset_server.load(TreeVariant::Tree3.tree_path()),
            asset_server.load(TreeVariant::Tree4.tree_path()),
        ],
        stump_images: [
            asset_server.load(TreeVariant::Tree1.stump_path()),
            asset_server.load(TreeVariant::Tree2.stump_path()),
            asset_server.load(TreeVariant::Tree3.stump_path()),
            asset_server.load(TreeVariant::Tree4.stump_path()),
        ],
        tree_layout_256: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(192, 256),
            8,
            1,
            None,
            None,
        )),
        tree_layout_192: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(192, 192),
            8,
            1,
            None,
            None,
        )),
    };
    commands.insert_resource(assets);

    let mut blocked = std::collections::HashSet::new();
    for &cell in &world_seed_candidates.tree_cells {
        if !mover_occupancy.is_free(cell) {
            blocked.insert(cell);
        }
    }

    if from_save.0 {
        return;
    }

    let seed = map_gen.seed.unwrap_or(0xD3ADB33Fu64) ^ 0xA11CE55u64;
    let mut rng = StdRng::seed_from_u64(seed);
    let mut candidates = world_seed_candidates.tree_cells.clone();
    candidates.retain(|cell| !blocked.contains(cell));
    candidates.shuffle(&mut rng);

    let desired = ((candidates.len() as f32) * TREE_DENSITY).round() as usize;
    let tree_count = desired.max(24).min(candidates.len());
    let selected_cells: Vec<IVec2> = candidates.into_iter().take(tree_count).collect();
    commands.insert_resource(TreeCells(selected_cells.clone()));

    sheep_canopy.0.clear();
    for &cell in &selected_cells {
        register_tree_canopy_cell(&mut sheep_canopy.0, cell, &grid);
    }
    for cell in selected_cells {
        spawn_tree(&mut commands, map_root.0, &balance, &mut rng, cell, &grid);
    }
}

pub(crate) fn spawn_saved_tree(
    commands: &mut Commands,
    map_root: Entity,
    cell: IVec2,
    variant: TreeVariant,
    frame: usize,
    anim_step: usize,
    wood_left: u32,
    translation: Vec3,
) -> Entity {
    let tree = commands
        .spawn((
            Name::new(format!("Tree {cell:?}")),
            Tree {
                cell,
                variant,
                frame,
                anim_step,
            },
            WoodSource::new(WoodSourceKind::Tree, wood_left),
            TreeAnimation {
                timer: Timer::from_seconds(
                    1.0 / TREE_ANIM_FPS_MIN.max(f32::EPSILON),
                    TimerMode::Repeating,
                ),
            },
            YSort { base_z: 1.7 },
            Transform::from_translation(translation),
        ))
        .id();
    commands.entity(map_root).add_child(tree);
    tree
}

fn spawn_tree(
    commands: &mut Commands,
    map_root: Entity,
    balance: &GameBalance,
    rng: &mut StdRng,
    cell: IVec2,
    grid: &MapGridDimensions,
) {
    let variant = match rng.random_range(0..4) {
        0 => TreeVariant::Tree1,
        1 => TreeVariant::Tree2,
        2 => TreeVariant::Tree3,
        _ => TreeVariant::Tree4,
    };
    let frame = rng.random_range(0..8);
    let wood_left = rng.random_range(balance.tree.wood_min..=balance.tree.wood_max);
    let translation = cell_center_local(cell, grid)
        + Vec2::new(0.0, CELL_SIZE.y * 0.45)
        + Vec2::new(
            rng.random_range(-CELL_SIZE.x * 0.12..=CELL_SIZE.x * 0.12),
            rng.random_range(-CELL_SIZE.y * 0.08..=CELL_SIZE.y * 0.08),
        );

    let tree = commands
        .spawn((
            Name::new(format!("Tree {cell:?}")),
            Tree {
                cell,
                variant,
                frame,
                anim_step: TREE_ANIM_SEQUENCE
                    .iter()
                    .position(|step| *step == frame)
                    .unwrap_or(0),
            },
            WoodSource::new(WoodSourceKind::Tree, wood_left),
            TreeAnimation {
                timer: Timer::from_seconds(
                    1.0 / rng.random_range(TREE_ANIM_FPS_MIN..=TREE_ANIM_FPS_MAX),
                    TimerMode::Repeating,
                ),
            },
            YSort { base_z: 1.7 },
            Transform::from_translation(translation.extend(1.2)),
        ))
        .id();
    commands.entity(map_root).add_child(tree);
}

pub fn sync_tree_visuals(
    assets: Option<Res<TreeAssets>>,
    mut commands: Commands,
    q: Query<(Entity, &Tree, &WoodSource), Or<(Added<Tree>, Changed<Tree>, Changed<WoodSource>)>>,
) {
    let Some(assets) = assets else {
        return;
    };

    for (entity, tree, wood) in &q {
        let mut entity_cmd = commands.entity(entity);
        if wood.wood_left <= STUMP_THRESHOLD {
            entity_cmd.insert(Sprite {
                image: assets.stump_image(tree.variant),
                texture_atlas: None,
                custom_size: Some(tree.variant.stump_size()),
                ..default()
            });
        } else {
            entity_cmd.insert(Sprite {
                image: assets.tree_image(tree.variant),
                texture_atlas: Some(TextureAtlas {
                    layout: assets.tree_layout(tree.variant),
                    index: tree.frame,
                }),
                custom_size: Some(tree.variant.tree_size()),
                ..default()
            });
        }
    }
}

pub fn animate_trees(
    time: Res<Time>,
    mut q: Query<(&mut Tree, &mut TreeAnimation, &mut Sprite, &WoodSource)>,
) {
    for (mut tree, mut anim, mut sprite, wood) in &mut q {
        if wood.wood_left <= STUMP_THRESHOLD {
            continue;
        }

        anim.timer.tick(time.delta());
        if anim.timer.just_finished() {
            tree.anim_step = (tree.anim_step + 1) % TREE_ANIM_SEQUENCE.len();
            tree.frame = TREE_ANIM_SEQUENCE[tree.anim_step];
            if let Some(atlas) = sprite.texture_atlas.as_mut() {
                atlas.index = tree.frame;
            }
        }
    }
}
