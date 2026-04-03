//! Сборка корня игрового UI (`UiTargetCamera` + топбар + панели).

use bevy::prelude::*;

use crate::hud::DeveloperMode;
use crate::map_camera::MapNavigateCamera;
use crate::ui_assets::UiAssets;

use super::components::GameTopbarRoot;
use super::pause_overlay_spawn::spawn_pause_overlay;
use super::settings_panel_spawn::spawn_settings_panel;
use super::topbar_strip::spawn_topbar_background;

pub fn setup_game_ui(
    mut commands: Commands,
    ui_assets: Res<UiAssets>,
    dev_mode: Res<DeveloperMode>,
    camera_q: Query<Entity, With<MapNavigateCamera>>,
) {
    let Ok(camera) = camera_q.single() else {
        return;
    };

    let topbar_height = 110.0_f32;
    let topbar_center_y = topbar_height * 0.5;
    let speed_button_size = Vec2::new(70.0, 50.0);
    let action_button_height = 50.0_f32;

    let food_icon = ui_assets.hud_meat.clone();
    let wood_icon = ui_assets.hud_wood.clone();
    let stone_icon = ui_assets.hud_stone.clone();
    let gold_icon = ui_assets.hud_gold.clone();
    let res_font = ui_assets.font_mono.clone();

    let font = ui_assets.font_display.clone();
    let mono_font = ui_assets.font_mono.clone();
    let btn_slicer = ui_assets.slicer_button_blue.clone();
    let btn_idle = ui_assets.ui_button_blue_pressed.clone();
    let dev_mode_label = if dev_mode.0 {
        "Dev Mode: On"
    } else {
        "Dev Mode: Off"
    };

    commands
        .spawn((
            Name::new("GameUiRoot"),
            GameTopbarRoot,
            UiTargetCamera(camera),
            Pickable::IGNORE,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                ..default()
            },
            GlobalZIndex(400),
        ))
        .with_children(|ui| {
            spawn_topbar_background(
                ui,
                topbar_height,
                topbar_center_y,
                food_icon,
                wood_icon,
                stone_icon,
                gold_icon,
                &res_font,
                &mono_font,
                &font,
                &btn_slicer,
                &btn_idle,
                dev_mode_label,
                speed_button_size,
                action_button_height,
            );

            spawn_settings_panel(ui, &ui_assets);
            spawn_pause_overlay(ui, &ui_assets);
        });
}
