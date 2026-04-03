use bevy::prelude::*;
use bevy_vello::prelude::{VelloLottie2d, VelloView};

use crate::ui_assets::UiAssets;

use super::components::{DevScenarioMenuCamera, DevScenarioMenuCat, DevScenarioMenuRoot};
use super::constants::*;
use super::rows::{spawn_back_button, spawn_scenario_row, spawn_ui_kit_row};
use super::types::DevScenarioKind;

pub(crate) fn setup_dev_scenario_menu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    ui: Res<UiAssets>,
) {
    let camera = commands
        .spawn((Camera2d, DevScenarioMenuCamera, VelloView))
        .id();

    commands.spawn((
        Name::new("DevScenarioMenuCat"),
        DevScenarioMenuCat,
        VelloLottie2d(asset_server.load("loading/loader_cat.json")),
        Transform::from_translation(Vec3::new(0.0, 0.0, 10.0)).with_scale(Vec3::splat(1.28)),
    ));

    let font = ui.font_display.clone();
    let btn_slicer = ui.slicer_button_blue.clone();
    let btn_idle = ui.ui_button_blue_pressed.clone();

    commands
        .spawn((
            Name::new("DevScenarioMenuRoot"),
            DevScenarioMenuRoot,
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
                    width: Val::Percent(46.0),
                    max_width: Val::Px(720.0),
                    height: Val::Percent(78.0),
                    max_height: Val::Px(620.0),
                    position_type: PositionType::Relative,
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(PANEL),
                BorderColor::all(PANEL_BORDER),
            ))
            .with_children(|panel| {
                let pad_x = 22.0_f32;
                let title_y = 18.0_f32;

                panel.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(pad_x),
                        top: Val::Px(title_y),
                        width: Val::Px(200.0),
                        height: Val::Px(36.0),
                        ..default()
                    },
                    BackgroundColor(super::constants::ACCENT.with_alpha(0.35)),
                    Pickable::IGNORE,
                ));

                panel.spawn((
                    Text::new("Dev scenarios"),
                    TextFont {
                        font: font.clone(),
                        font_size: 26.0,
                        ..default()
                    },
                    TextColor(TEXT_TITLE),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(pad_x + 10.0),
                        top: Val::Px(title_y + 6.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ));

                let subtitle_y = title_y + 44.0;
                panel.spawn((
                    Text::new("Quick starts for debugging. Full map-size presets will plug in here."),
                    TextFont {
                        font: font.clone(),
                        font_size: 15.0,
                        ..default()
                    },
                    TextColor(TEXT_MUTED),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(pad_x),
                        top: Val::Px(subtitle_y),
                        width: Val::Px(640.0),
                        height: Val::Px(46.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ));

                let btn_w = 520.0_f32;
                let btn_h = 52.0_f32;
                let left = pad_x;
                let mut y = subtitle_y + 50.0_f32;
                let row_step = btn_h + SECTION_VERTICAL_GAP;

                spawn_ui_kit_row(
                    panel,
                    &font,
                    &btn_slicer,
                    &btn_idle,
                    left,
                    y,
                    btn_w,
                    btn_h,
                );
                y += row_step;

                for kind in [
                    DevScenarioKind::Textures,
                    DevScenarioKind::Combat,
                    DevScenarioKind::Fight,
                    DevScenarioKind::Quests,
                    DevScenarioKind::Build,
                ] {
                    spawn_scenario_row(
                        panel,
                        &font,
                        &btn_slicer,
                        &btn_idle,
                        left,
                        y,
                        btn_w,
                        btn_h,
                        kind,
                    );
                    y += row_step;
                }

                spawn_back_button(panel, &font, &btn_slicer, &btn_idle, left, y + 6.0);
            });
        });
}
