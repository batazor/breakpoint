use bevy::{
    asset::RenderAssetUsages,
    image::{ImageSampler, TextureFormatPixelInfo},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension},
    sprite_render::{TileData, TilemapChunk, TilemapChunkTileData},
};

use crate::map::{TileKind, TileMap, CELL_SIZE};

use super::components::TerrainTilemap;

const KENNEY_TILE_WATER: u32 = 60;
const KENNEY_TILE_GRASS: u32 = 62;
const KENNEY_TILE_DIRT: u32 = 63;
const KENNEY_TILE_SAND: u32 = 65;
const KENNEY_ATLAS_TILE_PX: u32 = 16;
const KENNEY_ATLAS_SPACING_PX: u32 = 1;

const KENNEY_CHUNK_LAYER_GRASS: u16 = 0;
const KENNEY_CHUNK_LAYER_WATER: u16 = 1;
const KENNEY_CHUNK_LAYER_MOUNTAINS: u16 = 2;
const KENNEY_CHUNK_LAYER_SAND: u16 = 3;

fn tile_kind_to_chunk_layer(kind: TileKind) -> u16 {
    match kind {
        TileKind::Grass => KENNEY_CHUNK_LAYER_GRASS,
        TileKind::Water => KENNEY_CHUNK_LAYER_WATER,
        TileKind::Mountains => KENNEY_CHUNK_LAYER_MOUNTAINS,
        TileKind::Sand | TileKind::Shore => KENNEY_CHUNK_LAYER_SAND,
    }
}

pub(crate) fn build_chunk_tileset_array(source: &Image) -> Option<Image> {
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
    let stride = (KENNEY_ATLAS_TILE_PX + KENNEY_ATLAS_SPACING_PX) as usize;
    let cols: u32 = ((w + KENNEY_ATLAS_SPACING_PX as usize) / stride) as u32;

    let tw = KENNEY_ATLAS_TILE_PX as usize;
    let th = KENNEY_ATLAS_TILE_PX as usize;
    let layers: [u32; 4] = [
        KENNEY_TILE_GRASS,
        KENNEY_TILE_WATER,
        KENNEY_TILE_DIRT,
        KENNEY_TILE_SAND,
    ];
    let mut out = vec![0u8; tw * th * ps * layers.len()];

    for (layer, &atlas_idx) in layers.iter().enumerate() {
        let col = (atlas_idx % cols) as usize;
        let row = (atlas_idx / cols) as usize;
        let src_x0 = col * stride;
        let src_y0 = row * stride;
        for dy in 0..th {
            for dx in 0..tw {
                let sx = src_x0 + dx;
                let sy = src_y0 + dy;
                if sx >= w || sy >= h {
                    continue;
                }
                let src_off = (sy * w + sx) * ps;
                let dst_off = layer * tw * th * ps + dy * tw * ps + dx * ps;
                out[dst_off..dst_off + ps].copy_from_slice(&data[src_off..src_off + ps]);
            }
        }
    }

    Some(Image::new(
        Extent3d {
            width: KENNEY_ATLAS_TILE_PX,
            height: KENNEY_ATLAS_TILE_PX,
            depth_or_array_layers: layers.len() as u32,
        },
        TextureDimension::D2,
        out,
        format,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    ))
}

pub(crate) fn try_spawn_base(
    commands: &mut Commands,
    parent: Entity,
    tilemap: &TileMap,
    images: &mut Assets<Image>,
    terrain_texture: &Handle<Image>,
) -> bool {
    let Some(mut array_image) = images.get(terrain_texture).and_then(build_chunk_tileset_array)
    else {
        return false;
    };
    array_image.sampler = ImageSampler::nearest();
    let tileset = images.add(array_image);
    let chunk_w = tilemap.width;
    let chunk_h = tilemap.height;
    let tile_display = UVec2::new(CELL_SIZE.x as u32, CELL_SIZE.y as u32);
    let mut tile_data_vec = Vec::with_capacity((chunk_w * chunk_h) as usize);
    for y in 0..chunk_h {
        for x in 0..chunk_w {
            let kind = tilemap.tiles[(y * chunk_w + x) as usize];
            tile_data_vec.push(Some(TileData::from_tileset_index(
                tile_kind_to_chunk_layer(kind),
            )));
        }
    }
    let terrain_entity = commands
        .spawn((
            Name::new("TerrainTilemap"),
            TerrainTilemap,
            TilemapChunk {
                chunk_size: UVec2::new(chunk_w, chunk_h),
                tile_display_size: tile_display,
                tileset,
                ..default()
            },
            TilemapChunkTileData(tile_data_vec),
            Transform::default(),
        ))
        .id();
    commands.entity(parent).add_child(terrain_entity);
    true
}
