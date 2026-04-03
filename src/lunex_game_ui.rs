use bevy::prelude::*;
use bevy::window::SystemCursorIcon;
use bevy_lunex::prelude::*;

use crate::asset_loading::AppState;
use crate::buildings::{
    Building, BuildingLevel, castle_storage_capacity, highest_castle_level_for_owner,
};
use crate::hud::{
    DevOpenResourceEdit, DeveloperMode, FactionPanelRoot, GamePaused, GameTopbarState,
    HUD_FOOD_ICON_SIZE, HUD_TEXT_STONE_BUTTON, HudResourceKind, HudResourcesRoot, LocalPlayerId,
    LunexTsButtonHover, LunexTsSpeedPreset, LunexUiDisabled, TopbarDevModeText,
};
use crate::map::TileMap;
use crate::map_procgen::MapGenConfig;
use crate::match_setup::MatchSetup;
use crate::quests::QuestJournal;
use crate::resources::{Player, PlayerId, Stockpile};
use crate::save_game::{SaveCaptureQueries, capture_save_snapshot, write_save_to_default_path};
use crate::start_menu::StartMenuState;
use crate::time_of_day::{GameClock, GameSpeedPreset};
use crate::ui_assets::{ui_type, UiAssets};
use crate::ui_audio::{
    lunex_ts_pointer_click_sound, lunex_ts_pointer_out, lunex_ts_pointer_over,
};

#[derive(Message, Default, Clone, Copy)]
pub struct RequestSaveGame;

/// Пока идёт запись сейва — блокируем повторные нажатия «Save».
#[derive(Resource, Default)]
pub struct SaveGameInProgress(pub bool);

#[derive(Component)]
struct LunexTopbarRoot;

#[derive(Component)]
pub(crate) struct TopbarTimeText;

#[derive(Component)]
pub(crate) struct TopbarFoodValue;

#[derive(Component)]
pub(crate) struct TopbarWoodValue;

#[derive(Component)]
pub(crate) struct TopbarStoneValue;

#[derive(Component)]
pub(crate) struct TopbarGoldValue;

#[derive(Component)]
pub(crate) struct SettingsPanel;

#[derive(Component)]
pub(crate) struct TopbarSaveGameButton;

#[derive(Component)]
pub(crate) struct PauseOverlayRoot;

#[derive(Component)]
pub(crate) struct TopbarResourceFlash {
    remaining: f32,
    base: Color,
}

#[derive(Default)]
pub(crate) struct TopbarResourcePrev {
    ready: bool,
    food: u32,
    wood: u32,
    stone: u32,
    gold: u32,
}

/// Horizontal spacing between resource icon columns (icon + gap + number).
const TOPBAR_RES_SLOT_STEP: f32 = 118.0;
/// Отступ слева в px (на широких экранах не «плывём» — фиксированные зоны).
const TOPBAR_RES_LEFT: f32 = 14.0;
/// Правый блок: Dev mode + скорость + фракция + меню, закреплён от правого края.
const TOPBAR_RIGHT_ZONE_WIDTH: f32 = 698.0;
const TOPBAR_RIGHT_MARGIN: f32 = 12.0;
const TOPBAR_SPEED_GAP: f32 = 8.0;
const TOPBAR_CLUSTER_GAP: f32 = 14.0;
const TOPBAR_RES_SWING_THRESHOLD: u32 = 22;

fn spawn_topbar_resource_slot<M: Component>(
    bar: &mut ChildSpawnerCommands<'_>,
    x: f32,
    cy: f32,
    icon: Handle<Image>,
    icon_sz: f32,
    res_font: &Handle<Font>,
    marker: M,
    kind: HudResourceKind,
) {
    let text_x_off = icon_sz + 8.0;
    bar.spawn((
        UiLayout::window()
            .pos((Ab(x), Ab(cy)))
            .anchor(Anchor::CENTER_LEFT)
            .size((Ab(icon_sz), Ab(icon_sz)))
            .pack(),
        UiDepth::Add(7.0),
        Sprite {
            image: icon,
            custom_size: Some(Vec2::splat(icon_sz)),
            ..default()
        },
        Pickable::default(),
        OnHoverSetCursor::new(SystemCursorIcon::Pointer),
    ))
    .observe({
        let k = kind;
        move |_: On<Pointer<Click>>, mut w: MessageWriter<DevOpenResourceEdit>| {
            w.write(DevOpenResourceEdit(k));
        }
    });
    bar.spawn((
        UiLayout::window()
            .pos((Ab(x + text_x_off), Ab(cy)))
            .anchor(Anchor::CENTER_LEFT)
            .pack(),
        UiTextSize::from(Ab(ui_type::STAT_PX)),
        Text2d::new("0"),
        TextFont {
            font: res_font.clone(),
            font_size: ui_type::STAT_PX,
            ..default()
        },
        TextColor(HUD_TEXT_STONE_BUTTON),
        marker,
        UiDepth::Add(7.0),
        Pickable::default(),
        OnHoverSetCursor::new(SystemCursorIcon::Pointer),
    ))
    .observe({
        let k = kind;
        move |_: On<Pointer<Click>>, mut w: MessageWriter<DevOpenResourceEdit>| {
            w.write(DevOpenResourceEdit(k));
        }
    });
}

pub fn setup_lunex_game_ui(
    mut commands: Commands,
    mut materials: ResMut<Assets<ColorMaterial>>,
    ui_assets: Res<UiAssets>,
    dev_mode: Res<DeveloperMode>,
    camera_q: Query<Entity, With<UiSourceCamera<0>>>,
    window: Query<&Window, With<bevy::window::PrimaryWindow>>,
) {
    let Ok(camera) = camera_q.single() else {
        return;
    };
    let Ok(window) = window.single() else {
        return;
    };

    let topbar_height = 110.0_f32;
    let topbar_center_y = topbar_height * 0.5;
    let speed_button_size = Vec2::new(70.0, 50.0);
    let action_button_height = 50.0_f32;

    let food_icon = ui_assets.hud_meat.clone();
    let wood_icon = ui_assets.hud_wood.clone();
    let stone_icon = ui_assets.hud_stone.clone();
    let gold_icon = ui_assets.hud_gold.clone();
    let res_font = ui_assets.font_mono.clone();

    // HUD must be a child of the game camera; otherwise the tree stays at world origin while the
    // camera follows the map, and the bar appears in the middle of the screen (see bevy_lunex docs).
    let viewport_width = window.resolution.width();
    let viewport_height = window.resolution.height();

    commands.entity(camera).with_children(|parent| {
        parent
            .spawn((
                Name::new("LunexRoot"),
                LunexTopbarRoot,
                UiLayoutRoot::new_2d(),
                UiFetchFromCamera::<0>,
                UiLayout::window()
                    .size((Ab(viewport_width), Ab(viewport_height)))
                    .pack(),
            ))
            .with_children(|ui| {
                // Topbar background
                ui.spawn((
                    Name::new("TopbarBg"),
                    UiLayout::window()
                        .pos((Ab(0.0), Ab(0.0)))
                        .anchor(Anchor::TOP_LEFT)
                        .size((Rl(100.0), Ab(topbar_height)))
                        .pack(),
                    UiMeshPlane2d,
                    UiDepth::Add(5.0),
                    MeshMaterial2d(materials.add(Color::srgba(0.05, 0.06, 0.08, 0.90))),
                ))
                .with_children(|bar| {
                    let font = ui_assets.font_display.clone();
                    let mono_font = ui_assets.font_mono.clone();
                    let btn_slicer = ui_assets.slicer_button_blue.clone();
                    let btn_idle = ui_assets.ui_button_blue_pressed.clone();
                    let dev_mode_label = if dev_mode.0 {
                        "Dev Mode: On"
                    } else {
                        "Dev Mode: Off"
                    };

                    // Left: resources (same icons as left HUD ribbon — `hud/setup.rs`)
                    let icon_sz = HUD_FOOD_ICON_SIZE;
                    spawn_topbar_resource_slot(
                        bar,
                        TOPBAR_RES_LEFT + 0.0 * TOPBAR_RES_SLOT_STEP,
                        topbar_center_y,
                        food_icon,
                        icon_sz,
                        &res_font,
                        TopbarFoodValue,
                        HudResourceKind::Food,
                    );
                    spawn_topbar_resource_slot(
                        bar,
                        TOPBAR_RES_LEFT + 1.0 * TOPBAR_RES_SLOT_STEP,
                        topbar_center_y,
                        wood_icon,
                        icon_sz,
                        &res_font,
                        TopbarWoodValue,
                        HudResourceKind::Wood,
                    );
                    spawn_topbar_resource_slot(
                        bar,
                        TOPBAR_RES_LEFT + 2.0 * TOPBAR_RES_SLOT_STEP,
                        topbar_center_y,
                        stone_icon,
                        icon_sz,
                        &res_font,
                        TopbarStoneValue,
                        HudResourceKind::Stone,
                    );
                    spawn_topbar_resource_slot(
                        bar,
                        TOPBAR_RES_LEFT + 3.0 * TOPBAR_RES_SLOT_STEP,
                        topbar_center_y,
                        gold_icon,
                        icon_sz,
                        &res_font,
                        TopbarGoldValue,
                        HudResourceKind::Gold,
                    );

                    // Center: time (моноширинный «таймер»)
                    bar.spawn((
                        Name::new("TopbarTime"),
                        UiLayout::window()
                            .pos((Rl(50.0), Ab(topbar_center_y)))
                            .anchor(Anchor::CENTER)
                            .pack(),
                        UiTextSize::from(Ab(ui_type::TIME_PX + 2.0)),
                        Text2d::new("Day 1  06:00"),
                        TextFont {
                            font: mono_font.clone(),
                            font_size: ui_type::TIME_PX,
                            ..default()
                        },
                        TextColor(HUD_TEXT_STONE_BUTTON),
                        TopbarTimeText,
                        UiDepth::Add(7.0),
                        OnHoverSetCursor::new(SystemCursorIcon::Default),
                    ));

                    // Правый блок: скорость + Faction + Settings (якорь от правого края, без «плывущих» Rl).
                    bar.spawn((
                        Name::new("TopbarRightCluster"),
                        UiLayout::window()
                            .pos((Rl(100.0), Ab(0.0)))
                            .anchor(Anchor::TOP_RIGHT)
                            .size((
                                Ab(TOPBAR_RIGHT_ZONE_WIDTH + TOPBAR_RIGHT_MARGIN),
                                Ab(topbar_height),
                            ))
                            .pack(),
                        UiDepth::Add(8.0),
                        Pickable::IGNORE,
                    ))
                    .with_children(|right| {
                        let presets = [
                            (GameSpeedPreset::Normal, "1×"),
                            (GameSpeedPreset::Fast, "2×"),
                            (GameSpeedPreset::VeryFast, "4×"),
                        ];
                        let mut x = TOPBAR_RIGHT_MARGIN;
                        let dev_idle = btn_idle.clone();
                        right
                            .spawn((
                                Name::new("TopbarDevModeButton"),
                                LunexTsButtonHover::default(),
                                UiLayout::window()
                                    .pos((Ab(x), Ab(topbar_center_y)))
                                    .anchor(Anchor::CENTER_LEFT)
                                    .size((Ab(136.0), Ab(action_button_height)))
                                    .pack(),
                                UiDepth::Add(1.0),
                                Sprite {
                                    image: dev_idle,
                                    custom_size: Some(Vec2::new(136.0, action_button_height)),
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
                                    UiTextSize::from(Rh(64.0)),
                                    Text2d::new(dev_mode_label),
                                    TextFont {
                                        font: font.clone(),
                                        font_size: ui_type::DISPLAY_PX,
                                        ..default()
                                    },
                                    UiColor::new(vec![(
                                        UiBase::id(),
                                        Color::srgb(0.93, 0.88, 0.78),
                                    )]),
                                    TopbarDevModeText,
                                    Pickable::IGNORE,
                                ));
                            })
                            .observe(lunex_ts_pointer_over)
                            .observe(lunex_ts_pointer_out)
                            .observe(lunex_ts_pointer_click_sound)
                            .observe(|_: On<Pointer<Click>>, mut dm: ResMut<DeveloperMode>| {
                                dm.0 = !dm.0;
                            });
                        x += 136.0 + TOPBAR_CLUSTER_GAP;
                        for (preset, label) in presets {
                            let idle_img = btn_idle.clone();
                            let p = preset;
                            right
                                .spawn((
                                    Name::new(format!("TopbarSpeed{label}")),
                                    LunexTsButtonHover::default(),
                                    LunexTsSpeedPreset(preset),
                                    UiLayout::window()
                                        .pos((Ab(x), Ab(topbar_center_y)))
                                        .anchor(Anchor::CENTER_LEFT)
                                        .size((Ab(speed_button_size.x), Ab(speed_button_size.y)))
                                        .pack(),
                                    UiDepth::Add(1.0),
                                    Sprite {
                                        image: idle_img,
                                        custom_size: Some(speed_button_size),
                                        image_mode: SpriteImageMode::Sliced(btn_slicer.clone()),
                                        ..default()
                                    },
                                    OnHoverSetCursor::new(SystemCursorIcon::Pointer),
                                ))
                                .with_children(|slot| {
                                    slot.spawn((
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
                                        UiColor::new(vec![(
                                            UiBase::id(),
                                            Color::srgb(0.93, 0.88, 0.78),
                                        )]),
                                        Pickable::IGNORE,
                                    ));
                                })
                                .observe(lunex_ts_pointer_over)
                                .observe(lunex_ts_pointer_out)
                                .observe(lunex_ts_pointer_click_sound)
                                .observe(
                                    move |_: On<Pointer<Click>>, mut speed: ResMut<GameSpeedPreset>| {
                                        *speed = p;
                                    },
                                );
                            x += speed_button_size.x + TOPBAR_SPEED_GAP;
                        }

                        x += TOPBAR_CLUSTER_GAP;
                        let faction_idle = btn_idle.clone();
                        right
                            .spawn((
                                Name::new("TopbarFactionButton"),
                                LunexTsButtonHover::default(),
                                UiLayout::window()
                                    .pos((Ab(x), Ab(topbar_center_y)))
                                    .anchor(Anchor::CENTER_LEFT)
                                    .size((Ab(136.0), Ab(action_button_height)))
                                    .pack(),
                                UiDepth::Add(1.0),
                                Sprite {
                                    image: faction_idle,
                                    custom_size: Some(Vec2::new(136.0, action_button_height)),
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
                                    UiTextSize::from(Rh(64.0)),
                                    Text2d::new("Faction"),
                                    TextFont {
                                        font: font.clone(),
                                        font_size: ui_type::DISPLAY_PX,
                                        ..default()
                                    },
                                    UiColor::new(vec![(
                                        UiBase::id(),
                                        Color::srgb(0.93, 0.88, 0.78),
                                    )]),
                                    Pickable::IGNORE,
                                ));
                            })
                            .observe(lunex_ts_pointer_over)
                            .observe(lunex_ts_pointer_out)
                            .observe(lunex_ts_pointer_click_sound)
                            .observe(
                                |_: On<Pointer<Click>>, mut state: ResMut<GameTopbarState>| {
                                    state.faction_open = !state.faction_open;
                                },
                            );
                        x += 136.0 + TOPBAR_CLUSTER_GAP;

                        let settings_idle = btn_idle.clone();
                        right
                            .spawn((
                                Name::new("TopbarSettingsButton"),
                                LunexTsButtonHover::default(),
                                UiLayout::window()
                                    .pos((Ab(x), Ab(topbar_center_y)))
                                    .anchor(Anchor::CENTER_LEFT)
                                    .size((Ab(136.0), Ab(action_button_height)))
                                    .pack(),
                                UiDepth::Add(1.0),
                                Sprite {
                                    image: settings_idle,
                                    custom_size: Some(Vec2::new(136.0, action_button_height)),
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
                                    UiTextSize::from(Rh(64.0)),
                                    Text2d::new("Settings"),
                                    TextFont {
                                        font: font.clone(),
                                        font_size: ui_type::DISPLAY_PX,
                                        ..default()
                                    },
                                    UiColor::new(vec![(
                                        UiBase::id(),
                                        Color::srgb(0.93, 0.88, 0.78),
                                    )]),
                                    Pickable::IGNORE,
                                ));
                            })
                            .observe(lunex_ts_pointer_over)
                            .observe(lunex_ts_pointer_out)
                            .observe(lunex_ts_pointer_click_sound)
                            .observe(
                                |_: On<Pointer<Click>>, mut state: ResMut<GameTopbarState>| {
                                    state.settings_open = !state.settings_open;
                                },
                            );
                    });
                });

                // Settings panel (hidden by default; parchment banner 9-slice)
                let panel_w = 520.0_f32;
                let panel_h = 158.0_f32;
                let banner_slicer = ui_assets.slicer_banner_left.clone();
                let banner_img = ui_assets.ui_banner_connection_left.clone();
                ui.spawn((
                    Name::new("SettingsPanel"),
                    SettingsPanel,
                    UiLayout::boundary()
                        .pos1((Rl(70.0), Ab(76.0)))
                        .pos2((Rl(98.0), Ab(236.0)))
                        .pack(),
                    UiDepth::Add(10.0),
                    Sprite {
                        image: banner_img,
                        custom_size: Some(Vec2::new(panel_w, panel_h)),
                        image_mode: SpriteImageMode::Sliced(banner_slicer),
                        color: Color::WHITE,
                        ..default()
                    },
                    Pickable::IGNORE,
                    Visibility::Hidden,
                ))
                .with_children(|panel| {
                    let font = ui_assets.font.clone();
                    let btn_slicer = ui_assets.slicer_button_blue.clone();
                    let btn_idle = ui_assets.ui_button_blue_pressed.clone();

                    panel.spawn((
                        UiLayout::window()
                            .pos((Ab(56.0), Ab(36.0)))
                            .anchor(Anchor::TOP_LEFT)
                            .pack(),
                        UiTextSize::from(Ab(ui_type::PANEL_TITLE_PX)),
                        Text2d::new("Settings"),
                        TextFont {
                            font: font.clone(),
                            font_size: ui_type::PANEL_TITLE_PX,
                            ..default()
                        },
                        UiColor::new(vec![(UiBase::id(), Color::srgb(0.22, 0.16, 0.10))]),
                        Pickable::IGNORE,
                    ));

                    let save_idle = btn_idle.clone();
                    panel
                        .spawn((
                            Name::new("SettingsSaveButton"),
                            TopbarSaveGameButton,
                            LunexTsButtonHover::default(),
                            LunexUiDisabled(false),
                            UiLayout::window()
                                .pos((Ab(40.0), Ab(78.0)))
                                .anchor(Anchor::TOP_LEFT)
                                .size((Ab(200.0), Ab(42.0)))
                                .pack(),
                            UiDepth::Add(12.0),
                            Sprite {
                                image: save_idle,
                                custom_size: Some(Vec2::new(200.0, 42.0)),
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
                                UiTextSize::from(Rh(55.0)),
                                Text2d::new("Save game"),
                                TextFont {
                                    font: font.clone(),
                                    font_size: ui_type::PANEL_BODY_PX,
                                    ..default()
                                },
                                UiColor::new(vec![(UiBase::id(), Color::srgb(0.93, 0.88, 0.78))]),
                                Pickable::IGNORE,
                            ));
                        })
                        .observe(lunex_ts_pointer_over)
                        .observe(lunex_ts_pointer_out)
                        .observe(lunex_ts_pointer_click_sound)
                        .observe(
                            |_: On<Pointer<Click>>,
                             mut saves: MessageWriter<RequestSaveGame>,
                             busy: Res<SaveGameInProgress>| {
                                if busy.0 {
                                    return;
                                }
                                saves.write(RequestSaveGame);
                            },
                        );

                    let exit_idle = btn_idle.clone();
                    panel
                        .spawn((
                            Name::new("SettingsExitButton"),
                            LunexTsButtonHover::default(),
                            UiLayout::window()
                                .pos((Ab(40.0), Ab(128.0)))
                                .anchor(Anchor::TOP_LEFT)
                                .size((Ab(200.0), Ab(42.0)))
                                .pack(),
                            UiDepth::Add(12.0),
                            Sprite {
                                image: exit_idle,
                                custom_size: Some(Vec2::new(200.0, 42.0)),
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
                                UiTextSize::from(Rh(55.0)),
                                Text2d::new("Exit to menu"),
                                TextFont {
                                    font,
                                    font_size: ui_type::PANEL_BODY_PX,
                                    ..default()
                                },
                                UiColor::new(vec![(UiBase::id(), Color::srgb(0.93, 0.88, 0.78))]),
                                Pickable::IGNORE,
                            ));
                        })
                        .observe(lunex_ts_pointer_over)
                        .observe(lunex_ts_pointer_out)
                        .observe(lunex_ts_pointer_click_sound)
                        .observe(
                            |_: On<Pointer<Click>>, mut next: ResMut<NextState<AppState>>| {
                                next.set(AppState::MainMenu);
                            },
                        );
                });

                // Пауза (ESC): затемнение и три действия.
                let pause_mat = materials.add(Color::srgba(0.02, 0.03, 0.06, 0.62));
                let pause_btn_w = 280.0_f32;
                let pause_btn_h = 48.0_f32;
                let panel_font = ui_assets.font.clone();
                let display = ui_assets.font_display.clone();
                let pause_idle = ui_assets.ui_button_blue_pressed.clone();
                let pause_slicer = ui_assets.slicer_button_blue.clone();
                ui.spawn((
                    Name::new("PauseOverlay"),
                    PauseOverlayRoot,
                    UiLayout::window()
                        .pos((Ab(0.0), Ab(0.0)))
                        .anchor(Anchor::TOP_LEFT)
                        .size((Rl(100.0), Rl(100.0)))
                        .pack(),
                    UiDepth::Add(45.0),
                    UiMeshPlane2d,
                    MeshMaterial2d(pause_mat),
                    Visibility::Hidden,
                ))
                .with_children(|pause| {
                    pause.spawn((
                        UiLayout::window()
                            .pos((Rl(50.0), Rl(38.0)))
                            .anchor(Anchor::CENTER)
                            .pack(),
                        UiTextSize::from(Ab(ui_type::PAUSE_TITLE_PX)),
                        Text2d::new("Пауза"),
                        TextFont {
                            font: display.clone(),
                            font_size: ui_type::PAUSE_TITLE_PX,
                            ..default()
                        },
                        TextColor(Color::srgb(0.95, 0.92, 0.84)),
                        UiDepth::Add(46.0),
                        Pickable::IGNORE,
                    ));

                    pause
                        .spawn((
                            LunexTsButtonHover::default(),
                            UiLayout::window()
                                .pos((Rl(50.0), Rl(46.0)))
                                .anchor(Anchor::CENTER)
                                .size((Ab(pause_btn_w), Ab(pause_btn_h)))
                                .pack(),
                            UiDepth::Add(46.0),
                            Sprite {
                                image: pause_idle.clone(),
                                custom_size: Some(Vec2::new(pause_btn_w, pause_btn_h)),
                                image_mode: SpriteImageMode::Sliced(pause_slicer.clone()),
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
                                Text2d::new("Продолжить"),
                                TextFont {
                                    font: panel_font.clone(),
                                    font_size: ui_type::DISPLAY_PX,
                                    ..default()
                                },
                                UiColor::new(vec![(
                                    UiBase::id(),
                                    Color::srgb(0.93, 0.88, 0.78),
                                )]),
                                Pickable::IGNORE,
                            ));
                        })
                        .observe(lunex_ts_pointer_over)
                        .observe(lunex_ts_pointer_out)
                        .observe(lunex_ts_pointer_click_sound)
                        .observe(|_: On<Pointer<Click>>, mut state: ResMut<GamePaused>| {
                            state.0 = false;
                        });

                    pause
                        .spawn((
                            LunexTsButtonHover::default(),
                            UiLayout::window()
                                .pos((Rl(50.0), Rl(52.0)))
                                .anchor(Anchor::CENTER)
                                .size((Ab(pause_btn_w), Ab(pause_btn_h)))
                                .pack(),
                            UiDepth::Add(46.0),
                            Sprite {
                                image: pause_idle.clone(),
                                custom_size: Some(Vec2::new(pause_btn_w, pause_btn_h)),
                                image_mode: SpriteImageMode::Sliced(pause_slicer.clone()),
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
                                Text2d::new("Настройки"),
                                TextFont {
                                    font: panel_font.clone(),
                                    font_size: ui_type::DISPLAY_PX,
                                    ..default()
                                },
                                UiColor::new(vec![(
                                    UiBase::id(),
                                    Color::srgb(0.93, 0.88, 0.78),
                                )]),
                                Pickable::IGNORE,
                            ));
                        })
                        .observe(lunex_ts_pointer_over)
                        .observe(lunex_ts_pointer_out)
                        .observe(lunex_ts_pointer_click_sound)
                        .observe(
                            |_: On<Pointer<Click>>,
                             mut state: ResMut<GamePaused>,
                             mut top: ResMut<GameTopbarState>| {
                                state.0 = false;
                                top.settings_open = true;
                            },
                        );

                    pause
                        .spawn((
                            LunexTsButtonHover::default(),
                            UiLayout::window()
                                .pos((Rl(50.0), Rl(58.0)))
                                .anchor(Anchor::CENTER)
                                .size((Ab(pause_btn_w), Ab(pause_btn_h)))
                                .pack(),
                            UiDepth::Add(46.0),
                            Sprite {
                                image: pause_idle,
                                custom_size: Some(Vec2::new(pause_btn_w, pause_btn_h)),
                                image_mode: SpriteImageMode::Sliced(pause_slicer),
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
                                Text2d::new("В меню"),
                                TextFont {
                                    font: panel_font,
                                    font_size: ui_type::DISPLAY_PX,
                                    ..default()
                                },
                                UiColor::new(vec![(
                                    UiBase::id(),
                                    Color::srgb(0.93, 0.88, 0.78),
                                )]),
                                Pickable::IGNORE,
                            ));
                        })
                        .observe(lunex_ts_pointer_over)
                        .observe(lunex_ts_pointer_out)
                        .observe(lunex_ts_pointer_click_sound)
                        .observe(|_: On<Pointer<Click>>, mut next: ResMut<NextState<AppState>>| {
                            next.set(AppState::MainMenu);
                        });
                });
            });
    });
}

pub fn sync_topbar_texts(
    local: Res<LocalPlayerId>,
    clock: Res<GameClock>,
    players: Query<(&PlayerId, &Stockpile), With<Player>>,
    castles: Query<(&PlayerId, &Building, &BuildingLevel), With<Building>>,
    mut topbar_texts: ParamSet<(
        Query<&mut Text2d, With<TopbarTimeText>>,
        Query<&mut Text2d, With<TopbarFoodValue>>,
        Query<&mut Text2d, With<TopbarWoodValue>>,
        Query<&mut Text2d, With<TopbarStoneValue>>,
        Query<&mut Text2d, With<TopbarGoldValue>>,
    )>,
) {
    if let Ok(mut time) = topbar_texts.p0().single_mut() {
        *time = Text2d::new(clock.format_label());
    }

    let Some((_, sp)) = players.iter().find(|(id, _)| id.0 == local.0) else {
        return;
    };
    let owner = PlayerId(local.0);
    let castle_level = highest_castle_level_for_owner(owner, &castles);
    let cap = if castle_level == 0 {
        None
    } else {
        Some(castle_storage_capacity(castle_level))
    };
    let food_value = cap.map_or_else(
        || format!("{}", sp.food),
        |cap| format!("{} / {}", sp.food, cap),
    );
    let wood_value = cap.map_or_else(
        || format!("{}", sp.wood),
        |cap| format!("{} / {}", sp.wood, cap),
    );
    let stone_value = cap.map_or_else(
        || format!("{}", sp.stone),
        |cap| format!("{} / {}", sp.stone, cap),
    );
    let gold_value = format!("{}", sp.gold);

    if let Ok(mut t) = topbar_texts.p1().single_mut() {
        *t = Text2d::new(food_value);
    }
    if let Ok(mut t) = topbar_texts.p2().single_mut() {
        *t = Text2d::new(wood_value);
    }
    if let Ok(mut t) = topbar_texts.p3().single_mut() {
        *t = Text2d::new(stone_value);
    }
    if let Ok(mut t) = topbar_texts.p4().single_mut() {
        *t = Text2d::new(gold_value);
    }
}

/// Тёмная / светлая текстура кнопки Tiny Swords: hover или выбранная скорость.
pub fn sync_lunex_toolbar_button_sprites(
    ui: Res<UiAssets>,
    speed: Res<GameSpeedPreset>,
    mut q: Query<(
        &mut Sprite,
        &LunexTsButtonHover,
        Option<&LunexTsSpeedPreset>,
        Option<&LunexUiDisabled>,
    )>,
) {
    let bright = ui.ui_button_blue.clone();
    let idle = ui.ui_button_blue_pressed.clone();
    for (mut sprite, hover, preset, disabled) in &mut q {
        if disabled.is_some_and(|d| d.0) {
            sprite.image = idle.clone();
            continue;
        }
        let selected = preset.is_some_and(|p| p.0 == *speed);
        sprite.image = if hover.0 || selected {
            bright.clone()
        } else {
            idle.clone()
        };
    }
}

pub fn sync_pause_overlay_visibility(
    paused: Res<GamePaused>,
    mut q: Query<&mut Visibility, With<PauseOverlayRoot>>,
) {
    if let Ok(mut vis) = q.single_mut() {
        *vis = if paused.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

pub fn sync_save_button_busy(
    busy: Res<SaveGameInProgress>,
    mut q: Query<&mut LunexUiDisabled, With<TopbarSaveGameButton>>,
) {
    for mut d in &mut q {
        d.0 = busy.0;
    }
}

pub fn detect_topbar_resource_swings(
    local: Res<LocalPlayerId>,
    players: Query<(&PlayerId, &Stockpile), With<Player>>,
    mut prev: Local<TopbarResourcePrev>,
    mut commands: Commands,
    food_e: Query<Entity, With<TopbarFoodValue>>,
    wood_e: Query<Entity, With<TopbarWoodValue>>,
    stone_e: Query<Entity, With<TopbarStoneValue>>,
    gold_e: Query<Entity, With<TopbarGoldValue>>,
) {
    let Some((_, sp)) = players.iter().find(|(id, _)| id.0 == local.0) else {
        return;
    };

    if !prev.ready {
        prev.ready = true;
        prev.food = sp.food;
        prev.wood = sp.wood;
        prev.stone = sp.stone;
        prev.gold = sp.gold;
        return;
    }

    let mut bump = |entity: Result<Entity, _>, delta: u32| {
        let Ok(entity) = entity else {
            return;
        };
        if delta >= TOPBAR_RES_SWING_THRESHOLD {
            commands.entity(entity).insert(TopbarResourceFlash {
                remaining: 0.32,
                base: HUD_TEXT_STONE_BUTTON,
            });
        }
    };

    bump(food_e.single(), sp.food.abs_diff(prev.food));
    bump(wood_e.single(), sp.wood.abs_diff(prev.wood));
    bump(stone_e.single(), sp.stone.abs_diff(prev.stone));
    bump(gold_e.single(), sp.gold.abs_diff(prev.gold));

    prev.food = sp.food;
    prev.wood = sp.wood;
    prev.stone = sp.stone;
    prev.gold = sp.gold;
}

pub fn animate_topbar_resource_flash(
    time: Res<Time>,
    mut commands: Commands,
    mut q: Query<(Entity, &mut TopbarResourceFlash, &mut TextColor)>,
) {
    let dt = time.delta_secs();
    let accent = Color::srgb(1.0, 0.9, 0.48);
    for (entity, mut flash, mut color) in &mut q {
        if flash.remaining <= 0.0 {
            color.0 = flash.base;
            commands.entity(entity).remove::<TopbarResourceFlash>();
            continue;
        }
        flash.remaining -= dt;
        let t = (flash.remaining / 0.32).clamp(0.0, 1.0);
        color.0 = flash.base.mix(&accent, t * 0.65);
    }
}

pub fn sync_topbar_toggles(
    state: Res<GameTopbarState>,
    mut vis_q: ParamSet<(
        Query<&mut Visibility, With<HudResourcesRoot>>,
        Query<&mut Visibility, With<FactionPanelRoot>>,
        Query<&mut Visibility, With<SettingsPanel>>,
    )>,
) {
    // Keep old left HUD resources visible alongside topbar.
    if let Ok(mut vis) = vis_q.p0().single_mut() {
        *vis = Visibility::Inherited;
    }

    if let Ok(mut vis) = vis_q.p1().single_mut() {
        *vis = if state.faction_open {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }

    if let Ok(mut vis) = vis_q.p2().single_mut() {
        *vis = if state.settings_open {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

pub fn handle_request_save_game(
    mut ev: MessageReader<RequestSaveGame>,
    mut busy: ResMut<SaveGameInProgress>,
    tilemap: Res<TileMap>,
    map_gen: Res<MapGenConfig>,
    clock: Res<GameClock>,
    game_speed: Res<GameSpeedPreset>,
    local: Res<LocalPlayerId>,
    menu: Res<StartMenuState>,
    match_setup: Res<MatchSetup>,
    quest_journal: Res<QuestJournal>,
    queries: SaveCaptureQueries,
) {
    if ev.read().next().is_none() {
        return;
    }

    busy.0 = true;

    let save = capture_save_snapshot(
        &tilemap,
        &map_gen,
        &clock,
        &game_speed,
        local.0,
        &menu,
        &match_setup,
        &quest_journal,
        &queries.players,
        &queries.buildings,
        &queries.house_variants,
        &queries.npcs,
        &queries.equipped,
        &queries.building_footprints,
        &queries.world_items,
        &queries.gold_nodes,
        &queries.gold_mines,
        &queries.trees,
        &queries.rocks,
        &queries.bushes,
        &queries.crops,
        &queries.cats,
        &queries.ducks,
    );
    match write_save_to_default_path(&save) {
        Ok(()) => info!("Game saved."),
        Err(e) => warn!("Save failed: {e}"),
    }

    busy.0 = false;
}
