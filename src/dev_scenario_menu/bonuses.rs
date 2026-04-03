use bevy::prelude::*;

use crate::map::PendingTilemapOverride;
use crate::map_procgen::build_dev_demo_arena_tilemap;
use crate::resources::{Player, Stockpile};
use crate::save_game::PlayingFromSave;

use crate::factions::PlayerId;

use super::types::{ActiveDevScenario, DevScenarioKind};

/// После [`crate::match_setup::setup_players`] и загрузки сейва: бонусы для dev-сценариев.
pub fn apply_dev_scenario_start_bonuses(
    from_save: Res<PlayingFromSave>,
    scenario: Res<ActiveDevScenario>,
    mut q: Query<(&PlayerId, &mut Stockpile), With<Player>>,
) {
    if from_save.0 {
        return;
    }
    let Some(kind) = scenario.0 else {
        return;
    };
    if kind != DevScenarioKind::Build {
        return;
    }
    for (pid, mut stock) in &mut q {
        if pid.0 == 0 {
            stock.food = stock.food.saturating_add(900);
            stock.wood = stock.wood.saturating_add(900);
            stock.stone = stock.stone.saturating_add(900);
            stock.gold = stock.gold.saturating_add(500);
        }
    }
}

/// Перед [`crate::save_game::sync_tilemap_override_from_pending_payload`]:
/// — **Textures**, **Combat**, **Fight**, **Quests**: компактная арена 20×20 (вода ≥ ⅓, горы, песок);
/// — **Build** и обычная игра: без override (полный мир `GRID_CELLS`).
pub fn apply_dev_scenario_tilemap_override(
    from_save: Res<PlayingFromSave>,
    scenario: Res<ActiveDevScenario>,
    mut over: ResMut<PendingTilemapOverride>,
) {
    if from_save.0 {
        return;
    }
    match scenario.0 {
        Some(DevScenarioKind::Textures)
        | Some(DevScenarioKind::Combat)
        | Some(DevScenarioKind::Fight)
        | Some(DevScenarioKind::Quests) => {
            over.0 = Some(build_dev_demo_arena_tilemap());
        }
        _ => {}
    }
}
