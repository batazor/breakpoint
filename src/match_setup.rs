use bevy::prelude::*;
use game_types::{GameBalance, StartingResources};
use std::collections::HashMap;

use crate::{
    buildings::{
        Building, BuildingFootprint, BuildingKind, HouseVariant, spawn_completed_building,
    },
    bushes::Bush,
    dev_scenario_menu::{ActiveDevScenario, DevScenarioKind},
    factions::{
        Faction, FactionDiplomacy, FactionKind, FactionPower, Player, PlayerId,
        generated_faction_diplomacy,
    },
    map::{MapGridDimensions, MapRootEntity, TileKind, TileMap},
    npcs::{NpcAssets, NpcKind, spawn_npc},
    resources::{Stockpile, queue_despawn_if_exists},
    rocks::Rock,
    start_menu::StartMenuState,
    trees::Tree,
};
use sheep::MoverOccupancy;

#[derive(Clone, Copy)]
struct StartingBuilding {
    kind: BuildingKind,
    level: u8,
    origin_offset: IVec2,
}

#[derive(Clone, Copy)]
struct StartingUnit {
    kind: NpcKind,
    count: usize,
    cell_offset: IVec2,
}

#[derive(Clone)]
struct GameStartProfile {
    player_id: PlayerId,
    kind: FactionKind,
    name: &'static str,
    stockpile: Stockpile,
    buildings: &'static [StartingBuilding],
    units: &'static [StartingUnit],
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct FactionStartSummary {
    pub player_id: PlayerId,
    pub faction_name: String,
    pub kind: FactionKind,
    pub building_summary: Vec<String>,
    pub unit_summary: Vec<String>,
}

#[derive(Resource, Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct MatchSetup {
    pub factions: Vec<FactionStartSummary>,
}

const INITIAL_PLAYER_COUNT: u32 = 3;

pub(crate) const MAX_FACTION_DISPLAY_NAME_LEN: usize = 32;

pub(crate) fn resolved_faction_name_from_menu(
    menu: &StartMenuState,
    default_name: &str,
    player_id: PlayerId,
) -> String {
    let idx = player_id.0 as usize;
    let Some(raw) = menu.faction_name_overrides.get(idx) else {
        return default_name.to_string();
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return default_name.to_string();
    }
    trimmed.chars().take(MAX_FACTION_DISPLAY_NAME_LEN).collect()
}

/// Iron Banner — harder start: one pioneer, no prefab base, extra supplies in the stockpile.
const IRON_BANNER_BUILDINGS: &[StartingBuilding] = &[];
const IRON_BANNER_UNITS: &[StartingUnit] = &[StartingUnit {
    kind: NpcKind::Settler,
    count: 1,
    cell_offset: IVec2::new(2, 5),
}];
const HUMAN_TWO_BUILDINGS: &[StartingBuilding] = &[StartingBuilding {
    kind: BuildingKind::Castle,
    level: 1,
    origin_offset: IVec2::new(0, 0),
}];
const HUMAN_TWO_UNITS: &[StartingUnit] = &[StartingUnit {
    kind: NpcKind::Settler,
    count: 2,
    cell_offset: IVec2::new(2, 5),
}];
const ORC_BUILDINGS: &[StartingBuilding] = &[
    StartingBuilding {
        kind: BuildingKind::OrcHouse,
        level: 1,
        origin_offset: IVec2::new(0, 0),
    },
    StartingBuilding {
        kind: BuildingKind::OrcTower,
        level: 1,
        origin_offset: IVec2::new(2, 0),
    },
];
const ORC_UNITS: &[StartingUnit] = &[
    StartingUnit {
        kind: NpcKind::Goblin,
        count: 2,
        cell_offset: IVec2::new(1, 2),
    },
    StartingUnit {
        kind: NpcKind::Tnt,
        count: 1,
        cell_offset: IVec2::new(3, 2),
    },
];

fn stockpile_from_starting_resources(resources: StartingResources) -> Stockpile {
    Stockpile {
        food: resources.food,
        wood: resources.wood,
        stone: resources.stone,
        gold: resources.gold,
    }
}

fn iron_banner_starting_stockpile(balance: &GameBalance) -> Stockpile {
    let base = stockpile_from_starting_resources(balance.starting_resources.human);
    Stockpile {
        food: base.food.saturating_add(32),
        wood: base.wood.saturating_add(64),
        stone: base.stone.saturating_add(24),
        gold: base.gold.saturating_add(40),
    }
}

fn game_start_profiles(balance: &GameBalance) -> [GameStartProfile; INITIAL_PLAYER_COUNT as usize] {
    let human_stockpile = stockpile_from_starting_resources(balance.starting_resources.human);
    let orc_stockpile = stockpile_from_starting_resources(balance.starting_resources.orc);
    [
        GameStartProfile {
            player_id: PlayerId(0),
            kind: FactionKind::Human,
            name: "Iron Banner",
            stockpile: iron_banner_starting_stockpile(balance),
            buildings: IRON_BANNER_BUILDINGS,
            units: IRON_BANNER_UNITS,
        },
        GameStartProfile {
            player_id: PlayerId(1),
            kind: FactionKind::Human,
            name: "Ash Crown",
            stockpile: human_stockpile,
            buildings: HUMAN_TWO_BUILDINGS,
            units: HUMAN_TWO_UNITS,
        },
        GameStartProfile {
            player_id: PlayerId(2),
            kind: FactionKind::Orc,
            name: "Gor Maw",
            stockpile: orc_stockpile,
            buildings: ORC_BUILDINGS,
            units: ORC_UNITS,
        },
    ]
}

fn profile_summary(profile: &GameStartProfile, display_name: String) -> FactionStartSummary {
    FactionStartSummary {
        player_id: profile.player_id,
        faction_name: display_name,
        kind: profile.kind,
        building_summary: profile
            .buildings
            .iter()
            .map(|building| {
                if building.level > 1 {
                    format!("{} Lv{}", building.kind.label(), building.level)
                } else {
                    building.kind.label().to_string()
                }
            })
            .collect(),
        unit_summary: profile
            .units
            .iter()
            .map(|unit| {
                if unit.count > 1 {
                    format!("{} x{}", unit.kind.label(), unit.count)
                } else {
                    unit.kind.label().to_string()
                }
            })
            .collect(),
    }
}

/// Dev Fight: every player is at war with every other player (diplomacy score ≤ −40 ⇒ Enemy).
fn free_for_all_diplomacy(self_id: PlayerId) -> HashMap<PlayerId, i16> {
    let mut scores = HashMap::new();
    for other in 0..INITIAL_PLAYER_COUNT {
        let other_id = PlayerId(other);
        if other_id == self_id {
            continue;
        }
        scores.insert(other_id, -100);
    }
    scores
}

pub fn setup_players(
    mut commands: Commands,
    balance: Res<GameBalance>,
    menu: Res<StartMenuState>,
    scenario: Res<ActiveDevScenario>,
) {
    let profiles_all = game_start_profiles(&balance);
    let profiles: &[GameStartProfile] = if matches!(
        scenario.0,
        Some(DevScenarioKind::Textures)
            | Some(DevScenarioKind::Combat)
            | Some(DevScenarioKind::Quests)
    ) {
        &profiles_all[..1]
    } else {
        &profiles_all[..]
    };
    let match_setup = MatchSetup {
        factions: profiles
            .iter()
            .map(|p| {
                let display = resolved_faction_name_from_menu(&menu, p.name, p.player_id);
                profile_summary(p, display)
            })
            .collect(),
    };
    for profile in profiles {
        let name = resolved_faction_name_from_menu(&menu, profile.name, profile.player_id);
        commands.spawn((
            Player,
            profile.player_id,
            Faction {
                name,
                kind: profile.kind,
            },
            FactionPower::default(),
            FactionDiplomacy {
                scores: if matches!(scenario.0, Some(DevScenarioKind::Fight)) {
                    free_for_all_diplomacy(profile.player_id)
                } else {
                    generated_faction_diplomacy(profile.player_id, &balance)
                },
            },
            profile.stockpile,
        ));
    }
    commands.insert_resource(match_setup);
}

fn faction_anchor_cell(slot: usize, tilemap: &TileMap) -> IVec2 {
    match slot {
        0 => IVec2::new(4, 4),
        1 => IVec2::new(tilemap.width as i32 - 10, 4),
        _ => IVec2::new(tilemap.width as i32 / 2 - 1, tilemap.height as i32 - 8),
    }
}

fn overlaps_existing_footprints(
    footprint: BuildingFootprint,
    existing_buildings: &Query<&BuildingFootprint, With<Building>>,
    blocked: &std::collections::HashSet<IVec2>,
) -> bool {
    if footprint.cells().any(|cell| blocked.contains(&cell)) {
        return true;
    }
    existing_buildings.iter().any(|occupied| {
        occupied.cells().any(|cell| {
            cell.x >= footprint.origin.x
                && cell.y >= footprint.origin.y
                && cell.x < footprint.origin.x + footprint.size.x as i32
                && cell.y < footprint.origin.y + footprint.size.y as i32
        })
    })
}

fn can_place_start_building(
    tilemap: &TileMap,
    occupancy: &MoverOccupancy,
    existing_buildings: &Query<&BuildingFootprint, With<Building>>,
    blocked: &std::collections::HashSet<IVec2>,
    origin: IVec2,
    size: UVec2,
) -> bool {
    if origin.x < 0
        || origin.y < 0
        || origin.x + size.x as i32 > tilemap.width as i32
        || origin.y + size.y as i32 > tilemap.height as i32
    {
        return false;
    }

    let footprint = BuildingFootprint { origin, size };
    if overlaps_existing_footprints(footprint, existing_buildings, blocked) {
        return false;
    }

    footprint.cells().all(|cell| {
        tilemap.get(cell) == Some(TileKind::Grass)
            && occupancy.is_free(cell)
            && !blocked.contains(&cell)
    })
}

fn nearest_building_origin(
    desired_origin: IVec2,
    size: UVec2,
    tilemap: &TileMap,
    occupancy: &MoverOccupancy,
    existing_buildings: &Query<&BuildingFootprint, With<Building>>,
    blocked: &std::collections::HashSet<IVec2>,
) -> Option<IVec2> {
    let max_radius = tilemap.width.max(tilemap.height) as i32;
    for radius in 0..=max_radius {
        for y in desired_origin.y - radius..=desired_origin.y + radius {
            for x in desired_origin.x - radius..=desired_origin.x + radius {
                if radius > 0
                    && x > desired_origin.x - radius
                    && x < desired_origin.x + radius
                    && y > desired_origin.y - radius
                    && y < desired_origin.y + radius
                {
                    continue;
                }
                let origin = IVec2::new(x, y);
                if can_place_start_building(
                    tilemap,
                    occupancy,
                    existing_buildings,
                    blocked,
                    origin,
                    size,
                ) {
                    return Some(origin);
                }
            }
        }
    }
    None
}

pub fn nearest_free_unit_cell(
    desired_cell: IVec2,
    tilemap: &TileMap,
    occupancy: &mut MoverOccupancy,
    blocked: &std::collections::HashSet<IVec2>,
) -> Option<IVec2> {
    let max_radius = tilemap.width.max(tilemap.height) as i32;
    for radius in 0..=max_radius {
        for y in desired_cell.y - radius..=desired_cell.y + radius {
            for x in desired_cell.x - radius..=desired_cell.x + radius {
                if radius > 0
                    && x > desired_cell.x - radius
                    && x < desired_cell.x + radius
                    && y > desired_cell.y - radius
                    && y < desired_cell.y + radius
                {
                    continue;
                }
                let cell = IVec2::new(x, y);
                if cell.x < 0
                    || cell.y < 0
                    || cell.x >= tilemap.width as i32
                    || cell.y >= tilemap.height as i32
                {
                    continue;
                }
                if tilemap.get(cell) != Some(TileKind::Grass) || blocked.contains(&cell) {
                    continue;
                }
                if occupancy.try_occupy(cell) {
                    return Some(cell);
                }
            }
        }
    }
    None
}

fn clear_props_in_footprint(
    commands: &mut Commands,
    footprint: BuildingFootprint,
    trees: &Query<(Entity, &Tree)>,
    bushes: &Query<(Entity, &Bush)>,
    rocks: &Query<(Entity, &Rock)>,
) {
    let footprint_cells = footprint.cells().collect::<std::collections::HashSet<_>>();
    for (entity, tree) in trees {
        if footprint_cells.contains(&tree.cell) {
            queue_despawn_if_exists(commands, entity);
        }
    }
    for (entity, bush) in bushes {
        if footprint_cells.contains(&bush.cell) {
            queue_despawn_if_exists(commands, entity);
        }
    }
    for (entity, rock) in rocks {
        if footprint_cells.contains(&rock.cell) {
            queue_despawn_if_exists(commands, entity);
        }
    }
}

pub fn setup_faction_starts(
    mut commands: Commands,
    balance: Res<GameBalance>,
    npc_assets: Res<NpcAssets>,
    map_root: Res<MapRootEntity>,
    tilemap: Res<TileMap>,
    grid: Res<MapGridDimensions>,
    mut occupancy: ResMut<MoverOccupancy>,
    scenario: Res<ActiveDevScenario>,
    players: Query<(&PlayerId, &Faction), With<Player>>,
    existing_buildings: Query<&BuildingFootprint, With<Building>>,
    trees: Query<(Entity, &Tree)>,
    bushes: Query<(Entity, &Bush)>,
    rocks: Query<(Entity, &Rock)>,
) {
    let textures_no_units = matches!(
        scenario.0,
        Some(DevScenarioKind::Textures)
            | Some(DevScenarioKind::Combat)
            | Some(DevScenarioKind::Quests)
    );
    let mut blocked = std::collections::HashSet::new();

    for (slot, profile) in game_start_profiles(&balance).into_iter().enumerate() {
        let Some((owner, faction)) = players
            .iter()
            .find(|(owner, faction)| **owner == profile.player_id && faction.kind == profile.kind)
        else {
            continue;
        };
        let anchor = faction_anchor_cell(slot, &tilemap);

        for building in profile.buildings {
            let definition = crate::buildings::building_definition(building.kind);
            let desired_origin = anchor + building.origin_offset;
            let Some(origin) = nearest_building_origin(
                desired_origin,
                definition.footprint,
                &tilemap,
                &occupancy,
                &existing_buildings,
                &blocked,
            ) else {
                continue;
            };
            let footprint = BuildingFootprint {
                origin,
                size: definition.footprint,
            };
            clear_props_in_footprint(&mut commands, footprint, &trees, &bushes, &rocks);
            blocked.extend(footprint.cells());
            let house_variant =
                matches!(building.kind, BuildingKind::House).then_some(HouseVariant(1));
            let _ = spawn_completed_building(
                &mut commands,
                map_root.0,
                building.kind,
                building.level,
                *owner,
                footprint,
                house_variant,
            );
        }

        if !textures_no_units {
            let mut spawn_index = (owner.0 as usize) * 100;
            for unit in profile.units {
                for i in 0..unit.count {
                    let desired_cell = anchor + unit.cell_offset + IVec2::new(i as i32, 0);
                    let Some(cell) =
                        nearest_free_unit_cell(desired_cell, &tilemap, &mut occupancy, &blocked)
                    else {
                        continue;
                    };
                    let _ = spawn_npc(
                        &mut commands,
                        map_root.0,
                        &balance,
                        &npc_assets,
                        unit.kind,
                        cell,
                        spawn_index,
                        *owner,
                        &grid,
                    );
                    spawn_index += 1;
                }
            }
        }

        info!("spawned start profile for faction {}", faction.name);
    }
}
