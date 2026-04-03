//! NPC контекстное меню.

use bevy::prelude::*;
use bevy::ui::FocusPolicy;
use bevy::ui::widget::NodeImageMode;

use crate::ui_assets::UiAssets;

use super::*;
use super::helpers::spawn_labeled_ribbon_row;

/// Создает контекстное меню для NPC действий.
pub fn build_npc_context_menu(commands: &mut Commands, ui_assets: &UiAssets) {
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
                    padding: UiRect::axes(Val::Px(HUD_PARCHMENT_ROW_INSET_X), Val::Px(6.0)),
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
                    padding: UiRect::axes(Val::Px(HUD_PARCHMENT_ROW_INSET_X), Val::Px(6.0)),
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
