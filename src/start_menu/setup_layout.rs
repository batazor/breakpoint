//! Дерево `bevy_ui` главного меню.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use bevy::ui::widget::NodeImageMode;
use bevy::ui::FocusPolicy;

use crate::ui_assets::{ui_type, UiAssets, UI_FONT_GAME_TITLE_PATH};

use super::components::{
    StartMenuAction, StartMenuButton, StartMenuButtonLabel, StartMenuContinueHint, StartMenuClick,
    StartMenuState,
};
use super::constants::*;

fn abs_all(left: Val, top: Val, w: Val, h: Val) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left,
        top,
        width: w,
        height: h,
        ..default()
    }
}

fn abs_button(left: f32, top: f32, w: f32, h: f32) -> Node {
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

pub(crate) fn spawn_start_menu_ui(
    root: &mut ChildSpawnerCommands<'_>,
    ui: &UiAssets,
    menu: &StartMenuState,
    asset_server: &AssetServer,
) {
    let _ = asset_server.load::<Font>(UI_FONT_GAME_TITLE_PATH);
    let title_font = ui.font_game_title.clone();
    let font = ui.font_display.clone();
    let btn_slicer = ui.slicer_button_blue.clone();
    let btn_idle = ui.ui_button_blue_pressed.clone();

    root.spawn((
        Name::new("StartMenuBackgroundGlow"),
        abs_all(
            Val::Percent(5.0),
            Val::Percent(16.0),
            Val::Px(480.0),
            Val::Px(380.0),
        ),
        BackgroundColor(MENU_BACKGROUND_GLOW),
        Pickable::IGNORE,
    ));

    root.spawn((
        Name::new("StartMenuBrandColumn"),
        abs_all(
            Val::Percent(3.0),
            Val::Percent(4.0),
            Val::Percent(26.0),
            Val::Percent(72.0),
        ),
        Pickable::IGNORE,
    ))
    .with_children(|brand| {
        brand.spawn((
            Text::new("BREAKPOINT"),
            TextFont {
                font: title_font.clone(),
                font_size: 76.0,
                ..default()
            },
            TextColor(MENU_TEXT_TITLE),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ));
        brand.spawn((
            Text::new(
                "Three factions enter one frontier map.\n\
                 Build, train, and hold the line while\n\
                 diplomacy stays one mistake away from war.",
            ),
            TextFont {
                font: font.clone(),
                font_size: 20.0,
                ..default()
            },
            TextColor(Color::srgb(0.82, 0.78, 0.70)),
            abs_all(Val::Px(0.0), Val::Px(94.0), Val::Px(420.0), Val::Px(120.0)),
            Pickable::IGNORE,
        ));

        brand
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(230.0),
                    width: Val::Px(400.0),
                    height: Val::Px(118.0),
                    border: UiRect::all(Val::Px(2.0)),
                    padding: UiRect::all(Val::Px(14.0)),
                    ..default()
                },
                BackgroundColor(MENU_CARD_BACKGROUND),
                BorderColor::all(MENU_ACCENT_SETTINGS),
                Pickable::IGNORE,
            ))
            .with_children(|chip| {
                chip.spawn((
                    Text::new("Current match"),
                    TextFont {
                        font: font.clone(),
                        font_size: 16.0,
                        ..default()
                    },
                    TextColor(MENU_MATCH_LABEL),
                    Node {
                        margin: UiRect::bottom(Val::Px(6.0)),
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
                chip.spawn((
                    Text::new("2 Humans vs 1 Orc warband"),
                    TextFont {
                        font: font.clone(),
                        font_size: 24.0,
                        ..default()
                    },
                    TextColor(MENU_MATCH_VALUE),
                    Pickable::IGNORE,
                ));
            });
    });

    root.spawn((
        Name::new("StartMenuMenuColumn"),
        abs_all(
            Val::Percent(43.5),
            Val::Percent(26.0),
            Val::Percent(29.0),
            Val::Percent(48.0),
        ),
        Pickable::IGNORE,
    ))
    .with_children(|col| {
        let panel_w = 500.0_f32;
        let panel_h = 480.0_f32;
        col.spawn((
            abs_all(Val::Px(0.0), Val::Px(0.0), Val::Px(panel_w), Val::Px(panel_h)),
            BackgroundColor(MENU_PANEL),
            BorderColor::all(MENU_PANEL_BORDER),
            Pickable::IGNORE,
        ));

        let btn_w = 444.0_f32;
        let btn_h = 58.0_f32;
        let pad = 30.0_f32;
        let gap = 14.0_f32;
        let y = |i: usize| pad + (i as f32) * (btn_h + gap);

        let spawn_btn = |parent: &mut ChildSpawnerCommands<'_>,
                           action: StartMenuAction,
                           label: &str,
                           idx: usize| {
            let idle_img = btn_idle.clone();
            parent
                .spawn((
                    Name::new(format!("StartMenuBtn{label}")),
                    StartMenuButton { action },
                    Button,
                    Interaction::default(),
                    FocusPolicy::Block,
                    ImageNode::new(idle_img).with_mode(NodeImageMode::Sliced(btn_slicer.clone())),
                    abs_button(pad, y(idx), btn_w, btn_h),
                    BackgroundColor(Color::NONE),
                ))
                .with_children(|b| {
                    b.spawn((
                        StartMenuButtonLabel,
                        Text::new(label),
                        TextFont {
                            font: font.clone(),
                            font_size: ui_type::DISPLAY_PX,
                            ..default()
                        },
                        TextColor(Color::srgb(0.95, 0.92, 0.84)),
                        Node::default(),
                    ));
                })
                .observe(move |_: On<Pointer<Click>>, mut commands: Commands| {
                    commands.trigger(StartMenuClick(action));
                });
        };

        spawn_btn(col, StartMenuAction::NewGame, "New Game", 0);
        spawn_btn(col, StartMenuAction::Continue, "Continue", 1);
        spawn_btn(col, StartMenuAction::Settings, "Settings", 2);
        spawn_btn(col, StartMenuAction::DevMode, "Dev mode", 3);
        spawn_btn(col, StartMenuAction::Exit, "Exit", 4);

        col.spawn((
            StartMenuContinueHint,
            abs_all(
                Val::Px(pad),
                Val::Px(y(5) + 16.0),
                Val::Px(btn_w),
                Val::Px(56.0),
            ),
            Text::new(menu.hint),
            TextFont {
                font: font.clone(),
                font_size: ui_type::HINT_PX,
                ..default()
            },
            TextColor(Color::srgb(0.82, 0.78, 0.70)),
            Visibility::Hidden,
            Pickable::IGNORE,
        ));
    });
}

