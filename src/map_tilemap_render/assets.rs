use bevy::image::ImageSampler;
use bevy::prelude::*;

#[derive(Resource, Clone)]
pub struct TerrainTilemapAssets {
    pub texture: Handle<Image>,
    pub tinywar_water_texture: Handle<Image>,
    pub tinywar_foam_texture: Handle<Image>,
    pub tinywar_foam_layout: Handle<TextureAtlasLayout>,
    pub tinywar_shore_texture: Handle<Image>,
}

#[derive(Resource, Default)]
pub struct TerrainTextureFilterApplied(pub bool);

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
