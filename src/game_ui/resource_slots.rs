//! Слоты ресурсов в топбаре (иконка + число, клик → dev-редактор).

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use bevy::ui::FocusPolicy;
use crate::hud::{
    DevOpenResourceEdit, hud_text_shadow_light_fg, HUD_TEXT_STONE_BUTTON, HudResourceKind,
    HUD_FOOD_ICON_SIZE, HUD_GOLD_ICON_SIZE,
};
use crate::ui_assets::ui_type;

use super::components::{
    TopbarFoodValue, TopbarGoldValue, TopbarStoneValue, TopbarWoodValue,
};

pub(crate) fn spawn_topbar_resource_slot<M: Component>(
    bar: &mut ChildSpawnerCommands<'_>,
    x: f32,
    cy: f32,
    icon: Handle<Image>,
    icon_sz: f32,
    res_font: &Handle<Font>,
    marker: M,
    kind: HudResourceKind,
) {
    let row_h = icon_sz.max(28.0);
    let top = cy - row_h * 0.5;
    bar.spawn((
        Button,
        Interaction::default(),
        FocusPolicy::Block,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(x),
            top: Val::Px(top),
            width: Val::Px(icon_sz + 8.0 + 96.0),
            height: Val::Px(row_h),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            ..default()
        },
        BackgroundColor(Color::NONE),
        BorderColor::all(Color::NONE),
    ))
    .observe({
        let k = kind;
        move |_: On<Pointer<Click>>, mut commands: Commands| {
            commands.trigger(DevOpenResourceEdit(k));
        }
    })
    .with_children(|row| {
        row.spawn((
            ImageNode::new(icon),
            Node {
                width: Val::Px(icon_sz),
                height: Val::Px(icon_sz),
                flex_shrink: 0.0,
                ..default()
            },
        ));
        row.spawn((
            marker,
            Text::new("0"),
            TextFont {
                font: res_font.clone(),
                font_size: ui_type::STAT_PX,
                ..default()
            },
            hud_text_shadow_light_fg(),
            TextColor(HUD_TEXT_STONE_BUTTON),
            Node {
                flex_grow: 1.0,
                ..default()
            },
        ));
    });
}

/// Вызовы для четырёх слотов с фиксированными маркерами.
pub(crate) fn spawn_all_resource_slots(
    bar: &mut ChildSpawnerCommands<'_>,
    topbar_center_y: f32,
    food_icon: Handle<Image>,
    wood_icon: Handle<Image>,
    stone_icon: Handle<Image>,
    gold_icon: Handle<Image>,
    res_font: &Handle<Font>,
) {
    let icon_sz = HUD_FOOD_ICON_SIZE;
    use super::constants::TOPBAR_RES_LEFT;
    use super::constants::TOPBAR_RES_SLOT_STEP;

    spawn_topbar_resource_slot(
        bar,
        TOPBAR_RES_LEFT + 0.0 * TOPBAR_RES_SLOT_STEP,
        topbar_center_y,
        food_icon,
        icon_sz,
        res_font,
        TopbarFoodValue,
        HudResourceKind::Food,
    );
    spawn_topbar_resource_slot(
        bar,
        TOPBAR_RES_LEFT + 1.0 * TOPBAR_RES_SLOT_STEP,
        topbar_center_y,
        wood_icon,
        icon_sz,
        res_font,
        TopbarWoodValue,
        HudResourceKind::Wood,
    );
    spawn_topbar_resource_slot(
        bar,
        TOPBAR_RES_LEFT + 2.0 * TOPBAR_RES_SLOT_STEP,
        topbar_center_y,
        stone_icon,
        icon_sz,
        res_font,
        TopbarStoneValue,
        HudResourceKind::Stone,
    );
    spawn_topbar_resource_slot(
        bar,
        TOPBAR_RES_LEFT + 3.0 * TOPBAR_RES_SLOT_STEP,
        topbar_center_y,
        gold_icon,
        HUD_GOLD_ICON_SIZE,
        res_font,
        TopbarGoldValue,
        HudResourceKind::Gold,
    );
}
