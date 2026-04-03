//! HUD панель ресурсов (еда, дерево, камень, золото).

use bevy::prelude::*;
use bevy::text::LineHeight;
use bevy::ui::widget::NodeImageMode;
use bevy::ui::FocusPolicy;
use bevy_ui_widgets::{checkbox_self_update, observe, Checkbox, ControlOrientation, Scrollbar};

use crate::ui_assets::UiAssets;

use super::*;
use super::helpers::{spawn_labeled_ribbon_row, spawn_resource_text_with_icon, RibbonLabelStyle};

#[derive(Clone, Copy)]
pub struct ResourcesBarOptions {
    /// Панель для экрана теста UI: маркер для despawn и те же виджеты, что в бою.
    pub ui_kit_test: bool,
    /// Дублировать переключатель Dev mode в левой колонке (в бою он в верхней панели).
    pub show_dev_mode_row: bool,
}

impl Default for ResourcesBarOptions {
    fn default() -> Self {
        Self {
            ui_kit_test: false,
            show_dev_mode_row: false,
        }
    }
}

/// Создает панель ресурсов с иконками и значениями.
pub fn build_resources_bar(
    commands: &mut Commands,
    ui_assets: &UiAssets,
    food_icon: Handle<Image>,
    wood_icon: Handle<Image>,
    stone_icon: Handle<Image>,
    gold_icon: Handle<Image>,
    gold_highlight: Handle<Image>,
    gold_highlight_layout: Handle<TextureAtlasLayout>,
    options: ResourcesBarOptions,
) {
    let node = Node {
        position_type: PositionType::Absolute,
        top: Val::Px(12.0),
        left: Val::Px(12.0),
        max_height: Val::Px(HUD_RESOURCES_MAX_HEIGHT),
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(8.0),
        padding: hud_parchment_padding(HUD_PANEL_PADDING, HUD_PANEL_PADDING),
        overflow: Overflow::scroll_y(),
        ..default()
    };

    let mut entity_commands = commands.spawn((
        Name::new("HudResources"),
        HudResourcesRoot,
        UiPointerBlocker,
        Interaction::default(),
        FocusPolicy::Block,
        ImageNode::new(ui_assets.ui_banner_connection_left.clone())
            .with_mode(NodeImageMode::Sliced(ui_assets.slicer_banner_left.clone())),
        node,
        ScrollPosition::default(),
        HudScrollArea,
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
    ));
    if options.ui_kit_test {
        entity_commands.insert(UiKitTestOwned);
    }

    let entity_id = entity_commands.id();

    // Добавить Scrollbar для прокрутки вертикального содержимого
    entity_commands.insert(Scrollbar::new(entity_id, ControlOrientation::Vertical, 10.0));

    entity_commands
        .with_children(|parent| {
            parent
                .spawn((
                    Name::new("HudResourcesRibbon"),
                    IgnoreScroll(BVec2::new(false, true)),
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(HUD_RESOURCES_RIBBON_HEIGHT),
                        margin: UiRect::bottom(Val::Px(4.0)),
                        position_type: PositionType::Relative,
                        ..default()
                    },
                ))
                .with_children(|ribbon_row| {
                    ribbon_row.spawn((
                        ImageNode::new(ui_assets.ui_ribbon_yellow.clone())
                            .with_mode(NodeImageMode::Sliced(ui_assets.slicer_ribbon_256.clone())),
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            right: Val::Px(0.0),
                            top: Val::Px(0.0),
                            bottom: Val::Px(0.0),
                            ..default()
                        },
                    ));
                    ribbon_row.spawn((
                        Text::new("Ресурсы"),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 20.0,
                            ..default()
                        },
                        hud_text_shadow_light_fg(),
                        TextColor(Color::WHITE),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            justify_content: JustifyContent::FlexStart,
                            align_items: AlignItems::Center,
                            position_type: PositionType::Relative,
                            padding: hud_ribbon_label_padding(),
                            ..default()
                        },
                    ));
                });
            spawn_resource_text_with_icon(
                parent,
                "0",
                HudFoodText,
                HudResourceKind::Food,
                food_icon,
                ui_assets,
                "HudFoodRow",
                "HudFoodIcon",
            );
            spawn_resource_text_with_icon(
                parent,
                "0",
                HudWoodText,
                HudResourceKind::Wood,
                wood_icon,
                ui_assets,
                "HudWoodRow",
                "HudWoodIcon",
            );
            spawn_resource_text_with_icon(
                parent,
                "0",
                HudStoneText,
                HudResourceKind::Stone,
                stone_icon,
                ui_assets,
                "HudStoneRow",
                "HudStoneIcon",
            );

            parent
                .spawn((
                    Name::new("HudGoldRow"),
                    HudResourceButton(HudResourceKind::Gold),
                    UiPointerBlocker,
                    Button,
                    Interaction::default(),
                    FocusPolicy::Block,
                    HudTinySwordsBlueButton,
                    ImageNode::new(ui_assets.ui_button_blue_pressed.clone())
                        .with_mode(NodeImageMode::Sliced(ui_assets.slicer_button_blue.clone())),
                    Node {
                        align_items: AlignItems::Center,
                        min_width: Val::Px(HUD_ROW_MIN_WIDTH),
                        min_height: Val::Px(HUD_RESOURCES_ROW_HEIGHT),
                        padding: UiRect::new(
                            Val::Px(HUD_GOLD_ICON_SIZE + HUD_RESOURCE_TEXT_GAP_AFTER_ICON + 4.0),
                            Val::Px(10.0),
                            Val::Px(10.0),
                            Val::Px(10.0),
                        ),
                        border: UiRect::ZERO,
                        position_type: PositionType::Relative,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
                    BorderColor::all(Color::NONE),
                ))
                .with_children(|row| {
                    row.spawn((
                        Name::new("HudGoldIconRoot"),
                        Node {
                            width: Val::Px(HUD_GOLD_ICON_SIZE),
                            height: Val::Px(HUD_GOLD_ICON_SIZE),
                            position_type: PositionType::Absolute,
                            left: Val::Px(HUD_RESOURCE_ROW_ICON_LEFT),
                            top: Val::Px((HUD_RESOURCES_ROW_HEIGHT - HUD_GOLD_ICON_SIZE) * 0.5),
                            ..default()
                        },
                    ))
                    .with_children(|icon| {
                        icon.spawn((
                            Name::new("HudGoldIcon"),
                            ImageNode::new(gold_icon),
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Percent(100.0),
                                position_type: PositionType::Absolute,
                                left: Val::Px(0.0),
                                top: Val::Px(0.0),
                                ..default()
                            },
                        ));
                        icon.spawn((
                            Name::new("HudGoldHighlight"),
                            HudGoldHighlight,
                            HudGoldHighlightAnim {
                                timer: Timer::from_seconds(
                                    1.0 / HUD_GOLD_HIGHLIGHT_FPS,
                                    TimerMode::Repeating,
                                ),
                            },
                            ImageNode::from_atlas_image(
                                gold_highlight,
                                TextureAtlas {
                                    layout: gold_highlight_layout,
                                    index: 0,
                                },
                            ),
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Percent(100.0),
                                position_type: PositionType::Absolute,
                                left: Val::Px(0.0),
                                top: Val::Px(0.0),
                                ..default()
                            },
                        ));
                    });
                    row.spawn((
                        Name::new("HudGoldText"),
                        HudGoldText,
                        Text::new("0"),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: HUD_GOLD_FONT_SIZE,
                            ..default()
                        },
                        LineHeight::RelativeToFont(1.15),
                        hud_text_shadow_light_fg(),
                        TextColor(HUD_TEXT_STONE_BUTTON),
                    ));
                });

            parent
                .spawn((
                    Name::new("HudResourceEditModal"),
                    ResourceEditModalRoot,
                    UiPointerBlocker,
                    Visibility::Hidden,
                    Interaction::default(),
                    FocusPolicy::Block,
                    ImageNode::new(ui_assets.ui_banner_connection_left.clone())
                        .with_mode(NodeImageMode::Sliced(ui_assets.slicer_banner_left.clone())),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(220.0),
                        top: Val::Px(20.0),
                        width: Val::Px(HUD_MODAL_WIDTH),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(10.0),
                        padding: hud_parchment_padding(HUD_PANEL_PADDING, HUD_PANEL_PADDING),
                        border: UiRect::ZERO,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
                    BorderColor::all(Color::NONE),
                ))
                .with_children(|modal| {
                    spawn_labeled_ribbon_row(
                        modal,
                        ui_assets,
                        ui_assets.ui_ribbon_blue_large.clone(),
                        "Редактор",
                        "ResourceEditModalRibbon",
                        HUD_RIBBON_HEIGHT,
                        6.0,
                        hud_ribbon_label_padding(),
                        16.0,
                        false,
                        RibbonLabelStyle::default(),
                        None,
                    );
                    modal.spawn((
                        ResourceEditModalTitle,
                        Text::new("Set Resource"),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 22.0,
                            ..default()
                        },
                        hud_text_shadow_dark_fg(),
                        TextColor(HUD_TEXT_PARCHMENT_TITLE),
                    ));
                    modal.spawn((
                        ResourceEditModalValue,
                        Text::new("Value: 0|"),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 26.0,
                            ..default()
                        },
                        hud_text_shadow_light_fg(),
                        TextColor(Color::srgb(0.92, 0.90, 0.86)),
                        Node {
                            padding: UiRect::axes(Val::Px(HUD_PARCHMENT_ROW_INSET_X), Val::Px(8.0)),
                            border: UiRect::ZERO,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.10, 0.09, 0.08, 0.96)),
                        BorderColor::all(Color::NONE),
                    ));
                    modal.spawn((
                        ResourceEditModalHelp,
                        Text::new(
                            "Only digits 0-9. Backspace deletes. Enter applies. Esc cancels.",
                        ),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 15.0,
                            ..default()
                        },
                        hud_text_shadow_dark_fg(),
                        TextColor(HUD_TEXT_PARCHMENT_MUTED),
                    ));
                    modal
                        .spawn((Node {
                            width: Val::Percent(100.0),
                            column_gap: Val::Px(8.0),
                            ..default()
                        },))
                        .with_children(|buttons| {
                            buttons
                                .spawn((
                                    ResourceEditApplyButton,
                                    UiPointerBlocker,
                                    Button,
                                    Interaction::default(),
                                    HudTinySwordsBlueButton,
                                    ImageNode::new(ui_assets.ui_button_blue_pressed.clone())
                                        .with_mode(NodeImageMode::Sliced(
                                            ui_assets.slicer_button_blue.clone(),
                                        )),
                                    Node {
                                        min_width: Val::Px(140.0),
                                        min_height: Val::Px(HUD_UI_BUTTON_MIN_HEIGHT),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::ZERO,
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
                                    BorderColor::all(Color::NONE),
                                ))
                                .with_children(|button| {
                                    button.spawn((
                                        Text::new("Apply"),
                                        TextFont {
                                            font: ui_assets.font.clone(),
                                            font_size: 18.0,
                                            ..default()
                                        },
                                        hud_text_shadow_light_fg(),
                                        TextColor(HUD_TEXT_STONE_BUTTON),
                                    ));
                                });
                            buttons
                                .spawn((
                                    ResourceEditCancelButton,
                                    UiPointerBlocker,
                                    Button,
                                    Interaction::default(),
                                    HudTinySwordsBlueButton,
                                    ImageNode::new(ui_assets.ui_button_blue_pressed.clone())
                                        .with_mode(NodeImageMode::Sliced(
                                            ui_assets.slicer_button_blue.clone(),
                                        )),
                                    Node {
                                        min_width: Val::Px(140.0),
                                        min_height: Val::Px(HUD_UI_BUTTON_MIN_HEIGHT),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::ZERO,
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
                                    BorderColor::all(Color::NONE),
                                ))
                                .with_children(|button| {
                                    button.spawn((
                                        Text::new("Cancel"),
                                        TextFont {
                                            font: ui_assets.font.clone(),
                                            font_size: 18.0,
                                            ..default()
                                        },
                                        hud_text_shadow_light_fg(),
                                        TextColor(HUD_TEXT_STONE_BUTTON),
                                    ));
                                });
                        });
                });

            if options.show_dev_mode_row {
                parent
                    .spawn((
                        Name::new("HudDevModeRow"),
                        Node {
                            width: Val::Percent(100.0),
                            min_width: Val::Px(HUD_ROW_MIN_WIDTH),
                            min_height: Val::Px(HUD_RESOURCES_ROW_HEIGHT),
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                            border: UiRect::ZERO,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(12.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
                        BorderColor::all(Color::NONE),
                    ))
                    .with_children(|row| {
                        row.spawn((
                            Name::new("HudDevModeCheckbox"),
                            DevModeToggleButton,
                            Checkbox::default(),
                            observe(checkbox_self_update),
                            FocusPolicy::Block,
                            Node {
                                min_width: Val::Px(32.0),
                                min_height: Val::Px(32.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                        ));
                        row.spawn((
                            DevModeToggleText,
                            Text::new("Dev Mode"),
                            TextFont {
                                font: ui_assets.font.clone(),
                                font_size: HUD_ROW_FONT_SIZE,
                                ..default()
                            },
                            LineHeight::RelativeToFont(1.2),
                            hud_text_shadow_light_fg(),
                            TextColor(HUD_TEXT_STONE_BUTTON),
                        ));
                    });
            }

            parent
                .spawn((
                    Name::new("HudGameTimeRow"),
                    Node {
                        width: Val::Percent(100.0),
                        min_width: Val::Px(HUD_ROW_MIN_WIDTH),
                        min_height: Val::Px(HUD_RESOURCES_ROW_HEIGHT),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                        border: UiRect::ZERO,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
                    BorderColor::all(Color::NONE),
                ))
                .with_children(|row| {
                    row.spawn((
                        GameTimeText,
                        Text::new("Day 1  06:00"),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 18.0,
                            ..default()
                        },
                        LineHeight::RelativeToFont(1.0),
                        hud_text_shadow_dark_fg(),
                        TextColor(HUD_TEXT_PARCHMENT_BODY),
                    ));
                });

            parent
                .spawn((Node {
                    width: Val::Percent(100.0),
                    column_gap: Val::Px(6.0),
                    ..default()
                },))
                .with_children(|speeds| {
                    for preset in [
                        GameSpeedPreset::Normal,
                        GameSpeedPreset::Fast,
                        GameSpeedPreset::VeryFast,
                    ] {
                        speeds
                            .spawn((
                                Name::new(format!("GameSpeed{}", preset.label())),
                                GameSpeedButton(preset),
                                UiPointerBlocker,
                                Button,
                                Interaction::default(),
                                FocusPolicy::Block,
                                ImageNode::new(ui_assets.ui_button_blue_pressed.clone()).with_mode(
                                    NodeImageMode::Sliced(ui_assets.slicer_button_blue.clone()),
                                ),
                                Node {
                                    min_width: Val::Px(56.0),
                                    min_height: Val::Px(HUD_RESOURCES_ROW_HEIGHT),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    border: UiRect::ZERO,
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
                                BorderColor::all(Color::NONE),
                            ))
                            .with_children(|button| {
                                button.spawn((
                                    Text::new(preset.label()),
                                    TextFont {
                                        font: ui_assets.font.clone(),
                                        font_size: 16.0,
                                        ..default()
                                    },
                                    hud_text_shadow_light_fg(),
                                    TextColor(HUD_TEXT_STONE_BUTTON),
                                ));
                            });
                    }
                });
        });
}
