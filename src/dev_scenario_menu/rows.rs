//! Кнопки с тултипами под курсором.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use bevy::sprite::TextureSlicer;
use bevy::ui::widget::NodeImageMode;
use bevy::ui::FocusPolicy;

use super::components::{
    DevScenarioMenuClick, DevScenarioMenuAction, DevScenarioTooltipHost, DevScenarioTooltipPanel,
};
use super::constants::*;
use super::types::DevScenarioKind;

fn abs_btn(left: f32, top: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(left),
        top: Val::Px(top),
        width: Val::Px(w),
        height: Val::Px(h),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    }
}

fn spawn_tooltip_block(
    b: &mut ChildSpawnerCommands<'_>,
    font: &Handle<Font>,
    btn_w: f32,
    _btn_h: f32,
    text: &str,
) {
    let tip_h = 76.0_f32;
    b.spawn((
        DevScenarioTooltipPanel,
        Visibility::Hidden,
        GlobalZIndex(TOOLTIP_GLOBAL_Z_INDEX),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(6.0),
            bottom: Val::Px(-(8.0 + tip_h)),
            width: Val::Px(btn_w - 12.0),
            min_height: Val::Px(tip_h),
            padding: UiRect::all(Val::Px(10.0)),
            ..default()
        },
        BackgroundColor(TOOLTIP_BG),
        Pickable::IGNORE,
    ))
    .with_children(|tip| {
        tip.spawn((
            Text::new(text),
            TextFont {
                font: font.clone(),
                font_size: 13.0,
                ..default()
            },
            TextColor(TEXT_BODY),
            Node::default(),
            Pickable::IGNORE,
        ));
    });
}

pub(crate) fn spawn_ui_kit_row(
    root: &mut ChildSpawnerCommands<'_>,
    font: &Handle<Font>,
    btn_slicer: &TextureSlicer,
    btn_idle: &Handle<Image>,
    left: f32,
    top: f32,
    btn_w: f32,
    btn_h: f32,
) {
    const UI_KIT_TT: &str = "HUD: колонка ресурсов, панель персонажа, кнопки Tiny Swords, ленты.";
    root.spawn((
        Name::new("DevScenarioUiKit"),
        DevScenarioTooltipHost,
        Button,
        Interaction::default(),
        FocusPolicy::Block,
        ImageNode::new(btn_idle.clone()).with_mode(NodeImageMode::Sliced(btn_slicer.clone())),
        abs_btn(left, top, btn_w, btn_h),
        BackgroundColor(Color::NONE),
    ))
    .with_children(|b| {
        spawn_tooltip_block(b, font, btn_w, btn_h, UI_KIT_TT);
        b.spawn((
            Text::new("UI kit (HUD)"),
            TextFont {
                font: font.clone(),
                font_size: 20.0,
                ..default()
            },
            TextColor(Color::srgb(0.95, 0.92, 0.84)),
            Node::default(),
        ));
    })
    .observe(|_: On<Pointer<Click>>, mut commands: Commands| {
        commands.trigger(DevScenarioMenuClick(DevScenarioMenuAction::UiKit));
    });
}

pub(crate) fn spawn_scenario_row(
    root: &mut ChildSpawnerCommands<'_>,
    font: &Handle<Font>,
    btn_slicer: &TextureSlicer,
    btn_idle: &Handle<Image>,
    left: f32,
    top: f32,
    btn_w: f32,
    btn_h: f32,
    kind: DevScenarioKind,
) {
    let blurb = kind.blurb();
    root.spawn((
        Name::new(format!("DevScenario{}", kind.label())),
        DevScenarioTooltipHost,
        Button,
        Interaction::default(),
        FocusPolicy::Block,
        ImageNode::new(btn_idle.clone()).with_mode(NodeImageMode::Sliced(btn_slicer.clone())),
        abs_btn(left, top, btn_w, btn_h),
        BackgroundColor(Color::NONE),
    ))
    .with_children(|b| {
        spawn_tooltip_block(b, font, btn_w, btn_h, blurb);
        b.spawn((
            Text::new(kind.label()),
            TextFont {
                font: font.clone(),
                font_size: 20.0,
                ..default()
            },
            TextColor(Color::srgb(0.95, 0.92, 0.84)),
            Node::default(),
        ));
    })
    .observe(move |_: On<Pointer<Click>>, mut commands: Commands| {
        commands.trigger(DevScenarioMenuClick(DevScenarioMenuAction::Pick(kind)));
    });
}

pub(crate) fn spawn_back_button(
    root: &mut ChildSpawnerCommands<'_>,
    font: &Handle<Font>,
    btn_slicer: &TextureSlicer,
    btn_idle: &Handle<Image>,
    left: f32,
    top: f32,
) {
    root.spawn((
        Name::new("DevScenarioBack"),
        Button,
        Interaction::default(),
        FocusPolicy::Block,
        ImageNode::new(btn_idle.clone()).with_mode(NodeImageMode::Sliced(btn_slicer.clone())),
        abs_btn(left, top, 200.0, 48.0),
        BackgroundColor(Color::NONE),
    ))
    .with_children(|b| {
        b.spawn((
            Text::new("Back"),
            TextFont {
                font: font.clone(),
                font_size: 22.0,
                ..default()
            },
            TextColor(Color::srgb(0.95, 0.92, 0.84)),
            Node::default(),
        ));
    })
    .observe(|_: On<Pointer<Click>>, mut commands: Commands| {
        commands.trigger(DevScenarioMenuClick(DevScenarioMenuAction::Back));
    });
}
