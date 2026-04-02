use bevy::{image::ImageSampler, prelude::*};
use bevy_ecs_tilemap::prelude::*;

use crate::map::{TileKind, TileMap, cell_center_local};

#[derive(Component)]
pub struct TerrainTilemap;

const KENNEY_TILE_WATER: u32 = 60;
const KENNEY_TILE_GRASS: u32 = 62;
const KENNEY_TILE_DIRT: u32 = 63;
const KENNEY_TILE_SAND: u32 = 65;
const TINYWAR_WATER_TILE_PX: f32 = 64.0;
const TINYWAR_WATER_WORLD_SCALE: f32 = 0.5;
const TINYWAR_FOAM_FRAMES: usize = 13;
const TINYWAR_FOAM_WORLD_SIZE: f32 = 96.0;
const TINYWAR_FOAM_Z: f32 = 0.34;
const TINYWAR_WATER_Z: f32 = 0.12;
const TINYWAR_GRASS_Z: f32 = 0.18;
const TINYWAR_MOUNTAIN_Z: f32 = 0.24;
const TINYWAR_WATER_ALPHA: f32 = 0.96;
const TINYWAR_GRASS_ALPHA: f32 = 0.98;
const TINYWAR_MOUNTAIN_ALPHA: f32 = 1.0;

const TINYWAR_TILE_GRASS_FULL: u32 = 10;
const TINYWAR_TILE_SHORE_NW: u32 = 0;
const TINYWAR_TILE_SHORE_N: u32 = 1;
const TINYWAR_TILE_SHORE_NE: u32 = 3;
const TINYWAR_TILE_SHORE_W: u32 = 18;
const TINYWAR_TILE_SHORE_E: u32 = 21;
const TINYWAR_TILE_SHORE_SW: u32 = 36;
const TINYWAR_TILE_SHORE_S: u32 = 28;
const TINYWAR_TILE_SHORE_SE: u32 = 39;
const TINYWAR_TILE_CLIFF_S_LEFT: u32 = 50;
const TINYWAR_TILE_CLIFF_S_MID_A: u32 = 51;
const TINYWAR_TILE_CLIFF_S_MID_B: u32 = 52;
const TINYWAR_TILE_CLIFF_S_RIGHT: u32 = 53;

#[derive(Resource, Clone)]
pub struct TerrainTilemapAssets {
    pub texture: Handle<Image>,
    pub tile_size: TilemapTileSize,
    pub spacing: TilemapSpacing,
    pub world_scale: f32,
    pub tinywar_water_texture: Handle<Image>,
    pub tinywar_foam_texture: Handle<Image>,
    pub tinywar_foam_layout: Handle<TextureAtlasLayout>,
    #[allow(dead_code)]
    pub tinywar_shore_texture: Handle<Image>,
}

#[derive(Resource, Default)]
pub struct TerrainTextureFilterApplied(pub bool);

#[derive(Component)]
pub struct TinywarWaterTilemap;

#[derive(Component)]
pub struct TinywarGrassTilemap;

#[derive(Component)]
pub struct TinywarMountainTilemap;

#[derive(Component)]
pub struct ShoreFoam;

#[derive(Component)]
pub struct ShoreFoamAnimation {
    pub timer: Timer,
}

fn tile_texture_index(kind: TileKind) -> u32 {
    match kind {
        TileKind::Grass => KENNEY_TILE_GRASS,
        TileKind::Water => KENNEY_TILE_WATER,
        TileKind::Mountains => KENNEY_TILE_DIRT,
        TileKind::Sand => KENNEY_TILE_SAND,
        TileKind::Shore => KENNEY_TILE_SAND,
    }
}

pub fn apply_terrain_texture_filter(
    terrain_assets: Res<TerrainTilemapAssets>,
    mut applied: ResMut<TerrainTextureFilterApplied>,
    mut images: ResMut<Assets<Image>>,
) {
    if applied.0 {
        return;
    }
    let Some(image) = images.get_mut(&terrain_assets.texture) else {
        return;
    };
    image.sampler = ImageSampler::nearest();
    if let Some(image) = images.get_mut(&terrain_assets.tinywar_water_texture) {
        image.sampler = ImageSampler::nearest();
    }
    if let Some(image) = images.get_mut(&terrain_assets.tinywar_foam_texture) {
        image.sampler = ImageSampler::nearest();
    }
    if let Some(image) = images.get_mut(&terrain_assets.tinywar_shore_texture) {
        image.sampler = ImageSampler::nearest();
    }
    applied.0 = true;
}

pub fn spawn_tilemap_terrain(
    commands: &mut Commands,
    parent: Entity,
    tilemap: &TileMap,
    assets: &TerrainTilemapAssets,
) {
    let map_size = TilemapSize {
        x: tilemap.width,
        y: tilemap.height,
    };
    let tile_size = assets.tile_size;
    let grid_size: TilemapGridSize = tile_size.into();
    let map_type = TilemapType::default();
    let mut storage = TileStorage::empty(map_size);
    let tilemap_entity = commands.spawn_empty().id();

    for y in 0..tilemap.height {
        for x in 0..tilemap.width {
            let tile_pos = TilePos { x, y };
            let tile_kind = tilemap.tiles[(y * tilemap.width + x) as usize];
            let tile_entity = commands
                .spawn((TileBundle {
                    position: tile_pos,
                    tilemap_id: TilemapId(tilemap_entity),
                    texture_index: TileTextureIndex(tile_texture_index(tile_kind)),
                    ..Default::default()
                },))
                .id();
            storage.set(&tile_pos, tile_entity);
        }
    }

    commands.entity(tilemap_entity).insert((
        Name::new("TerrainTilemap"),
        TerrainTilemap,
        TilemapBundle {
            grid_size,
            map_type,
            size: map_size,
            storage,
            texture: TilemapTexture::Single(assets.texture.clone()),
            tile_size,
            spacing: assets.spacing,
            anchor: TilemapAnchor::Center,
            transform: Transform {
                translation: Vec3::ZERO,
                scale: Vec3::splat(assets.world_scale),
                ..Default::default()
            },
            ..Default::default()
        },
    ));
    commands.entity(parent).add_child(tilemap_entity);

    spawn_tinywar_water_tilemap(commands, parent, tilemap, assets);
    spawn_tinywar_grass_tilemap(commands, parent, tilemap, assets);
    spawn_tinywar_mountain_tilemap(commands, parent, tilemap, assets);
    spawn_shore_foam(commands, parent, tilemap, assets);
}

fn spawn_tinywar_water_tilemap(
    commands: &mut Commands,
    parent: Entity,
    tilemap: &TileMap,
    assets: &TerrainTilemapAssets,
) {
    let map_size = TilemapSize {
        x: tilemap.width,
        y: tilemap.height,
    };
    let tile_size = TilemapTileSize {
        x: TINYWAR_WATER_TILE_PX,
        y: TINYWAR_WATER_TILE_PX,
    };
    let grid_size: TilemapGridSize = tile_size.into();
    let mut storage = TileStorage::empty(map_size);
    let tilemap_entity = commands.spawn_empty().id();

    for y in 0..tilemap.height {
        for x in 0..tilemap.width {
            let idx = (y * tilemap.width + x) as usize;
            if tilemap.tiles[idx] != TileKind::Water {
                continue;
            }
            let tile_pos = TilePos { x, y };
            let tile_entity = commands
                .spawn(TileBundle {
                    position: tile_pos,
                    tilemap_id: TilemapId(tilemap_entity),
                    texture_index: TileTextureIndex(0),
                    color: TileColor(Color::srgba(1.0, 1.0, 1.0, TINYWAR_WATER_ALPHA)),
                    ..Default::default()
                })
                .id();
            storage.set(&tile_pos, tile_entity);
        }
    }

    commands.entity(tilemap_entity).insert((
        Name::new("TinywarWaterTilemap"),
        TinywarWaterTilemap,
        TilemapBundle {
            grid_size,
            map_type: TilemapType::default(),
            size: map_size,
            storage,
            texture: TilemapTexture::Single(assets.tinywar_water_texture.clone()),
            tile_size,
            spacing: TilemapSpacing::default(),
            anchor: TilemapAnchor::Center,
            transform: Transform {
                translation: Vec3::new(0.0, 0.0, TINYWAR_WATER_Z),
                scale: Vec3::splat(TINYWAR_WATER_WORLD_SCALE),
                ..Default::default()
            },
            ..Default::default()
        },
    ));
    commands.entity(parent).add_child(tilemap_entity);
}

fn spawn_shore_foam(
    commands: &mut Commands,
    parent: Entity,
    tilemap: &TileMap,
    assets: &TerrainTilemapAssets,
) {
    for y in 0..tilemap.height as i32 {
        for x in 0..tilemap.width as i32 {
            let cell = IVec2::new(x, y);
            if !is_coastal_water_cell(tilemap, cell) {
                continue;
            }
            let seed = splitmix64(((x as u64) << 32) ^ y as u64 ^ 0xA1CE_5501_u64);
            let fps = 5.2 + ((seed & 0xFF) as f32 / 255.0) * 2.0;
            let frame = ((seed >> 8) as usize) % TINYWAR_FOAM_FRAMES;
            let alpha = 0.46 + (((seed >> 20) & 0xFF) as f32 / 255.0) * 0.26;
            let jitter_x = ((((seed >> 32) & 0xFF) as f32 / 255.0) - 0.5) * 4.0;
            let jitter_y = ((((seed >> 40) & 0xFF) as f32 / 255.0) - 0.5) * 4.0;

            let mut timer = Timer::from_seconds(1.0 / fps, TimerMode::Repeating);
            for _ in 0..frame {
                timer.tick(timer.duration());
            }

            let entity = commands
                .spawn((
                    Name::new(format!("ShoreFoam {cell:?}")),
                    ShoreFoam,
                    ShoreFoamAnimation { timer },
                    Sprite {
                        image: assets.tinywar_foam_texture.clone(),
                        texture_atlas: Some(TextureAtlas {
                            layout: assets.tinywar_foam_layout.clone(),
                            index: frame,
                        }),
                        custom_size: Some(Vec2::splat(TINYWAR_FOAM_WORLD_SIZE)),
                        color: Color::srgba(1.0, 1.0, 1.0, alpha),
                        ..default()
                    },
                    Transform::from_translation(Vec3::new(
                        cell_center_local(cell).x + jitter_x,
                        cell_center_local(cell).y + jitter_y,
                        TINYWAR_FOAM_Z,
                    )),
                ))
                .id();
            commands.entity(parent).add_child(entity);
        }
    }
}

fn spawn_tinywar_grass_tilemap(
    commands: &mut Commands,
    parent: Entity,
    tilemap: &TileMap,
    assets: &TerrainTilemapAssets,
) {
    let map_size = TilemapSize {
        x: tilemap.width,
        y: tilemap.height,
    };
    let tile_size = TilemapTileSize {
        x: TINYWAR_WATER_TILE_PX,
        y: TINYWAR_WATER_TILE_PX,
    };
    let grid_size: TilemapGridSize = tile_size.into();
    let mut storage = TileStorage::empty(map_size);
    let tilemap_entity = commands.spawn_empty().id();

    for y in 0..tilemap.height {
        for x in 0..tilemap.width {
            let cell = IVec2::new(x as i32, y as i32);
            let Some(kind) = tilemap.get(cell) else {
                continue;
            };
            if !matches!(kind, TileKind::Grass | TileKind::Shore) {
                continue;
            }

            let texture_index = match kind {
                TileKind::Grass => TINYWAR_TILE_GRASS_FULL,
                TileKind::Shore => tinywar_shore_tile_index(tilemap, cell),
                _ => continue,
            };

            let tile_pos = TilePos { x, y };
            let tile_entity = commands
                .spawn(TileBundle {
                    position: tile_pos,
                    tilemap_id: TilemapId(tilemap_entity),
                    texture_index: TileTextureIndex(texture_index),
                    color: TileColor(Color::srgba(1.0, 1.0, 1.0, TINYWAR_GRASS_ALPHA)),
                    ..Default::default()
                })
                .id();
            storage.set(&tile_pos, tile_entity);
        }
    }

    commands.entity(tilemap_entity).insert((
        Name::new("TinywarGrassTilemap"),
        TinywarGrassTilemap,
        TilemapBundle {
            grid_size,
            map_type: TilemapType::default(),
            size: map_size,
            storage,
            texture: TilemapTexture::Single(assets.tinywar_shore_texture.clone()),
            tile_size,
            spacing: TilemapSpacing::default(),
            anchor: TilemapAnchor::Center,
            transform: Transform {
                translation: Vec3::new(0.0, 0.0, TINYWAR_GRASS_Z),
                scale: Vec3::splat(TINYWAR_WATER_WORLD_SCALE),
                ..Default::default()
            },
            ..Default::default()
        },
    ));
    commands.entity(parent).add_child(tilemap_entity);
}

fn spawn_tinywar_mountain_tilemap(
    commands: &mut Commands,
    parent: Entity,
    tilemap: &TileMap,
    assets: &TerrainTilemapAssets,
) {
    let map_size = TilemapSize {
        x: tilemap.width,
        y: tilemap.height,
    };
    let tile_size = TilemapTileSize {
        x: TINYWAR_WATER_TILE_PX,
        y: TINYWAR_WATER_TILE_PX,
    };
    let grid_size: TilemapGridSize = tile_size.into();
    let mut storage = TileStorage::empty(map_size);
    let tilemap_entity = commands.spawn_empty().id();

    for y in 0..tilemap.height {
        for x in 0..tilemap.width {
            let cell = IVec2::new(x as i32, y as i32);
            if tilemap.get(cell) != Some(TileKind::Mountains) {
                continue;
            }

            let texture_index = tinywar_mountain_tile_index(tilemap, cell);
            let tile_pos = TilePos { x, y };
            let tile_entity = commands
                .spawn(TileBundle {
                    position: tile_pos,
                    tilemap_id: TilemapId(tilemap_entity),
                    texture_index: TileTextureIndex(texture_index),
                    color: TileColor(Color::srgba(1.0, 1.0, 1.0, TINYWAR_MOUNTAIN_ALPHA)),
                    ..Default::default()
                })
                .id();
            storage.set(&tile_pos, tile_entity);
        }
    }

    commands.entity(tilemap_entity).insert((
        Name::new("TinywarMountainTilemap"),
        TinywarMountainTilemap,
        TilemapBundle {
            grid_size,
            map_type: TilemapType::default(),
            size: map_size,
            storage,
            texture: TilemapTexture::Single(assets.tinywar_shore_texture.clone()),
            tile_size,
            spacing: TilemapSpacing::default(),
            anchor: TilemapAnchor::Center,
            transform: Transform {
                translation: Vec3::new(0.0, 0.0, TINYWAR_MOUNTAIN_Z),
                scale: Vec3::splat(TINYWAR_WATER_WORLD_SCALE),
                ..Default::default()
            },
            ..Default::default()
        },
    ));
    commands.entity(parent).add_child(tilemap_entity);
}

pub fn animate_shore_foam(
    time: Res<Time>,
    mut q: Query<(&mut ShoreFoamAnimation, &mut Sprite), With<ShoreFoam>>,
) {
    for (mut anim, mut sprite) in &mut q {
        anim.timer.tick(time.delta());
        if anim.timer.just_finished() {
            if let Some(atlas) = sprite.texture_atlas.as_mut() {
                atlas.index = (atlas.index + 1) % TINYWAR_FOAM_FRAMES;
            }
        }
    }
}

fn is_coastal_water_cell(tilemap: &TileMap, cell: IVec2) -> bool {
    if tilemap.get(cell) != Some(TileKind::Water) {
        return false;
    }
    for offset in [
        IVec2::new(0, -1),
        IVec2::new(1, 0),
        IVec2::new(0, 1),
        IVec2::new(-1, 0),
    ] {
        let Some(kind) = tilemap.get(cell + offset) else {
            continue;
        };
        if kind != TileKind::Water {
            return true;
        }
    }
    false
}

fn tinywar_shore_tile_index(tilemap: &TileMap, cell: IVec2) -> u32 {
    let north_water = is_waterish(tilemap, cell + IVec2::new(0, -1));
    let south_water = is_waterish(tilemap, cell + IVec2::new(0, 1));
    let west_water = is_waterish(tilemap, cell + IVec2::new(-1, 0));
    let east_water = is_waterish(tilemap, cell + IVec2::new(1, 0));

    match (north_water, south_water, west_water, east_water) {
        (true, _, true, _) => TINYWAR_TILE_SHORE_NW,
        (true, _, _, true) => TINYWAR_TILE_SHORE_NE,
        (_, true, true, _) => TINYWAR_TILE_SHORE_SW,
        (_, true, _, true) => TINYWAR_TILE_SHORE_SE,
        (true, _, _, _) => TINYWAR_TILE_SHORE_N,
        (_, true, _, _) => TINYWAR_TILE_SHORE_S,
        (_, _, true, _) => TINYWAR_TILE_SHORE_W,
        (_, _, _, true) => TINYWAR_TILE_SHORE_E,
        _ => TINYWAR_TILE_GRASS_FULL,
    }
}

fn is_waterish(tilemap: &TileMap, cell: IVec2) -> bool {
    matches!(tilemap.get(cell), Some(TileKind::Water))
}

fn tinywar_mountain_tile_index(tilemap: &TileMap, cell: IVec2) -> u32 {
    let south_mountain = is_mountain(tilemap, cell + IVec2::new(0, 1));
    if south_mountain {
        return TINYWAR_TILE_GRASS_FULL;
    }

    let west_mountain = is_mountain(tilemap, cell + IVec2::new(-1, 0));
    let east_mountain = is_mountain(tilemap, cell + IVec2::new(1, 0));
    match (west_mountain, east_mountain) {
        (false, true) => TINYWAR_TILE_CLIFF_S_LEFT,
        (true, false) => TINYWAR_TILE_CLIFF_S_RIGHT,
        (true, true) => {
            if (cell.x + cell.y) & 1 == 0 {
                TINYWAR_TILE_CLIFF_S_MID_A
            } else {
                TINYWAR_TILE_CLIFF_S_MID_B
            }
        }
        (false, false) => TINYWAR_TILE_CLIFF_S_MID_A,
    }
}

fn is_mountain(tilemap: &TileMap, cell: IVec2) -> bool {
    matches!(tilemap.get(cell), Some(TileKind::Mountains))
}

fn splitmix64(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}
