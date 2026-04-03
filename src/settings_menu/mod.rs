//! Экран настроек: `bevy_ui` + отдельная камера.

mod components;
mod constants;
mod rows;
mod setup;
mod systems;
mod types;

use bevy::prelude::*;

use crate::asset_loading::AppState;

pub use types::AiSettings;

pub struct SettingsMenuPlugin;

impl Plugin for SettingsMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AiSettings>()
            .add_message::<types::SettingsMenuClick>()
            .add_systems(OnEnter(AppState::Settings), setup::setup_settings_menu)
            .add_systems(OnExit(AppState::Settings), systems::cleanup_settings_menu)
            .add_systems(
                Update,
                (
                    systems::process_settings_clicks,
                    systems::close_settings_on_escape,
                )
                    .run_if(in_state(AppState::Settings)),
            )
            .add_systems(
                PostUpdate,
                (
                    systems::sync_settings_volume_labels,
                    systems::sync_settings_buttons,
                    systems::sync_ai_mode_label,
                )
                    .chain()
                    .run_if(in_state(AppState::Settings)),
            );
    }
}
