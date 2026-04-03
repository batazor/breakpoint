//! Выпадающая панель Settings из топбара (баннер + Save / Exit).

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use bevy::ui::widget::NodeImageMode;
use bevy::ui::FocusPolicy;
use crate::asset_loading::AppState;
use crate::hud::{hud_text_shadow_dark_fg, hud_text_shadow_light_fg, TsToolbarButton};
use crate::ui_assets::{ui_type, UiAssets};

use super::components::{RequestSaveGame, SaveGameInProgress, SettingsPanel, TopbarSaveGameButton};

pub(crate) fn spawn_settings_panel(ui: &mut ChildSpawnerCommands<'_>, ui_assets: &UiAssets) {
    let panel_w = 520.0_f32;
    let panel_h = 188.0_f32;
    let banner_slicer = ui_assets.slicer_banner_left.clone();
    let banner_img = ui_assets.ui_banner_connection_left.clone();
    let btn_row_h = 44.0_f32;
    let pad_x = 22.0_f32;
    let pad_top = 18.0_f32;
    let pad_bottom = 16.0_f32;

    ui.spawn((
        Name::new("SettingsPanel"),
        SettingsPanel,
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(70.0),
            width: Val::Percent(28.0),
            top: Val::Px(76.0),
            min_height: Val::Px(panel_h),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Stretch,
            ..default()
        },
        Visibility::Hidden,
        GlobalZIndex(410),
    ))
    .with_children(|panel| {
        let font_panel = ui_assets.font.clone();
        let btn_slicer = ui_assets.slicer_button_blue.clone();
        let btn_idle = ui_assets.ui_button_blue_pressed.clone();

        panel.spawn((
            ImageNode::new(banner_img).with_mode(NodeImageMode::Sliced(banner_slicer)),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Px(panel_w),
                height: Val::Px(panel_h),
                ..default()
            },
            Pickable::IGNORE,
        ));

        panel
            .spawn((
                Name::new("SettingsPanelContent"),
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Relative,
                    width: Val::Px(panel_w),
                    min_height: Val::Px(panel_h),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(10.0),
                    padding: UiRect::new(
                        Val::Px(pad_x),
                        Val::Px(pad_x),
                        Val::Px(pad_top),
                        Val::Px(pad_bottom),
                    ),
                    align_items: AlignItems::Stretch,
                    ..default()
                },
            ))
            .with_children(|col| {
                col.spawn((
                    Text::new("Settings"),
                    TextFont {
                        font: font_panel.clone(),
                        font_size: ui_type::PANEL_TITLE_PX,
                        ..default()
                    },
                    hud_text_shadow_dark_fg(),
                    TextColor(Color::srgb(0.22, 0.16, 0.10)),
                    Node {
                        width: Val::Percent(100.0),
                        margin: UiRect::new(
                            Val::Px(42.0),
                            Val::ZERO,
                            Val::Px(6.0),
                            Val::ZERO,
                        ),
                        ..default()
                    },
                    Pickable::IGNORE,
                ));

                let save_idle = btn_idle.clone();
                col.spawn((
                    Name::new("SettingsSaveButton"),
                    TopbarSaveGameButton,
                    Button,
                    Interaction::default(),
                    FocusPolicy::Block,
                    TsToolbarButton,
                    ImageNode::new(save_idle).with_mode(NodeImageMode::Sliced(btn_slicer.clone())),
                    Node {
                        width: Val::Percent(100.0),
                        min_height: Val::Px(btn_row_h),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::ZERO,
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("Save game"),
                        TextFont {
                            font: font_panel.clone(),
                            font_size: ui_type::PANEL_BODY_PX,
                            ..default()
                        },
                        hud_text_shadow_light_fg(),
                        TextColor(Color::srgb(0.93, 0.88, 0.78)),
                        Node {
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                    ));
                })
                .observe(
                    |_: On<Pointer<Click>>,
                     mut commands: Commands,
                     busy: Res<SaveGameInProgress>| {
                        if busy.0 {
                            return;
                        }
                        commands.trigger(RequestSaveGame);
                    },
                );

                let exit_idle = btn_idle.clone();
                col.spawn((
                    Name::new("SettingsExitButton"),
                    Button,
                    Interaction::default(),
                    FocusPolicy::Block,
                    TsToolbarButton,
                    ImageNode::new(exit_idle).with_mode(NodeImageMode::Sliced(btn_slicer)),
                    Node {
                        width: Val::Percent(100.0),
                        min_height: Val::Px(btn_row_h),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::ZERO,
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("Exit to menu"),
                        TextFont {
                            font: font_panel.clone(),
                            font_size: ui_type::PANEL_BODY_PX,
                            ..default()
                        },
                        hud_text_shadow_light_fg(),
                        TextColor(Color::srgb(0.93, 0.88, 0.78)),
                        Node {
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                    ));
                })
                .observe(|_: On<Pointer<Click>>, mut next: ResMut<NextState<AppState>>| {
                    next.set(AppState::MainMenu);
                });
            });
    });
}
