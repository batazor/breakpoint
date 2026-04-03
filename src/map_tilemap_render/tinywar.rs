use bevy::{
    asset::RenderAssetUsages,
    image::TextureFormatPixelInfo,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension},
    sprite_render::{AlphaMode2d, TileData, TilemapChunk, TilemapChunkTileData},
};

use crate::map::{TileKind, TileMap, CELL_SIZE};

use super::components::{TinywarGrassTilemap, TinywarMountainTilemap, TinywarWaterTilemap};

const TINYWAR_WATER_ALPHA: f32 = 0.96;
const TINYWAR_GRASS_ALPHA: f32 = 0.98;
const TINYWAR_MOUNTAIN_ALPHA: f32 = 1.0;
const TINYWAR_WATER_Z: f32 = 0.12;
const TINYWAR_GRASS_Z: f32 = 0.18;
const TINYWAR_MOUNTAIN_Z: f32 = 0.24;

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

const TINYWAR_ATLAS_TILE_PX: u32 = 64;
const TINYWAR_COLOR3_ATLAS_COLS: u32 = 9;

const TINYWAR_COLOR3_ARRAY_SOURCES: [u32; 13] = [
    0, 1, 3, 10, 18, 21, 28, 36, 39, 50, 51, 52, 53,
];

fn color3_atlas_index_to_layer(atlas_idx: u32) -> Option<u16> {
    TINYWAR_COLOR3_ARRAY_SOURCES
        .iter()
        .position(|&i| i == atlas_idx)
        .map(|p| p as u16)
}

pub(crate) fn build_water_array(source: &Image) -> Option<Image> {
    let data = source.data.as_deref()?;
    let format = source.texture_descriptor.format;
    let ps = format.pixel_size().ok()?;
    if source.texture_descriptor.dimension != TextureDimension::D2
        || source.texture_descriptor.size.depth_or_array_layers != 1
    {
        return None;
    }
    let w = source.width();
    let h = source.height();
    if w != TINYWAR_ATLAS_TILE_PX || h != TINYWAR_ATLAS_TILE_PX {
        return None;
    }
    let expected = w as usize * h as usize * ps;
    if data.len() != expected {
        return None;
    }
    // TilemapChunkMaterial binds the tileset as a 2D array. A single-layer GPU texture
    // gets a D2 view; wgpu then rejects it against the shader's 2d_array binding.
    let layer = data.to_vec();
    let mut layers = Vec::with_capacity(layer.len() * 2);
    layers.extend_from_slice(&layer);
    layers.extend_from_slice(&layer);
    Some(Image::new(
        Extent3d {
            width: TINYWAR_ATLAS_TILE_PX,
            height: TINYWAR_ATLAS_TILE_PX,
            depth_or_array_layers: 2,
        },
        TextureDimension::D2,
        layers,
        format,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    ))
}

pub(crate) fn build_color3_array(source: &Image) -> Option<Image> {
    let data = source.data.as_deref()?;
    let format = source.texture_descriptor.format;
    let ps = format.pixel_size().ok()?;
    if source.texture_descriptor.dimension != TextureDimension::D2
        || source.texture_descriptor.size.depth_or_array_layers != 1
    {
        return None;
    }
    let w = source.width() as usize;
    let h = source.height() as usize;
    let tw = TINYWAR_ATLAS_TILE_PX as usize;
    let layers = TINYWAR_COLOR3_ARRAY_SOURCES.len();
    let mut out = vec![0u8; tw * tw * ps * layers];

    for (layer, &atlas_idx) in TINYWAR_COLOR3_ARRAY_SOURCES.iter().enumerate() {
        let col = (atlas_idx % TINYWAR_COLOR3_ATLAS_COLS) as usize;
        let row = (atlas_idx / TINYWAR_COLOR3_ATLAS_COLS) as usize;
        let src_x0 = col * tw;
        let src_y0 = row * tw;
        for dy in 0..tw {
            for dx in 0..tw {
                let sx = src_x0 + dx;
                let sy = src_y0 + dy;
                if sx >= w || sy >= h {
                    continue;
                }
                let src_off = (sy * w + sx) * ps;
                let dst_off = layer * tw * tw * ps + dy * tw * ps + dx * ps;
                out[dst_off..dst_off + ps].copy_from_slice(&data[src_off..src_off + ps]);
            }
        }
    }

    Some(Image::new(
        Extent3d {
            width: TINYWAR_ATLAS_TILE_PX,
            height: TINYWAR_ATLAS_TILE_PX,
            depth_or_array_layers: layers as u32,
        },
        TextureDimension::D2,
        out,
        format,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    ))
}

fn tile_display_size() -> UVec2 {
    UVec2::new(CELL_SIZE.x as u32, CELL_SIZE.y as u32)
}

fn tile_data_layer(layer: u16, color: Color) -> TileData {
    TileData {
        tileset_index: layer,
        color,
        visible: true,
    }
}

pub(crate) fn spawn_water(
    commands: &mut Commands,
    parent: Entity,
    tilemap: &TileMap,
    tileset: Handle<Image>,
) {
    let chunk_w = tilemap.width;
    let chunk_h = tilemap.height;
    let mut tile_data_vec = Vec::with_capacity((chunk_w * chunk_h) as usize);
    for y in 0..chunk_h {
        for x in 0..chunk_w {
            let idx = (y * chunk_w + x) as usize;
            let td = if tilemap.tiles[idx] == TileKind::Water {
                Some(tile_data_layer(
                    0,
                    Color::srgba(1.0, 1.0, 1.0, TINYWAR_WATER_ALPHA),
                ))
            } else {
                None
            };
            tile_data_vec.push(td);
        }
    }

    let entity = commands
        .spawn((
            Name::new("TinywarWaterTilemap"),
            TinywarWaterTilemap,
            TilemapChunk {
                chunk_size: UVec2::new(chunk_w, chunk_h),
                tile_display_size: tile_display_size(),
                tileset,
                alpha_mode: AlphaMode2d::Blend,
            },
            TilemapChunkTileData(tile_data_vec),
            Transform::from_translation(Vec3::new(0.0, 0.0, TINYWAR_WATER_Z)),
        ))
        .id();
    commands.entity(parent).add_child(entity);
}

pub(crate) fn spawn_grass(
    commands: &mut Commands,
    parent: Entity,
    tilemap: &TileMap,
    tileset: Handle<Image>,
) {
    let chunk_w = tilemap.width;
    let chunk_h = tilemap.height;
    let mut tile_data_vec = Vec::with_capacity((chunk_w * chunk_h) as usize);
    for y in 0..chunk_h {
        for x in 0..chunk_w {
            let cell = IVec2::new(x as i32, y as i32);
            let td = match tilemap.get(cell) {
                Some(TileKind::Grass) => {
                    let layer = color3_atlas_index_to_layer(TINYWAR_TILE_GRASS_FULL)
                        .expect("grass atlas index must be in TINYWAR_COLOR3_ARRAY_SOURCES");
                    Some(tile_data_layer(
                        layer,
                        Color::srgba(1.0, 1.0, 1.0, TINYWAR_GRASS_ALPHA),
                    ))
                }
                Some(TileKind::Shore) => {
                    let atlas_idx = shore_tile_index(tilemap, cell);
                    let layer = color3_atlas_index_to_layer(atlas_idx)
                        .expect("shore atlas index must be in TINYWAR_COLOR3_ARRAY_SOURCES");
                    Some(tile_data_layer(
                        layer,
                        Color::srgba(1.0, 1.0, 1.0, TINYWAR_GRASS_ALPHA),
                    ))
                }
                _ => None,
            };
            tile_data_vec.push(td);
        }
    }

    let entity = commands
        .spawn((
            Name::new("TinywarGrassTilemap"),
            TinywarGrassTilemap,
            TilemapChunk {
                chunk_size: UVec2::new(chunk_w, chunk_h),
                tile_display_size: tile_display_size(),
                tileset,
                alpha_mode: AlphaMode2d::Blend,
            },
            TilemapChunkTileData(tile_data_vec),
            Transform::from_translation(Vec3::new(0.0, 0.0, TINYWAR_GRASS_Z)),
        ))
        .id();
    commands.entity(parent).add_child(entity);
}

pub(crate) fn spawn_mountain(
    commands: &mut Commands,
    parent: Entity,
    tilemap: &TileMap,
    tileset: Handle<Image>,
) {
    let chunk_w = tilemap.width;
    let chunk_h = tilemap.height;
    let mut tile_data_vec = Vec::with_capacity((chunk_w * chunk_h) as usize);
    for y in 0..chunk_h {
        for x in 0..chunk_w {
            let cell = IVec2::new(x as i32, y as i32);
            let td = if tilemap.get(cell) == Some(TileKind::Mountains) {
                let atlas_idx = mountain_tile_index(tilemap, cell);
                let layer = color3_atlas_index_to_layer(atlas_idx)
                    .expect("mountain atlas index must be in TINYWAR_COLOR3_ARRAY_SOURCES");
                Some(tile_data_layer(
                    layer,
                    Color::srgba(1.0, 1.0, 1.0, TINYWAR_MOUNTAIN_ALPHA),
                ))
            } else {
                None
            };
            tile_data_vec.push(td);
        }
    }

    let entity = commands
        .spawn((
            Name::new("TinywarMountainTilemap"),
            TinywarMountainTilemap,
            TilemapChunk {
                chunk_size: UVec2::new(chunk_w, chunk_h),
                tile_display_size: tile_display_size(),
                tileset,
                ..default()
            },
            TilemapChunkTileData(tile_data_vec),
            Transform::from_translation(Vec3::new(0.0, 0.0, TINYWAR_MOUNTAIN_Z)),
        ))
        .id();
    commands.entity(parent).add_child(entity);
}

fn shore_tile_index(tilemap: &TileMap, cell: IVec2) -> u32 {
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

fn mountain_tile_index(tilemap: &TileMap, cell: IVec2) -> u32 {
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
