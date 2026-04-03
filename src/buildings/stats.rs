use bevy::prelude::Handle;

use super::assets::BuildingAssets;
use super::constants::*;
use super::types::{BuildCost, BuildingDefinition, BuildingKind, HouseVariant};

pub(crate) fn archery_upgrade_cost(next_level: u8) -> BuildCost {
    BuildCost {
        food: 0,
        wood: 40 + next_level as u32 * 12,
        stone: 18 + next_level as u32 * 8,
        gold: 4 + next_level as u32 * 2,
    }
}

pub(crate) fn archery_upgrade_time_secs(next_level: u8) -> f32 {
    ARCHERY_UPGRADE_TIME_BASE_SECS + next_level as f32 * 3.0
}

pub(crate) fn barracks_upgrade_cost(next_level: u8) -> BuildCost {
    BuildCost {
        food: 0,
        wood: 48 + next_level as u32 * 14,
        stone: 24 + next_level as u32 * 10,
        gold: 6 + next_level as u32 * 2,
    }
}

pub(crate) fn barracks_upgrade_time_secs(next_level: u8) -> f32 {
    BARRACKS_UPGRADE_TIME_BASE_SECS + next_level as f32 * 3.0
}

pub(crate) fn castle_upgrade_cost(next_level: u8) -> BuildCost {
    BuildCost {
        food: 0,
        wood: 130 + next_level as u32 * 45,
        stone: 100 + next_level as u32 * 38,
        gold: 28 + next_level as u32 * 12,
    }
}

pub(crate) fn castle_upgrade_time_secs(next_level: u8) -> f32 {
    CASTLE_UPGRADE_TIME_BASE_SECS + next_level as f32 * 8.0
}

pub(crate) fn tower_upgrade_cost(next_level: u8) -> BuildCost {
    BuildCost {
        food: 0,
        wood: 34 + next_level as u32 * 9,
        stone: 105 + next_level as u32 * 28,
        gold: 10 + next_level as u32 * 4,
    }
}

pub(crate) fn tower_upgrade_time_secs(next_level: u8) -> f32 {
    TOWER_UPGRADE_TIME_BASE_SECS + next_level as f32 * 5.0
}

pub(crate) fn building_definition(kind: BuildingKind) -> BuildingDefinition {
    match kind {
        BuildingKind::Archery => BuildingDefinition::archery(),
        BuildingKind::Barracks => BuildingDefinition::barracks(),
        BuildingKind::Bed => BuildingDefinition::bed(),
        BuildingKind::Campfire => BuildingDefinition::campfire(),
        BuildingKind::Castle => BuildingDefinition::castle(),
        BuildingKind::Garden => BuildingDefinition::garden(),
        BuildingKind::House => BuildingDefinition::house(),
        BuildingKind::Tent => BuildingDefinition::tent(),
        BuildingKind::OrcHouse => BuildingDefinition::orc_house(),
        BuildingKind::OrcTower => BuildingDefinition::orc_tower(),
        BuildingKind::Monastery => BuildingDefinition::monastery(),
        BuildingKind::Tower => BuildingDefinition::tower(),
    }
}

pub(crate) fn building_image(
    kind: BuildingKind,
    house_variant: Option<HouseVariant>,
    destroyed: bool,
    assets: &BuildingAssets,
) -> Handle<bevy::prelude::Image> {
    match kind {
        BuildingKind::Archery => assets.archery.clone(),
        BuildingKind::Barracks => assets.barracks.clone(),
        BuildingKind::Bed => assets.house1.clone(),
        BuildingKind::Campfire => assets.campfire.clone(),
        BuildingKind::Castle => {
            if destroyed {
                assets.castle_destroyed.clone()
            } else {
                assets.castle.clone()
            }
        }
        BuildingKind::Garden => assets.garden_preview.clone(),
        BuildingKind::Tent => assets.tent_sheet.clone(),
        BuildingKind::House => match house_variant.map(|variant| variant.0).unwrap_or(1) {
            _ if destroyed => assets.house_destroyed.clone(),
            2 => assets.house2.clone(),
            3 => assets.house3.clone(),
            _ => assets.house1.clone(),
        },
        BuildingKind::OrcHouse => {
            if destroyed {
                assets.orc_house_destroyed.clone()
            } else {
                assets.orc_house.clone()
            }
        }
        BuildingKind::OrcTower => {
            if destroyed {
                assets.orc_tower_destroyed.clone()
            } else {
                assets.orc_tower.clone()
            }
        }
        BuildingKind::Monastery => assets.monastery.clone(),
        BuildingKind::Tower => {
            if destroyed {
                assets.tower_destroyed.clone()
            } else {
                assets.tower.clone()
            }
        }
    }
}

pub(crate) fn building_hp(kind: BuildingKind) -> u32 {
    building_hp_for_level(kind, 1)
}

pub(crate) fn building_hp_for_level(kind: BuildingKind, level: u8) -> u32 {
    match kind {
        BuildingKind::Archery => ARCHERY_BUILDING_HP,
        BuildingKind::Barracks => BARRACKS_BUILDING_HP,
        BuildingKind::Bed => 80,
        BuildingKind::Campfire => CAMPFIRE_BUILDING_HP,
        BuildingKind::Castle => CASTLE_BUILDING_HP + level.saturating_sub(1) as u32 * 180,
        BuildingKind::Garden => 120,
        BuildingKind::House => HOUSE_BUILDING_HP,
        BuildingKind::Tent => TENT_BUILDING_HP,
        BuildingKind::OrcHouse => ORC_HOUSE_BUILDING_HP,
        BuildingKind::OrcTower => ORC_TOWER_BUILDING_HP,
        BuildingKind::Monastery => MONASTERY_BUILDING_HP,
        BuildingKind::Tower => {
            TOWER_BUILDING_HP + level.saturating_sub(1) as u32 * TOWER_HP_PER_LEVEL
        }
    }
}

pub(crate) fn building_upgrade_cost(kind: BuildingKind, next_level: u8) -> BuildCost {
    match kind {
        BuildingKind::Archery => archery_upgrade_cost(next_level),
        BuildingKind::Barracks => barracks_upgrade_cost(next_level),
        BuildingKind::Castle => castle_upgrade_cost(next_level),
        BuildingKind::Campfire
        | BuildingKind::Bed
        | BuildingKind::Garden
        | BuildingKind::House
        | BuildingKind::Tent
        | BuildingKind::OrcHouse
        | BuildingKind::OrcTower
        | BuildingKind::Monastery => BuildCost::default(),
        BuildingKind::Tower => tower_upgrade_cost(next_level),
    }
}

pub(crate) fn building_upgrade_time_secs(kind: BuildingKind, next_level: u8) -> f32 {
    match kind {
        BuildingKind::Archery => archery_upgrade_time_secs(next_level),
        BuildingKind::Barracks => barracks_upgrade_time_secs(next_level),
        BuildingKind::Castle => castle_upgrade_time_secs(next_level),
        BuildingKind::Campfire
        | BuildingKind::Bed
        | BuildingKind::Garden
        | BuildingKind::House
        | BuildingKind::Tent
        | BuildingKind::OrcHouse
        | BuildingKind::OrcTower
        | BuildingKind::Monastery => 0.0,
        BuildingKind::Tower => tower_upgrade_time_secs(next_level),
    }
}
