//! Экран после «New Game»: выбор фракции и базовые параметры генератора мира.

use bevy::{prelude::*, ui::UiSystems};
use bevy_kira_audio::prelude::{Audio, AudioControl};
use bevy_vello::prelude::{VelloLottie2d, VelloView};
use rand::Rng;

use crate::{
    asset_loading::AppState,
    factions::{FactionKind, PlayerId},
    hud::UiPointerBlocker,
    hud::style::section_title,
    map_procgen::MapGenConfig,
    start_menu::StartMenuState,
    ui_assets::UiAssets,
    ui_audio::UiAudioAssets,
};

const PANEL: Color = Color::srgba(0.10, 0.12, 0.14, 0.94);
const PANEL_BORDER: Color = Color::srgb(0.78, 0.62, 0.24);
const CARD_BG: Color = Color::srgba(0.16, 0.17, 0.18, 0.88);
const TEXT_TITLE: Color = Color::srgb(0.96, 0.91, 0.77);
const TEXT_BODY: Color = Color::srgb(0.83, 0.78, 0.67);
const TEXT_MUTED: Color = Color::srgb(0.61, 0.59, 0.53);
const ACCENT_HUMAN: Color = Color::srgb(0.42, 0.59, 0.87);
const ACCENT_ORC: Color = Color::srgb(0.68, 0.33, 0.22);
const ACCENT_SECTION: Color = Color::srgb(0.36, 0.74, 0.58);

const WATER_REGION_MIN: u32 = 10;
const WATER_REGION_MAX: u32 = 44;
const WATER_REGION_STEP: u32 = 3;

struct MenuFactionProfile {
    player_id: PlayerId,
    kind: FactionKind,
    name: &'static str,
}

const MENU_FACTIONS: [MenuFactionProfile; 3] = [
    MenuFactionProfile {
        player_id: PlayerId(0),
        kind: FactionKind::Human,
        name: "Iron Banner",
    },
    MenuFactionProfile {
        player_id: PlayerId(1),
        kind: FactionKind::Human,
        name: "Ash Crown",
    },
    MenuFactionProfile {
        player_id: PlayerId(2),
        kind: FactionKind::Orc,
        name: "Gor Maw",
    },
];

pub struct NewGameSetupPlugin;

impl Plugin for NewGameSetupPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GeneratorModalState>()
            .add_systems(
            OnEnter(AppState::NewGameSetup),
            setup_new_game_screen,
            )
            .add_systems(OnExit(AppState::NewGameSetup), cleanup_new_game_screen)
            .add_systems(
                Update,
                (
                    handle_new_game_nav_buttons,
                    close_new_game_on_escape,
                    handle_generator_modal_dimmer,
                )
                    .run_if(in_state(AppState::NewGameSetup)),
            )
            .add_systems(
                PostUpdate,
                (
                    sync_setup_faction_cards,
                    sync_setup_world_labels,
                    sync_generator_modal_visibility,
                )
                    .chain()
                    .after(UiSystems::Focus)
                    .run_if(in_state(AppState::NewGameSetup)),
            );
    }
}

#[derive(Resource, Default)]
struct GeneratorModalState {
    open: bool,
}

#[derive(Component)]
struct NewGameSetupRoot;

#[derive(Component)]
struct NewGameSetupCamera;

#[derive(Component)]
struct NewGameSetupCat;

#[derive(Component)]
struct SetupFactionCard {
    player_id: PlayerId,
}

#[derive(Component)]
struct SetupFactionBody;

#[derive(Component)]
struct SetupSeedLabel;

#[derive(Component)]
struct SetupWaterLabel;

#[derive(Component, Clone, Copy)]
enum SetupNav {
    StartSkirmish,
    BackToMenu,
    OpenGenerator,
    CloseGenerator,
    RandomSeed,
    VaryEachRun,
    MoreWater,
    LessWater,
}

#[derive(Component)]
struct SetupNavLabel;

#[derive(Component)]
struct GeneratorModalOverlay;

#[derive(Component)]
struct GeneratorModalDimmer;

fn setup_new_game_screen(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    ui: Res<UiAssets>,
    mut menu: ResMut<StartMenuState>,
    mut generator_modal: ResMut<GeneratorModalState>,
) {
    menu.open_diplomacy_on_start = false;
    generator_modal.open = false;

    commands.spawn((Camera2d, NewGameSetupCamera, VelloView));
    commands.spawn((
        Name::new("NewGameSetupCat"),
        NewGameSetupCat,
        VelloLottie2d(asset_server.load("loading/loader_cat.json")),
        Transform::from_translation(Vec3::new(440.0, -10.0, 4.0)).with_scale(Vec3::splat(1.45)),
    ));

    commands
        .spawn((
            Name::new("NewGameSetupRoot"),
            NewGameSetupRoot,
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
                Node {
                    width: Val::Percent(100.0),
                    max_width: Val::Px(640.0),
                    max_height: Val::Percent(90.0),
                    min_height: Val::Px(0.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(16.0),
                    padding: UiRect::all(Val::Px(26.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                BackgroundColor(PANEL),
                BorderColor::all(PANEL_BORDER),
                ScrollPosition::default(),
                Interaction::default(),
            ))
            .with_children(|panel| {
                panel.spawn((
                    Text::new("New game"),
                    TextFont {
                        font: ui.font.clone(),
                        font_size: 32.0,
                        ..default()
                    },
                    TextColor(TEXT_TITLE),
                ));
                panel.spawn((
                    Text::new("Choose your faction and how the frontier is generated."),
                    TextFont {
                        font: ui.font.clone(),
                        font_size: 18.0,
                        ..default()
                    },
                    TextColor(TEXT_MUTED),
                ));
                panel.spawn(section_title(&ui, "Faction", ACCENT_SECTION));
                for profile in MENU_FACTIONS {
                    panel.spawn(faction_card_bundle(&ui, profile));
                }

                panel.spawn(section_title(&ui, "World", ACCENT_SECTION));
                panel.spawn(nav_row(&ui, SetupNav::OpenGenerator, "World generator"));

                panel.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(14.0),
                    margin: UiRect::top(Val::Px(8.0)),
                    ..default()
                }).with_children(|row| {
                    row.spawn(nav_row_flex(&ui, SetupNav::BackToMenu, "Back"));
                    row.spawn(nav_row_flex(&ui, SetupNav::StartSkirmish, "New game"));
                });
            });

            // Generator modal overlay (hidden by default)
            root.spawn((
                Name::new("NewGameGeneratorModal"),
                GeneratorModalOverlay,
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
                    ..default()
                },
                ZIndex(20),
                Visibility::Hidden,
            ))
            .with_children(|overlay| {
                overlay.spawn((
                    Name::new("NewGameGeneratorDimmer"),
                    GeneratorModalDimmer,
                    Button,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        right: Val::Px(0.0),
                        top: Val::Px(0.0),
                        bottom: Val::Px(0.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.02, 0.02, 0.04, 0.72)),
                    UiPointerBlocker,
                    ZIndex(0),
                ));

                overlay
                    .spawn((
                        Node {
                            width: Val::Percent(92.0),
                            max_width: Val::Px(640.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(16.0),
                            padding: UiRect::all(Val::Px(26.0)),
                            border: UiRect::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(PANEL),
                        BorderColor::all(PANEL_BORDER),
                        ZIndex(1),
                    ))
                    .with_children(|panel| {
                        panel.spawn((
                            Text::new("World generator"),
                            TextFont {
                                font: ui.font.clone(),
                                font_size: 30.0,
                                ..default()
                            },
                            TextColor(TEXT_TITLE),
                        ));
                        panel.spawn((
                            Text::new("Tune how the frontier is generated. Esc or click outside to close."),
                            TextFont {
                                font: ui.font.clone(),
                                font_size: 18.0,
                                ..default()
                            },
                            TextColor(TEXT_MUTED),
                        ));

                        panel.spawn(section_title(&ui, "World seed", ACCENT_SECTION));
                        panel.spawn((
                            SetupSeedLabel,
                            Text::new(""),
                            TextFont {
                                font: ui.font.clone(),
                                font_size: 16.0,
                                ..default()
                            },
                            TextColor(TEXT_BODY),
                        ));
                        panel.spawn(nav_row(&ui, SetupNav::RandomSeed, "New random seed"));
                        panel.spawn(nav_row(&ui, SetupNav::VaryEachRun, "Surprise me each run"));

                        panel.spawn(section_title(&ui, "Terrain", ACCENT_SECTION));
                        panel.spawn((
                            SetupWaterLabel,
                            Text::new(""),
                            TextFont {
                                font: ui.font.clone(),
                                font_size: 16.0,
                                ..default()
                            },
                            TextColor(TEXT_BODY),
                        ));
                        panel
                            .spawn(Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Row,
                                column_gap: Val::Px(12.0),
                                ..default()
                            })
                            .with_children(|row| {
                                row.spawn(nav_row_flex(&ui, SetupNav::LessWater, "Fewer lakes"));
                                row.spawn(nav_row_flex(&ui, SetupNav::MoreWater, "More lakes"));
                            });

                        panel.spawn(nav_row(&ui, SetupNav::CloseGenerator, "Done"));
                    });
            });
        });
}

fn faction_card_bundle(ui: &UiAssets, profile: MenuFactionProfile) -> impl Bundle {
    (
        Button,
        Interaction::default(),
        SetupFactionCard {
            player_id: profile.player_id,
        },
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            padding: UiRect::all(Val::Px(14.0)),
            border: UiRect::left(Val::Px(4.0)),
            ..default()
        },
        BackgroundColor(CARD_BG),
        BorderColor::all(faction_accent(profile.kind)),
        children![
            (
                Text::new(format!(
                    "{} [{}]",
                    profile.name,
                    profile.kind.label()
                )),
                TextFont {
                    font: ui.font.clone(),
                    font_size: 22.0,
                    ..default()
                },
                TextColor(TEXT_TITLE),
            ),
            (
                SetupFactionBody,
                Text::new(""),
                TextFont {
                    font: ui.font.clone(),
                    font_size: 15.0,
                    ..default()
                },
                TextColor(TEXT_BODY),
            ),
        ],
    )
}

fn nav_row(ui: &UiAssets, action: SetupNav, label: &'static str) -> impl Bundle {
    nav_button_bundle(ui, action, label, None)
}

fn nav_row_flex(ui: &UiAssets, action: SetupNav, label: &'static str) -> impl Bundle {
    nav_button_bundle(ui, action, label, Some(1.0))
}

fn nav_button_bundle(
    ui: &UiAssets,
    action: SetupNav,
    label: &'static str,
    flex_grow: Option<f32>,
) -> impl Bundle {
    let mut node = Node {
        width: Val::Percent(100.0),
        min_height: Val::Px(50.0),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        padding: UiRect::axes(Val::Px(16.0), Val::Px(10.0)),
        border: UiRect::all(Val::Px(1.0)),
        ..default()
    };
    if let Some(g) = flex_grow {
        node.flex_grow = g;
        node.width = Val::Percent(50.0);
    }
    (
        Button,
        Interaction::default(),
        action,
        node,
        ImageNode::new(ui.ui_button_blue_pressed.clone())
            .with_mode(NodeImageMode::Sliced(ui.slicer_button_blue.clone())),
        BorderColor::all(Color::srgba(0.84, 0.73, 0.42, 0.18)),
        children![(
            SetupNavLabel,
            Text::new(label),
            TextFont {
                font: ui.font.clone(),
                font_size: 20.0,
                ..default()
            },
            TextColor(Color::srgb(0.95, 0.92, 0.84)),
        )],
    )
}

fn faction_accent(kind: FactionKind) -> Color {
    match kind {
        FactionKind::Human => ACCENT_HUMAN,
        FactionKind::Orc => ACCENT_ORC,
    }
}

fn player_kind(player_id: PlayerId) -> FactionKind {
    MENU_FACTIONS
        .iter()
        .find(|p| p.player_id == player_id)
        .map(|p| p.kind)
        .unwrap_or(FactionKind::Human)
}

fn relation_summary(player_id: PlayerId, selected: bool) -> String {
    let selected_suffix = if selected { "  |  selected" } else { "" };
    let mut lines = Vec::new();
    for profile in MENU_FACTIONS {
        if profile.player_id == player_id {
            continue;
        }
        let relation = match (player_kind(player_id), profile.kind) {
            (FactionKind::Human, FactionKind::Human) => "Ally  |  base +55",
            (FactionKind::Orc, FactionKind::Orc) => "Neutral  |  base +35",
            _ => "Enemy  |  base -70",
        };
        lines.push(format!("vs {}: {relation}", profile.name));
    }
    format!(
        "{}\nPlay as this faction{}",
        lines.join("\n"),
        selected_suffix
    )
}

fn handle_new_game_nav_buttons(
    mut commands: Commands,
    mut next_state: ResMut<NextState<AppState>>,
    mut menu: ResMut<StartMenuState>,
    mut map_gen: ResMut<MapGenConfig>,
    mut generator_modal: ResMut<GeneratorModalState>,
    buttons: Query<
        (&Interaction, &SetupNav),
        (With<Button>, Changed<Interaction>),
    >,
) {
    for (interaction, nav) in &buttons {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match *nav {
            SetupNav::StartSkirmish => {
                menu.open_diplomacy_on_start = true;
                commands.insert_resource(crate::save_game::PendingSavePayload(None));
                commands.insert_resource(crate::save_game::PlayingFromSave(false));
                next_state.set(AppState::Playing);
            }
            SetupNav::BackToMenu => {
                next_state.set(AppState::MainMenu);
            }
            SetupNav::OpenGenerator => {
                generator_modal.open = true;
            }
            SetupNav::CloseGenerator => {
                generator_modal.open = false;
            }
            SetupNav::RandomSeed => {
                map_gen.seed = Some(rand::rng().random::<u64>());
            }
            SetupNav::VaryEachRun => {
                map_gen.seed = None;
            }
            SetupNav::MoreWater => {
                map_gen.water_region_count = (map_gen.water_region_count + WATER_REGION_STEP)
                    .min(WATER_REGION_MAX);
            }
            SetupNav::LessWater => {
                map_gen.water_region_count = map_gen
                    .water_region_count
                    .saturating_sub(WATER_REGION_STEP)
                    .max(WATER_REGION_MIN);
            }
        }
    }
}

fn close_new_game_on_escape(
    mut next_state: ResMut<NextState<AppState>>,
    keys: Res<ButtonInput<KeyCode>>,
    audio: Res<Audio>,
    sounds: Res<UiAudioAssets>,
    mut generator_modal: ResMut<GeneratorModalState>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        audio.play(sounds.close.clone()).with_volume(-12.0);
        if generator_modal.open {
            generator_modal.open = false;
        } else {
            next_state.set(AppState::MainMenu);
        }
    }
}

fn handle_generator_modal_dimmer(
    mut generator_modal: ResMut<GeneratorModalState>,
    q: Query<&Interaction, (With<GeneratorModalDimmer>, Changed<Interaction>)>,
) {
    if !generator_modal.open {
        return;
    }
    for interaction in &q {
        if *interaction == Interaction::Pressed {
            generator_modal.open = false;
        }
    }
}

fn sync_generator_modal_visibility(
    generator_modal: Res<GeneratorModalState>,
    mut q: Query<(&mut Visibility, &mut Node), With<GeneratorModalOverlay>>,
) {
    if !generator_modal.is_changed() {
        return;
    }
    let show = generator_modal.open;
    for (mut vis, mut node) in &mut q {
        *vis = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        node.display = if show { Display::Flex } else { Display::None };
    }
}

fn sync_setup_faction_cards(
    mut menu: ResMut<StartMenuState>,
    cards: Query<(&Interaction, &SetupFactionCard, &Children), With<Button>>,
    mut card_bg_q: Query<(&SetupFactionCard, &mut BackgroundColor, &mut BorderColor)>,
    mut body_q: Query<&mut Text, With<SetupFactionBody>>,
) {
    for (interaction, card, _) in &cards {
        if *interaction == Interaction::Pressed {
            menu.selected_player = card.player_id;
        }
    }

    let mut hovered_player = None;
    for (interaction, card, _) in &cards {
        if *interaction == Interaction::Hovered {
            hovered_player = Some(card.player_id);
        }
    }

    for (card, mut bg, mut border) in &mut card_bg_q {
        let selected = card.player_id == menu.selected_player;
        let hovered = hovered_player == Some(card.player_id);
        *bg = if selected {
            BackgroundColor(Color::srgba(0.22, 0.20, 0.12, 0.96))
        } else if hovered {
            BackgroundColor(Color::srgba(0.20, 0.19, 0.16, 0.94))
        } else {
            BackgroundColor(CARD_BG)
        };
        *border = BorderColor::all(if selected {
            Color::srgb(0.94, 0.80, 0.35)
        } else if hovered {
            Color::srgba(0.94, 0.80, 0.35, 0.72)
        } else {
            faction_accent(player_kind(card.player_id))
        });
    }

    for (_, card, children) in &cards {
        let selected = card.player_id == menu.selected_player;
        let lines = relation_summary(card.player_id, selected);
        for child in children.iter() {
            if let Ok(mut text) = body_q.get_mut(child) {
                **text = lines.clone();
            }
        }
    }
}

fn sync_setup_world_labels(
    map_gen: Res<MapGenConfig>,
    mut labels: ParamSet<(
        Query<&mut Text, With<SetupSeedLabel>>,
        Query<&mut Text, With<SetupWaterLabel>>,
    )>,
) {
    let seed_line = match map_gen.seed {
        None => "Random — a new layout each time you generate (current default).".to_string(),
        Some(s) => format!("Fixed seed: {s:#018x} (same frontier when you restart with this seed)."),
    };
    for mut t in &mut labels.p0() {
        **t = seed_line.clone();
    }
    let water_line = format!(
        "Lake regions: {} (affects water patches on the map; default in balance is 27).",
        map_gen.water_region_count
    );
    for mut t in &mut labels.p1() {
        **t = water_line.clone();
    }
}

fn cleanup_new_game_screen(
    mut commands: Commands,
    roots: Query<Entity, With<NewGameSetupRoot>>,
    cameras: Query<Entity, With<NewGameSetupCamera>>,
    cats: Query<Entity, With<NewGameSetupCat>>,
) {
    for e in &roots {
        commands.entity(e).despawn();
    }
    for e in &cameras {
        commands.entity(e).despawn();
    }
    for e in &cats {
        commands.entity(e).despawn();
    }
}
