//! Визуал кнопок Tiny Swords и блокировка Save.

use bevy::prelude::*;
use bevy::ui::InteractionDisabled;

use crate::hud::{GamePaused, TsSpeedPreset, TsToolbarButton};
use crate::time_of_day::GameSpeedPreset;
use crate::ui_assets::UiAssets;

use super::components::{SaveGameInProgress, TopbarPauseButton, TopbarSaveGameButton};

pub fn sync_toolbar_button_sprites(
    ui: Res<UiAssets>,
    speed: Res<GameSpeedPreset>,
    paused: Res<GamePaused>,
    mut q: Query<
        (
            &mut ImageNode,
            &Interaction,
            Option<&TsSpeedPreset>,
            Option<&InteractionDisabled>,
            Has<TopbarPauseButton>,
        ),
        With<TsToolbarButton>,
    >,
) {
    let bright = ui.ui_button_blue.clone();
    let idle = ui.ui_button_blue_pressed.clone();
    for (mut img, interaction, preset, disabled, is_pause_btn) in &mut q {
        if disabled.is_some() {
            img.image = idle.clone();
            continue;
        }
        let selected = preset.is_some_and(|p| p.0 == *speed)
            || (is_pause_btn && paused.0);
        let hovered = matches!(
            *interaction,
            Interaction::Hovered | Interaction::Pressed
        );
        img.image = if hovered || selected {
            bright.clone()
        } else {
            idle.clone()
        };
    }
}

pub fn sync_save_button_busy(
    busy: Res<SaveGameInProgress>,
    mut commands: Commands,
    q: Query<Entity, With<TopbarSaveGameButton>>,
) {
    let Ok(e) = q.single() else {
        return;
    };
    if busy.0 {
        commands.entity(e).insert(InteractionDisabled);
    } else {
        commands.entity(e).remove::<InteractionDisabled>();
    }
}
