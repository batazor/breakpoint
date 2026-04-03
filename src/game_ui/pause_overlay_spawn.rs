//! Оверлей паузы (ESC): затемнение и три кнопки.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use bevy::ui::widget::NodeImageMode;
use bevy::ui::FocusPolicy;
use crate::asset_loading::AppState;
use crate::hud::{GamePaused, GameTopbarState, hud_text_shadow_light_fg, TsToolbarButton};
use crate::ui_assets::{ui_type, UiAssets};

use super::components::PauseOverlayRoot;

pub(crate) fn spawn_pause_overlay(ui: &mut ChildSpawnerCommands<'_>, ui_assets: &UiAssets) {
    let pause_btn_w = 280.0_f32;
    let pause_btn_h = 48.0_f32;
    let panel_font = ui_assets.font.clone();
    let display = ui_assets.font_display.clone();
    let pause_idle = ui_assets.ui_button_blue_pressed.clone();
    let pause_slicer = ui_assets.slicer_button_blue.clone();

    ui.spawn((
        Name::new("PauseOverlay"),
        PauseOverlayRoot,
        Pickable::IGNORE,
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(14.0),
            padding: UiRect::top(Val::Px(110.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.02, 0.03, 0.06, 0.62)),
        Visibility::Hidden,
        GlobalZIndex(500),
    ))
    .with_children(|pause| {
        pause.spawn((
            Text::new("Пауза"),
            TextFont {
                font: display.clone(),
                font_size: ui_type::PAUSE_TITLE_PX,
                ..default()
            },
            hud_text_shadow_light_fg(),
            TextColor(Color::srgb(0.95, 0.92, 0.84)),
            Node {
                margin: UiRect::bottom(Val::Px(8.0)),
                ..default()
            },
            Pickable::IGNORE,
        ));

        pause
            .spawn((
                Button,
                Interaction::default(),
                FocusPolicy::Block,
                TsToolbarButton,
                ImageNode::new(pause_idle.clone())
                    .with_mode(NodeImageMode::Sliced(pause_slicer.clone())),
                Node {
                    width: Val::Px(pause_btn_w),
                    height: Val::Px(pause_btn_h),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("Продолжить"),
                    TextFont {
                        font: panel_font.clone(),
                        font_size: ui_type::DISPLAY_PX,
                        ..default()
                    },
                    hud_text_shadow_light_fg(),
                    TextColor(Color::srgb(0.93, 0.88, 0.78)),
                    Node::default(),
                ));
            })
            .observe(|_: On<Pointer<Click>>, mut state: ResMut<GamePaused>| {
                state.0 = false;
            });

        pause
            .spawn((
                Button,
                Interaction::default(),
                FocusPolicy::Block,
                TsToolbarButton,
                ImageNode::new(pause_idle.clone())
                    .with_mode(NodeImageMode::Sliced(pause_slicer.clone())),
                Node {
                    width: Val::Px(pause_btn_w),
                    height: Val::Px(pause_btn_h),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("Настройки"),
                    TextFont {
                        font: panel_font.clone(),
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
                 mut state: ResMut<GamePaused>,
                 mut top: ResMut<GameTopbarState>| {
                    state.0 = false;
                    top.settings_open = true;
                },
            );

        pause
            .spawn((
                Button,
                Interaction::default(),
                FocusPolicy::Block,
                TsToolbarButton,
                ImageNode::new(pause_idle).with_mode(NodeImageMode::Sliced(pause_slicer)),
                Node {
                    width: Val::Px(pause_btn_w),
                    height: Val::Px(pause_btn_h),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("В меню"),
                    TextFont {
                        font: panel_font,
                        font_size: ui_type::DISPLAY_PX,
                        ..default()
                    },
                    hud_text_shadow_light_fg(),
                    TextColor(Color::srgb(0.93, 0.88, 0.78)),
                    Node::default(),
                ));
            })
            .observe(|_: On<Pointer<Click>>, mut next: ResMut<NextState<AppState>>| {
                next.set(AppState::MainMenu);
            });
    });
}
