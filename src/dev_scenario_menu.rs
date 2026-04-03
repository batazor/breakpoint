//! Экран выбора dev-сценария (главное меню → Dev mode).

use bevy::{prelude::*, window::PrimaryWindow, window::SystemCursorIcon};
use bevy_kira_audio::prelude::{Audio, AudioControl};
use bevy_lunex::prelude::*;
use bevy_vello::prelude::{VelloLottie2d, VelloView};

use crate::{
    asset_loading::AppState,
    factions::PlayerId,
    hud::{LunexTsButtonHover, LunexUiDisabled},
    resources::{Player, Stockpile},
    save_game::{PendingSavePayload, PlayingFromSave},
    start_menu::StartMenuState,
    ui_assets::UiAssets,
    ui_audio::{
        lunex_ts_pointer_click_sound, lunex_ts_pointer_out, lunex_ts_pointer_over, UiAudioAssets,
    },
};

const PANEL: Color = Color::srgba(0.10, 0.12, 0.14, 0.94);
const PANEL_BORDER: Color = Color::srgb(0.78, 0.62, 0.24);
const TEXT_TITLE: Color = Color::srgb(0.96, 0.91, 0.77);
const TEXT_BODY: Color = Color::srgb(0.83, 0.78, 0.67);
const TEXT_MUTED: Color = Color::srgb(0.61, 0.59, 0.53);
const ACCENT: Color = Color::srgb(0.36, 0.74, 0.58);

/// Высота блока описания над кнопкой (текст не должен наезжать на кнопку).
const BLURB_BLOCK_H: f32 = 44.0;
/// Зазор между низом описания и верхом кнопки.
const BLURB_TO_BUTTON_GAP: f32 = 12.0;
/// Между группами «описание + кнопка».
const SECTION_VERTICAL_GAP: f32 = 14.0;

const DEV_SCENARIO_CAT_RIGHT_INSET: f32 = 200.0;
const DEV_SCENARIO_CAT_TOP_FROM_CENTER: f32 = 140.0;

/// Активный dev-сценарий после старта матча (`None` — обычная игра).
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ActiveDevScenario(pub Option<DevScenarioKind>);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DevScenarioKind {
    /// Отладка тайлмапа и текстур (цель — компактная карта).
    Textures,
    /// Лук, динамит и прочая боевая физика.
    Combat,
    /// Строительство со щедрым стартовым складом.
    Build,
}

impl DevScenarioKind {
    fn label(self) -> &'static str {
        match self {
            DevScenarioKind::Textures => "Textures",
            DevScenarioKind::Combat => "Combat / physics",
            DevScenarioKind::Build => "Build (rich start)",
        }
    }

    fn blurb(self) -> &'static str {
        match self {
            DevScenarioKind::Textures => {
                "Тайлмап и генерация мира: без стартовых NPC и без других фракций."
            }
            DevScenarioKind::Combat => "Bow, TNT, projectiles — isolate combat systems.",
            DevScenarioKind::Build => "High stockpiles for the local player to place buildings.",
        }
    }
}

pub struct DevScenarioMenuPlugin;

impl Plugin for DevScenarioMenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<DevScenarioMenuClick>()
            .add_systems(OnEnter(AppState::DevScenarioMenu), setup_dev_scenario_menu)
            .add_systems(OnExit(AppState::DevScenarioMenu), cleanup_dev_scenario_menu)
            .add_systems(
                Update,
                (
                    process_dev_scenario_clicks,
                    close_dev_scenario_on_escape,
                    sync_dev_scenario_cat_layout,
                )
                    .run_if(in_state(AppState::DevScenarioMenu)),
            );
    }
}

#[derive(Message, Clone, Copy)]
struct DevScenarioMenuClick(pub DevScenarioMenuAction);

#[derive(Clone, Copy)]
enum DevScenarioMenuAction {
    Back,
    Pick(DevScenarioKind),
    UiKit,
}

#[derive(Component)]
struct DevScenarioMenuRoot;

#[derive(Component)]
struct DevScenarioMenuCamera;

#[derive(Component)]
struct DevScenarioMenuCat;

fn setup_dev_scenario_menu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    ui: Res<UiAssets>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn((Camera2d, DevScenarioMenuCamera, UiSourceCamera::<0>, VelloView));
    commands.spawn((
        Name::new("DevScenarioMenuCat"),
        DevScenarioMenuCat,
        VelloLottie2d(asset_server.load("loading/loader_cat.json")),
        Transform::from_translation(Vec3::new(0.0, 0.0, 10.0)).with_scale(Vec3::splat(1.28)),
    ));

    let panel_mat = materials.add(PANEL);
    let border_mat = materials.add(PANEL_BORDER);
    let font = ui.font_display.clone();
    let btn_slicer = ui.slicer_button_blue.clone();
    let btn_idle = ui.ui_button_blue_pressed.clone();
    let accent_border = materials.add(ACCENT);

    commands
        .spawn((
            Name::new("DevScenarioMenuRoot"),
            DevScenarioMenuRoot,
            UiLayoutRoot::new_2d(),
            UiFetchFromCamera::<0>,
        ))
        .with_children(|root| {
            root.spawn((
                Name::new("DevScenarioPanelHost"),
                UiLayout::window()
                    .pos((Rl(50.0), Rl(50.0)))
                    .anchor(Anchor::CENTER)
                    .size((Vw(46.0), Vh(78.0)))
                    .pack(),
                UiDepth::Add(0.0),
            ))
            .with_children(|panel| {
                panel.spawn((
                    Name::new("DevScenarioPanelBorder"),
                    UiLayout::window()
                        .pos((Ab(0.0), Ab(0.0)))
                        .anchor(Anchor::TOP_LEFT)
                        .size((Rl(100.0), Rl(100.0)))
                        .pack(),
                    UiMeshPlane2d,
                    MeshMaterial2d(border_mat.clone()),
                    UiDepth::Add(0.0),
                ));
                panel.spawn((
                    Name::new("DevScenarioPanel"),
                    UiLayout::window()
                        .pos((Ab(2.0), Ab(2.0)))
                        .anchor(Anchor::TOP_LEFT)
                        .size((Rl(100.0), Rl(100.0)))
                        .pack(),
                    UiMeshPlane2d,
                    MeshMaterial2d(panel_mat),
                    UiDepth::Add(1.0),
                ));

                let pad_x = 22.0_f32;
                let title_y = 18.0_f32;
                panel.spawn((
                    UiLayout::window()
                        .pos((Ab(pad_x), Ab(title_y)))
                        .anchor(Anchor::TOP_LEFT)
                        .size((Ab(200.0), Ab(36.0)))
                        .pack(),
                    UiMeshPlane2d,
                    MeshMaterial2d(accent_border),
                    UiDepth::Add(4.0),
                ));

                panel.spawn((
                    UiLayout::window()
                        .pos((Ab(pad_x + 10.0), Ab(title_y + 6.0)))
                        .anchor(Anchor::TOP_LEFT)
                        .pack(),
                    UiTextSize::from(Ab(26.0)),
                    Text2d::new("Dev scenarios"),
                    TextFont {
                        font: font.clone(),
                        font_size: 26.0,
                        ..default()
                    },
                    TextColor(TEXT_TITLE),
                    UiDepth::Add(5.0),
                    Pickable::IGNORE,
                ));

                let subtitle_y = title_y + 44.0;
                panel.spawn((
                    UiLayout::window()
                        .pos((Ab(pad_x), Ab(subtitle_y)))
                        .anchor(Anchor::TOP_LEFT)
                        .size((Ab(640.0), Ab(46.0)))
                        .pack(),
                    UiTextSize::from(Ab(15.0)),
                    Text2d::new("Quick starts for debugging. Full map-size presets will plug in here."),
                    TextFont {
                        font: font.clone(),
                        font_size: 15.0,
                        ..default()
                    },
                    TextColor(TEXT_MUTED),
                    UiDepth::Add(4.0),
                    Pickable::IGNORE,
                ));

                let btn_w = 520.0_f32;
                let btn_h = 52.0_f32;
                let left = pad_x;
                let mut y = subtitle_y + 50.0_f32;
                let row_step = BLURB_BLOCK_H + BLURB_TO_BUTTON_GAP + btn_h + SECTION_VERTICAL_GAP;

                spawn_ui_kit_row(
                    panel,
                    &font,
                    &btn_slicer,
                    &btn_idle,
                    left,
                    y,
                    btn_w,
                    btn_h,
                );
                y += row_step;

                for kind in [
                    DevScenarioKind::Textures,
                    DevScenarioKind::Combat,
                    DevScenarioKind::Build,
                ] {
                    spawn_scenario_row(
                        panel,
                        &font,
                        &btn_slicer,
                        &btn_idle,
                        left,
                        y,
                        btn_w,
                        btn_h,
                        kind,
                    );
                    y += row_step;
                }

                panel.spawn((
                    Name::new("DevScenarioBack"),
                    LunexTsButtonHover::default(),
                    LunexUiDisabled(false),
                    UiLayout::window()
                        .pos((Ab(left), Ab(y + 6.0)))
                        .anchor(Anchor::TOP_LEFT)
                        .size((Ab(200.0), Ab(48.0)))
                        .pack(),
                    UiDepth::Add(4.0),
                    Sprite {
                        image: btn_idle.clone(),
                        custom_size: Some(Vec2::new(200.0, 48.0)),
                        image_mode: SpriteImageMode::Sliced(btn_slicer.clone()),
                        ..default()
                    },
                    OnHoverSetCursor::new(SystemCursorIcon::Pointer),
                ))
                .with_children(|b| {
                    b.spawn((
                        UiLayout::window()
                            .pos(Rl(50.0))
                            .anchor(Anchor::CENTER)
                            .pack(),
                        UiTextSize::from(Rh(58.0)),
                        Text2d::new("Back"),
                        TextFont {
                            font: font.clone(),
                            font_size: 22.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.95, 0.92, 0.84)),
                        Pickable::IGNORE,
                    ));
                })
                .observe(
                    |_: On<Pointer<Click>>, mut w: MessageWriter<DevScenarioMenuClick>| {
                        w.write(DevScenarioMenuClick(DevScenarioMenuAction::Back));
                    },
                )
                .observe(lunex_ts_pointer_over)
                .observe(lunex_ts_pointer_out)
                .observe(lunex_ts_pointer_click_sound);
            });
        });
}

fn sync_dev_scenario_cat_layout(
    window: Query<&Window, With<PrimaryWindow>>,
    mut cat: Query<&mut Transform, With<DevScenarioMenuCat>>,
) {
    let Ok(window) = window.single() else {
        return;
    };
    let half_w = window.width() * 0.5;
    let half_h = window.height() * 0.5;
    let x = half_w - DEV_SCENARIO_CAT_RIGHT_INSET;
    let y = half_h - DEV_SCENARIO_CAT_TOP_FROM_CENTER;
    for mut tf in &mut cat {
        tf.translation.x = x;
        tf.translation.y = y;
        tf.translation.z = 10.0;
    }
}

fn spawn_ui_kit_row(
    root: &mut ChildSpawnerCommands<'_>,
    font: &Handle<Font>,
    btn_slicer: &bevy::sprite::TextureSlicer,
    btn_idle: &Handle<Image>,
    left: f32,
    top: f32,
    btn_w: f32,
    btn_h: f32,
) {
    root.spawn((
        UiLayout::window()
            .pos((Ab(left), Ab(top)))
            .anchor(Anchor::TOP_LEFT)
            .size((Ab(btn_w), Ab(BLURB_BLOCK_H)))
            .pack(),
        UiTextSize::from(Ab(14.0)),
        Text2d::new("HUD: resources column, actor panel, Tiny Swords buttons, ribbons."),
        TextFont {
            font: font.clone(),
            font_size: 14.0,
            ..default()
        },
        TextColor(TEXT_BODY),
        UiDepth::Add(4.0),
        Pickable::IGNORE,
    ));

    root.spawn((
        Name::new("DevScenarioUiKit"),
        LunexTsButtonHover::default(),
        LunexUiDisabled(false),
        UiLayout::window()
            .pos((Ab(left), Ab(top + BLURB_BLOCK_H + BLURB_TO_BUTTON_GAP)))
            .anchor(Anchor::TOP_LEFT)
            .size((Ab(btn_w), Ab(btn_h)))
            .pack(),
        UiDepth::Add(4.0),
        Sprite {
            image: btn_idle.clone(),
            custom_size: Some(Vec2::new(btn_w, btn_h)),
            image_mode: SpriteImageMode::Sliced(btn_slicer.clone()),
            ..default()
        },
        OnHoverSetCursor::new(SystemCursorIcon::Pointer),
    ))
    .with_children(|b| {
        b.spawn((
            UiLayout::window()
                .pos(Rl(50.0))
                .anchor(Anchor::CENTER)
                .pack(),
            UiTextSize::from(Rh(58.0)),
            Text2d::new("UI kit (HUD)"),
            TextFont {
                font: font.clone(),
                font_size: 20.0,
                ..default()
            },
            TextColor(Color::srgb(0.95, 0.92, 0.84)),
            Pickable::IGNORE,
        ));
    })
    .observe(
        |_: On<Pointer<Click>>, mut w: MessageWriter<DevScenarioMenuClick>| {
            w.write(DevScenarioMenuClick(DevScenarioMenuAction::UiKit));
        },
    )
    .observe(lunex_ts_pointer_over)
    .observe(lunex_ts_pointer_out)
    .observe(lunex_ts_pointer_click_sound);
}

fn spawn_scenario_row(
    root: &mut ChildSpawnerCommands<'_>,
    font: &Handle<Font>,
    btn_slicer: &bevy::sprite::TextureSlicer,
    btn_idle: &Handle<Image>,
    left: f32,
    top: f32,
    btn_w: f32,
    btn_h: f32,
    kind: DevScenarioKind,
) {
    root.spawn((
        UiLayout::window()
            .pos((Ab(left), Ab(top)))
            .anchor(Anchor::TOP_LEFT)
            .size((Ab(btn_w), Ab(BLURB_BLOCK_H)))
            .pack(),
        UiTextSize::from(Ab(14.0)),
        Text2d::new(kind.blurb()),
        TextFont {
            font: font.clone(),
            font_size: 14.0,
            ..default()
        },
        TextColor(TEXT_BODY),
        UiDepth::Add(4.0),
        Pickable::IGNORE,
    ));

    root.spawn((
        Name::new(format!("DevScenario{}", kind.label())),
        LunexTsButtonHover::default(),
        LunexUiDisabled(false),
        UiLayout::window()
            .pos((Ab(left), Ab(top + BLURB_BLOCK_H + BLURB_TO_BUTTON_GAP)))
            .anchor(Anchor::TOP_LEFT)
            .size((Ab(btn_w), Ab(btn_h)))
            .pack(),
        UiDepth::Add(4.0),
        Sprite {
            image: btn_idle.clone(),
            custom_size: Some(Vec2::new(btn_w, btn_h)),
            image_mode: SpriteImageMode::Sliced(btn_slicer.clone()),
            ..default()
        },
        OnHoverSetCursor::new(SystemCursorIcon::Pointer),
    ))
    .with_children(|b| {
        b.spawn((
            UiLayout::window()
                .pos(Rl(50.0))
                .anchor(Anchor::CENTER)
                .pack(),
            UiTextSize::from(Rh(58.0)),
            Text2d::new(kind.label()),
            TextFont {
                font: font.clone(),
                font_size: 20.0,
                ..default()
            },
            TextColor(Color::srgb(0.95, 0.92, 0.84)),
            Pickable::IGNORE,
        ));
    })
    .observe(
        move |_: On<Pointer<Click>>, mut w: MessageWriter<DevScenarioMenuClick>| {
            w.write(DevScenarioMenuClick(DevScenarioMenuAction::Pick(kind)));
        },
    )
    .observe(lunex_ts_pointer_over)
    .observe(lunex_ts_pointer_out)
    .observe(lunex_ts_pointer_click_sound);
}

fn close_dev_scenario_on_escape(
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

fn process_dev_scenario_clicks(
    mut commands: Commands,
    mut clicks: MessageReader<DevScenarioMenuClick>,
    mut next_state: ResMut<NextState<AppState>>,
    mut menu: ResMut<StartMenuState>,
) {
    for DevScenarioMenuClick(action) in clicks.read() {
        match *action {
            DevScenarioMenuAction::Back => {
                next_state.set(AppState::MainMenu);
            }
            DevScenarioMenuAction::Pick(kind) => {
                menu.open_diplomacy_on_start = false;
                menu.selected_player = PlayerId(0);
                commands.insert_resource(ActiveDevScenario(Some(kind)));
                commands.insert_resource(PendingSavePayload(None));
                commands.insert_resource(PlayingFromSave(false));
                next_state.set(AppState::Playing);
            }
            DevScenarioMenuAction::UiKit => {
                next_state.set(AppState::UiKitTest);
            }
        }
    }
}

/// После [`crate::match_setup::setup_players`] и загрузки сейва: бонусы для dev-сценариев.
pub fn apply_dev_scenario_start_bonuses(
    from_save: Res<PlayingFromSave>,
    scenario: Res<ActiveDevScenario>,
    mut q: Query<(&PlayerId, &mut Stockpile), With<Player>>,
) {
    if from_save.0 {
        return;
    }
    let Some(kind) = scenario.0 else {
        return;
    };
    if kind != DevScenarioKind::Build {
        return;
    }
    for (pid, mut stock) in &mut q {
        if pid.0 == 0 {
            stock.food = stock.food.saturating_add(900);
            stock.wood = stock.wood.saturating_add(900);
            stock.stone = stock.stone.saturating_add(900);
            stock.gold = stock.gold.saturating_add(500);
        }
    }
}

fn cleanup_dev_scenario_menu(
    mut commands: Commands,
    roots: Query<Entity, With<DevScenarioMenuRoot>>,
    cameras: Query<Entity, With<DevScenarioMenuCamera>>,
    cats: Query<Entity, With<DevScenarioMenuCat>>,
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
