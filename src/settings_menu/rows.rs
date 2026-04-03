//! Строки настроек и кнопки с `ImageNode`.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use bevy::sprite::TextureSlicer;
use bevy::ui::widget::NodeImageMode;
use bevy::ui::FocusPolicy;

use super::components::{
    AiModeDisplay, SettingsButton, SettingsButtonLabel, SettingsVolumeValue,
};
use super::constants::*;
use super::types::{SettingsMenuClick, SettingsUiAction, VolumeKind};

fn abs_px(left: f32, top: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(left),
        top: Val::Px(top),
        width: Val::Px(w),
        height: Val::Px(h),
        ..default()
    }
}

fn abs_button(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(x),
        top: Val::Px(y),
        width: Val::Px(w),
        height: Val::Px(h),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    }
}

pub(crate) fn spawn_section_title(parent: &mut ChildSpawnerCommands<'_>, font: &Handle<Font>, label: &str, left: f32, top: f32) {
    parent.spawn((
        Text::new(label),
        TextFont {
            font: font.clone(),
            font_size: 18.0,
            ..default()
        },
        TextColor(ACCENT),
        abs_px(left, top, 400.0, 24.0),
        Pickable::IGNORE,
    ));
}

pub(crate) fn spawn_info_row(
    parent: &mut ChildSpawnerCommands<'_>,
    font: &Handle<Font>,
    label: &str,
    body: &str,
    top: f32,
) {
    parent
        .spawn((
            abs_px(30.0, top, 640.0, 62.0),
            BackgroundColor(ROW_BG),
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn((
                Text::new(label),
                TextFont {
                    font: font.clone(),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(ACCENT),
                abs_px(18.0, 18.0, 80.0, 28.0),
                Pickable::IGNORE,
            ));
            row.spawn((
                Text::new(body),
                TextFont {
                    font: font.clone(),
                    font_size: 17.0,
                    ..default()
                },
                TextColor(TEXT_BODY),
                abs_px(104.0, 18.0, 500.0, 30.0),
                Pickable::IGNORE,
            ));
        });
}

pub(crate) fn spawn_volume_row(
    parent: &mut ChildSpawnerCommands<'_>,
    font: &Handle<Font>,
    mono_font: &Handle<Font>,
    btn_slicer: &TextureSlicer,
    btn_idle: &Handle<Image>,
    kind: VolumeKind,
    title: &str,
    top: f32,
) {
    parent
        .spawn((
            abs_px(30.0, top, 640.0, 68.0),
            BackgroundColor(ROW_BG),
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn((
                Text::new(title),
                TextFont {
                    font: font.clone(),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(ACCENT),
                abs_px(18.0, 22.0, 200.0, 24.0),
                Pickable::IGNORE,
            ));
            row.spawn((
                SettingsVolumeValue(kind),
                Text::new(""),
                TextFont {
                    font: mono_font.clone(),
                    font_size: 17.0,
                    ..default()
                },
                TextColor(TEXT_BODY),
                abs_px(350.0, 20.0, 140.0, 28.0),
                Pickable::IGNORE,
            ));

            spawn_primary_button(
                row,
                font,
                btn_slicer,
                btn_idle,
                "−",
                SettingsUiAction::Nudge {
                    kind,
                    delta_db: -VOL_STEP_DB,
                },
                510.0,
                10.0,
                48.0,
                46.0,
            );
            spawn_primary_button(
                row,
                font,
                btn_slicer,
                btn_idle,
                "+",
                SettingsUiAction::Nudge {
                    kind,
                    delta_db: VOL_STEP_DB,
                },
                572.0,
                10.0,
                48.0,
                46.0,
            );
        });
}

pub(crate) fn spawn_ai_mode_row(
    parent: &mut ChildSpawnerCommands<'_>,
    font: &Handle<Font>,
    btn_slicer: &TextureSlicer,
    btn_idle: &Handle<Image>,
    top: f32,
) {
    parent
        .spawn((
            abs_px(30.0, top, 640.0, 62.0),
            BackgroundColor(ROW_BG),
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn((
                Text::new("Description generation"),
                TextFont {
                    font: font.clone(),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(ACCENT),
                abs_px(18.0, 18.0, 300.0, 28.0),
                Pickable::IGNORE,
            ));
            row.spawn((
                AiModeDisplay,
                Text::new(""),
                TextFont {
                    font: font.clone(),
                    font_size: 17.0,
                    ..default()
                },
                TextColor(TEXT_BODY),
                abs_px(350.0, 18.0, 140.0, 28.0),
                Pickable::IGNORE,
            ));

            spawn_primary_button(
                row,
                font,
                btn_slicer,
                btn_idle,
                "Toggle",
                SettingsUiAction::ToggleAiDescriptionMode,
                510.0,
                10.0,
                110.0,
                46.0,
            );
        });
}

pub(crate) fn spawn_primary_button(
    parent: &mut ChildSpawnerCommands<'_>,
    font: &Handle<Font>,
    btn_slicer: &TextureSlicer,
    btn_idle: &Handle<Image>,
    label: &str,
    action: SettingsUiAction,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) {
    parent
        .spawn((
            SettingsButton,
            Button,
            Interaction::default(),
            FocusPolicy::Block,
            ImageNode::new(btn_idle.clone()).with_mode(NodeImageMode::Sliced(btn_slicer.clone())),
            abs_button(x, y, w, h),
            BackgroundColor(Color::NONE),
        ))
        .with_children(|b| {
            b.spawn((
                SettingsButtonLabel,
                Text::new(label),
                TextFont {
                    font: font.clone(),
                    font_size: if w <= 52.0 { 26.0 } else { 22.0 },
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.92, 0.84)),
                Node::default(),
            ));
        })
        .observe(move |_: On<Pointer<Click>>, mut w: MessageWriter<SettingsMenuClick>| {
            w.write(SettingsMenuClick(action));
        });
}
