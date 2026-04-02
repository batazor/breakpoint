use bevy::prelude::*;
use bevy_kira_audio::prelude::{Audio, AudioChannel, AudioControl};
use bevy_vello::prelude::{VelloLottie2d, VelloView};
use game_types::GameBalance;

use crate::{
    asset_loading::{merge_loaded_asset_resources, AppState},
    game_audio::MusicChannel,
    hud::style::section_title,
    ui_assets::UiAssets,
    ui_audio::UiAudioAssets,
};

const PANEL: Color = Color::srgba(0.10, 0.12, 0.14, 0.94);
const PANEL_BORDER: Color = Color::srgb(0.78, 0.62, 0.24);
const ROW_BG: Color = Color::srgba(0.20, 0.22, 0.24, 0.55);
const ROW_BG_HOVER: Color = Color::srgba(0.30, 0.33, 0.38, 0.78);
const ROW_BORDER: Color = Color::srgba(0.78, 0.62, 0.24, 0.35);
const ROW_BORDER_HOVER: Color = Color::srgba(0.94, 0.80, 0.35, 0.65);
const TEXT_TITLE: Color = Color::srgb(0.96, 0.91, 0.77);
const TEXT_BODY: Color = Color::srgb(0.83, 0.78, 0.67);
const TEXT_MUTED: Color = Color::srgb(0.61, 0.59, 0.53);
const ACCENT: Color = Color::srgb(0.87, 0.70, 0.32);

const VOL_DB_MIN: f32 = -48.0;
const VOL_DB_MAX: f32 = 0.0;
const VOL_STEP_DB: f32 = 2.0;

pub struct SettingsMenuPlugin;

impl Plugin for SettingsMenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(AppState::Settings),
            setup_settings_menu.after(merge_loaded_asset_resources),
        )
        .add_systems(OnExit(AppState::Settings), cleanup_settings_menu)
        .add_systems(
            Update,
            (handle_settings_buttons, close_settings_on_escape).run_if(in_state(AppState::Settings)),
        )
        .add_systems(
            PostUpdate,
            (
                sync_settings_volume_labels,
                sync_settings_row_hover,
                sync_back_button_hover,
            )
                .chain()
                .run_if(in_state(AppState::Settings)),
        );
    }
}

#[derive(Component)]
struct SettingsRoot;

#[derive(Component)]
struct SettingsCamera;

#[derive(Component)]
struct SettingsCat;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum SettingsAction {
    Back,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum VolumeKind {
    MenuMusic,
    GameplayMusic,
}

#[derive(Component)]
struct VolumeDisplay(VolumeKind);

#[derive(Component, Clone, Copy)]
struct VolumeNudge {
    kind: VolumeKind,
    delta_db: f32,
}

#[derive(Component)]
struct HoverRow;

#[derive(Component)]
struct BackButton;

#[derive(Component)]
struct BackButtonLabel;

fn setup_settings_menu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    ui: Res<UiAssets>,
) {
    commands.spawn((Camera2d, SettingsCamera, VelloView));
    commands.spawn((
        Name::new("SettingsCat"),
        SettingsCat,
        VelloLottie2d(asset_server.load("loading/loader_cat.json")),
        Transform::from_translation(Vec3::new(440.0, -10.0, 4.0)).with_scale(Vec3::splat(1.45)),
    ));

    commands
        .spawn((
            Name::new("SettingsRoot"),
            SettingsRoot,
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
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(14.0),
                    padding: UiRect::all(Val::Px(26.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(PANEL),
                BorderColor::all(PANEL_BORDER),
            ))
            .with_children(|panel| {
                panel.spawn((
                    Text::new("Settings"),
                    TextFont {
                        font: ui.font.clone(),
                        font_size: 34.0,
                        ..default()
                    },
                    TextColor(TEXT_TITLE),
                ));
                panel.spawn((
                    Text::new("Audio mixes are stored in your balance and applied to music."),
                    TextFont {
                        font: ui.font.clone(),
                        font_size: 18.0,
                        ..default()
                    },
                    TextColor(TEXT_MUTED),
                ));

                panel.spawn(section_title(&ui, "Audio", ACCENT));
                panel.spawn(volume_row(&ui, VolumeKind::MenuMusic, "Menu music"));
                panel.spawn(volume_row(&ui, VolumeKind::GameplayMusic, "Gameplay music"));

                panel.spawn(section_title(&ui, "Controls", ACCENT));
                panel.spawn(info_row(
                    &ui,
                    "Esc",
                    "Back to the main menu (in game: opens exit confirmation).",
                ));
                panel.spawn(info_row(&ui, "F5", "Save during a skirmish (enables Continue)."));

                panel
                    .spawn((
                        Button,
                        SettingsAction::Back,
                        BackButton,
                        Node {
                            width: Val::Percent(100.0),
                            min_height: Val::Px(54.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
                            border: UiRect::all(Val::Px(0.0)),
                            margin: UiRect::top(Val::Px(10.0)),
                            ..default()
                        },
                        ImageNode::new(ui.ui_button_blue_pressed.clone())
                            .with_mode(NodeImageMode::Sliced(ui.slicer_button_blue.clone())),
                        BorderColor::all(Color::NONE),
                        children![(
                            BackButtonLabel,
                            Text::new("Back"),
                            TextFont {
                                font: ui.font.clone(),
                                font_size: 22.0,
                                ..default()
                            },
                            TextColor(Color::srgb(0.95, 0.92, 0.84)),
                            Node {
                                position_type: PositionType::Relative,
                                top: Val::Px(0.0),
                                ..default()
                            },
                        )],
                    ))
                    ;
            });
        });
}

fn info_row(ui: &UiAssets, label: &str, body: &str) -> impl Bundle {
    (
        HoverRow,
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::FlexStart,
            column_gap: Val::Px(10.0),
            padding: UiRect::axes(Val::Px(12.0), Val::Px(12.0)),
            border: UiRect::left(Val::Px(4.0)),
            ..default()
        },
        BackgroundColor(ROW_BG),
        BorderColor::all(ROW_BORDER),
        children![
            (
                Text::new(label),
                TextFont {
                    font: ui.font.clone(),
                    font_size: 15.0,
                    ..default()
                },
                TextColor(ACCENT),
                Node {
                    width: Val::Px(84.0),
                    ..default()
                },
            ),
            (
                Text::new(body),
                TextFont {
                    font: ui.font.clone(),
                    font_size: 17.0,
                    ..default()
                },
                TextColor(TEXT_BODY),
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
            )
        ],
    )
}

fn volume_row(ui: &UiAssets, kind: VolumeKind, title: &'static str) -> impl Bundle {
    (
        HoverRow,
        Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(10.0),
            padding: UiRect::axes(Val::Px(12.0), Val::Px(12.0)),
            border: UiRect::left(Val::Px(4.0)),
            ..default()
        },
        BackgroundColor(ROW_BG),
        BorderColor::all(ROW_BORDER),
        children![
            (
                Text::new(title),
                TextFont {
                    font: ui.font.clone(),
                    font_size: 15.0,
                    ..default()
                },
                TextColor(ACCENT),
                Node {
                    width: Val::Px(160.0),
                    ..default()
                },
            ),
            (
                VolumeDisplay(kind),
                Text::new(""),
                TextFont {
                    font: ui.font.clone(),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(TEXT_BODY),
                Node {
                    flex_grow: 1.0,
                    justify_content: JustifyContent::FlexEnd,
                    ..default()
                },
            ),
            (
                Button,
                VolumeNudge {
                    kind,
                    delta_db: -VOL_STEP_DB,
                },
                Node {
                    min_width: Val::Px(44.0),
                    min_height: Val::Px(40.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.18, 0.20, 0.22, 0.92)),
                BorderColor::all(Color::srgba(0.84, 0.73, 0.42, 0.45)),
                children![(
                    Text::new("−"),
                    TextFont {
                        font: ui.font.clone(),
                        font_size: 22.0,
                        ..default()
                    },
                    TextColor(TEXT_TITLE),
                )],
            ),
            (
                Button,
                VolumeNudge {
                    kind,
                    delta_db: VOL_STEP_DB,
                },
                Node {
                    min_width: Val::Px(44.0),
                    min_height: Val::Px(40.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.18, 0.20, 0.22, 0.92)),
                BorderColor::all(Color::srgba(0.84, 0.73, 0.42, 0.45)),
                children![(
                    Text::new("+"),
                    TextFont {
                        font: ui.font.clone(),
                        font_size: 22.0,
                        ..default()
                    },
                    TextColor(TEXT_TITLE),
                )],
            ),
        ],
    )
}

fn close_settings_on_escape(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
    audio: Res<Audio>,
    sounds: Res<UiAudioAssets>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        audio.play(sounds.close.clone()).with_volume(-12.0);
        next_state.set(AppState::MainMenu);
    }
}

fn handle_settings_buttons(
    mut next_state: ResMut<NextState<AppState>>,
    audio: Res<Audio>,
    sounds: Res<UiAudioAssets>,
    mut balance: ResMut<GameBalance>,
    music: Res<AudioChannel<MusicChannel>>,
    app_state: Res<State<AppState>>,
    back_q: Query<&Interaction, (With<SettingsAction>, Changed<Interaction>)>,
    nudge_q: Query<(&Interaction, &VolumeNudge), (With<Button>, Changed<Interaction>)>,
) {
    for interaction in &back_q {
        if *interaction == Interaction::Pressed {
            audio.play(sounds.click.clone()).with_volume(-10.0);
            next_state.set(AppState::MainMenu);
        }
    }

    for (interaction, nudge) in &nudge_q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let m = &mut balance.music;
        match nudge.kind {
            VolumeKind::MenuMusic => {
                m.menu_volume_db = (m.menu_volume_db + nudge.delta_db).clamp(VOL_DB_MIN, VOL_DB_MAX);
                if *app_state.get() == AppState::Settings {
                    let _ = music.set_volume(m.menu_volume_db);
                }
            }
            VolumeKind::GameplayMusic => {
                m.gameplay_volume_db =
                    (m.gameplay_volume_db + nudge.delta_db).clamp(VOL_DB_MIN, VOL_DB_MAX);
            }
        }
        audio.play(sounds.click.clone()).with_volume(-14.0);
    }
}

fn sync_settings_volume_labels(balance: Res<GameBalance>, mut q: Query<(&VolumeDisplay, &mut Text)>) {
    for (disp, mut text) in &mut q {
        let v = match disp.0 {
            VolumeKind::MenuMusic => balance.music.menu_volume_db,
            VolumeKind::GameplayMusic => balance.music.gameplay_volume_db,
        };
        let s = format!("{v:.1} dB");
        if **text != s {
            **text = s;
        }
    }
}

fn sync_settings_row_hover(
    mut q: Query<(&Interaction, &mut BackgroundColor, &mut BorderColor), With<HoverRow>>,
) {
    for (interaction, mut bg, mut border) in &mut q {
        let hovered = matches!(*interaction, Interaction::Hovered | Interaction::Pressed);
        *bg = if hovered {
            BackgroundColor(ROW_BG_HOVER)
        } else {
            BackgroundColor(ROW_BG)
        };
        *border = BorderColor::all(if hovered {
            ROW_BORDER_HOVER
        } else {
            ROW_BORDER
        });
    }
}

fn sync_back_button_hover(
    ui: Res<UiAssets>,
    audio: Res<Audio>,
    sounds: Res<UiAudioAssets>,
    mut q: Query<(&Interaction, &mut ImageNode, &Children), (With<BackButton>, Changed<Interaction>)>,
    mut label_q: Query<&mut Node, With<BackButtonLabel>>,
) {
    for (interaction, mut image, children) in &mut q {
        let hovered = matches!(*interaction, Interaction::Hovered | Interaction::Pressed);
        image.image = if hovered {
            ui.ui_button_blue.clone()
        } else {
            ui.ui_button_blue_pressed.clone()
        };

        match *interaction {
            Interaction::Hovered => {
                audio.play(sounds.hover.clone()).with_volume(-16.0);
            }
            Interaction::Pressed => {
                audio.play(sounds.click.clone()).with_volume(-10.0);
            }
            _ => {}
        }

        // Nudge label upward on press for tactile feedback.
        for child in children.iter() {
            if let Ok(mut node) = label_q.get_mut(child) {
                node.top = if *interaction == Interaction::Pressed {
                    Val::Px(-15.0)
                } else {
                    Val::Px(0.0)
                };
            }
        }
    }
}

fn cleanup_settings_menu(
    mut commands: Commands,
    roots: Query<Entity, With<SettingsRoot>>,
    cameras: Query<Entity, With<SettingsCamera>>,
    cats: Query<Entity, With<SettingsCat>>,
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

