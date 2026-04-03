use bevy::prelude::*;

#[derive(Component)]
pub struct TerrainTilemap;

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
