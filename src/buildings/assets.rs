use bevy::prelude::*;

use crate::map::{CELL_SIZE, YSort};

/// Четыре тайла палатки в одном листе (2×2 в сетке, не анимация) — `assets/terrain/main_tiles.tsx`, kind=tent.
pub(crate) fn tent_tile_atlas_layout() -> TextureAtlasLayout {
    const COLS: u32 = 57;
    const TW: u32 = 16;
    const TH: u32 = 16;
    const SP: u32 = 1;
    let rect = |id: u32| {
        let col = id % COLS;
        let row = id / COLS;
        let x = col * (TW + SP);
        let y = row * (TH + SP);
        URect {
            min: UVec2::new(x, y),
            max: UVec2::new(x + TW, y + TH),
        }
    };
    let mut layout = TextureAtlasLayout::new_empty(UVec2::new(968, 526));
    for id in [616u32, 617, 673, 674] {
        layout.add_texture(rect(id));
    }
    // Один регион на весь блок 2×2 (для призрака стройки / UI), индекс 4.
    let r616 = rect(616);
    let r674 = rect(674);
    layout.add_texture(URect {
        min: r616.min,
        max: r674.max,
    });
    layout
}

use super::constants::*;
use super::stats::building_image;
use super::types::{BuildingKind, HouseVariant};

#[derive(Resource, Clone)]
pub struct BuildingAssets {
    pub archery: Handle<Image>,
    pub barracks: Handle<Image>,
    pub campfire: Handle<Image>,
    pub campfire_layout: Handle<TextureAtlasLayout>,
    pub castle: Handle<Image>,
    pub castle_destroyed: Handle<Image>,
    pub castle_construction: Handle<Image>,
    pub garden_preview: Handle<Image>,
    pub house_construction: Handle<Image>,
    pub house_destroyed: Handle<Image>,
    pub house1: Handle<Image>,
    pub house2: Handle<Image>,
    pub house3: Handle<Image>,
    pub orc_house: Handle<Image>,
    pub orc_house_destroyed: Handle<Image>,
    pub orc_tower: Handle<Image>,
    pub orc_tower_destroyed: Handle<Image>,
    pub orc_tower_construction: Handle<Image>,
    pub orc_tower_layout: Handle<TextureAtlasLayout>,
    pub monastery: Handle<Image>,
    pub tower: Handle<Image>,
    pub tower_construction: Handle<Image>,
    pub tower_destroyed: Handle<Image>,
    /// Лист с четырьмя тайлами палатки (индексы 0–3 в `tent_layout`).
    pub tent_sheet: Handle<Image>,
    pub tent_layout: Handle<TextureAtlasLayout>,
}

#[derive(Component, Debug, Default)]
pub struct DestroyedBuilding;

pub(crate) fn building_world_size(kind: BuildingKind) -> Vec2 {
    match kind {
        BuildingKind::Archery => {
            Vec2::new(ARCHERY_WORLD_WIDTH, ARCHERY_WORLD_WIDTH * (256.0 / 192.0))
        }
        BuildingKind::Barracks => {
            Vec2::new(ARCHERY_WORLD_WIDTH, ARCHERY_WORLD_WIDTH * (256.0 / 192.0))
        }
        BuildingKind::Bed => Vec2::new(HOUSE_WORLD_WIDTH, HOUSE_WORLD_WIDTH * (192.0 / 128.0)),
        BuildingKind::Campfire => Vec2::splat(CAMPFIRE_WORLD_WIDTH),
        BuildingKind::Castle => Vec2::new(CASTLE_WORLD_WIDTH, CASTLE_WORLD_WIDTH * (256.0 / 320.0)),
        BuildingKind::Garden => CELL_SIZE * Vec2::new(4.0, 4.0),
        BuildingKind::House => Vec2::new(HOUSE_WORLD_WIDTH, HOUSE_WORLD_WIDTH * (192.0 / 128.0)),
        BuildingKind::OrcHouse => Vec2::new(
            ORC_HOUSE_WORLD_WIDTH,
            ORC_HOUSE_WORLD_WIDTH * (192.0 / 128.0),
        ),
        BuildingKind::OrcTower => Vec2::new(
            ORC_TOWER_WORLD_WIDTH,
            ORC_TOWER_WORLD_WIDTH * (192.0 / 128.0),
        ),
        BuildingKind::Monastery => Vec2::new(
            MONASTERY_WORLD_WIDTH,
            MONASTERY_WORLD_WIDTH * (256.0 / 192.0),
        ),
        BuildingKind::Tent => Vec2::splat(TENT_WORLD_WIDTH),
        BuildingKind::Tower => Vec2::new(TOWER_WORLD_WIDTH, TOWER_WORLD_WIDTH * (192.0 / 128.0)),
    }
}

pub(crate) fn building_sprite(kind: BuildingKind, image: Handle<Image>, alpha: f32) -> Sprite {
    let mut sprite = Sprite {
        image,
        custom_size: Some(building_world_size(kind)),
        ..default()
    };
    sprite.color = Color::srgba(1.0, 1.0, 1.0, alpha);
    sprite
}

pub(crate) fn construction_image(
    kind: BuildingKind,
    house_variant: Option<HouseVariant>,
    assets: &BuildingAssets,
) -> Handle<Image> {
    match kind {
        BuildingKind::Castle => assets.castle_construction.clone(),
        BuildingKind::House => assets.house_construction.clone(),
        BuildingKind::OrcTower => assets.orc_tower_construction.clone(),
        BuildingKind::Tower => assets.tower_construction.clone(),
        _ => building_image(kind, house_variant, false, assets),
    }
}

pub(crate) fn configure_building_sprite_visual(
    sprite: &mut Sprite,
    kind: BuildingKind,
    house_variant: Option<HouseVariant>,
    destroyed: bool,
    construction: bool,
    assets: &BuildingAssets,
) {
    let preserved_atlas_index = sprite.texture_atlas.as_ref().map(|atlas| atlas.index);
    sprite.image = if construction {
        construction_image(kind, house_variant, assets)
    } else {
        building_image(kind, house_variant, destroyed, assets)
    };
    sprite.texture_atlas = match (kind, destroyed, construction) {
        (BuildingKind::OrcTower, false, false) => Some(TextureAtlas {
            layout: assets.orc_tower_layout.clone(),
            index: preserved_atlas_index.unwrap_or(0) % 4,
        }),
        (BuildingKind::Campfire, false, false) => Some(TextureAtlas {
            layout: assets.campfire_layout.clone(),
            index: preserved_atlas_index.unwrap_or(0) % 24,
        }),
        (BuildingKind::Tent, _, _) => Some(TextureAtlas {
            layout: assets.tent_layout.clone(),
            index: 4,
        }),
        _ => None,
    };
}

pub(crate) fn building_y_sort() -> YSort {
    YSort {
        base_z: ARCHERY_BUILDING_Z,
    }
}
