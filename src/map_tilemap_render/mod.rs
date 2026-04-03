//! Рендер процедурной карты: Kenney + Tinywar слои через [`TilemapChunk`], пена берега спрайтами.

mod assets;
mod components;
mod foam;
mod kenney;
mod tinywar;

pub use assets::{
    TerrainTextureFilterApplied, TerrainTilemapAssets, apply_terrain_texture_filter,
};
pub use foam::animate_shore_foam;

use bevy::image::ImageSampler;
use bevy::prelude::*;

use crate::map::{MapGridDimensions, TileMap};

pub fn spawn_tilemap_terrain(
    commands: &mut Commands,
    parent: Entity,
    tilemap: &TileMap,
    assets: &TerrainTilemapAssets,
    grid: &MapGridDimensions,
    images: &mut Assets<Image>,
) {
    if kenney::try_spawn_base(commands, parent, tilemap, images, &assets.texture) {
        // ok
    } else {
        warn!(
            "Kenney terrain texture missing or unsupported; base ground layer not spawned (Tinywar layers still spawn)."
        );
    }

    let water_tileset = images
        .get(&assets.tinywar_water_texture)
        .and_then(tinywar::build_water_array)
        .map(|mut img| {
            img.sampler = ImageSampler::nearest();
            images.add(img)
        });
    let color3_tileset = images
        .get(&assets.tinywar_shore_texture)
        .and_then(tinywar::build_color3_array)
        .map(|mut img| {
            img.sampler = ImageSampler::nearest();
            images.add(img)
        });

    if let Some(h) = water_tileset {
        tinywar::spawn_water(commands, parent, tilemap, h);
    } else {
        warn!("Tinywar water texture missing or invalid; water overlay not spawned.");
    }
    if let Some(h) = color3_tileset {
        let h_mountain = h.clone();
        tinywar::spawn_grass(commands, parent, tilemap, h);
        tinywar::spawn_mountain(commands, parent, tilemap, h_mountain);
    } else {
        warn!("Tinywar Tilemap_color3 texture missing or invalid; grass/mountain overlays not spawned.");
    }

    foam::spawn_shore_foam(commands, parent, tilemap, assets, grid);
}
