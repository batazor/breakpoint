use bevy::prelude::*;
use bevy_kira_audio::prelude::{Audio, AudioControl};

use crate::asset_loading::AppState;
use crate::ui_assets::UiAssets;
use crate::ui_audio::UiAudioAssets;

use super::components::{AiModeDisplay, SettingsButton, SettingsCamera, SettingsCat, SettingsRoot, SettingsVolumeValue};
use super::types::{AiDescriptionMode, AiSettings, SettingsMenuClick, SettingsUiAction, VolumeKind};

pub(crate) fn close_settings_on_escape(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
    audio: Res<Audio>,
    sounds: Res<UiAudioAssets>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        audio.play(sounds.close.clone()).with_volume(-12.0);
        next_state.set(AppState::MainMenu);
    }
}

pub(crate) fn process_settings_clicks(
    mut clicks: MessageReader<SettingsMenuClick>,
    mut next_state: ResMut<NextState<AppState>>,
    audio: Res<Audio>,
    sounds: Res<UiAudioAssets>,
    mut balance: ResMut<game_types::GameBalance>,
    mut ai_settings: ResMut<AiSettings>,
) {
    for SettingsMenuClick(action) in clicks.read() {
        match *action {
            SettingsUiAction::Back => {
                next_state.set(AppState::MainMenu);
            }
            SettingsUiAction::Nudge { kind, delta_db } => {
                let music = &mut balance.music;
                match kind {
                    VolumeKind::MenuMusic => {
                        music.menu_volume_db =
                            (music.menu_volume_db + delta_db).clamp(super::constants::VOL_DB_MIN, super::constants::VOL_DB_MAX);
                    }
                    VolumeKind::GameplayMusic => {
                        music.gameplay_volume_db =
                            (music.gameplay_volume_db + delta_db).clamp(super::constants::VOL_DB_MIN, super::constants::VOL_DB_MAX);
                    }
                }
                audio.play(sounds.click.clone()).with_volume(-14.0);
            }
            SettingsUiAction::ToggleAiDescriptionMode => {
                ai_settings.description_mode = match ai_settings.description_mode {
                    AiDescriptionMode::Programmatic => AiDescriptionMode::Llm,
                    AiDescriptionMode::Llm => AiDescriptionMode::Programmatic,
                };
                audio.play(sounds.click.clone()).with_volume(-14.0);
            }
        }
    }
}

pub(crate) fn sync_settings_volume_labels(
    balance: Res<game_types::GameBalance>,
    mut q: Query<(&SettingsVolumeValue, &mut Text)>,
) {
    for (disp, mut text) in &mut q {
        let value = match disp.0 {
            VolumeKind::MenuMusic => balance.music.menu_volume_db,
            VolumeKind::GameplayMusic => balance.music.gameplay_volume_db,
        };
        **text = format!("{value:.1} dB");
    }
}

pub(crate) fn sync_settings_buttons(
    ui: Res<UiAssets>,
    mut q: Query<(&Interaction, &mut ImageNode), With<SettingsButton>>,
) {
    let bright = ui.ui_button_blue.clone();
    let idle = ui.ui_button_blue_pressed.clone();
    for (interaction, mut img) in &mut q {
        img.image = if matches!(*interaction, Interaction::Hovered | Interaction::Pressed) {
            bright.clone()
        } else {
            idle.clone()
        };
    }
}

pub(crate) fn sync_ai_mode_label(
    ai_settings: Res<AiSettings>,
    mut q: Query<&mut Text, With<AiModeDisplay>>,
) {
    for mut text in &mut q {
        let mode_text = match ai_settings.description_mode {
            AiDescriptionMode::Programmatic => "Programmatic",
            AiDescriptionMode::Llm => "LLM",
        };
        **text = mode_text.to_string();
    }
}

pub(crate) fn cleanup_settings_menu(
    mut commands: Commands,
    roots: Query<Entity, With<SettingsRoot>>,
    cameras: Query<Entity, With<SettingsCamera>>,
    cats: Query<Entity, With<SettingsCat>>,
) {
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    for entity in &cameras {
        commands.entity(entity).despawn();
    }
    for entity in &cats {
        commands.entity(entity).despawn();
    }
}
