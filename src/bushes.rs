//! Ресурсные кусты на карте.

use bevy::prelude::*;
use game_types::GameBalance;
use rand::{Rng, SeedableRng, rngs::StdRng, seq::SliceRandom};
use sheep::MoverOccupancy;

use crate::{
    gatherables::{WoodSource, WoodSourceKind},
    map::{
        CELL_SIZE, MapGridDimensions, MapRootEntity, WorldSeedCandidates, YSort, cell_center_local,
    },
    map_procgen::MapGenConfig,
    save_game::PlayingFromSave,
};

const BUSH_FRAME_PX: u32 = 128;
const BUSH_FRAMES: usize = 8;
const BUSH_DENSITY: f32 = 0.035;
const BUSH_MIN_COUNT: usize = 32;
const BUSH_WORLD_WIDTH: f32 = CELL_SIZE.x * 1.25;
const BUSH_ANIM_FPS_MIN: f32 = 2.2;
const BUSH_ANIM_FPS_MAX: f32 = 3.8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum BushVariant {
    Bush1,
    Bush2,
    Bush3,
    Bush4,
}

impl BushVariant {
    fn path(self) -> &'static str {
        match self {
            BushVariant::Bush1 => "bushes/Bushe1.png",
            BushVariant::Bush2 => "bushes/Bushe2.png",
            BushVariant::Bush3 => "bushes/Bushe3.png",
            BushVariant::Bush4 => "bushes/Bushe4.png",
        }
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct Bush {
    pub cell: IVec2,
    pub(crate) variant: BushVariant,
    pub(crate) frame: usize,
}

#[derive(Component)]
pub struct BushAnimation {
    timer: Timer,
}

#[derive(Resource)]
pub(crate) struct BushAssets {
    images: [Handle<Image>; 4],
    layout: Handle<TextureAtlasLayout>,
}

impl BushAssets {
    fn image(&self, variant: BushVariant) -> Handle<Image> {
        match variant {
            BushVariant::Bush1 => self.images[0].clone(),
            BushVariant::Bush2 => self.images[1].clone(),
            BushVariant::Bush3 => self.images[2].clone(),
            BushVariant::Bush4 => self.images[3].clone(),
        }
    }
}

pub fn setup_bushes(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
    world_seed_candidates: Res<WorldSeedCandidates>,
    map_root: Res<MapRootEntity>,
    map_gen: Res<MapGenConfig>,
    balance: Res<GameBalance>,
    mover_occupancy: Res<MoverOccupancy>,
    from_save: Res<PlayingFromSave>,
    grid: Res<MapGridDimensions>,
) {
    commands.insert_resource(BushAssets {
        images: [
            asset_server.load(BushVariant::Bush1.path()),
            asset_server.load(BushVariant::Bush2.path()),
            asset_server.load(BushVariant::Bush3.path()),
            asset_server.load(BushVariant::Bush4.path()),
        ],
        layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(BUSH_FRAME_PX),
            BUSH_FRAMES as u32,
            1,
            None,
            None,
        )),
    });

    let mut blocked = std::collections::HashSet::new();
    for &cell in &world_seed_candidates.bush_cells {
        if !mover_occupancy.is_free(cell) {
            blocked.insert(cell);
        }
    }

    if from_save.0 {
        return;
    }

    let seed = map_gen.seed.unwrap_or(0xD3ADB33Fu64) ^ 0xB055_AA11u64;
    let mut rng = StdRng::seed_from_u64(seed);
    let mut candidates = world_seed_candidates.bush_cells.clone();
    candidates.retain(|cell| !blocked.contains(cell));
    candidates.shuffle(&mut rng);

    let desired = ((candidates.len() as f32) * BUSH_DENSITY).round() as usize;
    let bush_count = desired.max(BUSH_MIN_COUNT).min(candidates.len());

    for cell in candidates.into_iter().take(bush_count) {
        spawn_bush(&mut commands, map_root.0, &balance, &mut rng, cell, &grid);
    }
}

pub(crate) fn spawn_saved_bush(
    commands: &mut Commands,
    map_root: Entity,
    cell: IVec2,
    variant: BushVariant,
    frame: usize,
    wood_left: u32,
    translation: Vec3,
) -> Entity {
    let bush = commands
        .spawn((
            Name::new(format!("Bush {cell:?}")),
            Bush {
                cell,
                variant,
                frame,
            },
            BushAnimation {
                timer: Timer::from_seconds(
                    1.0 / BUSH_ANIM_FPS_MIN.max(f32::EPSILON),
                    TimerMode::Repeating,
                ),
            },
            WoodSource::new(WoodSourceKind::Bush, wood_left),
            YSort { base_z: 1.65 },
            Transform::from_translation(translation),
        ))
        .id();
    commands.entity(map_root).add_child(bush);
    bush
}

fn spawn_bush(
    commands: &mut Commands,
    map_root: Entity,
    balance: &GameBalance,
    rng: &mut StdRng,
    cell: IVec2,
    grid: &MapGridDimensions,
) {
    let variant = match rng.random_range(0..4) {
        0 => BushVariant::Bush1,
        1 => BushVariant::Bush2,
        2 => BushVariant::Bush3,
        _ => BushVariant::Bush4,
    };
    let wood_left = rng.random_range(balance.bush.wood_min..=balance.bush.wood_max);
    let frame = rng.random_range(0..BUSH_FRAMES);

    let translation = cell_center_local(cell, grid)
        + Vec2::new(
            rng.random_range(-CELL_SIZE.x * 0.18..=CELL_SIZE.x * 0.18),
            rng.random_range(-CELL_SIZE.y * 0.16..=CELL_SIZE.y * 0.12),
        );

    let bush = commands
        .spawn((
            Name::new(format!("Bush {cell:?}")),
            Bush {
                cell,
                variant,
                frame,
            },
            BushAnimation {
                timer: Timer::from_seconds(
                    1.0 / rng.random_range(BUSH_ANIM_FPS_MIN..=BUSH_ANIM_FPS_MAX),
                    TimerMode::Repeating,
                ),
            },
            WoodSource::new(WoodSourceKind::Bush, wood_left),
            YSort { base_z: 1.65 },
            Transform::from_translation(translation.extend(1.05)),
        ))
        .id();
    commands.entity(map_root).add_child(bush);
}

pub fn sync_bush_visuals(
    assets: Option<Res<BushAssets>>,
    mut commands: Commands,
    q: Query<(Entity, &Bush), Or<(Added<Bush>, Changed<Bush>)>>,
) {
    let Some(assets) = assets else {
        return;
    };

    for (entity, bush) in &q {
        commands.entity(entity).insert(Sprite {
            image: assets.image(bush.variant),
            texture_atlas: Some(TextureAtlas {
                layout: assets.layout.clone(),
                index: bush.frame,
            }),
            custom_size: Some(Vec2::splat(BUSH_WORLD_WIDTH)),
            ..default()
        });
    }
}

pub fn animate_bushes(time: Res<Time>, mut q: Query<(&mut Bush, &mut BushAnimation, &mut Sprite)>) {
    for (mut bush, mut anim, mut sprite) in &mut q {
        anim.timer.tick(time.delta());
        if anim.timer.just_finished() {
            bush.frame = (bush.frame + 1) % BUSH_FRAMES;
            if let Some(atlas) = sprite.texture_atlas.as_mut() {
                atlas.index = bush.frame;
            }
        }
    }
}
