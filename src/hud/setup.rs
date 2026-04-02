use bevy::{
    prelude::*,
    text::LineHeight,
    ui::{FocusPolicy, widget::NodeImageMode},
};
use pyri_tooltip::prelude::Tooltip;

use crate::buildings::BuildingAssets;

use super::*;

fn spawn_labeled_ribbon_row(
    parent: &mut ChildSpawnerCommands,
    ui_assets: &UiAssets,
    ribbon: Handle<Image>,
    label: &'static str,
    name: &'static str,
    ribbon_height: f32,
    bottom_margin: f32,
    label_padding: UiRect,
    title_font_size: f32,
) {
    parent
        .spawn((
            Name::new(name),
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(ribbon_height),
                margin: UiRect::bottom(Val::Px(bottom_margin)),
                position_type: PositionType::Relative,
                ..default()
            },
        ))
        .with_children(|ribbon_row| {
            ribbon_row.spawn((
                ImageNode::new(ribbon)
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
                Text::new(label),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: title_font_size,
                    ..default()
                },
                TextColor(HUD_TEXT_PARCHMENT_TITLE),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    position_type: PositionType::Relative,
                    padding: label_padding,
                    ..default()
                },
            ));
        });
}

pub fn setup_hud(
    mut commands: Commands,
    ui_assets: Res<UiAssets>,
    building_assets: Res<BuildingAssets>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let food_icon = ui_assets.hud_meat.clone();
    let wood_icon = ui_assets.hud_wood.clone();
    let stone_icon = ui_assets.hud_stone.clone();
    let gold_icon = ui_assets.hud_gold.clone();
    let house_preview = building_assets.house1.clone();
    let orc_house_preview = building_assets.orc_house.clone();
    let orc_tower_preview = building_assets.orc_tower.clone();
    let archery_preview = building_assets.archery.clone();
    let barracks_preview = building_assets.barracks.clone();
    let campfire_preview = building_assets.campfire.clone();
    let campfire_preview_layout = building_assets.campfire_layout.clone();
    let castle_preview = building_assets.castle.clone();
    let garden_preview = building_assets.garden_preview.clone();
    let monastery_preview = building_assets.monastery.clone();
    let tower_preview = building_assets.tower.clone();
    let gold_highlight = ui_assets.hud_gold_highlight.clone();
    let gold_highlight_layout = atlas_layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(128),
        HUD_GOLD_HIGHLIGHT_FRAMES as u32,
        1,
        None,
        None,
    ));

    build_resources_bar(
        &mut commands,
        &ui_assets,
        food_icon,
        wood_icon,
        stone_icon,
        gold_icon,
        gold_highlight,
        gold_highlight_layout,
    );
    build_actor_panel(&mut commands, &ui_assets);
    build_npc_context_menu(&mut commands, &ui_assets);
    build_trade_modal(&mut commands, &ui_assets);
    build_faction_panel(
        &mut commands,
        &ui_assets,
        house_preview,
        orc_house_preview,
        orc_tower_preview,
        archery_preview,
        barracks_preview,
        campfire_preview,
        campfire_preview_layout,
        castle_preview,
        garden_preview,
        monastery_preview,
        tower_preview,
    );
}

fn build_npc_context_menu(commands: &mut Commands, ui_assets: &UiAssets) {
    commands
        .spawn((
            Name::new("NpcContextMenu"),
            NpcContextMenuRoot,
            UiPointerBlocker,
            Visibility::Hidden,
            Interaction::default(),
            FocusPolicy::Block,
            ImageNode::new(ui_assets.ui_banner_connection_left.clone())
                .with_mode(NodeImageMode::Sliced(ui_assets.slicer_banner_left.clone())),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Px(220.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                padding: hud_parchment_padding(12.0, 12.0),
                border: UiRect::ZERO,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
            BorderColor::all(Color::NONE),
        ))
        .with_children(|menu| {
            spawn_labeled_ribbon_row(
                menu,
                ui_assets,
                ui_assets.ui_ribbon_blue_large.clone(),
                "Меню",
                "NpcContextMenuRibbon",
                HUD_RIBBON_HEIGHT,
                4.0,
                UiRect::ZERO,
                16.0,
            );
            menu.spawn((
                NpcContextMenuTitle,
                Text::new("Действия"),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 18.0,
                    ..default()
                },
                TextColor(HUD_TEXT_PARCHMENT_BODY),
            ));
            menu.spawn((
                NpcContextMenuCampfireButton,
                UiPointerBlocker,
                Button,
                Visibility::Inherited,
                Interaction::default(),
                HudTinySwordsBlueButton,
                ImageNode::new(ui_assets.ui_button_blue_pressed.clone())
                    .with_mode(NodeImageMode::Sliced(ui_assets.slicer_button_blue.clone())),
                Node {
                    width: Val::Percent(100.0),
                    min_height: Val::Px(43.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::ZERO,
                    padding: UiRect::axes(
                        Val::Px(HUD_PARCHMENT_ROW_INSET_X),
                        Val::Px(6.0),
                    ),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
                BorderColor::all(Color::NONE),
            ))
            .with_children(|button| {
                button.spawn((
                    Text::new("Развести костер"),
                    TextFont {
                        font: ui_assets.font.clone(),
                        font_size: 16.0,
                        ..default()
                    },
                    TextColor(HUD_TEXT_STONE_BUTTON),
                ));
            });
            menu.spawn((
                NpcContextMenuHarvestButton,
                UiPointerBlocker,
                Button,
                Visibility::Hidden,
                Interaction::default(),
                HudTinySwordsBlueButton,
                ImageNode::new(ui_assets.ui_button_blue_pressed.clone())
                    .with_mode(NodeImageMode::Sliced(ui_assets.slicer_button_blue.clone())),
                Node {
                    width: Val::Percent(100.0),
                    min_height: Val::Px(43.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::ZERO,
                    padding: UiRect::axes(
                        Val::Px(HUD_PARCHMENT_ROW_INSET_X),
                        Val::Px(6.0),
                    ),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
                BorderColor::all(Color::NONE),
            ))
            .with_children(|button| {
                button.spawn((
                    Text::new("Собрать урожай"),
                    TextFont {
                        font: ui_assets.font.clone(),
                        font_size: 16.0,
                        ..default()
                    },
                    TextColor(HUD_TEXT_STONE_BUTTON),
                ));
            });
        });
}

fn build_trade_modal(commands: &mut Commands, ui_assets: &UiAssets) {
    commands
        .spawn((
            Name::new("TradeModal"),
            TradeModalRoot,
            UiPointerBlocker,
            Visibility::Hidden,
            Interaction::default(),
            FocusPolicy::Block,
            ImageNode::new(ui_assets.ui_banner_connection_left.clone())
                .with_mode(NodeImageMode::Sliced(ui_assets.slicer_banner_left.clone())),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(10.0),
                top: Val::Percent(9.0),
                width: Val::Percent(80.0),
                max_width: Val::Px(1120.0),
                height: Val::Percent(82.0),
                max_height: Val::Px(760.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(12.0),
                padding: hud_parchment_padding(18.0, 18.0),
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
                "Trade",
                "TradeModalRibbon",
                HUD_RIBBON_HEIGHT,
                4.0,
                UiRect::ZERO,
                16.0,
            );
            modal.spawn((
                TradeModalTitle,
                Text::new("Trade"),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 22.0,
                    ..default()
                },
                TextColor(HUD_TEXT_PARCHMENT_TITLE),
            ));
            modal.spawn((
                TradeModalStatus,
                Text::new("Balance pending."),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 15.0,
                    ..default()
                },
                TextColor(HUD_TEXT_PARCHMENT_BODY),
            ));
            modal
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        column_gap: Val::Px(12.0),
                        ..default()
                    },
                ))
                .with_children(|row| {
                    for side in [TradePartySide::Left, TradePartySide::Right] {
                        row.spawn((
                            Node {
                                width: Val::Percent(50.0),
                                height: Val::Percent(100.0),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(8.0),
                                ..default()
                            },
                        ))
                        .with_children(|column| {
                            let inventory_label = match side {
                                TradePartySide::Left => "Selected Inventory",
                                TradePartySide::Right => "Target Inventory",
                            };
                            column.spawn((
                                Text::new(inventory_label),
                                TextFont {
                                    font: ui_assets.font.clone(),
                                    font_size: 15.0,
                                    ..default()
                                },
                                TextColor(HUD_TEXT_PARCHMENT_MUTED),
                            ));
                            column
                                .spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        flex_wrap: FlexWrap::Wrap,
                                        column_gap: Val::Px(8.0),
                                        row_gap: Val::Px(8.0),
                                        ..default()
                                    },
                                ))
                                .with_children(|grid| {
                                    for index in 0..ACTOR_INVENTORY_SLOTS {
                                        spawn_trade_slot(
                                            grid,
                                            ui_assets,
                                            side,
                                            TradeSlotArea::Inventory,
                                            index,
                                        );
                                    }
                                });

                            let offer_label = match side {
                                TradePartySide::Left => "Offer",
                                TradePartySide::Right => "Receive / Counter-offer",
                            };
                            column.spawn((
                                Text::new(offer_label),
                                TextFont {
                                    font: ui_assets.font.clone(),
                                    font_size: 15.0,
                                    ..default()
                                },
                                TextColor(HUD_TEXT_PARCHMENT_MUTED),
                            ));
                            column
                                .spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        flex_wrap: FlexWrap::Wrap,
                                        column_gap: Val::Px(8.0),
                                        row_gap: Val::Px(8.0),
                                        ..default()
                                    },
                                ))
                                .with_children(|grid| {
                                    for index in 0..8 {
                                        spawn_trade_slot(
                                            grid,
                                            ui_assets,
                                            side,
                                            TradeSlotArea::Offer,
                                            index,
                                        );
                                    }
                                });
                        });
                    }
                });
            modal
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::FlexEnd,
                        column_gap: Val::Px(10.0),
                        margin: UiRect::top(Val::Px(6.0)),
                        ..default()
                    },
                ))
                .with_children(|buttons| {
                    buttons
                        .spawn((
                            TradeConfirmButton,
                            UiPointerBlocker,
                            Button,
                            Interaction::default(),
                            HudTinySwordsBlueButton,
                            ImageNode::new(ui_assets.ui_button_blue_pressed.clone()).with_mode(
                                NodeImageMode::Sliced(ui_assets.slicer_button_blue.clone()),
                            ),
                            Node {
                                min_width: Val::Px(160.0),
                                min_height: Val::Px(HUD_UI_BUTTON_MIN_HEIGHT),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                            BorderColor::all(Color::NONE),
                        ))
                        .with_children(|button| {
                            button.spawn((
                                TradeConfirmButtonText,
                                Text::new("Confirm"),
                                TextFont {
                                    font: ui_assets.font.clone(),
                                    font_size: 16.0,
                                    ..default()
                                },
                                TextColor(HUD_TEXT_STONE_BUTTON),
                            ));
                        });
                    buttons
                        .spawn((
                            TradeCancelButton,
                            UiPointerBlocker,
                            Button,
                            Interaction::default(),
                            HudTinySwordsBlueButton,
                            ImageNode::new(ui_assets.ui_button_blue_pressed.clone()).with_mode(
                                NodeImageMode::Sliced(ui_assets.slicer_button_blue.clone()),
                            ),
                            Node {
                                min_width: Val::Px(160.0),
                                min_height: Val::Px(HUD_UI_BUTTON_MIN_HEIGHT),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                            BorderColor::all(Color::NONE),
                        ))
                        .with_children(|button| {
                            button.spawn((
                                Text::new("Cancel"),
                                TextFont {
                                    font: ui_assets.font.clone(),
                                    font_size: 16.0,
                                    ..default()
                                },
                                TextColor(HUD_TEXT_STONE_BUTTON),
                            ));
                        });
                });
        });

    commands
        .spawn((
            TradeDragPreview,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.18, 0.13, 0.07, 0.96)),
            BorderColor::all(Color::srgb(0.42, 0.34, 0.18)),
        ))
        .with_children(|preview| {
            preview.spawn((
                TradeDragPreviewText,
                Text::new("Dragging"),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 14.0,
                    ..default()
                },
                TextColor(HUD_TEXT_STONE_BUTTON),
            ));
        });
}

fn spawn_trade_slot(
    parent: &mut ChildSpawnerCommands,
    ui_assets: &UiAssets,
    side: TradePartySide,
    area: TradeSlotArea,
    index: usize,
) {
    parent
        .spawn((
            TradeSlotButton { side, area, index },
            UiPointerBlocker,
            Button,
            Interaction::default(),
            Node {
                width: Val::Percent(31.8),
                min_width: Val::Px(92.0),
                min_height: Val::Px(72.0),
                padding: UiRect::all(Val::Px(6.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.11, 0.10, 0.09, 0.92)),
            BorderColor::all(Color::NONE),
        ))
        .with_children(|slot| {
            slot.spawn((
                TradeSlotText,
                Text::new("Empty"),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 12.0,
                    ..default()
                },
                TextColor(HUD_TEXT_PARCHMENT_BODY),
            ));
        });
}

fn build_resources_bar(
    commands: &mut Commands,
    ui_assets: &UiAssets,
    food_icon: Handle<Image>,
    wood_icon: Handle<Image>,
    stone_icon: Handle<Image>,
    gold_icon: Handle<Image>,
    gold_highlight: Handle<Image>,
    gold_highlight_layout: Handle<TextureAtlasLayout>,
) {
    commands
        .spawn((
            Name::new("HudResources"),
            HudResourcesRoot,
            UiPointerBlocker,
            Interaction::default(),
            FocusPolicy::Block,
            ImageNode::new(ui_assets.ui_banner_connection_left.clone())
                .with_mode(NodeImageMode::Sliced(ui_assets.slicer_banner_left.clone())),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                left: Val::Px(12.0),
                max_height: Val::Px(HUD_RESOURCES_MAX_HEIGHT),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                padding: hud_parchment_padding(HUD_PANEL_PADDING, HUD_PANEL_PADDING),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
            HudScrollArea,
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Name::new("HudResourcesRibbon"),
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
                        ImageNode::new(ui_assets.ui_ribbon_yellow.clone()).with_mode(
                            NodeImageMode::Sliced(ui_assets.slicer_ribbon_256.clone()),
                        ),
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
                        TextColor(Color::WHITE),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            justify_content: JustifyContent::FlexStart,
                            align_items: AlignItems::Center,
                            position_type: PositionType::Relative,
                            padding: UiRect::left(Val::Px(30.0)),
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
                            Val::Px(
                                HUD_FOOD_ICON_SIZE + HUD_RESOURCE_TEXT_GAP_AFTER_ICON + 4.0,
                            ),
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
                            width: Val::Px(HUD_FOOD_ICON_SIZE),
                            height: Val::Px(HUD_FOOD_ICON_SIZE),
                            position_type: PositionType::Absolute,
                            left: Val::Px(HUD_RESOURCE_ROW_ICON_LEFT),
                            top: Val::Px((HUD_RESOURCES_ROW_HEIGHT - HUD_FOOD_ICON_SIZE) * 0.5),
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
                        UiRect::ZERO,
                        16.0,
                    );
                    modal.spawn((
                        ResourceEditModalTitle,
                        Text::new("Set Resource"),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 22.0,
                            ..default()
                        },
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
                        TextColor(Color::srgb(0.92, 0.90, 0.86)),
                        Node {
                            padding: UiRect::axes(
                                Val::Px(HUD_PARCHMENT_ROW_INSET_X),
                                Val::Px(8.0),
                            ),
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
                                        TextColor(HUD_TEXT_STONE_BUTTON),
                                    ));
                                });
                        });
                });

            parent
                .spawn((
                    Name::new("HudDevModeRow"),
                    DevModeToggleButton,
                    UiPointerBlocker,
                    Button,
                    Interaction::default(),
                    FocusPolicy::Block,
                    HudTinySwordsBlueButton,
                    ImageNode::new(ui_assets.ui_button_blue_pressed.clone())
                        .with_mode(NodeImageMode::Sliced(ui_assets.slicer_button_blue.clone())),
                    Node {
                        min_width: Val::Px(HUD_ROW_MIN_WIDTH),
                        min_height: Val::Px(HUD_RESOURCES_ROW_HEIGHT),
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                        border: UiRect::ZERO,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
                    BorderColor::all(Color::NONE),
                ))
                .with_children(|row| {
                    row.spawn((
                        DevModeToggleText,
                        Text::new("Dev Mode: Off"),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: HUD_ROW_FONT_SIZE,
                            ..default()
                        },
                        LineHeight::RelativeToFont(1.2),
                        TextColor(HUD_TEXT_STONE_BUTTON),
                    ));
                });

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
                        TextColor(Color::srgb(0.98, 0.88, 0.66)),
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
                                    TextColor(HUD_TEXT_STONE_BUTTON),
                                ));
                            });
                    }
                });
        });
}

fn build_actor_panel(commands: &mut Commands, ui_assets: &UiAssets) {
    commands
        .spawn((
            Name::new("ActorPanel"),
            ActorPanelRoot,
            UiPointerBlocker,
            Visibility::Hidden,
            Interaction::default(),
            FocusPolicy::Block,
            ImageNode::new(ui_assets.ui_banner_connection_left.clone())
                .with_mode(NodeImageMode::Sliced(ui_assets.slicer_banner_left.clone())),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                right: Val::Px(12.0),
                width: Val::Px(ACTOR_PANEL_WIDTH),
                max_height: Val::Vh(92.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                padding: hud_parchment_padding(18.0, 44.0),
                border: UiRect::ZERO,
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
            HudScrollArea,
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
            BorderColor::all(Color::NONE),
        ))
        .with_children(|panel| {
            spawn_labeled_ribbon_row(
                panel,
                ui_assets,
                ui_assets.ui_ribbon_blue_large.clone(),
                "Персонаж",
                "ActorPanelRibbon",
                HUD_RIBBON_HEIGHT,
                4.0,
                UiRect::new(
                    Val::Px(HUD_RIBBON_TEXT_INSET_LEFT),
                    Val::Px(12.0),
                    Val::Px(6.0),
                    Val::Px(6.0),
                ),
                16.0,
            );
            panel.spawn((
                ActorPanelTitle,
                Text::new("Actor"),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 24.0,
                    ..default()
                },
                TextColor(HUD_TEXT_PARCHMENT_TITLE),
                Node {
                    width: Val::Percent(100.0),
                    margin: UiRect::bottom(Val::Px(4.0)),
                    padding: UiRect::horizontal(Val::Px(2.0)),
                    ..default()
                },
            ));

            panel
                .spawn((
                    UiPointerBlocker,
                    Interaction::default(),
                    FocusPolicy::Block,
                    HudHorizontalScrollArea,
                    Node {
                        width: Val::Percent(100.0),
                        min_height: Val::Px(HUD_UI_BUTTON_MIN_HEIGHT),
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(8.0),
                        overflow: Overflow::scroll_x(),
                        ..default()
                    },
                    ScrollPosition::default(),
                ))
                .with_children(|tabs| {
                    for (label, tab) in [
                        ("Overview", ActorPanelTab::Overview),
                        ("Inventory", ActorPanelTab::Inventory),
                        ("Relations", ActorPanelTab::Relations),
                        ("Schedule", ActorPanelTab::Schedule),
                    ] {
                        let tooltip = match tab {
                            ActorPanelTab::Overview => "Обзор выбранного персонажа",
                            ActorPanelTab::Inventory => "Инвентарь и экипировка NPC",
                            ActorPanelTab::Relations => "Отношения с другими существами",
                            ActorPanelTab::Schedule => "Распорядок дня персонажа",
                        };
                        tabs.spawn((
                            Name::new(format!("ActorTab{label}")),
                            ActorPanelTabButton(tab),
                            Tooltip::cursor(tooltip),
                            UiPointerBlocker,
                            Button,
                            Interaction::default(),
                            ImageNode::new(ui_assets.ui_button_blue_pressed.clone())
                                .with_mode(NodeImageMode::Sliced(ui_assets.slicer_button_blue.clone())),
                            Node {
                                min_width: Val::Px(96.0),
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
                                Text::new(label),
                                TextFont {
                                    font: ui_assets.font.clone(),
                                    font_size: 16.0,
                                    ..default()
                                },
                                TextColor(HUD_TEXT_STONE_BUTTON),
                            ));
                        });
                    }
                });

            panel
                .spawn((
                    ActorOverviewRoot,
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(10.0),
                        padding: UiRect::bottom(Val::Px(12.0)),
                        ..default()
                    },
                ))
                .with_children(|overview| {
                    overview
                        .spawn((
                            ActorPreviewRoot,
                            Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                row_gap: Val::Px(6.0),
                                ..default()
                            },
                        ))
                        .with_children(|preview_root| {
                            preview_root
                                .spawn((Node {
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    column_gap: Val::Px(10.0),
                                    ..default()
                                },))
                                .with_children(|preview_row| {
                                    preview_row.spawn((
                                        ActorPreviewImage,
                                        ImageNode::default(),
                                        Node {
                                            width: Val::Px(ACTOR_PREVIEW_SIZE),
                                            height: Val::Px(ACTOR_PREVIEW_SIZE),
                                            border: UiRect::ZERO,
                                            padding: UiRect::all(Val::Px(4.0)),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(0.16, 0.13, 0.10, 0.96)),
                                        BorderColor::all(Color::NONE),
                                    ));
                                    preview_row
                                        .spawn((
                                            ActorFocusCameraButton,
                                            Tooltip::cursor(
                                                "Переместить камеру к персонажу и приблизить вид",
                                            ),
                                            UiPointerBlocker,
                                            Button,
                                            Interaction::default(),
                                            Visibility::Hidden,
                                            HudTinySwordsBlueButton,
                                            ImageNode::new(
                                                ui_assets.ui_button_blue_pressed.clone(),
                                            )
                                            .with_mode(NodeImageMode::Sliced(
                                                ui_assets.slicer_button_blue.clone(),
                                            )),
                                            Node {
                                                width: Val::Px(48.0),
                                                height: Val::Px(48.0),
                                                min_width: Val::Px(48.0),
                                                min_height: Val::Px(48.0),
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
                                                ImageNode::new(
                                                    ui_assets.actor_focus_camera_icon.clone(),
                                                ),
                                                Node {
                                                    width: Val::Px(24.0),
                                                    height: Val::Px(24.0),
                                                    ..default()
                                                },
                                            ));
                                        });
                                });
                        });

                    overview.spawn((
                        ActorPanelBody,
                        Text::new(""),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 16.0,
                            ..default()
                        },
                        TextColor(HUD_TEXT_PARCHMENT_BODY),
                        LineHeight::RelativeToFont(1.38),
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::horizontal(Val::Px(2.0)),
                            ..default()
                        },
                    ));

                    overview
                        .spawn((
                            ActorDialogueButton,
                            UiPointerBlocker,
                            Button,
                            Interaction::default(),
                            Visibility::Hidden,
                            HudTinySwordsBlueButton,
                            ImageNode::new(ui_assets.ui_button_blue_pressed.clone())
                                .with_mode(NodeImageMode::Sliced(ui_assets.slicer_button_blue.clone())),
                            Node {
                                width: Val::Percent(100.0),
                                min_height: Val::Px(HUD_UI_BUTTON_MIN_HEIGHT),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::ZERO,
                                margin: UiRect::top(Val::Px(4.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
                            BorderColor::all(Color::NONE),
                        ))
                        .with_children(|button| {
                            button.spawn((
                                Text::new("Поговорить"),
                                TextFont {
                                    font: ui_assets.font.clone(),
                                    font_size: 16.0,
                                    ..default()
                                },
                                TextColor(HUD_TEXT_STONE_BUTTON),
                            ));
                        });
                });

            panel
                .spawn((
                    ActorInventoryRoot,
                    Visibility::Hidden,
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        padding: UiRect::bottom(Val::Px(12.0)),
                        ..default()
                    },
                ))
                .with_children(|inventory| {
                    inventory.spawn((
                        ActorInventoryText,
                        Text::new("Слоты"),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(HUD_TEXT_PARCHMENT_MUTED),
                    ));
                    inventory
                        .spawn((
                            ActorInventoryGrid,
                            Node {
                                width: Val::Percent(100.0),
                                flex_wrap: FlexWrap::Wrap,
                                column_gap: Val::Px(8.0),
                                row_gap: Val::Px(8.0),
                                ..default()
                            },
                        ))
                        .with_children(|grid| {
                            for slot in 0..ACTOR_INVENTORY_SLOTS {
                                grid.spawn((
                                    ActorInventorySlot(slot),
                                    ActorInventorySlotButton(slot),
                                    UiPointerBlocker,
                                    Button,
                                    Interaction::default(),
                                    Node {
                                        width: Val::Percent(31.8),
                                        min_width: Val::Px(92.0),
                                        min_height: Val::Px(72.0),
                                        padding: UiRect::all(Val::Px(6.0)),
                                        border: UiRect::ZERO,
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        position_type: PositionType::Relative,
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.13, 0.11, 0.09, 0.94)),
                                    BorderColor::all(Color::NONE),
                                ))
                                .with_children(|slot_parent| {
                                    slot_parent.spawn((
                                        ActorInventorySlotIcon(slot),
                                        ImageNode::default(),
                                        Node {
                                            width: Val::Px(44.0),
                                            height: Val::Px(44.0),
                                            position_type: PositionType::Absolute,
                                            left: Val::Percent(50.0),
                                            top: Val::Percent(50.0),
                                            margin: UiRect::new(
                                                Val::Px(-22.0),
                                                Val::Px(0.0),
                                                Val::Px(-22.0),
                                                Val::Px(0.0),
                                            ),
                                            ..default()
                                        },
                                        Visibility::Hidden,
                                    ));
                                    slot_parent.spawn((
                                        ActorInventorySlotText(slot),
                                        Text::new("Empty"),
                                        TextFont {
                                            font: ui_assets.font.clone(),
                                            font_size: 13.0,
                                            ..default()
                                        },
                                        TextColor(HUD_TEXT_PARCHMENT_BODY),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(6.0),
                                            right: Val::Px(6.0),
                                            bottom: Val::Px(4.0),
                                            ..default()
                                        },
                                    ));
                                });
                            }
                        });
                    inventory.spawn((
                        Text::new("Прокрутка табов: колесо мыши влево/вправо или обычное колесо над полосой вкладок."),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 13.0,
                            ..default()
                        },
                        TextColor(HUD_TEXT_PARCHMENT_MUTED),
                    ));
                });

            panel
                .spawn((
                    ActorRelationsRoot,
                    Visibility::Hidden,
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.0),
                        padding: UiRect::bottom(Val::Px(12.0)),
                        ..default()
                    },
                ))
                .with_children(|relations| {
                    relations.spawn((
                        ActorRelationEmptyText,
                        Text::new("No visible relations yet."),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(HUD_TEXT_PARCHMENT_MUTED),
                    ));
                    for row in 0..ACTOR_RELATION_ROWS {
                        relations
                            .spawn((
                                ActorRelationRow(row),
                                UiPointerBlocker,
                                Button,
                                Interaction::default(),
                                Visibility::Hidden,
                                Node {
                                    width: Val::Percent(100.0),
                                    min_height: Val::Px(36.0),
                                    align_items: AlignItems::Center,
                                    padding: UiRect::axes(
                                        Val::Px(HUD_PARCHMENT_ROW_INSET_X),
                                        Val::Px(5.0),
                                    ),
                                    border: UiRect::ZERO,
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.13, 0.11, 0.09, 0.92)),
                                BorderColor::all(Color::NONE),
                            ))
                            .with_children(|row_parent| {
                                row_parent.spawn((
                                    ActorRelationRowText(row),
                                    Text::new(""),
                                    TextFont {
                                        font: ui_assets.font.clone(),
                                        font_size: 15.0,
                                        ..default()
                                    },
                                    TextColor(HUD_TEXT_PARCHMENT_BODY),
                                ));
                            });
                    }
                });

            panel
                .spawn((
                    ActorScheduleRoot,
                    Visibility::Hidden,
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        padding: UiRect::bottom(Val::Px(12.0)),
                        ..default()
                    },
                ))
                .with_children(|schedule| {
                    schedule.spawn((
                        Text::new("24 hours. Click cells to toggle Sleep/Work."),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(HUD_TEXT_PARCHMENT_MUTED),
                    ));

                    for row in 0..4 {
                        schedule
                            .spawn((Node {
                                width: Val::Percent(100.0),
                                column_gap: Val::Px(6.0),
                                ..default()
                            },))
                            .with_children(|row_parent| {
                                for col in 0..6 {
                                    let hour = row * 6 + col;
                                    row_parent
                                        .spawn((
                                            Name::new(format!("ActorScheduleHour{hour}")),
                                            ActorScheduleHourButton(hour),
                                            UiPointerBlocker,
                                            Button,
                                            Interaction::default(),
                                            Node {
                                                min_width: Val::Px(48.0),
                                                min_height: Val::Px(40.0),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                border: UiRect::all(Val::Px(1.0)),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(0.15, 0.13, 0.10, 0.92)),
                                            BorderColor::all(Color::NONE),
                                        ))
                                        .with_children(|button| {
                                            button.spawn((
                                                ActorScheduleHourLabel(hour),
                                                Text::new(format!("{hour:02}")),
                                                TextFont {
                                                    font: ui_assets.font.clone(),
                                                    font_size: 15.0,
                                                    ..default()
                                                },
                                                TextColor(HUD_TEXT_STONE_BUTTON),
                                            ));
                                        });
                                }
                            });
                    }
                });
        });

    // Drag-preview для инвентаря актёра (иконка + текст под курсором).
    commands
        .spawn((
            Name::new("ActorInventoryDragPreview"),
            ActorInventoryDragPreview,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
                column_gap: Val::Px(8.0),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.18, 0.13, 0.07, 0.96)),
            BorderColor::all(Color::srgb(0.42, 0.34, 0.18)),
        ))
        .with_children(|preview| {
            preview.spawn((
                ActorInventoryDragPreviewIcon,
                ImageNode::default(),
                Node {
                    width: Val::Px(34.0),
                    height: Val::Px(34.0),
                    ..default()
                },
            ));
            preview.spawn((
                ActorInventoryDragPreviewText,
                Text::new("Dragging"),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 14.0,
                    ..default()
                },
                TextColor(HUD_TEXT_STONE_BUTTON),
            ));
        });
}

fn build_faction_panel(
    commands: &mut Commands,
    ui_assets: &UiAssets,
    house_preview: Handle<Image>,
    orc_house_preview: Handle<Image>,
    orc_tower_preview: Handle<Image>,
    archery_preview: Handle<Image>,
    barracks_preview: Handle<Image>,
    campfire_preview: Handle<Image>,
    campfire_preview_layout: Handle<TextureAtlasLayout>,
    castle_preview: Handle<Image>,
    garden_preview: Handle<Image>,
    monastery_preview: Handle<Image>,
    tower_preview: Handle<Image>,
) {
    commands
        .spawn((
            Name::new("FactionPanel"),
            FactionPanelRoot,
            UiPointerBlocker,
            Interaction::default(),
            FocusPolicy::Block,
            ImageNode::new(ui_assets.ui_banner_connection_left.clone())
                .with_mode(NodeImageMode::Sliced(ui_assets.slicer_banner_left.clone())),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(FACTION_PANEL_TOP_OFFSET),
                left: Val::Px(FACTION_PANEL_MARGIN),
                width: Val::Px(FACTION_PANEL_WIDTH),
                max_height: Val::Px(520.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                padding: hud_parchment_padding(14.0, 14.0),
                border: UiRect::ZERO,
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
            HudScrollArea,
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
            BorderColor::all(Color::NONE),
        ))
        .with_children(|panel| {
            panel
                .spawn((
                    Name::new("FactionPanelRibbon"),
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(HUD_RESOURCES_RIBBON_HEIGHT + 20.0),
                        margin: UiRect::bottom(Val::Px(4.0)),
                        position_type: PositionType::Relative,
                        ..default()
                    },
                ))
                .with_children(|ribbon_row| {
                    ribbon_row.spawn((
                        ImageNode::new(ui_assets.ui_ribbon_blue_large.clone()).with_mode(
                            NodeImageMode::Sliced(ui_assets.slicer_ribbon_256.clone()),
                        ),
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
                        Text::new("Фракция"),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 20.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            justify_content: JustifyContent::FlexStart,
                            align_items: AlignItems::Center,
                            position_type: PositionType::Relative,
                            padding: UiRect::left(Val::Px(30.0)),
                            ..default()
                        },
                    ));
                });
            panel.spawn((
                FactionTitleText,
                Text::new("Faction"),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 22.0,
                    ..default()
                },
                TextColor(HUD_TEXT_PARCHMENT_TITLE),
            ));
            panel.spawn((
                FactionStartProfileText,
                Text::new("Start profile"),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 14.0,
                    ..default()
                },
                TextColor(HUD_TEXT_PARCHMENT_BODY),
            ));
            panel.spawn((
                FactionDescriptionText,
                Text::new("Generating faction description..."),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 14.0,
                    ..default()
                },
                TextColor(HUD_TEXT_PARCHMENT_MUTED),
                LineHeight::RelativeToFont(1.28),
                Node {
                    width: Val::Percent(100.0),
                    margin: UiRect::bottom(Val::Px(6.0)),
                    ..default()
                },
            ));

            panel
                .spawn((
                    UiPointerBlocker,
                    Interaction::default(),
                    FocusPolicy::Block,
                    HudHorizontalScrollArea,
                    Node {
                        width: Val::Percent(100.0),
                        min_height: Val::Px(HUD_RESOURCES_ROW_HEIGHT),
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(8.0),
                        overflow: Overflow::scroll_x(),
                        ..default()
                    },
                    ScrollPosition::default(),
                ))
                .with_children(|tabs| {
                    for (label, tab) in [
                        ("Construction", FactionPanelTab::Construction),
                        ("Members", FactionPanelTab::Members),
                        ("Diplomacy", FactionPanelTab::Diplomacy),
                    ] {
                        tabs.spawn((
                            FactionTabButton(tab),
                            UiPointerBlocker,
                            Button,
                            Interaction::default(),
                            ImageNode::new(ui_assets.ui_button_blue_pressed.clone()).with_mode(
                                NodeImageMode::Sliced(ui_assets.slicer_button_blue.clone()),
                            ),
                            Node {
                                min_width: Val::Px(102.0),
                                min_height: Val::Px(HUD_RESOURCES_ROW_HEIGHT),
                                padding: UiRect::axes(
                                    Val::Px(HUD_PARCHMENT_ROW_INSET_X),
                                    Val::Px(6.0),
                                ),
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
                                Text::new(label),
                                TextFont {
                                    font: ui_assets.font.clone(),
                                    font_size: 16.0,
                                    ..default()
                                },
                                LineHeight::RelativeToFont(1.15),
                                TextColor(HUD_TEXT_STONE_BUTTON),
                            ));
                        });
                    }
                });

            panel
                .spawn((
                    FactionConstructionRoot,
                    Node {
                        width: Val::Percent(100.0),
                        row_gap: Val::Px(4.0),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    },
                ))
                .with_children(|root| {
                    root.spawn((
                        Text::new("Choose a building to place a new construction site."),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(HUD_TEXT_PARCHMENT_MUTED),
                        Node {
                            width: Val::Percent(100.0),
                            margin: UiRect::bottom(Val::Px(2.0)),
                            ..default()
                        },
                    ));

                    root.spawn((
                        FactionConstructionCardsRoot,
                        Interaction::default(),
                        HudHorizontalScrollArea,
                        Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(8.0),
                            row_gap: Val::Px(8.0),
                            padding: UiRect::horizontal(Val::Px(HUD_PARCHMENT_ROW_INSET_X)),
                            overflow: Overflow::scroll_x(),
                            ..default()
                        },
                        ScrollPosition::default(),
                    ))
                    .with_children(|cards| {
                        for (kind, preview) in [
                            (crate::buildings::BuildingKind::House, house_preview.clone()),
                            (crate::buildings::BuildingKind::Tent, house_preview.clone()),
                            (
                                crate::buildings::BuildingKind::OrcHouse,
                                orc_house_preview.clone(),
                            ),
                            (
                                crate::buildings::BuildingKind::OrcTower,
                                orc_tower_preview.clone(),
                            ),
                            (
                                crate::buildings::BuildingKind::Archery,
                                archery_preview.clone(),
                            ),
                            (
                                crate::buildings::BuildingKind::Barracks,
                                barracks_preview.clone(),
                            ),
                            (
                                crate::buildings::BuildingKind::Campfire,
                                campfire_preview.clone(),
                            ),
                            (
                                crate::buildings::BuildingKind::Castle,
                                castle_preview.clone(),
                            ),
                            (
                                crate::buildings::BuildingKind::Garden,
                                garden_preview.clone(),
                            ),
                            (
                                crate::buildings::BuildingKind::Monastery,
                                monastery_preview.clone(),
                            ),
                            (crate::buildings::BuildingKind::Tower, tower_preview.clone()),
                        ] {
                            cards
                                .spawn((
                                    FactionConstructionButton(kind),
                                    UiPointerBlocker,
                                    Button,
                                    Interaction::default(),
                                    Node {
                                        width: Val::Px(CONSTRUCTION_TILE_WIDTH),
                                        min_height: Val::Px(CONSTRUCTION_TILE_HEIGHT),
                                        flex_direction: FlexDirection::Column,
                                        justify_content: JustifyContent::FlexStart,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(Val::Px(1.0)),
                                        padding: UiRect::axes(
                                            Val::Px(HUD_PARCHMENT_ROW_INSET_X),
                                            Val::Px(8.0),
                                        ),
                                        row_gap: Val::Px(6.0),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.16, 0.12, 0.08, 0.92)),
                                    BorderColor::all(Color::NONE),
                                ))
                                .with_children(|button| {
                                    let image_node = if matches!(
                                        kind,
                                        crate::buildings::BuildingKind::Campfire
                                    ) {
                                        ImageNode::from_atlas_image(
                                            preview,
                                            TextureAtlas {
                                                layout: campfire_preview_layout.clone(),
                                                index: 0,
                                            },
                                        )
                                    } else {
                                        ImageNode::new(preview)
                                    };
                                    button.spawn((
                                        image_node,
                                        Node {
                                            width: Val::Px(112.0),
                                            height: Val::Px(64.0),
                                            ..default()
                                        },
                                    ));
                                    button.spawn((
                                        Text::new(kind.label()),
                                        TextFont {
                                            font: ui_assets.font.clone(),
                                            font_size: 16.0,
                                            ..default()
                                        },
                                        TextColor(HUD_TEXT_STONE_BUTTON),
                                    ));
                                });
                        }
                    });
                });

            panel
                .spawn((
                    FactionMembersRoot,
                    Visibility::Hidden,
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.0),
                        ..default()
                    },
                ))
                .with_children(|root| {
                    root.spawn((
                        FactionMembersEmptyText,
                        Text::new("No members in faction."),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(HUD_TEXT_PARCHMENT_MUTED),
                    ));
                    for row in 0..FACTION_MEMBER_ROWS {
                        root.spawn((
                            FactionMemberRow(row),
                            UiPointerBlocker,
                            Button,
                            Interaction::default(),
                            Visibility::Hidden,
                            Node {
                                width: Val::Percent(100.0),
                                min_height: Val::Px(34.0),
                                align_items: AlignItems::Center,
                                padding: UiRect::axes(
                                    Val::Px(HUD_PARCHMENT_ROW_INSET_X),
                                    Val::Px(5.0),
                                ),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.13, 0.11, 0.09, 0.92)),
                            BorderColor::all(Color::NONE),
                        ))
                        .with_children(|row_parent| {
                            row_parent.spawn((
                                FactionMemberRowText(row),
                                Text::new(""),
                                TextFont {
                                    font: ui_assets.font.clone(),
                                    font_size: 15.0,
                                    ..default()
                                },
                                TextColor(HUD_TEXT_ON_DARK_ROW),
                            ));
                        });
                    }

                    root.spawn((
                        FactionMemberScheduleTitle,
                        Text::new("Select a member to edit schedule."),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(HUD_TEXT_PARCHMENT_MUTED),
                    ));

                    for row in 0..4 {
                        root.spawn((Node {
                            width: Val::Percent(100.0),
                            column_gap: Val::Px(6.0),
                            ..default()
                        },))
                            .with_children(|row_parent| {
                                for col in 0..6 {
                                    let hour = row * 6 + col;
                                    row_parent
                                        .spawn((
                                            FactionScheduleHourButton(hour),
                                            UiPointerBlocker,
                                            Button,
                                            Interaction::default(),
                                            Node {
                                                min_width: Val::Px(52.0),
                                                min_height: Val::Px(38.0),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                border: UiRect::all(Val::Px(1.0)),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(0.15, 0.13, 0.10, 0.92)),
                                            BorderColor::all(Color::NONE),
                                        ))
                                        .with_children(|button| {
                                            button.spawn((
                                                FactionScheduleHourLabel(hour),
                                                Text::new(format!("{hour:02}")),
                                                TextFont {
                                                    font: ui_assets.font.clone(),
                                                    font_size: 14.0,
                                                    ..default()
                                                },
                                                TextColor(HUD_TEXT_STONE_BUTTON),
                                            ));
                                        });
                                }
                            });
                    }
                });

            panel
                .spawn((
                    FactionDiplomacyRoot,
                    Visibility::Hidden,
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.0),
                        ..default()
                    },
                ))
                .with_children(|root| {
                    root.spawn((
                        FactionDiplomacyEmptyText,
                        Text::new("No other factions."),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(HUD_TEXT_PARCHMENT_MUTED),
                    ));
                    for row in 0..FACTION_DIPLOMACY_ROWS {
                        root.spawn((
                            FactionDiplomacyRow(row),
                            Visibility::Hidden,
                            Node {
                                width: Val::Percent(100.0),
                                min_height: Val::Px(34.0),
                                align_items: AlignItems::Center,
                                padding: UiRect::axes(
                                    Val::Px(HUD_PARCHMENT_ROW_INSET_X),
                                    Val::Px(5.0),
                                ),
                                border: UiRect::ZERO,
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.13, 0.11, 0.09, 0.92)),
                            BorderColor::all(Color::NONE),
                        ))
                        .with_children(|row_parent| {
                            row_parent.spawn((
                                FactionDiplomacyRowText(row),
                                Text::new(""),
                                TextFont {
                                    font: ui_assets.font.clone(),
                                    font_size: 15.0,
                                    ..default()
                                },
                                TextColor(HUD_TEXT_ON_DARK_ROW),
                            ));
                        });
                    }
                });
        });
}

fn spawn_resource_text_with_icon<T: Component>(
    parent: &mut ChildSpawnerCommands,
    value: &str,
    marker: T,
    kind: HudResourceKind,
    icon: Handle<Image>,
    ui_assets: &UiAssets,
    row_name: &'static str,
    icon_name: &'static str,
) {
    parent
        .spawn((
            Name::new(row_name),
            HudResourceButton(kind),
            UiPointerBlocker,
            Button,
            Interaction::default(),
            FocusPolicy::Block,
            HudTinySwordsBlueButton,
            ImageNode::new(ui_assets.ui_button_blue_pressed.clone())
                .with_mode(NodeImageMode::Sliced(ui_assets.slicer_button_blue.clone())),
            Node {
                min_width: Val::Px(HUD_ROW_MIN_WIDTH),
                min_height: Val::Px(HUD_RESOURCES_ROW_HEIGHT),
                padding: UiRect::new(
                    Val::Px(HUD_FOOD_ICON_SIZE + HUD_RESOURCE_TEXT_GAP_AFTER_ICON + 4.0),
                    Val::Px(10.0),
                    Val::Px(10.0),
                    Val::Px(10.0),
                ),
                border: UiRect::ZERO,
                align_items: AlignItems::Center,
                position_type: PositionType::Relative,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
            BorderColor::all(Color::NONE),
        ))
        .with_children(|row| {
            row.spawn((
                Name::new(icon_name),
                ImageNode::new(icon),
                Node {
                    width: Val::Px(HUD_FOOD_ICON_SIZE),
                    height: Val::Px(HUD_FOOD_ICON_SIZE),
                    position_type: PositionType::Absolute,
                    left: Val::Px(HUD_RESOURCE_ROW_ICON_LEFT),
                    top: Val::Px((HUD_RESOURCES_ROW_HEIGHT - HUD_FOOD_ICON_SIZE) * 0.5),
                    ..default()
                },
            ));
            row.spawn((
                marker,
                Text::new(value),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: HUD_ROW_FONT_SIZE,
                    ..default()
                },
                LineHeight::RelativeToFont(1.15),
                TextColor(HUD_TEXT_STONE_BUTTON),
                Node::default(),
            ));
        });
}
