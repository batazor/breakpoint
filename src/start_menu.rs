use bevy::{
    app::AppExit,
    ecs::hierarchy::ChildSpawnerCommands,
    input::mouse::{MouseScrollUnit, MouseWheel},
    prelude::*,
    ui::UiSystems,
};
use bevy_kira_audio::prelude::{Audio, AudioChannel, AudioControl};
use bevy_vello::prelude::{VelloLottie2d, VelloView};
use game_types::GameBalance;

use crate::{
    asset_loading::AppState,
    factions::PlayerId,
    game_audio::MusicChannel,
    hud::{FactionPanelState, FactionPanelTab, LocalPlayerId, UiPointerBlocker},
    ui_assets::UiAssets,
    ui_audio::UiAudioAssets,
};

const MENU_BACKGROUND_GLOW: Color = Color::srgba(0.31, 0.21, 0.09, 0.28);
const MENU_PANEL: Color = Color::srgba(0.10, 0.12, 0.14, 0.94);
const MENU_PANEL_BORDER: Color = Color::srgb(0.78, 0.62, 0.24);
const MENU_CARD_BACKGROUND: Color = Color::srgba(0.16, 0.17, 0.18, 0.88);
const MENU_SETTINGS_BACKGROUND: Color = Color::srgba(0.13, 0.15, 0.17, 0.90);
const MENU_TEXT_TITLE: Color = Color::srgb(0.96, 0.91, 0.77);
const MENU_TEXT_BODY: Color = Color::srgb(0.83, 0.78, 0.67);
const MENU_TEXT_MUTED: Color = Color::srgb(0.61, 0.59, 0.53);
const MENU_TEXT_DISABLED: Color = Color::srgb(0.45, 0.47, 0.49);
const MENU_ACCENT_SETTINGS: Color = Color::srgb(0.87, 0.70, 0.32);

const START_MENU_ROW_BG: Color = Color::srgba(0.20, 0.22, 0.24, 0.55);
const START_MENU_ROW_BG_HOVER: Color = Color::srgba(0.30, 0.33, 0.38, 0.78);
const START_MENU_ROW_BORDER: Color = Color::srgba(0.78, 0.62, 0.24, 0.35);
const START_MENU_ROW_BORDER_HOVER: Color = Color::srgba(0.94, 0.80, 0.35, 0.65);
const START_MENU_NUDGE_BG: Color = Color::srgba(0.18, 0.20, 0.22, 0.92);
const START_MENU_NUDGE_BG_HOVER: Color = Color::srgba(0.30, 0.34, 0.40, 0.96);
const START_MENU_NUDGE_BORDER_IDLE: Color = Color::srgba(0.84, 0.73, 0.42, 0.45);
const START_MENU_NUDGE_BORDER_HOVER: Color = Color::srgba(0.96, 0.84, 0.42, 0.85);

const START_MENU_VOL_DB_MIN: f32 = -48.0;
const START_MENU_VOL_DB_MAX: f32 = 0.0;
const START_MENU_VOL_STEP_DB: f32 = 2.0;

pub struct StartMenuPlugin;

impl Plugin for StartMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StartMenuState>()
            .add_systems(
                OnEnter(AppState::MainMenu),
                setup_start_menu,
            )
            .add_systems(
                Update,
                close_start_menu_modal_on_escape.run_if(in_state(AppState::MainMenu)),
            )
            .add_systems(
                PostUpdate,
                (
                    scroll_start_menu_modal,
                    handle_start_menu_buttons,
                    handle_start_menu_modal_dimmer,
                    handle_start_menu_volume_nudge,
                    sync_start_menu_screen,
                    sync_start_menu_buttons,
                    sync_start_menu_volume_labels,
                    sync_start_menu_info_row_hover,
                    sync_start_menu_volume_nudge_hover,
                    sync_continue_hint,
                )
                    .chain()
                    .after(UiSystems::Focus)
                    .run_if(in_state(AppState::MainMenu)),
            )
            .add_systems(OnExit(AppState::MainMenu), cleanup_start_menu);
    }
}

#[derive(Component)]
struct StartMenuRoot;

#[derive(Component)]
struct StartMenuCamera;

#[derive(Component)]
struct StartMenuCat;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum StartMenuAction {
    NewGame,
    Continue,
    Settings,
    Exit,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum StartMenuScreen {
    #[default]
    Briefing,
    Settings,
}

#[derive(Resource)]
pub(crate) struct StartMenuState {
    screen: StartMenuScreen,
    continue_available: bool,
    hint: &'static str,
    pub(crate) selected_player: PlayerId,
    pub(crate) open_diplomacy_on_start: bool,
}

#[derive(Component)]
struct StartMenuButton {
    action: StartMenuAction,
}

#[derive(Component)]
struct StartMenuButtonLabel;

#[derive(Component)]
struct StartMenuContinueHint;

#[derive(Component)]
struct StartMenuSettingsPanel;

#[derive(Component)]
struct StartMenuModalOverlay;

#[derive(Component)]
struct StartMenuModalScrollArea;

#[derive(Component)]
struct StartMenuModalDimmer;

#[derive(Clone, Copy, PartialEq, Eq)]
enum StartMenuVolumeKind {
    MenuMusic,
    GameplayMusic,
}

#[derive(Component)]
struct StartMenuVolumeDisplay(StartMenuVolumeKind);

#[derive(Component, Clone, Copy)]
struct StartMenuVolumeNudge {
    kind: StartMenuVolumeKind,
    delta_db: f32,
}

#[derive(Component)]
struct StartMenuInfoRow;

impl Default for StartMenuState {
    fn default() -> Self {
        Self {
            screen: StartMenuScreen::Briefing,
            continue_available: false,
            hint: "No save yet. In game, press F5 to save — then Continue works.",
            selected_player: PlayerId(0),
            open_diplomacy_on_start: false,
        }
    }
}

fn setup_start_menu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    ui: Res<UiAssets>,
    mut menu: ResMut<StartMenuState>,
) {
    menu.screen = StartMenuScreen::Briefing;
    menu.continue_available = crate::save_game::save_file_exists();
    menu.hint = if menu.continue_available {
        "Pick an action above."
    } else {
        "No save yet. In game, press F5 to save — then Continue works."
    };
    menu.selected_player = PlayerId(0);
    menu.open_diplomacy_on_start = false;

    commands.spawn((Camera2d, StartMenuCamera, VelloView));
    commands.spawn((
        Name::new("StartMenuCat"),
        StartMenuCat,
        VelloLottie2d(asset_server.load("loading/loader_cat.json")),
        // Keep the cat clearly visible on the right side of the main menu.
        Transform::from_translation(Vec3::new(640.0, -10.0, 6.0)).with_scale(Vec3::splat(1.45)),
    ));

    commands
        .spawn((
            Name::new("StartMenuRoot"),
            StartMenuRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(28.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|root| {
            root.spawn((
                Name::new("StartMenuBackgroundGlow"),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(7.0),
                    top: Val::Percent(18.0),
                    width: Val::Px(460.0),
                    height: Val::Px(340.0),
                    ..default()
                },
                BackgroundColor(MENU_BACKGROUND_GLOW),
                ZIndex(0),
            ));
            // Full-height grid: left brand column, right centered menu column.
            root.spawn((
                Name::new("StartMenuGrid"),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Stretch,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(56.0),
                    ..default()
                },
                ZIndex(1),
            ))
            .with_children(|grid| {
                // Left: brand (top-left aligned within a full-height column).
                grid.spawn((
                    Name::new("StartMenuBrandColumn"),
                    Node {
                        width: Val::Px(440.0),
                        height: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::FlexStart,
                        align_items: AlignItems::FlexStart,
                        padding: UiRect::new(
                            Val::Px(16.0),
                            Val::Px(0.0),
                            Val::Px(8.0),
                            Val::Px(0.0),
                        ),
                        row_gap: Val::Px(10.0),
                        ..default()
                    },
                    ZIndex(2),
                ))
                .with_children(|brand| {
                    brand.spawn((
                        Text::new("BREAKPOINT"),
                        TextFont {
                            font: ui.font.clone(),
                            font_size: 76.0,
                            ..default()
                        },
                        TextColor(MENU_TEXT_TITLE),
                    ));
                    // Removed "Skirmish Prototype" line.
                    brand.spawn((
                        Text::new(
                            "Three factions enter one frontier map. Build, train, and hold the line while diplomacy stays one mistake away from war.",
                        ),
                        TextFont {
                            font: ui.font.clone(),
                            font_size: 20.0,
                            ..default()
                        },
                        TextColor(MENU_TEXT_MUTED),
                        Node {
                            margin: UiRect::top(Val::Px(10.0)),
                            max_width: Val::Px(420.0),
                            ..default()
                        },
                    ));
                    brand
                        .spawn((
                            Node {
                                margin: UiRect::top(Val::Px(18.0)),
                                padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                                border: UiRect::new(
                                    Val::Px(4.0),
                                    Val::Px(1.0),
                                    Val::Px(1.0),
                                    Val::Px(1.0),
                                ),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(4.0),
                                ..default()
                            },
                            BackgroundColor(MENU_CARD_BACKGROUND),
                            BorderColor {
                                left: MENU_ACCENT_SETTINGS,
                                top: MENU_PANEL_BORDER,
                                right: MENU_PANEL_BORDER,
                                bottom: MENU_PANEL_BORDER,
                            },
                        ))
                        .with_children(|chip| {
                            chip.spawn((
                                Text::new("Current match"),
                                TextFont {
                                    font: ui.font.clone(),
                                    font_size: 16.0,
                                    ..default()
                                },
                                TextColor(MENU_TEXT_MUTED),
                            ));
                            chip.spawn((
                                Text::new("2 Humans vs 1 Orc warband"),
                                TextFont {
                                    font: ui.font.clone(),
                                    font_size: 24.0,
                                    ..default()
                                },
                                TextColor(MENU_TEXT_BODY),
                            ));
                        });
                });

                // Right: menu (centered within a full-height column).
                grid.spawn((
                    Name::new("StartMenuMenuColumn"),
                    Node {
                        width: Val::Px(540.0),
                        height: Val::Percent(100.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                ))
                .with_children(|col| {
                    col.spawn((
                        Node {
                            width: Val::Px(540.0),
                            max_width: Val::Px(540.0),
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::FlexStart,
                            row_gap: Val::Px(14.0),
                            padding: UiRect::all(Val::Px(26.0)),
                            border: UiRect::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(MENU_PANEL),
                        BorderColor::all(MENU_PANEL_BORDER),
                    ))
                    .with_children(|panel| {
                        panel
                            .spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(12.0),
                                    ..default()
                                },
                            ))
                            .with_children(|buttons| {
                                buttons.spawn(menu_button(&ui, "New Game", StartMenuAction::NewGame));
                                buttons.spawn(menu_button(&ui, "Continue", StartMenuAction::Continue));
                                buttons.spawn(menu_button(&ui, "Settings", StartMenuAction::Settings));
                                buttons.spawn(menu_button(&ui, "Exit", StartMenuAction::Exit));
                            });
                        panel.spawn((
                            StartMenuContinueHint,
                            Text::new(menu.hint),
                            TextFont {
                                font: ui.font.clone(),
                                font_size: 15.0,
                                ..default()
                            },
                            TextColor(MENU_TEXT_MUTED),
                            Node {
                                margin: UiRect::top(Val::Px(2.0)),
                                ..default()
                            },
                            Visibility::Hidden,
                        ));
                    });
                });
            });

            root.spawn((
                Name::new("StartMenuModal"),
                StartMenuModalOverlay,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    right: Val::Px(0.0),
                    top: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                ZIndex(20),
                Visibility::Hidden,
            ))
            .with_children(|overlay| {
                overlay.spawn((
                    Name::new("StartMenuModalDim"),
                    StartMenuModalDimmer,
                    Button,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        right: Val::Px(0.0),
                        top: Val::Px(0.0),
                        bottom: Val::Px(0.0),
                        ..default()
                    },
                    ZIndex(0),
                    BackgroundColor(Color::srgba(0.02, 0.02, 0.04, 0.72)),
                    UiPointerBlocker,
                ));
                overlay
                    .spawn((
                        Name::new("StartMenuModalCard"),
                        Node {
                            width: Val::Percent(90.0),
                            max_width: Val::Px(540.0),
                            max_height: Val::Percent(88.0),
                            min_height: Val::Px(0.0),
                            flex_direction: FlexDirection::Column,
                            padding: UiRect::all(Val::Px(4.0)),
                            ..default()
                        },
                        ZIndex(1),
                    ))
                    .with_children(|frame| {
                        frame
                            .spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    flex_grow: 1.0,
                                    flex_shrink: 1.0,
                                    min_height: Val::Px(0.0),
                                    flex_direction: FlexDirection::Column,
                                    border: UiRect::all(Val::Px(2.0)),
                                    padding: UiRect::all(Val::Px(18.0)),
                                    row_gap: Val::Px(12.0),
                                    overflow: Overflow::scroll_y(),
                                    ..default()
                                },
                                BackgroundColor(MENU_PANEL),
                                BorderColor::all(MENU_PANEL_BORDER),
                                ScrollPosition::default(),
                                Interaction::default(),
                                StartMenuModalScrollArea,
                            ))
                            .with_children(|scroll| {
                                scroll
                                    .spawn((
                                        StartMenuSettingsPanel,
                                        Node {
                                            width: Val::Percent(100.0),
                                            flex_direction: FlexDirection::Column,
                                            row_gap: Val::Px(10.0),
                                            padding: UiRect::all(Val::Px(14.0)),
                                            border: UiRect::left(Val::Px(4.0)),
                                            ..default()
                                        },
                                        BackgroundColor(MENU_SETTINGS_BACKGROUND),
                                        BorderColor::all(MENU_ACCENT_SETTINGS),
                                        Visibility::Hidden,
                                    ))
                                    .with_children(|settings| {
                                        settings.spawn(menu_title(&ui, "Settings", 26.0));
                                        settings.spawn(menu_body(
                                            &ui,
                                            "Adjust music below (− / +). Other lines are control hints (hover for highlight). Esc or click outside the card closes this overlay.",
                                            17.0,
                                        ));
                                        spawn_menu_volume_row(
                                            settings,
                                            &ui,
                                            StartMenuVolumeKind::MenuMusic,
                                            "Menu music",
                                        );
                                        spawn_menu_volume_row(
                                            settings,
                                            &ui,
                                            StartMenuVolumeKind::GameplayMusic,
                                            "Gameplay music",
                                        );
                                        settings.spawn(setting_info_row(
                                            &ui,
                                            "Camera",
                                            "WASD or edge-pan, mouse wheel to zoom",
                                        ));
                                        settings.spawn(setting_info_row(
                                            &ui,
                                            "World input",
                                            "Left click selects, right click issues movement",
                                        ));
                                        settings.spawn(setting_info_row(
                                            &ui,
                                            "Time control",
                                            "Use HUD buttons to pause or change simulation speed",
                                        ));
                                        settings.spawn(setting_info_row(
                                            &ui,
                                            "Save / load",
                                            "F5 during a game writes saves/breakpoint_skirmish.ron; Continue loads it",
                                        ));
                                    });
                            });
                    });
            });
        });
}

fn menu_title(ui: &UiAssets, text: &str, font_size: f32) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font: ui.font.clone(),
            font_size,
            ..default()
        },
        TextColor(MENU_TEXT_TITLE),
    )
}

fn menu_body(ui: &UiAssets, text: &str, font_size: f32) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font: ui.font.clone(),
            font_size,
            ..default()
        },
        TextColor(MENU_TEXT_BODY),
        Node {
            margin: UiRect::bottom(Val::Px(4.0)),
            ..default()
        },
    )
}

fn spawn_menu_volume_row(
    parent: &mut ChildSpawnerCommands,
    ui: &UiAssets,
    kind: StartMenuVolumeKind,
    title: &'static str,
) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(10.0)),
                border: UiRect::left(Val::Px(4.0)),
                ..default()
            },
            BackgroundColor(START_MENU_ROW_BG),
            BorderColor::all(START_MENU_ROW_BORDER),
        ))
        .with_children(|row| {
            row.spawn((
                Text::new(title),
                TextFont {
                    font: ui.font.clone(),
                    font_size: 15.0,
                    ..default()
                },
                TextColor(MENU_ACCENT_SETTINGS),
                Node {
                    width: Val::Percent(36.0),
                    ..default()
                },
            ));
            row.spawn((
                StartMenuVolumeDisplay(kind),
                Text::new(""),
                TextFont {
                    font: ui.font.clone(),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(MENU_TEXT_BODY),
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
            ));
            row.spawn((
                Button,
                StartMenuVolumeNudge {
                    kind,
                    delta_db: -START_MENU_VOL_STEP_DB,
                },
                Node {
                    min_width: Val::Px(44.0),
                    min_height: Val::Px(38.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(START_MENU_NUDGE_BG),
                BorderColor::all(START_MENU_NUDGE_BORDER_IDLE),
                children![(
                    Text::new("−"),
                    TextFont {
                        font: ui.font.clone(),
                        font_size: 22.0,
                        ..default()
                    },
                    TextColor(MENU_TEXT_TITLE),
                )],
            ));
            row.spawn((
                Button,
                StartMenuVolumeNudge {
                    kind,
                    delta_db: START_MENU_VOL_STEP_DB,
                },
                Node {
                    min_width: Val::Px(44.0),
                    min_height: Val::Px(38.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(START_MENU_NUDGE_BG),
                BorderColor::all(START_MENU_NUDGE_BORDER_IDLE),
                children![(
                    Text::new("+"),
                    TextFont {
                        font: ui.font.clone(),
                        font_size: 22.0,
                        ..default()
                    },
                    TextColor(MENU_TEXT_TITLE),
                )],
            ));
        });
}

fn setting_info_row(ui: &UiAssets, label: &str, body: &str) -> impl Bundle {
    (
        Button,
        StartMenuInfoRow,
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            padding: UiRect::axes(Val::Px(12.0), Val::Px(10.0)),
            border: UiRect::left(Val::Px(4.0)),
            ..default()
        },
        BackgroundColor(START_MENU_ROW_BG),
        BorderColor::all(START_MENU_ROW_BORDER),
        children![
            (
                Text::new(label),
                TextFont {
                    font: ui.font.clone(),
                    font_size: 15.0,
                    ..default()
                },
                TextColor(MENU_ACCENT_SETTINGS),
            ),
            (
                Text::new(body),
                TextFont {
                    font: ui.font.clone(),
                    font_size: 17.0,
                    ..default()
                },
                TextColor(MENU_TEXT_BODY),
            )
        ],
    )
}

fn menu_button(ui: &UiAssets, label: &str, action: StartMenuAction) -> impl Bundle {
    (
        Button,
        Interaction::default(),
        StartMenuButton { action },
        Node {
            width: Val::Percent(100.0),
            min_height: Val::Px(58.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        },
        ImageNode::new(ui.ui_button_blue_pressed.clone())
            .with_mode(NodeImageMode::Sliced(ui.slicer_button_blue.clone())),
        BorderColor::all(Color::srgba(0.84, 0.73, 0.42, 0.18)),
        children![(
            StartMenuButtonLabel,
            Text::new(label),
            TextFont {
                font: ui.font.clone(),
                font_size: 24.0,
                ..default()
            },
            TextColor(Color::srgb(0.95, 0.92, 0.84)),
        )],
    )
}

fn scroll_start_menu_modal(
    mut mouse_wheel: MessageReader<MouseWheel>,
    mut q: Query<
        (
            &Interaction,
            &Node,
            &ComputedNode,
            &mut ScrollPosition,
        ),
        With<StartMenuModalScrollArea>,
    >,
) {
    let mut delta = Vec2::ZERO;
    for wheel in mouse_wheel.read() {
        let mut event_delta = -Vec2::new(wheel.x, wheel.y);
        if wheel.unit == MouseScrollUnit::Line {
            event_delta *= 24.0;
        }
        delta += event_delta;
    }

    if delta == Vec2::ZERO {
        return;
    }

    for (interaction, node, computed, mut scroll) in &mut q {
        if !matches!(*interaction, Interaction::Hovered | Interaction::Pressed) {
            continue;
        }
        let max_offset =
            (computed.content_size() - computed.size()) * computed.inverse_scale_factor();
        if node.overflow.y == OverflowAxis::Scroll && max_offset.y > 0.0 {
            scroll.y = (scroll.y + delta.y).clamp(0.0, max_offset.y);
            break;
        }
    }
}

fn dismiss_start_menu_overlay(menu: &mut StartMenuState) {
    if menu.screen != StartMenuScreen::Briefing {
        menu.screen = StartMenuScreen::Briefing;
        menu.hint = "Pick an action above.";
    }
}

fn close_start_menu_modal_on_escape(
    mut menu: ResMut<StartMenuState>,
    keys: Res<ButtonInput<KeyCode>>,
    audio: Res<Audio>,
    sounds: Res<UiAudioAssets>,
) {
    if !keys.just_pressed(KeyCode::Escape) {
        return;
    }
    if menu.screen == StartMenuScreen::Settings {
        audio.play(sounds.close.clone()).with_volume(-12.0);
        dismiss_start_menu_overlay(&mut menu);
    }
}

fn handle_start_menu_modal_dimmer(
    mut menu: ResMut<StartMenuState>,
    q: Query<&Interaction, (With<StartMenuModalDimmer>, Changed<Interaction>)>,
) {
    for interaction in &q {
        if *interaction == Interaction::Pressed {
            dismiss_start_menu_overlay(&mut menu);
        }
    }
}

fn handle_start_menu_volume_nudge(
    mut balance: ResMut<GameBalance>,
    music: Res<AudioChannel<MusicChannel>>,
    app_state: Res<State<AppState>>,
    q: Query<(&Interaction, &StartMenuVolumeNudge), (With<Button>, Changed<Interaction>)>,
) {
    for (interaction, nudge) in &q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let m = &mut balance.music;
        match nudge.kind {
            StartMenuVolumeKind::MenuMusic => {
                m.menu_volume_db = (m.menu_volume_db + nudge.delta_db)
                    .clamp(START_MENU_VOL_DB_MIN, START_MENU_VOL_DB_MAX);
                if *app_state.get() == AppState::MainMenu {
                    let _ = music.set_volume(m.menu_volume_db);
                }
            }
            StartMenuVolumeKind::GameplayMusic => {
                m.gameplay_volume_db = (m.gameplay_volume_db + nudge.delta_db)
                    .clamp(START_MENU_VOL_DB_MIN, START_MENU_VOL_DB_MAX);
            }
        }
    }
}

fn sync_start_menu_volume_labels(
    balance: Res<GameBalance>,
    mut q: Query<(&StartMenuVolumeDisplay, &mut Text)>,
) {
    for (disp, mut text) in &mut q {
        let v = match disp.0 {
            StartMenuVolumeKind::MenuMusic => balance.music.menu_volume_db,
            StartMenuVolumeKind::GameplayMusic => balance.music.gameplay_volume_db,
        };
        let s = format!("{v:.1} dB");
        if **text != s {
            **text = s;
        }
    }
}

fn sync_start_menu_info_row_hover(
    mut q: Query<(&Interaction, &mut BackgroundColor, &mut BorderColor), With<StartMenuInfoRow>>,
) {
    for (interaction, mut bg, mut border) in &mut q {
        let hovered = matches!(*interaction, Interaction::Hovered | Interaction::Pressed);
        *bg = if hovered {
            BackgroundColor(START_MENU_ROW_BG_HOVER)
        } else {
            BackgroundColor(START_MENU_ROW_BG)
        };
        *border = BorderColor::all(if hovered {
            START_MENU_ROW_BORDER_HOVER
        } else {
            START_MENU_ROW_BORDER
        });
    }
}

fn sync_start_menu_volume_nudge_hover(
    mut q: Query<(&Interaction, &mut BackgroundColor, &mut BorderColor), With<StartMenuVolumeNudge>>,
) {
    for (interaction, mut bg, mut border) in &mut q {
        let hovered = matches!(*interaction, Interaction::Hovered | Interaction::Pressed);
        *bg = if hovered {
            BackgroundColor(START_MENU_NUDGE_BG_HOVER)
        } else {
            BackgroundColor(START_MENU_NUDGE_BG)
        };
        *border = BorderColor::all(if hovered {
            START_MENU_NUDGE_BORDER_HOVER
        } else {
            START_MENU_NUDGE_BORDER_IDLE
        });
    }
}

fn handle_start_menu_buttons(
    mut commands: Commands,
    mut next_state: ResMut<NextState<AppState>>,
    mut app_exit: MessageWriter<AppExit>,
    mut menu: ResMut<StartMenuState>,
    buttons: Query<
        (&Interaction, &StartMenuButton),
        (With<Button>, Changed<Interaction>),
    >,
) {
    for (interaction, button) in &buttons {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match button.action {
            StartMenuAction::NewGame => {
                next_state.set(AppState::NewGameSetup);
            }
            StartMenuAction::Continue => {
                if !menu.continue_available {
                    menu.hint = "No save yet. In game, press F5 to save — then Continue works.";
                    continue;
                }
                match crate::save_game::load_save_from_default_path() {
                    Ok(save) => {
                        commands.insert_resource(crate::save_game::PendingSavePayload(Some(save)));
                        commands.insert_resource(crate::save_game::PlayingFromSave(true));
                        next_state.set(AppState::Playing);
                    }
                    Err(_) => {
                        menu.hint = "Save file missing or invalid. Start a new skirmish or save with F5.";
                        menu.continue_available = false;
                    }
                }
            }
            StartMenuAction::Settings => {
                // Settings have moved to their own screen.
                next_state.set(AppState::Settings);
            }
            StartMenuAction::Exit => {
                app_exit.write(AppExit::Success);
            }
        }
    }
}

fn sync_start_menu_screen(
    menu: Res<StartMenuState>,
    mut vis_q: ParamSet<(
        Query<(&mut Visibility, &mut Node), With<StartMenuSettingsPanel>>,
        Query<(&mut Visibility, &mut Node), With<StartMenuModalOverlay>>,
    )>,
) {
    if !menu.is_changed() {
        return;
    }

    let show_settings = menu.screen == StartMenuScreen::Settings;
    for (mut visibility, mut node) in &mut vis_q.p0() {
        *visibility = if show_settings {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        node.display = if show_settings {
            Display::Flex
        } else {
            Display::None
        };
    }
    for (mut visibility, mut node) in &mut vis_q.p1() {
        *visibility = if show_settings {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        node.display = if show_settings {
            Display::Flex
        } else {
            Display::None
        };
    }
}

fn sync_start_menu_buttons(
    ui: Res<UiAssets>,
    menu: Res<StartMenuState>,
    mut buttons: Query<
        (
            &StartMenuButton,
            &Interaction,
            &mut ImageNode,
            &mut BorderColor,
            &Children,
        ),
        With<Button>,
    >,
    mut labels: Query<(&mut Text, &mut TextColor), With<StartMenuButtonLabel>>,
) {
    for (button, interaction, mut image, mut border, children) in &mut buttons {
        let disabled = button.action == StartMenuAction::Continue && !menu.continue_available;
        let selected = button.action == StartMenuAction::Settings
            && menu.screen == StartMenuScreen::Settings;
        let hovered = *interaction == Interaction::Hovered;

        image.image = if disabled {
            ui.ui_button_blue_pressed.clone()
        } else if selected || hovered || *interaction == Interaction::Pressed {
            ui.ui_button_blue.clone()
        } else {
            ui.ui_button_blue_pressed.clone()
        };
        *border = BorderColor::all(if disabled {
            Color::srgba(0.38, 0.40, 0.44, 0.18)
        } else if selected {
            Color::srgb(0.96, 0.82, 0.36)
        } else if hovered {
            Color::srgba(0.93, 0.79, 0.38, 0.62)
        } else {
            Color::srgba(0.84, 0.73, 0.42, 0.18)
        });

        for child in children.iter() {
            if let Ok((mut text, mut color)) = labels.get_mut(child) {
                if disabled {
                    **text = "Continue Locked".to_string();
                    color.0 = MENU_TEXT_DISABLED;
                } else {
                    **text = match button.action {
                        StartMenuAction::NewGame => "New Game".to_string(),
                        StartMenuAction::Continue => "Continue".to_string(),
                        StartMenuAction::Settings => {
                            if selected {
                                "Close overlay".to_string()
                            } else {
                                "Settings".to_string()
                            }
                        }
                        StartMenuAction::Exit => "Exit".to_string(),
                    };
                    color.0 = if selected {
                        MENU_TEXT_TITLE
                    } else if hovered {
                        Color::srgb(0.99, 0.95, 0.86)
                    } else {
                        Color::srgb(0.95, 0.92, 0.84)
                    };
                }
            }
        }
    }
}

fn sync_continue_hint(
    menu: Res<StartMenuState>,
    mut hint_q: Query<(&mut Text, &mut Visibility), With<StartMenuContinueHint>>,
) {
    if !menu.is_changed() {
        return;
    }

    for (mut text, mut visibility) in &mut hint_q {
        **text = menu.hint.to_string();
        *visibility = if menu.screen == StartMenuScreen::Settings || !menu.continue_available {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

pub(crate) fn apply_start_menu_game_context(
    menu: Res<StartMenuState>,
    mut local_player: ResMut<LocalPlayerId>,
    mut faction_panel: ResMut<FactionPanelState>,
) {
    local_player.0 = menu.selected_player.0;
    if menu.open_diplomacy_on_start {
        faction_panel.tab = FactionPanelTab::Diplomacy;
        faction_panel.selected_member = None;
    } else {
        faction_panel.tab = FactionPanelTab::Construction;
    }
}

fn cleanup_start_menu(
    mut commands: Commands,
    roots: Query<Entity, With<StartMenuRoot>>,
    cameras: Query<Entity, With<StartMenuCamera>>,
    cats: Query<Entity, With<StartMenuCat>>,
) {
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    for entity in &cameras {
        commands.entity(entity).despawn();
    }
    for entity in &cats {
        commands.entity(entity).despawn();
    }
}
