use bevy::prelude::*;
use bevy_vello::prelude::{VelloLottie2d, VelloView};

use crate::ui_assets::UiAssets;

use super::components::{SettingsCamera, SettingsCat, SettingsRoot};
use super::constants::*;
use super::rows::{
    spawn_ai_mode_row, spawn_info_row, spawn_section_title, spawn_primary_button, spawn_volume_row,
};
use super::types::SettingsUiAction;
use super::types::VolumeKind;

pub(crate) fn setup_settings_menu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    ui: Res<UiAssets>,
) {
    let camera = commands
        .spawn((Camera2d, SettingsCamera, VelloView))
        .id();

    commands.spawn((
        Name::new("SettingsCat"),
        SettingsCat,
        VelloLottie2d(asset_server.load("loading/loader_cat.json")),
        Transform::from_translation(Vec3::new(440.0, -10.0, 4.0)).with_scale(Vec3::splat(1.45)),
    ));

    let font = ui.font_display.clone();
    let mono_font = ui.font_mono.clone();
    let btn_slicer = ui.slicer_button_blue.clone();
    let btn_idle = ui.ui_button_blue_pressed.clone();

    commands
        .spawn((
            Name::new("SettingsRoot"),
            SettingsRoot,
            UiTargetCamera(camera),
            Pickable::IGNORE,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(720.0),
                    height: Val::Px(720.0),
                    position_type: PositionType::Relative,
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(PANEL),
                BorderColor::all(PANEL_BORDER),
            ))
            .with_children(|panel| {
                panel.spawn((
                    Text::new("Settings"),
                    TextFont {
                        font: font.clone(),
                        font_size: 34.0,
                        ..default()
                    },
                    TextColor(TEXT_TITLE),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(30.0),
                        top: Val::Px(26.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
                panel.spawn((
                    Text::new("Audio mixes are stored in your balance and applied to music."),
                    TextFont {
                        font: font.clone(),
                        font_size: 18.0,
                        ..default()
                    },
                    TextColor(TEXT_MUTED),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(30.0),
                        top: Val::Px(72.0),
                        width: Val::Px(620.0),
                        height: Val::Px(48.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ));

                spawn_section_title(panel, &font, "Audio", 30.0, 128.0);
                spawn_volume_row(
                    panel,
                    &font,
                    &mono_font,
                    &btn_slicer,
                    &btn_idle,
                    VolumeKind::MenuMusic,
                    "Menu music",
                    166.0,
                );
                spawn_volume_row(
                    panel,
                    &font,
                    &mono_font,
                    &btn_slicer,
                    &btn_idle,
                    VolumeKind::GameplayMusic,
                    "Gameplay music",
                    248.0,
                );

                spawn_section_title(panel, &font, "Controls", 30.0, 348.0);
                spawn_info_row(
                    panel,
                    &font,
                    "Esc",
                    "Back to the main menu.",
                    386.0,
                );
                spawn_info_row(
                    panel,
                    &font,
                    "F5",
                    "Save during a skirmish.",
                    462.0,
                );

                spawn_section_title(panel, &font, "AI", 30.0, 538.0);
                spawn_ai_mode_row(panel, &font, &btn_slicer, &btn_idle, 576.0);

                spawn_primary_button(
                    panel,
                    &font,
                    &btn_slicer,
                    &btn_idle,
                    "Back",
                    SettingsUiAction::Back,
                    30.0,
                    658.0,
                    220.0,
                    52.0,
                );
            });
        });
}
