use bevy::{prelude::*, window::SystemCursorIcon};
use bevy_kira_audio::prelude::{Audio, AudioControl};
use bevy_lunex::prelude::*;
use bevy_vello::prelude::{VelloLottie2d, VelloView};

use crate::{
    asset_loading::AppState,
    hud::{LunexTsButtonHover, LunexUiDisabled},
    ui_assets::UiAssets,
    ui_audio::{
        lunex_ts_pointer_click_sound, lunex_ts_pointer_out, lunex_ts_pointer_over, UiAudioAssets,
    },
};

const PANEL: Color = Color::srgba(0.10, 0.12, 0.14, 0.94);
const PANEL_BORDER: Color = Color::srgb(0.78, 0.62, 0.24);
const ROW_BG: Color = Color::srgba(0.20, 0.22, 0.24, 0.55);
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
        app.init_resource::<AiSettings>()
            .add_message::<SettingsMenuClick>()
            .add_systems(OnEnter(AppState::Settings), setup_settings_menu)
            .add_systems(OnExit(AppState::Settings), cleanup_settings_menu)
            .add_systems(
                Update,
                (process_settings_clicks, close_settings_on_escape)
                    .run_if(in_state(AppState::Settings)),
            )
            .add_systems(
                PostUpdate,
                (sync_settings_volume_labels, sync_settings_buttons, sync_ai_mode_label)
                    .chain()
                    .run_if(in_state(AppState::Settings)),
            );
    }
}

#[derive(Message, Clone, Copy)]
struct SettingsMenuClick(pub SettingsUiAction);

#[derive(Clone, Copy)]
enum SettingsUiAction {
    Back,
    Nudge { kind: VolumeKind, delta_db: f32 },
    ToggleAiDescriptionMode,
}

#[derive(Component)]
struct SettingsRoot;

#[derive(Component)]
struct SettingsCamera;

#[derive(Component)]
struct SettingsCat;

#[derive(Component)]
struct SettingsButtonLabel;

#[derive(Component)]
struct SettingsVolumeValue(VolumeKind);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum VolumeKind {
    MenuMusic,
    GameplayMusic,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AiDescriptionMode {
    Programmatic,
    Llm,
}

impl Default for AiDescriptionMode {
    fn default() -> Self {
        Self::Programmatic
    }
}

#[derive(Resource, Clone, Copy)]
pub struct AiSettings {
    pub description_mode: AiDescriptionMode,
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            description_mode: AiDescriptionMode::Programmatic,
        }
    }
}

#[derive(Component)]
struct AiModeDisplay;

#[derive(Component)]
struct SettingsButton {
    #[allow(dead_code)]
    action: SettingsUiAction,
}

fn setup_settings_menu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    ui: Res<UiAssets>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn((Camera2d, SettingsCamera, UiSourceCamera::<0>, VelloView));
    commands.spawn((
        Name::new("SettingsCat"),
        SettingsCat,
        VelloLottie2d(asset_server.load("loading/loader_cat.json")),
        Transform::from_translation(Vec3::new(440.0, -10.0, 4.0)).with_scale(Vec3::splat(1.45)),
    ));

    let panel_mat = materials.add(PANEL);
    let border_mat = materials.add(PANEL_BORDER);
    let row_mat = materials.add(ROW_BG);
    let font = ui.font_display.clone();
    let mono_font = ui.font_mono.clone();
    let btn_slicer = ui.slicer_button_blue.clone();
    let btn_idle = ui.ui_button_blue_pressed.clone();

    commands
        .spawn((
            Name::new("SettingsRoot"),
            SettingsRoot,
            UiLayoutRoot::new_2d(),
            UiFetchFromCamera::<0>,
        ))
        .with_children(|root| {
            root.spawn((
                Name::new("SettingsPanel"),
                UiLayout::window()
                    .pos((Rl(50.0), Rl(50.0)))
                    .anchor(Anchor::TOP_LEFT)
                    .size((Vw(42.0), Vh(90.0)))
                    .pack(),
                UiDepth::Add(1.0),
            ))
            .with_children(|panel| {
                panel.spawn((
                    UiLayout::window()
                        .pos((Ab(0.0), Ab(0.0)))
                        .anchor(Anchor::TOP_LEFT)
                        .size((Ab(720.0), Ab(720.0)))
                        .pack(),
                    UiMeshPlane2d,
                    MeshMaterial2d(border_mat.clone()),
                    Pickable::IGNORE,
                ));
                panel.spawn((
                    UiLayout::window()
                        .pos((Ab(2.0), Ab(2.0)))
                        .anchor(Anchor::TOP_LEFT)
                        .size((Ab(716.0), Ab(716.0)))
                        .pack(),
                    UiMeshPlane2d,
                    MeshMaterial2d(panel_mat.clone()),
                    Pickable::IGNORE,
                ));

                panel.spawn((
                    UiLayout::window()
                        .pos((Ab(30.0), Ab(26.0)))
                        .anchor(Anchor::TOP_LEFT)
                        .pack(),
                    UiTextSize::from(Ab(34.0)),
                    Text2d::new("Settings"),
                    TextFont {
                        font: font.clone(),
                        font_size: 34.0,
                        ..default()
                    },
                    TextColor(TEXT_TITLE),
                    Pickable::IGNORE,
                ));
                panel.spawn((
                    UiLayout::window()
                        .pos((Ab(30.0), Ab(72.0)))
                        .anchor(Anchor::TOP_LEFT)
                        .size((Ab(620.0), Ab(48.0)))
                        .pack(),
                    UiTextSize::from(Ab(18.0)),
                    Text2d::new("Audio mixes are stored in your balance and applied to music."),
                    TextFont {
                        font: font.clone(),
                        font_size: 18.0,
                        ..default()
                    },
                    TextColor(TEXT_MUTED),
                    Pickable::IGNORE,
                ));

                panel.spawn(section_title_lunex(&font, "Audio", Ab((30.0, 128.0))));
                spawn_volume_row(
                    panel,
                    &font,
                    &mono_font,
                    &btn_slicer,
                    &btn_idle,
                    &row_mat,
                    VolumeKind::MenuMusic,
                    "Menu music",
                    166.0,
                );
                spawn_volume_row(
                    panel,
                    &font,
                    &mono_font,
                    &btn_slicer,
                    &btn_idle,
                    &row_mat,
                    VolumeKind::GameplayMusic,
                    "Gameplay music",
                    248.0,
                );

                panel.spawn(section_title_lunex(&font, "Controls", Ab((30.0, 348.0))));
                spawn_info_row(
                    panel,
                    &font,
                    &row_mat,
                    "Esc",
                    "Back to the main menu.",
                    386.0,
                );
                spawn_info_row(
                    panel,
                    &font,
                    &row_mat,
                    "F5",
                    "Save during a skirmish.",
                    462.0,
                );

                panel.spawn(section_title_lunex(&font, "AI", Ab((30.0, 538.0))));
                spawn_ai_mode_row(
                    panel,
                    &font,
                    &row_mat,
                    &btn_slicer,
                    &btn_idle,
                    576.0,
                );

                spawn_primary_button(
                    panel,
                    &font,
                    &btn_slicer,
                    &btn_idle,
                    "Back",
                    SettingsUiAction::Back,
                    Vec2::new(30.0, 658.0),
                    Vec2::new(220.0, 52.0),
                );
            });
        });
}

fn section_title_lunex(
    font: &Handle<Font>,
    label: &str,
    pos: impl Into<UiValue<Vec2>>,
) -> impl Bundle {
    (
        UiLayout::window().pos(pos).anchor(Anchor::TOP_LEFT).pack(),
        UiTextSize::from(Ab(18.0)),
        Text2d::new(label),
        TextFont {
            font: font.clone(),
            font_size: 18.0,
            ..default()
        },
        TextColor(ACCENT),
        Pickable::IGNORE,
    )
}

fn spawn_info_row(
    parent: &mut ChildSpawnerCommands<'_>,
    font: &Handle<Font>,
    row_mat: &Handle<ColorMaterial>,
    label: &str,
    body: &str,
    top: f32,
) {
    parent
        .spawn((
            UiLayout::window()
                .pos((Ab(30.0), Ab(top)))
                .anchor(Anchor::TOP_LEFT)
                .size((Ab(640.0), Ab(62.0)))
                .pack(),
            UiDepth::Add(2.0),
        ))
        .with_children(|row| {
            row.spawn((
                UiLayout::window()
                    .pos((Ab(0.0), Ab(0.0)))
                    .anchor(Anchor::TOP_LEFT)
                    .size((Ab(640.0), Ab(62.0)))
                    .pack(),
                UiMeshPlane2d,
                MeshMaterial2d(row_mat.clone()),
                Pickable::IGNORE,
            ));
            row.spawn((
                UiLayout::window()
                    .pos((Ab(18.0), Ab(18.0)))
                    .anchor(Anchor::TOP_LEFT)
                    .pack(),
                UiTextSize::from(Ab(16.0)),
                Text2d::new(label),
                TextFont {
                    font: font.clone(),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(ACCENT),
                Pickable::IGNORE,
            ));
            row.spawn((
                UiLayout::window()
                    .pos((Ab(104.0), Ab(18.0)))
                    .anchor(Anchor::TOP_LEFT)
                    .size((Ab(500.0), Ab(30.0)))
                    .pack(),
                UiTextSize::from(Ab(17.0)),
                Text2d::new(body),
                TextFont {
                    font: font.clone(),
                    font_size: 17.0,
                    ..default()
                },
                TextColor(TEXT_BODY),
                Pickable::IGNORE,
            ));
        });
}

fn spawn_volume_row(
    parent: &mut ChildSpawnerCommands<'_>,
    font: &Handle<Font>,
    mono_font: &Handle<Font>,
    btn_slicer: &TextureSlicer,
    btn_idle: &Handle<Image>,
    row_mat: &Handle<ColorMaterial>,
    kind: VolumeKind,
    title: &str,
    top: f32,
) {
    parent
        .spawn((
            UiLayout::window()
                .pos((Ab(30.0), Ab(top)))
                .anchor(Anchor::TOP_LEFT)
                .size((Ab(640.0), Ab(68.0)))
                .pack(),
            UiDepth::Add(2.0),
        ))
        .with_children(|row| {
            row.spawn((
                UiLayout::window()
                    .pos((Ab(0.0), Ab(0.0)))
                    .anchor(Anchor::TOP_LEFT)
                    .size((Ab(640.0), Ab(68.0)))
                    .pack(),
                UiMeshPlane2d,
                MeshMaterial2d(row_mat.clone()),
                Pickable::IGNORE,
            ));
            row.spawn((
                UiLayout::window()
                    .pos((Ab(18.0), Ab(22.0)))
                    .anchor(Anchor::TOP_LEFT)
                    .pack(),
                UiTextSize::from(Ab(16.0)),
                Text2d::new(title),
                TextFont {
                    font: font.clone(),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(ACCENT),
                Pickable::IGNORE,
            ));
            row.spawn((
                SettingsVolumeValue(kind),
                UiLayout::window()
                    .pos((Ab(350.0), Ab(20.0)))
                    .anchor(Anchor::TOP_LEFT)
                    .pack(),
                UiTextSize::from(Ab(17.0)),
                Text2d::new(""),
                TextFont {
                    font: mono_font.clone(),
                    font_size: 17.0,
                    ..default()
                },
                TextColor(TEXT_BODY),
                Pickable::IGNORE,
            ));

            spawn_primary_button(
                row,
                font,
                btn_slicer,
                btn_idle,
                "−",
                SettingsUiAction::Nudge {
                    kind,
                    delta_db: -VOL_STEP_DB,
                },
                Vec2::new(510.0, 10.0),
                Vec2::new(48.0, 46.0),
            );
            spawn_primary_button(
                row,
                font,
                btn_slicer,
                btn_idle,
                "+",
                SettingsUiAction::Nudge {
                    kind,
                    delta_db: VOL_STEP_DB,
                },
                Vec2::new(572.0, 10.0),
                Vec2::new(48.0, 46.0),
            );
        });
}

fn spawn_ai_mode_row(
    parent: &mut ChildSpawnerCommands<'_>,
    font: &Handle<Font>,
    row_mat: &Handle<ColorMaterial>,
    btn_slicer: &TextureSlicer,
    btn_idle: &Handle<Image>,
    top: f32,
) {
    parent
        .spawn((
            UiLayout::window()
                .pos((Ab(30.0), Ab(top)))
                .anchor(Anchor::TOP_LEFT)
                .size((Ab(640.0), Ab(62.0)))
                .pack(),
            UiDepth::Add(2.0),
        ))
        .with_children(|row| {
            row.spawn((
                UiLayout::window()
                    .pos((Ab(0.0), Ab(0.0)))
                    .anchor(Anchor::TOP_LEFT)
                    .size((Ab(640.0), Ab(62.0)))
                    .pack(),
                UiMeshPlane2d,
                MeshMaterial2d(row_mat.clone()),
                Pickable::IGNORE,
            ));
            row.spawn((
                UiLayout::window()
                    .pos((Ab(18.0), Ab(18.0)))
                    .anchor(Anchor::TOP_LEFT)
                    .pack(),
                UiTextSize::from(Ab(16.0)),
                Text2d::new("Description generation"),
                TextFont {
                    font: font.clone(),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(ACCENT),
                Pickable::IGNORE,
            ));
            row.spawn((
                AiModeDisplay,
                UiLayout::window()
                    .pos((Ab(350.0), Ab(18.0)))
                    .anchor(Anchor::TOP_LEFT)
                    .pack(),
                UiTextSize::from(Ab(17.0)),
                Text2d::new(""),
                TextFont {
                    font: font.clone(),
                    font_size: 17.0,
                    ..default()
                },
                TextColor(TEXT_BODY),
                Pickable::IGNORE,
            ));

            spawn_primary_button(
                row,
                font,
                btn_slicer,
                btn_idle,
                "Toggle",
                SettingsUiAction::ToggleAiDescriptionMode,
                Vec2::new(510.0, 10.0),
                Vec2::new(110.0, 46.0),
            );
        });
}

fn spawn_primary_button(
    parent: &mut ChildSpawnerCommands<'_>,
    font: &Handle<Font>,
    btn_slicer: &TextureSlicer,
    btn_idle: &Handle<Image>,
    label: &str,
    action: SettingsUiAction,
    pos: Vec2,
    size: Vec2,
) {
    parent
        .spawn((
            SettingsButton { action },
            LunexTsButtonHover::default(),
            LunexUiDisabled(false),
            UiLayout::window()
                .pos((Ab(pos.x), Ab(pos.y)))
                .anchor(Anchor::TOP_LEFT)
                .size((Ab(size.x), Ab(size.y)))
                .pack(),
            UiDepth::Add(4.0),
            Sprite {
                image: btn_idle.clone(),
                custom_size: Some(size),
                image_mode: SpriteImageMode::Sliced(btn_slicer.clone()),
                ..default()
            },
            OnHoverSetCursor::new(SystemCursorIcon::Pointer),
        ))
        .with_children(|b| {
            b.spawn((
                SettingsButtonLabel,
                UiLayout::window()
                    .pos(Rl(50.0))
                    .anchor(Anchor::CENTER)
                    .pack(),
                UiTextSize::from(Rh(60.0)),
                Text2d::new(label),
                TextFont {
                    font: font.clone(),
                    font_size: if size.x <= 52.0 { 26.0 } else { 22.0 },
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.92, 0.84)),
                Pickable::IGNORE,
            ));
        })
        .observe(
            move |_: On<Pointer<Click>>, mut w: MessageWriter<SettingsMenuClick>| {
                w.write(SettingsMenuClick(action));
            },
        )
        .observe(lunex_ts_pointer_over)
        .observe(lunex_ts_pointer_out)
        .observe(lunex_ts_pointer_click_sound);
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

fn process_settings_clicks(
    mut clicks: MessageReader<SettingsMenuClick>,
    mut next_state: ResMut<NextState<AppState>>,
    audio: Res<Audio>,
    sounds: Res<UiAudioAssets>,
    mut balance: ResMut<game_types::GameBalance>,
    mut ai_settings: ResMut<AiSettings>,
) {
    for SettingsMenuClick(action) in clicks.read() {
        match *action {
            SettingsUiAction::Back => {
                next_state.set(AppState::MainMenu);
            }
            SettingsUiAction::Nudge { kind, delta_db } => {
                let music = &mut balance.music;
                match kind {
                    VolumeKind::MenuMusic => {
                        music.menu_volume_db =
                            (music.menu_volume_db + delta_db).clamp(VOL_DB_MIN, VOL_DB_MAX);
                    }
                    VolumeKind::GameplayMusic => {
                        music.gameplay_volume_db =
                            (music.gameplay_volume_db + delta_db).clamp(VOL_DB_MIN, VOL_DB_MAX);
                    }
                }
                audio.play(sounds.click.clone()).with_volume(-14.0);
            }
            SettingsUiAction::ToggleAiDescriptionMode => {
                ai_settings.description_mode = match ai_settings.description_mode {
                    AiDescriptionMode::Programmatic => AiDescriptionMode::Llm,
                    AiDescriptionMode::Llm => AiDescriptionMode::Programmatic,
                };
                audio.play(sounds.click.clone()).with_volume(-14.0);
            }
        }
    }
}

fn sync_settings_volume_labels(
    balance: Res<game_types::GameBalance>,
    mut q: Query<(&SettingsVolumeValue, &mut Text2d)>,
) {
    for (disp, mut text) in &mut q {
        let value = match disp.0 {
            VolumeKind::MenuMusic => balance.music.menu_volume_db,
            VolumeKind::GameplayMusic => balance.music.gameplay_volume_db,
        };
        *text = Text2d::new(format!("{value:.1} dB"));
    }
}

fn sync_settings_buttons(
    ui: Res<UiAssets>,
    mut buttons: Query<
        (&LunexTsButtonHover, &LunexUiDisabled, &mut Sprite),
        With<SettingsButton>,
    >,
) {
    for (hover, disabled, mut sprite) in &mut buttons {
        sprite.image = if disabled.0 {
            ui.ui_button_blue_pressed.clone()
        } else if hover.0 {
            ui.ui_button_blue.clone()
        } else {
            ui.ui_button_blue_pressed.clone()
        };
    }
}

fn sync_ai_mode_label(
    ai_settings: Res<AiSettings>,
    mut q: Query<&mut Text2d, With<AiModeDisplay>>,
) {
    for mut text in &mut q {
        let mode_text = match ai_settings.description_mode {
            AiDescriptionMode::Programmatic => "Programmatic",
            AiDescriptionMode::Llm => "LLM",
        };
        *text = Text2d::new(mode_text);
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
