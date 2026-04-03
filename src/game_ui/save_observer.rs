//! Обработчик `RequestSaveGame`: снимок мира и запись на диск.

use bevy::prelude::*;

use crate::map::{MapGridDimensions, TileMap};
use crate::map_procgen::MapGenConfig;
use crate::match_setup::MatchSetup;
use crate::quests::{CatPetStatus, QuestJournal};
use crate::save_game::{SaveCaptureQueries, capture_save_snapshot, write_save_to_default_path};
use crate::start_menu::StartMenuState;
use crate::time_of_day::{GameClock, GameSpeedPreset};

use crate::hud::LocalPlayerId;

use super::components::{RequestSaveGame, SaveGameInProgress};

pub fn observe_request_save_game(
    _trigger: On<RequestSaveGame>,
    mut busy: ResMut<SaveGameInProgress>,
    tilemap: Res<TileMap>,
    grid: Res<MapGridDimensions>,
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
    busy.0 = true;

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
        Ok(()) => info!("Game saved."),
        Err(e) => warn!("Save failed: {e}"),
    }

    busy.0 = false;
}
