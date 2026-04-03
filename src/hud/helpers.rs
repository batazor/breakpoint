//! HUD вспомогательные функции для создания элементов UI.

use bevy::prelude::*;
use bevy::text::LineHeight;
use bevy::ui::widget::NodeImageMode;
use bevy::ui::FocusPolicy;

use crate::ui_assets::UiAssets;

use super::*;

/// Создает декоративную ленту с центрированным заголовком.
pub fn spawn_labeled_ribbon_row(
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

/// Создает кнопку ресурса с иконкой и значением.
pub fn spawn_resource_text_with_icon<T: Component>(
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
