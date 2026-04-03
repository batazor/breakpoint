//! Видимость паузы, выпадающих панелей, кнопки выхода из dev-сценария.

use bevy::prelude::*;

use crate::dev_scenario_menu::ActiveDevScenario;
use crate::hud::{FactionPanelRoot, GamePaused, GameTopbarState, HudResourcesRoot};

use super::components::{PauseOverlayRoot, SettingsPanel, TopbarDevScenarioExitButton};

pub fn sync_pause_overlay_visibility(
    paused: Res<GamePaused>,
    mut q: Query<&mut Visibility, With<PauseOverlayRoot>>,
) {
    if let Ok(mut vis) = q.single_mut() {
        *vis = if paused.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

pub fn sync_topbar_toggles(
    state: Res<GameTopbarState>,
    mut vis_q: ParamSet<(
        Query<&mut Visibility, With<HudResourcesRoot>>,
        Query<&mut Visibility, With<FactionPanelRoot>>,
        Query<&mut Visibility, With<SettingsPanel>>,
    )>,
) {
    if let Ok(mut vis) = vis_q.p0().single_mut() {
        *vis = Visibility::Inherited;
    }

    if let Ok(mut vis) = vis_q.p1().single_mut() {
        *vis = if state.faction_open {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }

    if let Ok(mut vis) = vis_q.p2().single_mut() {
        *vis = if state.settings_open {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

pub fn sync_dev_scenario_exit_button_visibility(
    scenario: Res<ActiveDevScenario>,
    mut q: Query<&mut Visibility, With<TopbarDevScenarioExitButton>>,
) {
    let vis = if scenario.0.is_some() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut v in &mut q {
        *v = vis;
    }
}
