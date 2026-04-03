use bevy::app::AppExit;
use bevy::prelude::*;
use bevy_kira_audio::prelude::{Audio, AudioControl};

use crate::asset_loading::AppState;
use crate::dev_scenario_menu::ActiveDevScenario;
use crate::ui_audio::UiAudioAssets;

use super::components::{StartMenuAction, StartMenuClick, StartMenuState};

pub(crate) fn observe_start_menu_click(
    trigger: On<StartMenuClick>,
    state: Res<State<AppState>>,
    mut commands: Commands,
    mut next_state: ResMut<NextState<AppState>>,
    mut app_exit: MessageWriter<AppExit>,
    mut menu: ResMut<StartMenuState>,
    audio: Res<Audio>,
    sounds: Res<UiAudioAssets>,
) {
    if *state.get() != AppState::MainMenu {
        return;
    }
    match trigger.event().0 {
        StartMenuAction::NewGame => {
            next_state.set(AppState::NewGameSetup);
        }
        StartMenuAction::Continue => {
            if !menu.continue_available || menu.continue_loading {
                menu.hint = "Нет сохранения — в игре F5, затем Continue.";
                return;
            }
            menu.continue_loading = true;
            match crate::save_game::load_save_from_default_path() {
                Ok(save) => {
                    commands.insert_resource(crate::save_game::PendingSavePayload(Some(save)));
                    commands.insert_resource(crate::save_game::PlayingFromSave(true));
                    commands.insert_resource(ActiveDevScenario(None));
                    next_state.set(AppState::Playing);
                }
                Err(_) => {
                    menu.hint = "Сейв недоступен. Новая игра или сохранение через F5.";
                    menu.continue_available = false;
                }
            }
            menu.continue_loading = false;
        }
        StartMenuAction::Settings => {
            audio.play(sounds.close.clone()).with_volume(-12.0);
            next_state.set(AppState::Settings);
        }
        StartMenuAction::DevMode => {
            audio.play(sounds.click.clone()).with_volume(-10.0);
            next_state.set(AppState::DevScenarioMenu);
        }
        StartMenuAction::Exit => {
            app_exit.write(AppExit::Success);
        }
    }
}
