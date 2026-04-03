//! Фон топбара: ресурсы, время по центру, правый кластер кнопок.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use bevy::sprite::TextureSlicer;
use bevy::ui::widget::NodeImageMode;
use bevy::ui::FocusPolicy;

use crate::buildings::SelectedBuilding;
use crate::gold::SelectedGoldMine;
use crate::hud::{
    GamePaused, GameTopbarState, SelectedActor, TsToolbarButton, hud_text_shadow_light_fg,
    HUD_TEXT_STONE_BUTTON,
};
use crate::ui_assets::ui_type;

use super::components::{TopbarPauseButton, TopbarTimeText};
use super::resource_slots::spawn_all_resource_slots;
use super::topbar_right_cluster::spawn_topbar_right_cluster_host;

pub(crate) fn spawn_topbar_background(
    ui: &mut ChildSpawnerCommands<'_>,
    topbar_height: f32,
    topbar_center_y: f32,
    food_icon: Handle<Image>,
    wood_icon: Handle<Image>,
    stone_icon: Handle<Image>,
    gold_icon: Handle<Image>,
    res_font: &Handle<Font>,
    mono_font: &Handle<Font>,
    font: &Handle<Font>,
    btn_slicer: &TextureSlicer,
    btn_idle: &Handle<Image>,
    dev_mode_label: &str,
    speed_button_size: Vec2,
    action_button_height: f32,
) {
    ui.spawn((
        Name::new("TopbarBg"),
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(topbar_height),
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.05, 0.06, 0.08, 0.90)),
        Pickable::IGNORE,
    ))
    .with_children(|bar| {
        spawn_all_resource_slots(
            bar,
            topbar_center_y,
            food_icon,
            wood_icon,
            stone_icon,
            gold_icon,
            res_font,
        );

        bar.spawn((
            Name::new("TopbarTimeLayer"),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                height: Val::Px(topbar_height),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|c| {
            c.spawn((
                Name::new("TopbarTimeRow"),
                Pickable::IGNORE,
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                },
            ))
            .with_children(|row| {
                let pause_idle = btn_idle.clone();
                let pause_slicer = btn_slicer.clone();
                let pause_font = font.clone();
                let pause_w = 52.0_f32;
                let pause_h = speed_button_size.y;
                row.spawn((
                    Name::new("TopbarPauseButton"),
                    TopbarPauseButton,
                    Button,
                    Interaction::default(),
                    FocusPolicy::Block,
                    TsToolbarButton,
                    ImageNode::new(pause_idle).with_mode(NodeImageMode::Sliced(pause_slicer)),
                    Node {
                        width: Val::Px(pause_w),
                        height: Val::Px(pause_h),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        flex_shrink: 0.0,
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("⏸"),
                        TextFont {
                            font: pause_font,
                            font_size: ui_type::DISPLAY_PX,
                            ..default()
                        },
                        hud_text_shadow_light_fg(),
                        TextColor(Color::srgb(0.93, 0.88, 0.78)),
                        Node::default(),
                    ));
                })
                .observe(
                    |_: On<Pointer<Click>>,
                     mut paused: ResMut<GamePaused>,
                     mut topbar: ResMut<GameTopbarState>,
                     mut selected_actor: ResMut<SelectedActor>,
                     mut selected_building: ResMut<SelectedBuilding>,
                     mut selected_gold_mine: ResMut<SelectedGoldMine>| {
                        if paused.0 {
                            paused.0 = false;
                        } else {
                            paused.0 = true;
                            topbar.faction_open = false;
                            topbar.settings_open = false;
                            selected_actor.0 = None;
                            selected_building.0 = None;
                            selected_gold_mine.0 = None;
                        }
                    },
                );

                row.spawn((
                    Name::new("TopbarTime"),
                    TopbarTimeText,
                    Text::new("Day 1  06:00"),
                    TextFont {
                        font: mono_font.clone(),
                        font_size: ui_type::TIME_PX,
                        ..default()
                    },
                    hud_text_shadow_light_fg(),
                    TextColor(HUD_TEXT_STONE_BUTTON),
                    Node::default(),
                ));
            });
        });

        spawn_topbar_right_cluster_host(
            bar,
            topbar_height,
            font,
            btn_slicer,
            btn_idle,
            dev_mode_label,
            speed_button_size,
            action_button_height,
        );
    });
}
