use bevy::prelude::*;

use crate::asset_loading::AppState;
use crate::factions::PlayerId;
use crate::save_game::{PendingSavePayload, PlayingFromSave};
use crate::start_menu::StartMenuState;

use super::components::{DevScenarioMenuAction, DevScenarioMenuClick};
use super::types::ActiveDevScenario;

pub(crate) fn observe_dev_scenario_menu_click(
    trigger: On<DevScenarioMenuClick>,
    mut commands: Commands,
    mut next_state: ResMut<NextState<AppState>>,
    mut menu: ResMut<StartMenuState>,
) {
    match trigger.event().0 {
        DevScenarioMenuAction::Back => {
            next_state.set(AppState::MainMenu);
        }
        DevScenarioMenuAction::Pick(kind) => {
            menu.open_diplomacy_on_start = false;
            menu.selected_player = PlayerId(0);
            commands.insert_resource(ActiveDevScenario(Some(kind)));
            commands.insert_resource(PendingSavePayload(None));
            commands.insert_resource(PlayingFromSave(false));
            next_state.set(AppState::Playing);
        }
        DevScenarioMenuAction::UiKit => {
            next_state.set(AppState::UiKitTest);
        }
    }
}
