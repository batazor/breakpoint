//! Сохранение и загрузка скирмиша (RON в `saves/breakpoint_skirmish.ron`).

use std::collections::HashMap;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use game_types::{GameBalance, Hp, Relations};
use serde::{Deserialize, Serialize};
use sheep::{MoverOccupancy, SheepTreeCanopyCells};

use crate::buildings::{
    Building, BuildingFootprint, BuildingKind, BuildingLevel, HouseVariant,
    spawn_completed_building,
};
use crate::bushes::{Bush, BushVariant, spawn_saved_bush};
use crate::cats::{Cat, CatAssets, spawn_cat};
use crate::ducks::{Duck, DuckDrift, spawn_saved_duck};
use crate::farming::{CropKind, CropPlot, spawn_saved_crop_plot};
use crate::gatherables::{FoodSource, GoldSource, StoneSource, WoodSource};
use crate::gold::{
    GoldMine, GoldMineState, GoldNode, GoldVariant, spawn_saved_gold, spawn_saved_gold_mine,
};
use crate::hud::LocalPlayerId;
use crate::inventory::{EquippedTool, Inventory, ItemKind, ItemStack, WorldItem, spawn_world_item};
use crate::map::{
    GRID_CELLS, MapRootEntity, PendingTilemapOverride, TileMap, world_pos_to_cell,
    world_pos_to_cell_dims,
};
use crate::map_procgen::MapGenConfig;
use crate::match_setup::MatchSetup;
use crate::npcs::{MapCell, Npc, NpcAssets, NpcBuildPower, NpcKind, NpcRole, NpcSkills, spawn_npc};
use crate::quests::{CatPetStatus, QuestJournal};
use crate::resources::{
    Faction, FactionDiplomacy, FactionKind, FactionPower, Player, PlayerId, Stockpile,
};
use crate::rocks::{Rock, RockVariant, spawn_saved_rock};
use crate::start_menu::StartMenuState;
use crate::time_of_day::{GameClock, GameSpeedPreset};
use crate::trees::{register_tree_canopy_cell, Tree, TreeVariant, spawn_saved_tree};

pub const SAVE_VERSION: u32 = 4;
pub const SAVE_FILE_NAME: &str = "breakpoint_skirmish.ron";

#[derive(Resource, Default, Clone)]
pub struct PendingSavePayload(pub Option<SaveGameV2>);

#[derive(Resource, Default, Clone, Copy)]
pub struct PlayingFromSave(pub bool);

#[derive(SystemParam)]
pub struct SaveCaptureQueries<'w, 's> {
    pub players: Query<
        'w,
        's,
        (
            &'static PlayerId,
            &'static Faction,
            &'static Stockpile,
            &'static FactionDiplomacy,
            &'static FactionPower,
        ),
        With<Player>,
    >,
    pub buildings: Query<
        'w,
        's,
        (
            Entity,
            &'static Building,
            &'static BuildingLevel,
            &'static BuildingFootprint,
            &'static PlayerId,
            &'static Hp,
        ),
        With<Building>,
    >,
    pub house_variants: Query<'w, 's, &'static HouseVariant>,
    pub npcs: Query<
        'w,
        's,
        (
            Entity,
            &'static PlayerId,
            &'static NpcKind,
            &'static NpcRole,
            &'static MapCell,
            &'static Hp,
            &'static Inventory,
            &'static Relations,
        ),
        With<Npc>,
    >,
    pub equipped: Query<'w, 's, &'static EquippedTool>,
    pub building_footprints:
        Query<'w, 's, (Entity, &'static Building, &'static BuildingFootprint), With<Building>>,
    pub world_items: Query<'w, 's, (&'static ItemStack, &'static Transform), With<WorldItem>>,
    pub gold_nodes:
        Query<'w, 's, (&'static GoldNode, &'static GoldSource, &'static Transform), With<GoldNode>>,
    pub gold_mines: Query<
        'w,
        's,
        (
            &'static GoldMine,
            &'static GoldSource,
            &'static Hp,
            &'static Transform,
        ),
        With<GoldMine>,
    >,
    pub trees: Query<'w, 's, (&'static Tree, &'static WoodSource, &'static Transform), With<Tree>>,
    pub rocks: Query<'w, 's, (&'static Rock, &'static StoneSource, &'static Transform), With<Rock>>,
    pub bushes: Query<'w, 's, (&'static Bush, &'static WoodSource, &'static Transform), With<Bush>>,
    pub crops: Query<'w, 's, &'static CropPlot>,
    pub cats: Query<'w, 's, (&'static Transform, &'static Hp), With<Cat>>,
    pub ducks: Query<'w, 's, (&'static DuckDrift, &'static FoodSource, &'static Hp), With<Duck>>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SaveGameV2 {
    pub version: u32,
    pub globals: SavedGlobalState,
    pub players: Vec<SavedPlayerSnapshot>,
    pub world: SavedWorldState,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SavedGlobalState {
    pub map_gen: MapGenConfig,
    pub game_clock: GameClock,
    pub game_speed: GameSpeedPreset,
    pub local_player_id: u32,
    pub selected_player_id: u32,
    pub open_diplomacy_on_start: bool,
    pub match_setup: MatchSetup,
    pub quest_journal: QuestJournal,
    #[serde(default)]
    pub cat_pet_status: CatPetStatus,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SavedWorldState {
    pub tilemap: TileMap,
    pub buildings: Vec<SavedBuildingSnapshot>,
    pub npcs: Vec<SavedNpcSnapshot>,
    pub npc_relation_edges: Vec<NpcRelationEdge>,
    pub world_items: Vec<SavedWorldItemSnapshot>,
    pub gold_nodes: Vec<SavedGoldNodeSnapshot>,
    pub gold_mines: Vec<SavedGoldMineSnapshot>,
    pub trees: Vec<SavedTreeSnapshot>,
    pub rocks: Vec<SavedRockSnapshot>,
    pub bushes: Vec<SavedBushSnapshot>,
    pub crops: Vec<SavedCropSnapshot>,
    pub cats: Vec<SavedCatSnapshot>,
    pub ducks: Vec<SavedDuckSnapshot>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SavedPlayerSnapshot {
    pub player_id: u32,
    pub faction_name: String,
    pub faction_kind: FactionKind,
    pub stockpile: Stockpile,
    pub diplomacy_scores: Vec<(u32, i16)>,
    pub power_current: u32,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SavedBuildingSnapshot {
    pub kind: BuildingKind,
    pub level: u8,
    pub owner: u32,
    pub origin: [i32; 2],
    pub size: [u32; 2],
    pub hp_current: u32,
    pub hp_max: u32,
    pub house_variant: Option<u8>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SavedNpcSnapshot {
    pub owner: u32,
    pub kind: NpcKind,
    pub role: NpcRole,
    pub cell: [i32; 2],
    pub hp_current: u32,
    pub hp_max: u32,
    pub inventory: SavedInventoryState,
    pub relations_npc_default: i16,
    pub relations_animal_default: i16,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SavedInventoryState {
    pub stacks: Vec<SavedItemStack>,
    pub equipped: Option<ItemKind>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SavedItemStack {
    pub kind: ItemKind,
    pub amount: u32,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct NpcRelationEdge {
    pub from: usize,
    pub to: usize,
    pub score: i16,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SavedWorldItemSnapshot {
    pub kind: ItemKind,
    pub amount: u32,
    pub translation: [f32; 3],
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SavedGoldNodeSnapshot {
    pub variant: GoldVariant,
    pub frame: usize,
    pub gold_left: u32,
    pub translation: [f32; 3],
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SavedGoldMineSnapshot {
    pub state: GoldMineState,
    pub restore_progress_secs: f32,
    pub gold_left: u32,
    pub hp_current: u32,
    pub hp_max: u32,
    pub translation: [f32; 3],
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SavedTreeSnapshot {
    pub cell: [i32; 2],
    pub variant: TreeVariant,
    pub frame: usize,
    pub anim_step: usize,
    pub wood_left: u32,
    pub translation: [f32; 3],
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SavedRockSnapshot {
    pub cell: [i32; 2],
    pub variant: RockVariant,
    pub stone_left: u32,
    pub translation: [f32; 3],
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SavedBushSnapshot {
    pub cell: [i32; 2],
    pub variant: BushVariant,
    pub frame: usize,
    pub wood_left: u32,
    pub translation: [f32; 3],
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SavedCropSnapshot {
    pub owner: Option<u32>,
    pub crop: CropKind,
    pub cell: [i32; 2],
    pub stage: u8,
    pub growth_elapsed_secs: f32,
    pub yield_amount: u32,
    pub planted_in_garden_origin: Option<[i32; 2]>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SavedCatSnapshot {
    pub cell: [i32; 2],
    pub hp_current: u32,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SavedDuckSnapshot {
    pub cell: [i32; 2],
    pub hp_current: u32,
    pub food_left: u32,
}

pub fn default_save_path() -> PathBuf {
    PathBuf::from("saves").join(SAVE_FILE_NAME)
}

pub fn save_file_exists() -> bool {
    default_save_path().is_file()
}

pub fn load_save_from_default_path() -> Result<SaveGameV2, String> {
    load_save_from_path(&default_save_path())
}

fn validate_save(save: &SaveGameV2) -> Result<(), String> {
    fn validate_cell(cell: [i32; 2], tilemap: &TileMap, label: &str) -> Result<(), String> {
        if cell[0] < 0
            || cell[1] < 0
            || cell[0] >= tilemap.width as i32
            || cell[1] >= tilemap.height as i32
        {
            return Err(format!("{label} at {cell:?} lies outside tilemap"));
        }
        Ok(())
    }

    fn validate_translation(
        translation: [f32; 3],
        tilemap: &TileMap,
        label: &str,
    ) -> Result<(), String> {
        if world_pos_to_cell_dims(
            Vec2::new(translation[0], translation[1]),
            tilemap.width,
            tilemap.height,
        )
        .is_none()
        {
            return Err(format!(
                "{label} at [{}, {}, {}] lies outside tilemap",
                translation[0], translation[1], translation[2]
            ));
        }
        let _ = tilemap;
        Ok(())
    }

    if save.version != SAVE_VERSION {
        return Err(format!(
            "unsupported save version {} (expected {})",
            save.version, SAVE_VERSION
        ));
    }
    let tilemap = &save.world.tilemap;
    if tilemap.width != GRID_CELLS.x || tilemap.height != GRID_CELLS.y {
        return Err(format!(
            "tilemap size {}x{} != expected {}x{}",
            tilemap.width, tilemap.height, GRID_CELLS.x, GRID_CELLS.y
        ));
    }
    let expected = (tilemap.width * tilemap.height) as usize;
    if tilemap.tiles.len() != expected {
        return Err(format!(
            "tile count {} != width*height {}",
            tilemap.tiles.len(),
            expected
        ));
    }
    for building in &save.world.buildings {
        if building.origin[0] < 0
            || building.origin[1] < 0
            || building.origin[0] + building.size[0] as i32 > tilemap.width as i32
            || building.origin[1] + building.size[1] as i32 > tilemap.height as i32
        {
            return Err(format!(
                "building {:?} at {:?} with size {:?} lies outside tilemap",
                building.kind, building.origin, building.size
            ));
        }
    }
    for npc in &save.world.npcs {
        validate_cell(npc.cell, tilemap, &format!("npc {:?}", npc.kind))?;
    }
    for edge in &save.world.npc_relation_edges {
        if edge.from >= save.world.npcs.len() || edge.to >= save.world.npcs.len() {
            return Err(format!(
                "npc relation edge {} -> {} is outside npc list of length {}",
                edge.from,
                edge.to,
                save.world.npcs.len()
            ));
        }
    }
    for tree in &save.world.trees {
        validate_cell(tree.cell, tilemap, "tree")?;
        validate_translation(tree.translation, tilemap, "tree")?;
    }
    for rock in &save.world.rocks {
        validate_cell(rock.cell, tilemap, "rock")?;
        validate_translation(rock.translation, tilemap, "rock")?;
    }
    for bush in &save.world.bushes {
        validate_cell(bush.cell, tilemap, "bush")?;
        validate_translation(bush.translation, tilemap, "bush")?;
    }
    for crop in &save.world.crops {
        validate_cell(crop.cell, tilemap, "crop")?;
    }
    for cat in &save.world.cats {
        validate_cell(cat.cell, tilemap, "cat")?;
    }
    for duck in &save.world.ducks {
        validate_cell(duck.cell, tilemap, "duck")?;
    }
    for item in &save.world.world_items {
        validate_translation(item.translation, tilemap, "world item")?;
    }
    for node in &save.world.gold_nodes {
        validate_translation(node.translation, tilemap, "gold node")?;
    }
    for mine in &save.world.gold_mines {
        validate_translation(mine.translation, tilemap, "gold mine")?;
    }
    Ok(())
}

pub fn write_save_to_default_path(save: &SaveGameV2) -> Result<(), String> {
    write_save_to_path(save, &default_save_path())
}

fn load_save_from_path(path: &Path) -> Result<SaveGameV2, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("read {:?}: {e}", path))?;
    let save: SaveGameV2 = ron::from_str(&text).map_err(|e| format!("parse save: {e}"))?;
    validate_save(&save)?;
    Ok(save)
}

fn write_save_to_path(save: &SaveGameV2, path: &Path) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("create_dir {:?}: {e}", dir))?;
    }
    let pretty = ron::ser::PrettyConfig::new()
        .indentor("  ".to_string())
        .new_line("\n".to_string());
    let body =
        ron::ser::to_string_pretty(save, pretty).map_err(|e| format!("serialize save: {e}"))?;
    let suffix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    let tmp_path = path.with_extension(format!("ron.tmp-{}-{suffix}", std::process::id()));
    let mut file =
        fs::File::create(&tmp_path).map_err(|e| format!("create {:?}: {e}", tmp_path))?;
    file.write_all(body.as_bytes())
        .map_err(|e| format!("write {:?}: {e}", tmp_path))?;
    file.sync_all()
        .map_err(|e| format!("sync {:?}: {e}", tmp_path))?;
    drop(file);
    if let Err(err) = fs::rename(&tmp_path, &path) {
        if err.kind() == ErrorKind::AlreadyExists {
            let _ = fs::remove_file(&path);
            fs::rename(&tmp_path, &path).map_err(|e| format!("replace {:?}: {e}", path))?;
        } else {
            let _ = fs::remove_file(&tmp_path);
            return Err(format!("replace {:?}: {err}", path));
        }
    }
    Ok(())
}

fn capture_globals(
    map_gen: &MapGenConfig,
    clock: &GameClock,
    game_speed: &GameSpeedPreset,
    local_player_id: u32,
    menu: &StartMenuState,
    match_setup: &MatchSetup,
    quest_journal: &QuestJournal,
    cat_pet_status: &CatPetStatus,
) -> SavedGlobalState {
    SavedGlobalState {
        map_gen: map_gen.clone(),
        game_clock: *clock,
        game_speed: *game_speed,
        local_player_id,
        selected_player_id: menu.selected_player.0,
        open_diplomacy_on_start: menu.open_diplomacy_on_start,
        match_setup: match_setup.clone(),
        quest_journal: quest_journal.clone(),
        cat_pet_status: cat_pet_status.clone(),
    }
}

fn capture_players(
    players: &Query<
        (
            &PlayerId,
            &Faction,
            &Stockpile,
            &FactionDiplomacy,
            &FactionPower,
        ),
        With<Player>,
    >,
) -> Vec<SavedPlayerSnapshot> {
    let mut player_snaps = Vec::new();
    for (pid, faction, stock, dip, pow) in players.iter() {
        let diplomacy_scores: Vec<(u32, i16)> =
            dip.scores.iter().map(|(&PlayerId(o), &s)| (o, s)).collect();
        player_snaps.push(SavedPlayerSnapshot {
            player_id: pid.0,
            faction_name: faction.name.clone(),
            faction_kind: faction.kind,
            stockpile: *stock,
            diplomacy_scores,
            power_current: pow.current,
        });
    }
    player_snaps.sort_by_key(|p| p.player_id);
    player_snaps
}

fn capture_world(
    tilemap: &TileMap,
    grid: &crate::map::MapGridDimensions,
    buildings: &Query<
        (
            Entity,
            &Building,
            &BuildingLevel,
            &BuildingFootprint,
            &PlayerId,
            &Hp,
        ),
        With<Building>,
    >,
    house_variants: &Query<&HouseVariant>,
    npcs: &Query<
        (
            Entity,
            &PlayerId,
            &NpcKind,
            &NpcRole,
            &MapCell,
            &Hp,
            &Inventory,
            &Relations,
        ),
        With<Npc>,
    >,
    equipped: &Query<&EquippedTool>,
    building_footprints: &Query<(Entity, &Building, &BuildingFootprint), With<Building>>,
    world_items: &Query<(&ItemStack, &Transform), With<WorldItem>>,
    gold_nodes: &Query<(&GoldNode, &GoldSource, &Transform), With<GoldNode>>,
    gold_mines: &Query<(&GoldMine, &GoldSource, &Hp, &Transform), With<GoldMine>>,
    trees: &Query<(&Tree, &WoodSource, &Transform), With<Tree>>,
    rocks: &Query<(&Rock, &StoneSource, &Transform), With<Rock>>,
    bushes: &Query<(&Bush, &WoodSource, &Transform), With<Bush>>,
    crops: &Query<&CropPlot>,
    cats: &Query<(&Transform, &Hp), With<Cat>>,
    ducks: &Query<(&DuckDrift, &FoodSource, &Hp), With<Duck>>,
) -> SavedWorldState {
    let mut building_snaps = Vec::new();
    for (entity, building, level, footprint, owner, hp) in buildings.iter() {
        let house_variant = house_variants.get(entity).ok().map(|hv| hv.0);
        building_snaps.push(SavedBuildingSnapshot {
            kind: building.kind,
            level: level.0,
            owner: owner.0,
            origin: [footprint.origin.x, footprint.origin.y],
            size: [footprint.size.x, footprint.size.y],
            hp_current: hp.current,
            hp_max: hp.max,
            house_variant,
        });
    }

    let mut npc_rows: Vec<_> = npcs.iter().collect();
    npc_rows.sort_by(|a, b| {
        (a.1.0, a.4.0.x, a.4.0.y, a.0.to_bits()).cmp(&(b.1.0, b.4.0.x, b.4.0.y, b.0.to_bits()))
    });

    let mut entity_to_idx: HashMap<Entity, usize> = HashMap::new();
    for (i, row) in npc_rows.iter().enumerate() {
        entity_to_idx.insert(row.0, i);
    }

    let mut npc_relation_edges = Vec::new();
    for row in &npc_rows {
        let (entity, _, _, _, _, _, _, relations) = row;
        let Some(&from_i) = entity_to_idx.get(entity) else {
            continue;
        };
        for (&target, &score) in &relations.explicit {
            if let Some(&to_i) = entity_to_idx.get(&target) {
                npc_relation_edges.push(NpcRelationEdge {
                    from: from_i,
                    to: to_i,
                    score,
                });
            }
        }
    }

    let mut npc_snaps = Vec::new();
    for row in &npc_rows {
        let (entity, owner, kind, role, cell, hp, inventory, relations) = row;
        let stacks: Vec<SavedItemStack> = inventory
            .stacks
            .iter()
            .map(|s| SavedItemStack {
                kind: s.kind,
                amount: s.amount,
            })
            .collect();
        npc_snaps.push(SavedNpcSnapshot {
            owner: owner.0,
            kind: **kind,
            role: **role,
            cell: [cell.0.x, cell.0.y],
            hp_current: hp.current,
            hp_max: hp.max,
            inventory: SavedInventoryState {
                stacks,
                equipped: equipped.get(*entity).ok().map(|e| e.kind),
            },
            relations_npc_default: relations.npc_default,
            relations_animal_default: relations.animal_default,
        });
    }

    let world_items = world_items
        .iter()
        .map(|(stack, tf)| SavedWorldItemSnapshot {
            kind: stack.kind,
            amount: stack.amount,
            translation: [tf.translation.x, tf.translation.y, tf.translation.z],
        })
        .collect();

    let gold_nodes = gold_nodes
        .iter()
        .map(|(node, source, tf)| SavedGoldNodeSnapshot {
            variant: node.variant,
            frame: node.frame,
            gold_left: source.gold_left,
            translation: [tf.translation.x, tf.translation.y, tf.translation.z],
        })
        .collect();

    let gold_mines = gold_mines
        .iter()
        .map(|(mine, source, hp, tf)| SavedGoldMineSnapshot {
            state: mine.state,
            restore_progress_secs: mine.restore_progress_secs,
            gold_left: source.gold_left,
            hp_current: hp.current,
            hp_max: hp.max,
            translation: [tf.translation.x, tf.translation.y, tf.translation.z],
        })
        .collect();

    let trees = trees
        .iter()
        .map(|(tree, source, tf)| SavedTreeSnapshot {
            cell: [tree.cell.x, tree.cell.y],
            variant: tree.variant,
            frame: tree.frame,
            anim_step: tree.anim_step,
            wood_left: source.wood_left,
            translation: [tf.translation.x, tf.translation.y, tf.translation.z],
        })
        .collect();

    let rocks = rocks
        .iter()
        .map(|(rock, source, tf)| SavedRockSnapshot {
            cell: [rock.cell.x, rock.cell.y],
            variant: rock.variant,
            stone_left: source.stone_left,
            translation: [tf.translation.x, tf.translation.y, tf.translation.z],
        })
        .collect();

    let bushes = bushes
        .iter()
        .map(|(bush, source, tf)| SavedBushSnapshot {
            cell: [bush.cell.x, bush.cell.y],
            variant: bush.variant,
            frame: bush.frame,
            wood_left: source.wood_left,
            translation: [tf.translation.x, tf.translation.y, tf.translation.z],
        })
        .collect();

    let crops = crops
        .iter()
        .map(|crop| {
            let planted_in_garden_origin = crop.planted_in_garden.and_then(|entity| {
                building_footprints
                    .get(entity)
                    .ok()
                    .and_then(|(_, building, footprint)| {
                        (building.kind == BuildingKind::Garden)
                            .then_some([footprint.origin.x, footprint.origin.y])
                    })
            });
            SavedCropSnapshot {
                owner: crop.owner.map(|owner| owner.0),
                crop: crop.crop,
                cell: [crop.cell.x, crop.cell.y],
                stage: crop.stage,
                growth_elapsed_secs: crop.growth_timer.elapsed_secs(),
                yield_amount: crop.yield_amount,
                planted_in_garden_origin,
            }
        })
        .collect();

    let cats = cats
        .iter()
        .filter_map(|(tf, hp)| {
            world_pos_to_cell(tf.translation.truncate(), grid).map(|cell| SavedCatSnapshot {
                cell: [cell.x, cell.y],
                hp_current: hp.current,
            })
        })
        .collect();

    let ducks = ducks
        .iter()
        .map(|(drift, source, hp)| SavedDuckSnapshot {
            cell: [drift.cell.x, drift.cell.y],
            hp_current: hp.current,
            food_left: source.food_left,
        })
        .collect();

    SavedWorldState {
        tilemap: tilemap.clone(),
        buildings: building_snaps,
        npcs: npc_snaps,
        npc_relation_edges,
        world_items,
        gold_nodes,
        gold_mines,
        trees,
        rocks,
        bushes,
        crops,
        cats,
        ducks,
    }
}

fn spawn_index_for_saved_npc(kind: NpcKind, role: NpcRole, fallback: usize) -> usize {
    if kind != NpcKind::Settler {
        return fallback;
    }
    match role {
        NpcRole::Settler => 0,
        NpcRole::Miner => 1,
        NpcRole::Soldier => 2,
        NpcRole::Noble => 3,
        NpcRole::Builder => 4,
        NpcRole::Farmer => 5,
        NpcRole::AnimalKeeper => 6,
        _ => fallback,
    }
}

pub(crate) fn capture_save_snapshot(
    tilemap: &TileMap,
    grid: &crate::map::MapGridDimensions,
    map_gen: &MapGenConfig,
    clock: &GameClock,
    game_speed: &GameSpeedPreset,
    local_player_id: u32,
    menu: &StartMenuState,
    match_setup: &MatchSetup,
    quest_journal: &QuestJournal,
    cat_pet_status: &CatPetStatus,
    players: &Query<
        (
            &PlayerId,
            &Faction,
            &Stockpile,
            &FactionDiplomacy,
            &FactionPower,
        ),
        With<Player>,
    >,
    buildings: &Query<
        (
            Entity,
            &Building,
            &BuildingLevel,
            &BuildingFootprint,
            &PlayerId,
            &Hp,
        ),
        With<Building>,
    >,
    house_variants: &Query<&HouseVariant>,
    npcs: &Query<
        (
            Entity,
            &PlayerId,
            &NpcKind,
            &NpcRole,
            &MapCell,
            &Hp,
            &Inventory,
            &Relations,
        ),
        With<Npc>,
    >,
    equipped: &Query<&EquippedTool>,
    building_footprints: &Query<(Entity, &Building, &BuildingFootprint), With<Building>>,
    world_items: &Query<(&ItemStack, &Transform), With<WorldItem>>,
    gold_nodes: &Query<(&GoldNode, &GoldSource, &Transform), With<GoldNode>>,
    gold_mines: &Query<(&GoldMine, &GoldSource, &Hp, &Transform), With<GoldMine>>,
    trees: &Query<(&Tree, &WoodSource, &Transform), With<Tree>>,
    rocks: &Query<(&Rock, &StoneSource, &Transform), With<Rock>>,
    bushes: &Query<(&Bush, &WoodSource, &Transform), With<Bush>>,
    crops: &Query<&CropPlot>,
    cats: &Query<(&Transform, &Hp), With<Cat>>,
    ducks: &Query<(&DuckDrift, &FoodSource, &Hp), With<Duck>>,
) -> SaveGameV2 {
    SaveGameV2 {
        version: SAVE_VERSION,
        globals: capture_globals(
            map_gen,
            clock,
            game_speed,
            local_player_id,
            menu,
            match_setup,
            quest_journal,
            cat_pet_status,
        ),
        players: capture_players(players),
        world: capture_world(
            tilemap,
            grid,
            buildings,
            house_variants,
            npcs,
            equipped,
            building_footprints,
            world_items,
            gold_nodes,
            gold_mines,
            trees,
            rocks,
            bushes,
            crops,
            cats,
            ducks,
        ),
    }
}

pub fn save_game_hotkey(
    keys: Res<ButtonInput<KeyCode>>,
    tilemap: Res<TileMap>,
    grid: Res<crate::map::MapGridDimensions>,
    map_gen: Res<MapGenConfig>,
    clock: Res<GameClock>,
    game_speed: Res<GameSpeedPreset>,
    local: Res<LocalPlayerId>,
    menu: Res<StartMenuState>,
    match_setup: Res<MatchSetup>,
    quest_journal: Res<QuestJournal>,
    cat_pet_status: Res<CatPetStatus>,
    queries: SaveCaptureQueries,
) {
    if !keys.just_pressed(KeyCode::F5) {
        return;
    }
    let save = capture_save_snapshot(
        &tilemap,
        &grid,
        &map_gen,
        &clock,
        &game_speed,
        local.0,
        &menu,
        &match_setup,
        &quest_journal,
        &cat_pet_status,
        &queries.players,
        &queries.buildings,
        &queries.house_variants,
        &queries.npcs,
        &queries.equipped,
        &queries.building_footprints,
        &queries.world_items,
        &queries.gold_nodes,
        &queries.gold_mines,
        &queries.trees,
        &queries.rocks,
        &queries.bushes,
        &queries.crops,
        &queries.cats,
        &queries.ducks,
    );
    match write_save_to_default_path(&save) {
        Ok(()) => info!("Game saved to {:?}.", default_save_path()),
        Err(e) => warn!("Save failed: {e}"),
    }
}

/// Перед `setup_tile_map`: подставить карту из сохранения.
pub fn sync_tilemap_override_from_pending_payload(
    payload: Res<PendingSavePayload>,
    mut over: ResMut<PendingTilemapOverride>,
) {
    if let Some(save) = payload.0.as_ref() {
        over.0 = Some(save.world.tilemap.clone());
    }
}

pub fn apply_pending_save_globals(
    payload: Res<PendingSavePayload>,
    mut map_gen: ResMut<MapGenConfig>,
    mut clock: ResMut<GameClock>,
    mut game_speed: ResMut<GameSpeedPreset>,
    mut local: ResMut<LocalPlayerId>,
    mut menu: ResMut<StartMenuState>,
    mut quest_journal: ResMut<QuestJournal>,
    mut cat_pet_status: ResMut<CatPetStatus>,
    mut commands: Commands,
) {
    let Some(save) = payload.0.as_ref() else {
        return;
    };
    *map_gen = save.globals.map_gen.clone();
    *clock = save.globals.game_clock;
    *game_speed = save.globals.game_speed;
    local.0 = save.globals.local_player_id;
    menu.selected_player = PlayerId(save.globals.selected_player_id);
    menu.open_diplomacy_on_start = save.globals.open_diplomacy_on_start;
    *quest_journal = save.globals.quest_journal.clone();
    *cat_pet_status = save.globals.cat_pet_status.clone();
    commands.insert_resource(save.globals.match_setup.clone());
}

pub fn apply_pending_save_players(
    payload: Res<PendingSavePayload>,
    mut q: Query<
        (
            &PlayerId,
            &mut Faction,
            &mut Stockpile,
            &mut FactionDiplomacy,
            &mut FactionPower,
        ),
        With<Player>,
    >,
) {
    let Some(save) = payload.0.as_ref() else {
        return;
    };
    for row in &save.players {
        for (pid, mut faction, mut stock, mut dip, mut pow) in q.iter_mut() {
            if pid.0 != row.player_id {
                continue;
            }
            faction.name = row.faction_name.clone();
            faction.kind = row.faction_kind;
            *stock = row.stockpile;
            dip.scores.clear();
            for (other, score) in &row.diplomacy_scores {
                dip.scores.insert(PlayerId(*other), *score);
            }
            pow.current = row.power_current;
            break;
        }
    }
}

pub fn spawn_world_from_save(
    mut commands: Commands,
    payload: Res<PendingSavePayload>,
    mut occupancy: ResMut<MoverOccupancy>,
    map_root: Res<MapRootEntity>,
    grid: Res<crate::map::MapGridDimensions>,
    balance: Res<GameBalance>,
    npc_assets: Res<NpcAssets>,
    mut relations_q: Query<&mut Relations>,
    mut inventory_q: Query<&mut Inventory>,
    mut hp_q: Query<&mut Hp>,
) {
    let Some(save) = payload.0.as_ref() else {
        return;
    };
    let world = &save.world;

    for b in &world.buildings {
        let origin = IVec2::new(b.origin[0], b.origin[1]);
        let size = UVec2::new(b.size[0], b.size[1]);
        let footprint = BuildingFootprint { origin, size };
        for c in footprint.cells() {
            occupancy.force_occupy(c);
        }
        let house_variant = b.house_variant.map(HouseVariant);
        let e = spawn_completed_building(
            &mut commands,
            map_root.0,
            b.kind,
            b.level,
            PlayerId(b.owner),
            footprint,
            house_variant,
        );
        if let Ok(mut hp) = hp_q.get_mut(e) {
            hp.current = b.hp_current;
            hp.max = b.hp_max.max(1);
        }
    }

    let mut spawned_entities: Vec<Entity> = Vec::with_capacity(world.npcs.len());
    for (idx, n) in world.npcs.iter().enumerate() {
        let cell = IVec2::new(n.cell[0], n.cell[1]);
        occupancy.force_occupy(cell);
        let e = spawn_npc(
            &mut commands,
            map_root.0,
            &balance,
            &npc_assets,
            n.kind,
            cell,
            spawn_index_for_saved_npc(n.kind, n.role, idx),
            PlayerId(n.owner),
            &grid,
        );
        spawned_entities.push(e);

        if let Ok(mut inv) = inventory_q.get_mut(e) {
            inv.stacks.clear();
            for s in &n.inventory.stacks {
                inv.stacks.push(ItemStack::new(s.kind, s.amount));
            }
        }
        if let Ok(mut hp) = hp_q.get_mut(e) {
            hp.current = n.hp_current;
            hp.max = n.hp_max.max(1);
        }
        let skills = NpcSkills::from_role(n.role);
        let equipped = n.inventory.equipped;
        commands.entity(e).insert((
            n.role,
            skills,
            n.role.traits(),
            NpcBuildPower {
                speed_multiplier: equipped
                    .and_then(|tool| tool.tool_spec())
                    .map(|spec| spec.build_speed_multiplier)
                    .unwrap_or(1.0)
                    * skills.construction_speed_multiplier(),
            },
        ));
        commands.entity(e).remove::<EquippedTool>();
        if let Some(kind) = equipped {
            commands.entity(e).insert(EquippedTool { kind });
        }
        if let Ok(mut rel) = relations_q.get_mut(e) {
            rel.npc_default = n.relations_npc_default;
            rel.animal_default = n.relations_animal_default;
            rel.explicit.clear();
        }
    }

    for edge in &world.npc_relation_edges {
        let Some(&from_e) = spawned_entities.get(edge.from) else {
            continue;
        };
        let Some(&to_e) = spawned_entities.get(edge.to) else {
            continue;
        };
        if let Ok(mut rel) = relations_q.get_mut(from_e) {
            rel.explicit.insert(to_e, edge.score);
        }
    }
}

fn saved_translation(translation: [f32; 3]) -> Vec3 {
    Vec3::new(translation[0], translation[1], translation[2])
}

pub fn restore_saved_world_populate_phase(
    payload: Res<PendingSavePayload>,
    mut commands: Commands,
    map_root: Res<MapRootEntity>,
    balance: Res<GameBalance>,
    grid: Res<crate::map::MapGridDimensions>,
    mut sheep_canopy: ResMut<SheepTreeCanopyCells>,
) {
    let Some(save) = payload.0.as_ref() else {
        return;
    };

    for item in &save.world.world_items {
        spawn_world_item(
            &mut commands,
            map_root.0,
            item.kind,
            item.amount,
            saved_translation(item.translation),
        );
    }

    for node in &save.world.gold_nodes {
        spawn_saved_gold(
            &mut commands,
            map_root.0,
            node.variant,
            node.frame,
            node.gold_left,
            saved_translation(node.translation),
        );
    }

    for mine in &save.world.gold_mines {
        spawn_saved_gold_mine(
            &mut commands,
            map_root.0,
            mine.gold_left,
            mine.state,
            mine.restore_progress_secs,
            mine.hp_current,
            mine.hp_max,
            saved_translation(mine.translation),
        );
    }

    sheep_canopy.0.clear();
    for tree in &save.world.trees {
        let cell = IVec2::new(tree.cell[0], tree.cell[1]);
        register_tree_canopy_cell(&mut sheep_canopy.0, cell, &grid);
        spawn_saved_tree(
            &mut commands,
            map_root.0,
            cell,
            tree.variant,
            tree.frame,
            tree.anim_step,
            tree.wood_left,
            saved_translation(tree.translation),
        );
    }

    for rock in &save.world.rocks {
        spawn_saved_rock(
            &mut commands,
            map_root.0,
            IVec2::new(rock.cell[0], rock.cell[1]),
            rock.variant,
            rock.stone_left,
            saved_translation(rock.translation),
        );
    }

    for bush in &save.world.bushes {
        spawn_saved_bush(
            &mut commands,
            map_root.0,
            IVec2::new(bush.cell[0], bush.cell[1]),
            bush.variant,
            bush.frame,
            bush.wood_left,
            saved_translation(bush.translation),
        );
    }

    for duck in &save.world.ducks {
        spawn_saved_duck(
            &mut commands,
            map_root.0,
            &balance,
            IVec2::new(duck.cell[0], duck.cell[1]),
            duck.food_left,
            duck.hp_current,
            &grid,
        );
    }
}

pub fn restore_saved_world_finalize_phase(
    payload: Res<PendingSavePayload>,
    mut commands: Commands,
    map_root: Res<MapRootEntity>,
    grid: Res<crate::map::MapGridDimensions>,
    cat_assets: Option<Res<CatAssets>>,
    buildings: Query<(Entity, &Building, &BuildingFootprint), With<Building>>,
) {
    let Some(save) = payload.0.as_ref() else {
        return;
    };

    let garden_entities: HashMap<[i32; 2], Entity> = buildings
        .iter()
        .filter(|(_, building, _)| building.kind == BuildingKind::Garden)
        .map(|(entity, _, footprint)| ([footprint.origin.x, footprint.origin.y], entity))
        .collect();

    for crop in &save.world.crops {
        let planted_in_garden = crop
            .planted_in_garden_origin
            .and_then(|origin| garden_entities.get(&origin).copied());
        spawn_saved_crop_plot(
            &mut commands,
            map_root.0,
            crop.owner.map(PlayerId),
            crop.crop,
            IVec2::new(crop.cell[0], crop.cell[1]),
            crop.stage,
            crop.yield_amount,
            planted_in_garden,
            crop.growth_elapsed_secs,
        );
    }

    if let Some(cat_assets) = cat_assets {
        for cat in &save.world.cats {
            let entity = spawn_cat(
                &mut commands,
                map_root.0,
                &cat_assets,
                IVec2::new(cat.cell[0], cat.cell[1]),
                &grid,
            );
            commands
                .entity(entity)
                .insert(Hp::new(cat.hp_current, cat.hp_current.max(1)));
        }
    }
}

pub fn run_if_not_loading_from_save(from_save: Res<PlayingFromSave>) -> bool {
    !from_save.0
}

pub fn run_if_loading_from_save(from_save: Res<PlayingFromSave>) -> bool {
    from_save.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::factions::FactionKind;
    use crate::map::TileKind;
    use crate::match_setup::FactionStartSummary;
    use crate::resources::Stockpile;

    fn sample_tilemap() -> TileMap {
        TileMap {
            width: GRID_CELLS.x,
            height: GRID_CELLS.y,
            tiles: vec![TileKind::Grass; (GRID_CELLS.x * GRID_CELLS.y) as usize],
        }
    }

    fn sample_save() -> SaveGameV2 {
        SaveGameV2 {
            version: SAVE_VERSION,
            globals: SavedGlobalState {
                map_gen: MapGenConfig::default(),
                game_clock: GameClock::default(),
                game_speed: GameSpeedPreset::Normal,
                local_player_id: 0,
                selected_player_id: 0,
                open_diplomacy_on_start: false,
                match_setup: MatchSetup {
                    factions: vec![FactionStartSummary {
                        player_id: PlayerId(0),
                        faction_name: "Iron Banner".to_string(),
                        kind: FactionKind::Human,
                        building_summary: vec![],
                        unit_summary: vec!["Settler".to_string()],
                    }],
                },
                quest_journal: QuestJournal::default(),
                cat_pet_status: CatPetStatus::default(),
            },
            players: vec![SavedPlayerSnapshot {
                player_id: 0,
                faction_name: "Iron Banner".to_string(),
                faction_kind: FactionKind::Human,
                stockpile: Stockpile {
                    food: 30,
                    wood: 12,
                    stone: 7,
                    gold: 4,
                },
                diplomacy_scores: vec![(1, -20), (2, 35)],
                power_current: 99,
            }],
            world: SavedWorldState {
                tilemap: sample_tilemap(),
                buildings: vec![SavedBuildingSnapshot {
                    kind: BuildingKind::Castle,
                    level: 1,
                    owner: 0,
                    origin: [10, 10],
                    size: [3, 3],
                    hp_current: 180,
                    hp_max: 200,
                    house_variant: None,
                }],
                npcs: vec![SavedNpcSnapshot {
                    owner: 0,
                    kind: NpcKind::Settler,
                    role: NpcRole::Builder,
                    cell: [12, 14],
                    hp_current: 45,
                    hp_max: 50,
                    inventory: SavedInventoryState {
                        stacks: vec![
                            SavedItemStack {
                                kind: ItemKind::Hammer,
                                amount: 1,
                            },
                            SavedItemStack {
                                kind: ItemKind::Wood,
                                amount: 12,
                            },
                        ],
                        equipped: Some(ItemKind::Hammer),
                    },
                    relations_npc_default: 3,
                    relations_animal_default: 8,
                }],
                npc_relation_edges: vec![],
                world_items: vec![SavedWorldItemSnapshot {
                    kind: ItemKind::Food,
                    amount: 5,
                    translation: [0.0, 0.0, 1.0],
                }],
                gold_nodes: vec![SavedGoldNodeSnapshot {
                    variant: GoldVariant::Gold1,
                    frame: 1,
                    gold_left: 120,
                    translation: [32.0, 0.0, 1.0],
                }],
                gold_mines: vec![SavedGoldMineSnapshot {
                    state: GoldMineState::Active,
                    restore_progress_secs: 3.5,
                    gold_left: 450,
                    hp_current: 90,
                    hp_max: 100,
                    translation: [64.0, 0.0, 1.0],
                }],
                trees: vec![SavedTreeSnapshot {
                    cell: [20, 21],
                    variant: TreeVariant::Tree1,
                    frame: 2,
                    anim_step: 1,
                    wood_left: 55,
                    translation: [96.0, 96.0, 1.0],
                }],
                rocks: vec![SavedRockSnapshot {
                    cell: [22, 18],
                    variant: RockVariant::Rock1,
                    stone_left: 40,
                    translation: [128.0, 64.0, 1.0],
                }],
                bushes: vec![SavedBushSnapshot {
                    cell: [25, 19],
                    variant: BushVariant::Bush1,
                    frame: 0,
                    wood_left: 12,
                    translation: [160.0, 64.0, 1.0],
                }],
                crops: vec![SavedCropSnapshot {
                    owner: Some(0),
                    crop: CropKind::Carrot,
                    cell: [16, 16],
                    stage: 2,
                    growth_elapsed_secs: 14.0,
                    yield_amount: 3,
                    planted_in_garden_origin: Some([14, 14]),
                }],
                cats: vec![SavedCatSnapshot {
                    cell: [8, 8],
                    hp_current: 16,
                }],
                ducks: vec![SavedDuckSnapshot {
                    cell: [30, 30],
                    hp_current: 8,
                    food_left: 2,
                }],
            },
        }
    }

    fn unique_test_save_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "breakpoint-save-tests-{}-{}-{}",
            name,
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or_default()
        ))
    }

    #[test]
    fn save_file_round_trip_preserves_snapshot_fields() {
        let path = unique_test_save_path("round-trip");
        let save = sample_save();

        write_save_to_path(&save, &path).expect("save write should succeed");
        let loaded = load_save_from_path(&path).expect("save load should succeed");

        assert_eq!(loaded.version, save.version);
        assert_eq!(loaded.players.len(), 1);
        assert_eq!(loaded.players[0].stockpile.gold, 4);
        assert_eq!(loaded.world.npcs.len(), 1);
        assert_eq!(loaded.world.npcs[0].kind, NpcKind::Settler);
        assert_eq!(loaded.world.npcs[0].role, NpcRole::Builder);
        assert_eq!(
            loaded.world.npcs[0].inventory.equipped,
            Some(ItemKind::Hammer)
        );
        assert_eq!(loaded.world.gold_mines[0].state, GoldMineState::Active);
        assert_eq!(loaded.world.crops[0].crop, CropKind::Carrot);
        assert_eq!(loaded.world.ducks[0].food_left, 2);

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn save_file_round_trip_remains_stable_across_repeated_writes() {
        let path = unique_test_save_path("repeated");
        let save = sample_save();

        for _ in 0..20 {
            write_save_to_path(&save, &path).expect("save write should succeed");
            let loaded = load_save_from_path(&path).expect("save load should succeed");
            assert_eq!(loaded.world.buildings.len(), 1);
            assert_eq!(loaded.world.world_items[0].amount, 5);
            assert_eq!(loaded.world.npcs[0].kind, NpcKind::Settler);
            assert_eq!(loaded.world.npcs[0].role, NpcRole::Builder);
        }

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn validate_save_rejects_invalid_relation_edge() {
        let mut save = sample_save();
        save.world.npc_relation_edges.push(NpcRelationEdge {
            from: 0,
            to: 9,
            score: 10,
        });

        let err = validate_save(&save).expect_err("invalid edge should be rejected");
        assert!(err.contains("npc relation edge"));
    }

    #[test]
    fn validate_save_rejects_out_of_bounds_crop_cell() {
        let mut save = sample_save();
        save.world.crops[0].cell = [GRID_CELLS.x as i32, 0];

        let err = validate_save(&save).expect_err("out-of-bounds crop should be rejected");
        assert!(err.contains("crop"));
        assert!(err.contains("outside tilemap"));
    }

    #[test]
    fn validate_save_rejects_out_of_bounds_world_item_translation() {
        let mut save = sample_save();
        save.world.world_items[0].translation = [10_000.0, 10_000.0, 1.0];

        let err = validate_save(&save).expect_err("out-of-bounds item should be rejected");
        assert!(err.contains("world item"));
        assert!(err.contains("outside tilemap"));
    }
}
