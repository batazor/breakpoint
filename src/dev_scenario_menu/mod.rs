//! Экран выбора dev-сценария (главное меню → Dev mode).

mod bonuses;
mod components;
mod constants;
mod observer;
mod rows;
mod setup;
mod systems;
mod types;

use bevy::prelude::*;

use crate::asset_loading::AppState;

pub use bonuses::{apply_dev_scenario_start_bonuses, apply_dev_scenario_tilemap_override};
pub use types::{ActiveDevScenario, DevScenarioKind};

pub struct DevScenarioMenuPlugin;

impl Plugin for DevScenarioMenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(observer::observe_dev_scenario_menu_click)
            .add_systems(OnEnter(AppState::DevScenarioMenu), setup::setup_dev_scenario_menu)
            .add_systems(OnExit(AppState::DevScenarioMenu), systems::cleanup_dev_scenario_menu)
            .add_systems(
                Update,
                (
                    systems::close_dev_scenario_on_escape,
                    systems::sync_dev_scenario_cat_layout,
                    systems::sync_dev_scenario_tooltip_visibility,
                )
                    .run_if(in_state(AppState::DevScenarioMenu)),
            );
    }
}
