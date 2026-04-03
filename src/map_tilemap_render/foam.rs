use bevy::prelude::*;

use crate::map::{MapGridDimensions, TileKind, TileMap, cell_center_local};

use super::assets::TerrainTilemapAssets;
use super::components::{ShoreFoam, ShoreFoamAnimation};

const TINYWAR_FOAM_FRAMES: usize = 13;
const TINYWAR_FOAM_WORLD_SIZE: f32 = 96.0;
const TINYWAR_FOAM_Z: f32 = 0.34;

pub fn spawn_shore_foam(
    commands: &mut Commands,
    parent: Entity,
    tilemap: &TileMap,
    assets: &TerrainTilemapAssets,
    grid: &MapGridDimensions,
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
                        cell_center_local(cell, grid).x + jitter_x,
                        cell_center_local(cell, grid).y + jitter_y,
                        TINYWAR_FOAM_Z,
                    )),
                ))
                .id();
            commands.entity(parent).add_child(entity);
        }
    }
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

fn splitmix64(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}
