use bevy::prelude::*;
use bevy_kira_audio::{
    AudioSource as KiraAudioSource,
    prelude::{Audio, AudioControl},
};

use crate::asset_loading::AppState;
use crate::hud::{LunexTsButtonHover, LunexUiDisabled, ResourceEditModalState};

#[derive(Resource, Clone)]
pub struct UiAudioAssets {
    pub hover: Handle<KiraAudioSource>,
    pub click: Handle<KiraAudioSource>,
    pub close: Handle<KiraAudioSource>,
}

pub struct UiAudioPlugin;

impl Plugin for UiAudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, play_ui_button_sounds.run_if(ui_audio_active_state))
            .add_systems(
                Update,
                play_resource_modal_close_sound.run_if(in_state(AppState::Playing)),
            );
    }
}

fn ui_audio_active_state(state: Res<State<AppState>>) -> bool {
    matches!(
        state.get(),
        AppState::MainMenu
            | AppState::NewGameSetup
            | AppState::DevScenarioMenu
            | AppState::UiKitTest
            | AppState::Playing
    )
}

fn play_ui_button_sounds(
    audio: Res<Audio>,
    sounds: Res<UiAudioAssets>,
    q: Query<&Interaction, (With<Button>, Changed<Interaction>)>,
) {
    for interaction in &q {
        match *interaction {
            Interaction::Hovered => {
                audio.play(sounds.hover.clone()).with_volume(-16.0);
            }
            Interaction::Pressed => {
                audio.play(sounds.click.clone()).with_volume(-10.0);
            }
            Interaction::None => {}
        }
    }
}

/// Общие звуки для Lunex-кнопок (меню, топбар, настройки в игре).
pub fn lunex_ts_pointer_over(
    ev: On<Pointer<Over>>,
    audio: Res<Audio>,
    sounds: Res<UiAudioAssets>,
    disabled: Query<&LunexUiDisabled>,
    mut q: Query<&mut LunexTsButtonHover>,
) {
    if disabled.get(ev.entity).is_ok_and(|d| d.0) {
        return;
    }
    if let Ok(mut h) = q.get_mut(ev.entity) {
        h.0 = true;
    }
    audio.play(sounds.hover.clone()).with_volume(-16.0);
}

pub fn lunex_ts_pointer_out(
    ev: On<Pointer<Out>>,
    mut q: Query<&mut LunexTsButtonHover>,
) {
    if let Ok(mut h) = q.get_mut(ev.entity) {
        h.0 = false;
    }
}

pub fn lunex_ts_pointer_click_sound(
    ev: On<Pointer<Click>>,
    audio: Res<Audio>,
    sounds: Res<UiAudioAssets>,
    disabled: Query<&LunexUiDisabled>,
) {
    if disabled.get(ev.entity).is_ok_and(|d| d.0) {
        return;
    }
    audio.play(sounds.click.clone()).with_volume(-10.0);
}

fn play_resource_modal_close_sound(
    audio: Res<Audio>,
    sounds: Res<UiAudioAssets>,
    modal: Res<ResourceEditModalState>,
    mut was_open: Local<bool>,
) {
    if *was_open && !modal.open {
        audio.play(sounds.close.clone()).with_volume(-12.0);
    }

    *was_open = modal.open;
}
