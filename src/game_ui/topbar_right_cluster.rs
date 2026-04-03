//! Правый блок топбара: выход из dev-сценария, Dev mode, скорость, Faction, Settings.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use bevy::sprite::TextureSlicer;
use bevy::ui::widget::NodeImageMode;
use bevy::ui::FocusPolicy;
use crate::asset_loading::AppState;
use crate::hud::{
    DeveloperMode, GameTopbarState, hud_text_shadow_light_fg, TopbarDevModeText, TsSpeedPreset,
    TsToolbarButton,
};
use crate::time_of_day::GameSpeedPreset;
use crate::ui_assets::ui_type;

use super::components::TopbarDevScenarioExitButton;
use super::constants::{
    TOPBAR_CLUSTER_GAP, TOPBAR_RIGHT_MARGIN, TOPBAR_RIGHT_ZONE_WIDTH, TOPBAR_SPEED_GAP,
};

pub(crate) fn spawn_topbar_right_cluster(
    right: &mut ChildSpawnerCommands<'_>,
    font: &Handle<Font>,
    btn_slicer: &TextureSlicer,
    btn_idle: &Handle<Image>,
    dev_mode_label: &str,
    speed_button_size: Vec2,
    action_button_height: f32,
) {
    let presets = [
        (GameSpeedPreset::Normal, "1×"),
        (GameSpeedPreset::Fast, "2×"),
        (GameSpeedPreset::VeryFast, "4×"),
    ];
    let exit_btn_w = 132.0_f32;
    let scenarios_idle = btn_idle.clone();

    right
        .spawn((
            Name::new("TopbarDevScenarioExit"),
            TopbarDevScenarioExitButton,
            Button,
            Interaction::default(),
            FocusPolicy::Block,
            TsToolbarButton,
            Visibility::Hidden,
            ImageNode::new(scenarios_idle).with_mode(NodeImageMode::Sliced(btn_slicer.clone())),
            Node {
                width: Val::Px(exit_btn_w),
                height: Val::Px(action_button_height),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new("← Сценарии"),
                TextFont {
                    font: font.clone(),
                    font_size: ui_type::DISPLAY_PX - 2.0,
                    ..default()
                },
                hud_text_shadow_light_fg(),
                TextColor(Color::srgb(0.93, 0.88, 0.78)),
                Node::default(),
            ));
        })
        .observe(|_: On<Pointer<Click>>, mut next: ResMut<NextState<AppState>>| {
            next.set(AppState::DevScenarioMenu);
        });

    let dev_idle = btn_idle.clone();
    right
        .spawn((
            Name::new("TopbarDevModeButton"),
            Button,
            Interaction::default(),
            FocusPolicy::Block,
            TsToolbarButton,
            ImageNode::new(dev_idle).with_mode(NodeImageMode::Sliced(btn_slicer.clone())),
            Node {
                width: Val::Px(136.0),
                height: Val::Px(action_button_height),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(dev_mode_label),
                TextFont {
                    font: font.clone(),
                    font_size: ui_type::DISPLAY_PX,
                    ..default()
                },
                hud_text_shadow_light_fg(),
                TextColor(Color::srgb(0.93, 0.88, 0.78)),
                TopbarDevModeText,
                Node::default(),
            ));
        })
        .observe(|_: On<Pointer<Click>>, mut dm: ResMut<DeveloperMode>| {
            dm.0 = !dm.0;
        });

    for (preset, label) in presets {
        let idle_img = btn_idle.clone();
        let p = preset;
        right
            .spawn((
                Name::new(format!("TopbarSpeed{label}")),
                Button,
                Interaction::default(),
                FocusPolicy::Block,
                TsToolbarButton,
                TsSpeedPreset(preset),
                ImageNode::new(idle_img).with_mode(NodeImageMode::Sliced(btn_slicer.clone())),
                Node {
                    width: Val::Px(speed_button_size.x),
                    height: Val::Px(speed_button_size.y),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    flex_shrink: 0.0,
                    margin: UiRect::right(Val::Px(TOPBAR_SPEED_GAP)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ))
            .with_children(|slot| {
                slot.spawn((
                    Text::new(label),
                    TextFont {
                        font: font.clone(),
                        font_size: ui_type::DISPLAY_PX,
                        ..default()
                    },
                    hud_text_shadow_light_fg(),
                    TextColor(Color::srgb(0.93, 0.88, 0.78)),
                    Node::default(),
                ));
            })
            .observe(move |_: On<Pointer<Click>>, mut speed: ResMut<GameSpeedPreset>| {
                *speed = p;
            });
    }

    let faction_idle = btn_idle.clone();
    right
        .spawn((
            Name::new("TopbarFactionButton"),
            Button,
            Interaction::default(),
            FocusPolicy::Block,
            TsToolbarButton,
            ImageNode::new(faction_idle).with_mode(NodeImageMode::Sliced(btn_slicer.clone())),
            Node {
                width: Val::Px(136.0),
                height: Val::Px(action_button_height),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new("Faction"),
                TextFont {
                    font: font.clone(),
                    font_size: ui_type::DISPLAY_PX,
                    ..default()
                },
                hud_text_shadow_light_fg(),
                TextColor(Color::srgb(0.93, 0.88, 0.78)),
                Node::default(),
            ));
        })
        .observe(|_: On<Pointer<Click>>, mut state: ResMut<GameTopbarState>| {
            state.faction_open = !state.faction_open;
        });

    let settings_idle = btn_idle.clone();
    right
        .spawn((
            Name::new("TopbarSettingsButton"),
            Button,
            Interaction::default(),
            FocusPolicy::Block,
            TsToolbarButton,
            ImageNode::new(settings_idle).with_mode(NodeImageMode::Sliced(btn_slicer.clone())),
            Node {
                width: Val::Px(136.0),
                height: Val::Px(action_button_height),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new("Settings"),
                TextFont {
                    font: font.clone(),
                    font_size: ui_type::DISPLAY_PX,
                    ..default()
                },
                hud_text_shadow_light_fg(),
                TextColor(Color::srgb(0.93, 0.88, 0.78)),
                Node::default(),
            ));
        })
        .observe(|_: On<Pointer<Click>>, mut state: ResMut<GameTopbarState>| {
            state.settings_open = !state.settings_open;
        });
}

/// Контейнер `TopbarRightCluster` + вызов [`spawn_topbar_right_cluster`].
pub(crate) fn spawn_topbar_right_cluster_host(
    bar: &mut ChildSpawnerCommands<'_>,
    topbar_height: f32,
    font: &Handle<Font>,
    btn_slicer: &TextureSlicer,
    btn_idle: &Handle<Image>,
    dev_mode_label: &str,
    speed_button_size: Vec2,
    action_button_height: f32,
) {
    bar.spawn((
        Name::new("TopbarRightCluster"),
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Px(TOPBAR_RIGHT_ZONE_WIDTH + TOPBAR_RIGHT_MARGIN),
            height: Val::Px(topbar_height),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(TOPBAR_CLUSTER_GAP),
            padding: UiRect::left(Val::Px(TOPBAR_RIGHT_MARGIN)),
            ..default()
        },
    ))
    .with_children(|right| {
        spawn_topbar_right_cluster(
            right,
            font,
            btn_slicer,
            btn_idle,
            dev_mode_label,
            speed_button_size,
            action_button_height,
        );
    });
}
