//! Главное меню: `bevy_ui` + `UiTargetCamera` на отдельную камеру.

mod cleanup;
mod components;
mod constants;
mod observer;
mod setup;
mod setup_layout;
mod sync;

use bevy::prelude::*;

use crate::asset_loading::AppState;

pub use components::StartMenuState;
pub use sync::apply_start_menu_game_context;

pub struct StartMenuPlugin;

impl Plugin for StartMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StartMenuState>()
            .add_observer(observer::observe_start_menu_click)
            .add_systems(OnEnter(AppState::MainMenu), setup::setup_start_menu)
            .add_systems(
                PostUpdate,
                (sync::sync_start_menu_buttons, sync::sync_continue_hint)
                    .chain()
                    .run_if(in_state(AppState::MainMenu)),
            )
            .add_systems(
                PostUpdate,
                sync::sync_start_menu_cat_layout.run_if(in_state(AppState::MainMenu)),
            )
            .add_systems(OnExit(AppState::MainMenu), cleanup::cleanup_start_menu);
    }
}
