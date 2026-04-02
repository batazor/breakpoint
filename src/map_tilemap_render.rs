use bevy::{image::ImageSampler, prelude::*};
use bevy_ecs_tilemap::prelude::*;

use crate::map::{TileKind, TileMap};

#[derive(Component)]
pub struct TerrainTilemap;

const KENNEY_TILE_WATER: u32 = 60;
const KENNEY_TILE_GRASS: u32 = 62;
const KENNEY_TILE_DIRT: u32 = 63;
const KENNEY_TILE_SAND: u32 = 65;

#[derive(Resource, Clone)]
pub struct TerrainTilemapAssets {
    pub texture: Handle<Image>,
    pub tile_size: TilemapTileSize,
    pub spacing: TilemapSpacing,
    pub world_scale: f32,
}

#[derive(Resource, Default)]
pub struct TerrainTextureFilterApplied(pub bool);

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
}
