use bevy::{app::AppExit, prelude::*, window::PrimaryWindow, window::SystemCursorIcon};
use bevy_kira_audio::prelude::{Audio, AudioControl};
use bevy_lunex::prelude::*;
use bevy_vello::prelude::{VelloLottie2d, VelloView};

use crate::{
    asset_loading::AppState,
    dev_scenario_menu::ActiveDevScenario,
    factions::PlayerId,
    hud::{
        FactionPanelState, FactionPanelTab, LocalPlayerId, LunexTsButtonHover, LunexUiDisabled,
    },
    ui_assets::{ui_type, UiAssets},
    ui_audio::{lunex_ts_pointer_click_sound, lunex_ts_pointer_out, lunex_ts_pointer_over, UiAudioAssets},
};

const MENU_BACKGROUND_GLOW: Color = Color::srgba(0.31, 0.21, 0.09, 0.28);
const MENU_PANEL: Color = Color::srgba(0.10, 0.12, 0.14, 0.94);
const MENU_PANEL_BORDER: Color = Color::srgb(0.78, 0.62, 0.24);
const MENU_CARD_BACKGROUND: Color = Color::srgba(0.16, 0.17, 0.18, 0.88);
const MENU_TEXT_TITLE: Color = Color::srgb(0.96, 0.91, 0.77);
const MENU_TEXT_MUTED: Color = Color::srgb(0.75, 0.73, 0.65);
const MENU_TEXT_DISABLED: Color = Color::srgb(0.68, 0.66, 0.62);
const MENU_ACCENT_SETTINGS: Color = Color::srgb(0.87, 0.70, 0.32);
/// Match card caption; brighter than `MENU_TEXT_MUTED` for contrast on brown.
const MENU_MATCH_LABEL: Color = Color::srgb(0.82, 0.78, 0.70);
/// Match summary line (cream, readable on the card).
const MENU_MATCH_VALUE: Color = Color::srgb(0.94, 0.90, 0.80);

/// Inset from the right edge of the default 2D camera view (x = +width/2) so the menu cat Lottie stays on screen.
const START_MENU_CAT_RIGHT_INSET: f32 = 210.0;
const START_MENU_CAT_VERTICAL_OFFSET: f32 = -18.0;

pub struct StartMenuPlugin;

#[derive(Message, Clone, Copy)]
struct StartMenuClick(pub StartMenuAction);

impl Plugin for StartMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StartMenuState>()
            .add_message::<StartMenuClick>()
            .add_systems(OnEnter(AppState::MainMenu), setup_start_menu)
            .add_systems(
                Update,
                process_start_menu_clicks.run_if(in_state(AppState::MainMenu)),
            )
            .add_systems(
                PostUpdate,
                (sync_start_menu_buttons, sync_continue_hint)
                    .chain()
                    .run_if(in_state(AppState::MainMenu)),
            )
            .add_systems(
                PostUpdate,
                sync_start_menu_cat_layout.run_if(in_state(AppState::MainMenu)),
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
    DevMode,
    Exit,
}

#[derive(Resource)]
pub(crate) struct StartMenuState {
    pub(crate) continue_available: bool,
    hint: &'static str,
    /// Загрузка сейва по Continue (блокируем повторные клики).
    pub(crate) continue_loading: bool,
    pub(crate) selected_player: PlayerId,
    pub(crate) open_diplomacy_on_start: bool,
    /// Per-player custom faction names on the New Game screen; empty means use the default profile name.
    pub(crate) faction_name_overrides: [String; 3],
}

#[derive(Component)]
struct StartMenuButton {
    action: StartMenuAction,
}

#[derive(Component)]
struct StartMenuButtonLabel;

#[derive(Component)]
struct StartMenuContinueHint;

impl Default for StartMenuState {
    fn default() -> Self {
        Self {
            continue_available: false,
            hint: "Нет сохранения — в игре F5, затем Continue.",
            continue_loading: false,
            selected_player: PlayerId(0),
            open_diplomacy_on_start: false,
            faction_name_overrides: std::array::from_fn(|_| String::new()),
        }
    }
}

fn setup_start_menu(
    mut commands: Commands,
    mut materials: ResMut<Assets<ColorMaterial>>,
    asset_server: Res<AssetServer>,
    ui: Res<UiAssets>,
    mut menu: ResMut<StartMenuState>,
) {
    menu.continue_available = crate::save_game::save_file_exists();
    menu.hint = if menu.continue_available {
        "Выберите действие."
    } else {
        "Нет сохранения — в игре F5, затем Continue."
    };
    menu.continue_loading = false;
    menu.selected_player = PlayerId(0);
    menu.open_diplomacy_on_start = false;
    menu.faction_name_overrides = std::array::from_fn(|_| String::new());

    commands.spawn((Camera2d, StartMenuCamera, UiSourceCamera::<0>, VelloView));
    commands.spawn((
        Name::new("StartMenuCat"),
        StartMenuCat,
        VelloLottie2d(asset_server.load("loading/loader_cat.json")),
        Transform::from_translation(Vec3::new(0.0, 0.0, 10.0)).with_scale(Vec3::splat(1.98)),
    ));

    let glow_mat = materials.add(MENU_BACKGROUND_GLOW);
    let panel_mat = materials.add(MENU_PANEL);
    let panel_border_mat = materials.add(MENU_PANEL_BORDER);
    let card_mat = materials.add(MENU_CARD_BACKGROUND);
    let accent_border_mat = materials.add(MENU_ACCENT_SETTINGS);

    let font = ui.font_display.clone();
    let btn_slicer = ui.slicer_button_blue.clone();
    let btn_idle = ui.ui_button_blue_pressed.clone();

    commands
        .spawn((
            Name::new("StartMenuRoot"),
            StartMenuRoot,
            UiLayoutRoot::new_2d(),
            UiFetchFromCamera::<0>,
        ))
        .with_children(|root| {
            root.spawn((
                Name::new("StartMenuBackgroundGlow"),
                UiLayout::window()
                    .pos((Rl(5.0), Rl(16.0)))
                    .anchor(Anchor::TOP_LEFT)
                    .size((Ab(480.0), Ab(380.0)))
                    .pack(),
                UiMeshPlane2d,
                UiDepth::Add(0.0),
                MeshMaterial2d(glow_mat),
            ));

            // Left: title + pitch + match card
            root.spawn((
                Name::new("StartMenuBrandColumn"),
                UiLayout::window()
                    .pos((Vw(3.0), Vh(4.0)))
                    .anchor(Anchor::TOP_LEFT)
                    .size((Vw(26.0), Vh(72.0)))
                    .pack(),
                UiDepth::Add(2.0),
            ))
            .with_children(|brand| {
                brand.spawn((
                    UiLayout::window()
                        .pos((Ab(0.0), Ab(0.0)))
                        .anchor(Anchor::TOP_LEFT)
                        .pack(),
                    UiTextSize::from(Ab(76.0)),
                    Text2d::new("BREAKPOINT"),
                    TextFont {
                        font: font.clone(),
                        font_size: 76.0,
                        ..default()
                    },
                    TextColor(MENU_TEXT_TITLE),
                    Pickable::IGNORE,
                ));
                brand.spawn((
                    UiLayout::window()
                        .pos((Ab(0.0), Ab(94.0)))
                        .anchor(Anchor::TOP_LEFT)
                        .size((Ab(420.0), Ab(120.0)))
                        .pack(),
                    UiTextSize::from(Ab(20.0)),
                    Text2d::new(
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
                    Pickable::IGNORE,
                ));
                brand
                    .spawn((
                        UiLayout::window()
                            .pos((Ab(0.0), Ab(230.0)))
                            .anchor(Anchor::TOP_LEFT)
                            .size((Ab(400.0), Ab(118.0)))
                            .pack(),
                        UiDepth::Add(1.0),
                    ))
                    .with_children(|chip| {
                        chip.spawn((
                            UiLayout::window()
                                .pos((Ab(-2.0), Ab(-2.0)))
                                .anchor(Anchor::TOP_LEFT)
                                .size((Ab(404.0), Ab(122.0)))
                                .pack(),
                            UiMeshPlane2d,
                            MeshMaterial2d(accent_border_mat.clone()),
                            Pickable::IGNORE,
                        ));
                        chip.spawn((
                            UiLayout::window()
                                .pos((Ab(0.0), Ab(0.0)))
                                .anchor(Anchor::TOP_LEFT)
                                .size((Ab(400.0), Ab(118.0)))
                                .pack(),
                            UiMeshPlane2d,
                            MeshMaterial2d(panel_border_mat.clone()),
                            Pickable::IGNORE,
                        ));
                        chip.spawn((
                            UiLayout::window()
                                .pos((Ab(2.0), Ab(2.0)))
                                .anchor(Anchor::TOP_LEFT)
                                .size((Ab(396.0), Ab(114.0)))
                                .pack(),
                            UiMeshPlane2d,
                            MeshMaterial2d(card_mat.clone()),
                            Pickable::IGNORE,
                        ));
                        chip.spawn((
                            UiLayout::window()
                                .pos((Ab(16.0), Ab(14.0)))
                                .anchor(Anchor::TOP_LEFT)
                                .pack(),
                            UiTextSize::from(Ab(16.0)),
                            Text2d::new("Current match"),
                            TextFont {
                                font: font.clone(),
                                font_size: 16.0,
                                ..default()
                            },
                            TextColor(MENU_MATCH_LABEL),
                            UiDepth::Add(8.0),
                            Pickable::IGNORE,
                        ));
                        chip.spawn((
                            UiLayout::window()
                                .pos((Ab(16.0), Ab(44.0)))
                                .anchor(Anchor::TOP_LEFT)
                                .pack(),
                            UiTextSize::from(Ab(24.0)),
                            Text2d::new("2 Humans vs 1 Orc warband"),
                            TextFont {
                                font: font.clone(),
                                font_size: 24.0,
                                ..default()
                            },
                            TextColor(MENU_MATCH_VALUE),
                            UiDepth::Add(8.0),
                            Pickable::IGNORE,
                        ));
                    });
            });

            // Right: main panel + buttons
            root.spawn((
                Name::new("StartMenuMenuColumn"),
                UiLayout::window()
                    .pos((Vw(58.0), Vh(50.0)))
                    .anchor(Anchor::CENTER)
                    .size((Vw(29.0), Vh(48.0)))
                    .pack(),
                UiDepth::Add(1.0),
            ))
            .with_children(|col| {
                let panel_w = 500.0_f32;
                let panel_h = 480.0_f32;
                col.spawn((
                    UiLayout::window()
                        .pos((Ab(0.0), Ab(0.0)))
                        .anchor(Anchor::TOP_LEFT)
                        .size((Ab(panel_w), Ab(panel_h)))
                        .pack(),
                    UiMeshPlane2d,
                    MeshMaterial2d(panel_border_mat.clone()),
                    Pickable::IGNORE,
                ));
                col.spawn((
                    UiLayout::window()
                        .pos((Ab(2.0), Ab(2.0)))
                        .anchor(Anchor::TOP_LEFT)
                        .size((Ab(panel_w - 4.0), Ab(panel_h - 4.0)))
                        .pack(),
                    UiMeshPlane2d,
                    MeshMaterial2d(panel_mat.clone()),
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
                            LunexTsButtonHover::default(),
                            LunexUiDisabled(false),
                            UiLayout::window()
                                .pos((Ab(pad), Ab(y(idx))))
                                .anchor(Anchor::TOP_LEFT)
                                .size((Ab(btn_w), Ab(btn_h)))
                                .pack(),
                            UiDepth::Add(4.0),
                            Sprite {
                                image: idle_img,
                                custom_size: Some(Vec2::new(btn_w, btn_h)),
                                image_mode: SpriteImageMode::Sliced(btn_slicer.clone()),
                                ..default()
                            },
                            OnHoverSetCursor::new(SystemCursorIcon::Pointer),
                        ))
                        .with_children(|b: &mut ChildSpawnerCommands<'_>| {
                            b.spawn((
                                StartMenuButtonLabel,
                                UiLayout::window()
                                    .pos(Rl(50.0))
                                    .anchor(Anchor::CENTER)
                                    .pack(),
                                UiTextSize::from(Rh(62.0)),
                                Text2d::new(label),
                                TextFont {
                                    font: font.clone(),
                                    font_size: ui_type::DISPLAY_PX,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.95, 0.92, 0.84)),
                                Pickable::IGNORE,
                            ));
                        })
                        .observe(
                            move |_: On<Pointer<Click>>, mut w: MessageWriter<StartMenuClick>| {
                                w.write(StartMenuClick(action));
                            },
                        )
                        .observe(lunex_ts_pointer_over)
                        .observe(lunex_ts_pointer_out)
                        .observe(lunex_ts_pointer_click_sound);
                };

                spawn_btn(col, StartMenuAction::NewGame, "New Game", 0);
                spawn_btn(col, StartMenuAction::Continue, "Continue", 1);
                spawn_btn(col, StartMenuAction::Settings, "Settings", 2);
                spawn_btn(col, StartMenuAction::DevMode, "Dev mode", 3);
                spawn_btn(col, StartMenuAction::Exit, "Exit", 4);

                col.spawn((
                    StartMenuContinueHint,
                    UiLayout::window()
                        .pos((Ab(pad), Ab(y(5) + 16.0)))
                        .anchor(Anchor::TOP_LEFT)
                        .size((Ab(btn_w), Ab(56.0)))
                        .pack(),
                    UiTextSize::from(Ab(ui_type::HINT_PX)),
                    Text2d::new(menu.hint),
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
        });
}

fn process_start_menu_clicks(
    mut commands: Commands,
    mut clicks: MessageReader<StartMenuClick>,
    mut next_state: ResMut<NextState<AppState>>,
    mut app_exit: MessageWriter<AppExit>,
    mut menu: ResMut<StartMenuState>,
    audio: Res<Audio>,
    sounds: Res<UiAudioAssets>,
) {
    for StartMenuClick(action) in clicks.read() {
        match action {
            StartMenuAction::NewGame => {
                next_state.set(AppState::NewGameSetup);
            }
            StartMenuAction::Continue => {
                if !menu.continue_available || menu.continue_loading {
                    menu.hint = "Нет сохранения — в игре F5, затем Continue.";
                    continue;
                }
                menu.continue_loading = true;
                match crate::save_game::load_save_from_default_path() {
                    Ok(save) => {
                        commands.insert_resource(crate::save_game::PendingSavePayload(Some(save)));
                        commands.insert_resource(crate::save_game::PlayingFromSave(true));
                        commands.insert_resource(ActiveDevScenario(None));
                        next_state.set(AppState::Playing);
                    }
                    Err(_) => {
                        menu.hint =
                            "Сейв недоступен. Новая игра или сохранение через F5.";
                        menu.continue_available = false;
                    }
                }
                menu.continue_loading = false;
            }
            StartMenuAction::Settings => {
                audio.play(sounds.close.clone()).with_volume(-12.0);
                next_state.set(AppState::Settings);
            }
            StartMenuAction::DevMode => {
                audio.play(sounds.click.clone()).with_volume(-10.0);
                next_state.set(AppState::DevScenarioMenu);
            }
            StartMenuAction::Exit => {
                app_exit.write(AppExit::Success);
            }
        }
    }
}

fn sync_start_menu_cat_layout(
    window: Query<&Window, With<PrimaryWindow>>,
    mut cat: Query<&mut Transform, With<StartMenuCat>>,
) {
    let Ok(window) = window.single() else {
        return;
    };
    let half_w = window.width() * 0.5;
    let x = half_w - START_MENU_CAT_RIGHT_INSET;
    let y = START_MENU_CAT_VERTICAL_OFFSET;
    for mut tf in &mut cat {
        tf.translation.x = x;
        tf.translation.y = y;
        tf.translation.z = 10.0;
    }
}

fn sync_start_menu_buttons(
    ui: Res<UiAssets>,
    menu: Res<StartMenuState>,
    mut buttons: Query<
        (
            &StartMenuButton,
            &LunexTsButtonHover,
            &mut LunexUiDisabled,
            &mut Sprite,
            &Children,
        ),
        With<StartMenuButton>,
    >,
    mut labels: Query<(&mut Text2d, &mut TextColor), With<StartMenuButtonLabel>>,
) {
    let bright = ui.ui_button_blue.clone();
    let idle = ui.ui_button_blue_pressed.clone();

    for (button, hover, mut disabled_comp, mut sprite, children) in &mut buttons {
        let disabled = button.action == StartMenuAction::Continue
            && (!menu.continue_available || menu.continue_loading);
        disabled_comp.0 = disabled;
        sprite.image = if disabled {
            idle.clone()
        } else if hover.0 {
            bright.clone()
        } else {
            idle.clone()
        };

        for child in children.iter() {
            if let Ok((mut text, mut color)) = labels.get_mut(child) {
                if disabled {
                    if text.0 != "Continue Locked" {
                        *text = Text2d::new("Continue Locked");
                    }
                    color.0 = MENU_TEXT_DISABLED;
                } else {
                    let label = match button.action {
                        StartMenuAction::NewGame => "New Game",
                        StartMenuAction::Continue => "Continue",
                        StartMenuAction::Settings => "Settings",
                        StartMenuAction::DevMode => "Dev mode",
                        StartMenuAction::Exit => "Exit",
                    };
                    if text.0 != label {
                        *text = Text2d::new(label);
                    }
                    let c = if hover.0 {
                        Color::srgb(0.99, 0.95, 0.86)
                    } else {
                        Color::srgb(0.95, 0.92, 0.84)
                    };
                    if color.0 != c {
                        color.0 = c;
                    }
                }
            }
        }
    }
}

fn sync_continue_hint(
    menu: Res<StartMenuState>,
    mut hint_q: Query<(&mut Text2d, &mut Visibility), With<StartMenuContinueHint>>,
) {
    if !menu.is_changed() {
        return;
    }

    for (mut text, mut visibility) in &mut hint_q {
        *text = Text2d::new(menu.hint);
        *visibility = if !menu.continue_available {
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
