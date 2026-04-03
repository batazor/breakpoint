//! Загрузка ассетов через [bevy_asset_loader](https://github.com/NiklasEi/bevy_asset_loader) и переход в игру.

use bevy::{asset::LoadedUntypedAsset, prelude::*};
use bevy_asset_loader::prelude::*;

use crate::pipelines_ready::{PipelinesReady, PipelinesReadyPlugin};
use bevy_kira_audio::AudioSource as KiraAudioSource;
use bevy_vello::prelude::{VelloLottie2d, VelloView};

use crate::buildings::{
    BuildingAssets, ConstructionPlacementPreview, ConstructionPlacementState, SelectedBuilding,
    tent_tile_atlas_layout,
};
use crate::combat::CombatAssets;
use crate::farming::CropAssets;
use crate::game_audio::{GameplayAudioAssets, MusicAudioAssets};
use crate::gold::GoldAssets;
use crate::hud::hud_text_shadow_light_fg;
use crate::inventory::WorldItemAssets;
use crate::map_tilemap_render::{TerrainTextureFilterApplied, TerrainTilemapAssets};
use crate::ui_assets::{
    UiAssets, UI_FONT_GAME_TITLE_PATH, ts_slicer_3slides_192x64, ts_slicer_3slides_256x64,
    ts_slicer_banner_connection_down, ts_slicer_banner_connection_left,
};
use crate::ui_audio::UiAudioAssets;

const LOADING_PANEL_BORDER: Color = Color::srgb(0.56, 0.47, 0.24);
const LOADING_TRACK: Color = Color::srgb(0.19, 0.18, 0.15);
const LOADING_FILL_START: Color = Color::srgb(0.92, 0.72, 0.26);
const LOADING_FILL_END: Color = Color::srgb(0.78, 0.48, 0.16);
const LOADING_TEXT_MAIN: Color = Color::srgb(0.95, 0.92, 0.84);
const LOADING_TEXT_MUTED: Color = Color::srgb(0.72, 0.68, 0.58);

/// Состояние приложения: загрузка ассетов → игра.
#[derive(Clone, Eq, PartialEq, Debug, Hash, Default, States)]
pub enum AppState {
    #[default]
    AssetLoading,
    /// Ассеты загружены, ждём компиляцию GPU-пайплайнов (и несколько кадров стабилизации).
    AssetWarmup,
    MainMenu,
    Settings,
    /// Выбор фракции и параметров мира после «New Game».
    NewGameSetup,
    /// Dev-сценарии (главное меню → Dev mode).
    DevScenarioMenu,
    /// Тест HUD / UI-kit (кнопки, ресурсы, панели).
    UiKitTest,
    Playing,
}

/// Игровая логика, зависящая от карты и мира, должна выполняться только в [`AppState::Playing`].
pub fn in_playing_state(state: Res<State<AppState>>) -> bool {
    matches!(*state.get(), AppState::Playing)
}

/// HUD без мира: экран теста UI-kit (переключение Dev mode и подписи).
pub fn in_playing_or_ui_kit_test(state: Res<State<AppState>>) -> bool {
    matches!(*state.get(), AppState::Playing | AppState::UiKitTest)
}

fn in_asset_loading_or_warmup(state: Res<State<AppState>>) -> bool {
    matches!(
        *state.get(),
        AppState::AssetLoading | AppState::AssetWarmup
    )
}

/// Сколько кадров подряд `PipelinesReady` должен быть true перед переходом в меню.
#[derive(Resource)]
struct AssetWarmupProgress {
    confirmation_frames_target: usize,
    confirmation_frames_count: usize,
}

impl Default for AssetWarmupProgress {
    fn default() -> Self {
        Self {
            confirmation_frames_target: 5,
            confirmation_frames_count: 0,
        }
    }
}

const UI_ASSET_PATHS: &[&str] = &[
    "fonts/Roboto.ttf",
    "ui/tiny_swords/Banner_Connection_Left.png",
    "ui/tiny_swords/Banner_Connection_Down.png",
    "ui/tiny_swords/Button_Blue_3Slides.png",
    "ui/tiny_swords/Button_Blue_3Slides_Pressed.png",
    "ui/tiny_swords/Ribbon_Yellow_3Slides.png",
    "ui/tiny_swords/Ribbon_Blue_3Slides_1.png",
    "ui/tiny_swords/Ribbon_Blue_3Slides.png",
    "ui/avatars/archer.png",
    "ui/avatars/lancer.png",
    "ui/avatars/monk.png",
    "ui/avatars/pawn.png",
    "ui/avatars/warrior.png",
    "cursors/kenney/look_b.png",
    "hud/Meat_Resource.png",
    "hud/Wood_Resource.png",
    "hud/Stone_Resource.png",
    "hud/Gold_Resource.png",
    "hud/Gold_Resource_Highlight.png",
];

const UI_AUDIO_PATHS: &[&str] = &[
    "ui/sounds/select_001.ogg",
    "ui/sounds/click_001.ogg",
    "ui/sounds/close_001.ogg",
];

const GAMEPLAY_AUDIO_PATHS: &[&str] = &[
    "sounds/rpg/handleCoins.ogg",
    "sounds/rpg/handleCoins2.ogg",
    "sounds/impact/impactPunch_medium_000.ogg",
    "sounds/impact/impactPunch_medium_001.ogg",
    "sounds/impact/impactPunch_medium_002.ogg",
    "sounds/impact/impactPunch_medium_003.ogg",
    "sounds/impact/impactPunch_medium_004.ogg",
    "sounds/impact/impactPlank_medium_000.ogg",
    "sounds/impact/impactPlank_medium_001.ogg",
    "sounds/impact/impactPlank_medium_002.ogg",
    "sounds/impact/impactPlank_medium_003.ogg",
    "sounds/impact/impactPlank_medium_004.ogg",
    "sounds/impact/impactMining_000.ogg",
    "sounds/impact/impactMining_001.ogg",
    "sounds/impact/impactMining_002.ogg",
    "sounds/impact/impactMining_003.ogg",
    "sounds/impact/impactMining_004.ogg",
    "sounds/impact/impactWood_light_000.ogg",
    "sounds/impact/impactWood_light_001.ogg",
    "sounds/impact/impactWood_light_002.ogg",
    "sounds/impact/impactWood_light_003.ogg",
    "sounds/impact/impactWood_light_004.ogg",
    "sounds/impact/impactWood_medium_000.ogg",
    "sounds/impact/impactWood_medium_001.ogg",
    "sounds/impact/impactWood_medium_002.ogg",
    "sounds/impact/impactWood_medium_003.ogg",
    "sounds/impact/impactWood_medium_004.ogg",
    "sounds/impact/impactWood_heavy_000.ogg",
    "sounds/impact/impactWood_heavy_001.ogg",
    "sounds/impact/impactWood_heavy_002.ogg",
    "sounds/impact/impactWood_heavy_003.ogg",
    "sounds/impact/impactWood_heavy_004.ogg",
];

const MUSIC_AUDIO_PATHS: &[&str] = &[
    "music/Sunlight_on_the_Pond.mp3",
    "music/Tea_in_the_Orchard.mp3",
    "music/Orchard_Path_at_Dawn.mp3",
];

const BUILDING_IMAGE_PATHS: &[&str] = &[
    "buildings/Archery.png",
    "buildings/Barracks.png",
    "buildings/Campfire.png",
    "buildings/Castle.png",
    "buildings/Castle_Destroyed.png",
    "buildings/Castle_Construction.png",
    "farming/crops_dense_fall_48x48.png",
    "buildings/House_Construction.png",
    "buildings/House_Destroyed.png",
    "buildings/House1.png",
    "buildings/House2.png",
    "buildings/House3.png",
    "buildings/OrcHouse.png",
    "buildings/OrcHouse_Destroyed.png",
    "buildings/OrcTower.png",
    "buildings/OrcTower_Destroyed.png",
    "buildings/OrcTower_InConstruction.png",
    "buildings/Monastery.png",
    "buildings/Tower.png",
    "buildings/Tower_Construction.png",
    "buildings/Tower_Destroyed.png",
    "terrain/roguelikeSheet_transparent.png",
];

const COMBAT_IMAGE_PATHS: &[&str] = &[
    "loot/Arrow.png",
    "fx_water_splash.png",
    "fx_fire_01.png",
    "fx_fire_02.png",
    "fx_fire_03.png",
    "loot/Dynamite.png",
];

const WORLD_ITEM_IMAGE_PATHS: &[&str] = &[
    "loot/Meat_Resource.png",
    "loot/Wood_Resource.png",
    "loot/Stone_Resource.png",
    "loot/Gold_Resource.png",
    "loot/Goblin_Skull.png",
    "loot/Arrow.png",
    "loot/Dynamite.png",
    "loot/Tool_01.png",
    "loot/Tool_02.png",
    "loot/Tool_03.png",
    "loot/Tool_04.png",
];

const CROP_IMAGE_PATHS: &[&str] = &["farming/crops_dense_fall_48x48.png"];
const TERRAIN_IMAGE_PATHS: &[&str] = &[
    "terrain/roguelikeSheet_transparent.png",
    "terrain/tinywar/Water_Background_color.png",
    "terrain/tinywar/Water_Foam.png",
    "terrain/tinywar/Tilemap_color3.png",
];

const GOLD_IMAGE_PATHS: &[&str] = &[
    "gold/Gold Stone 1.png",
    "gold/Gold Stone 2.png",
    "gold/Gold Stone 3.png",
    "gold/Gold Stone 4.png",
    "gold/Gold Stone 1_Highlight.png",
    "gold/Gold Stone 2_Highlight.png",
    "gold/Gold Stone 3_Highlight.png",
    "gold/Gold Stone 4_Highlight.png",
    "gold/GoldMine_Active.png",
    "gold/GoldMine_Inactive.png",
    "gold/GoldMine_Destroyed.png",
];

#[derive(Resource)]
struct LoadingProgressTracker {
    groups: Vec<LoadingProgressGroup>,
}

struct LoadingProgressGroup {
    label: &'static str,
    handles: Vec<Handle<LoadedUntypedAsset>>,
}

#[derive(Component)]
struct LoadingScreenRoot;

#[derive(Component)]
struct LoadingScreenCamera;

#[derive(Component)]
struct LoadingScreenCat;

#[derive(Component)]
struct LoadingProgressFill;

#[derive(Component)]
struct LoadingStageText;

#[derive(Component)]
struct LoadingPercentText;

// --- Коллекции для LoadingState ---

#[derive(AssetCollection, Resource)]
pub struct UiAssetCollection {
    #[asset(path = "fonts/Roboto.ttf")]
    pub font: Handle<Font>,
    #[asset(path = "fonts/FiraSans-Bold.ttf")]
    pub font_display: Handle<Font>,
    #[asset(path = "fonts/FiraMono-Medium.ttf")]
    pub font_mono: Handle<Font>,
    // Путь = `UI_FONT_GAME_TITLE_PATH` (дублируем литерал: derive принимает только str literal).
    #[asset(path = "fonts/BrontidevpDemoStyle2-ZV8E3.otf")]
    pub font_game_title: Handle<Font>,
    #[asset(path = "ui/tiny_swords/Banner_Connection_Left.png")]
    pub ui_banner_connection_left: Handle<Image>,
    #[asset(path = "ui/tiny_swords/Banner_Connection_Down.png")]
    pub ui_banner_connection_down: Handle<Image>,
    #[asset(path = "ui/tiny_swords/Button_Blue_3Slides.png")]
    pub ui_button_blue: Handle<Image>,
    #[asset(path = "ui/tiny_swords/Button_Blue_3Slides_Pressed.png")]
    pub ui_button_blue_pressed: Handle<Image>,
    #[asset(path = "ui/tiny_swords/Ribbon_Yellow_3Slides.png")]
    pub ui_ribbon_yellow: Handle<Image>,
    #[asset(path = "ui/tiny_swords/Ribbon_Blue_3Slides_1.png")]
    pub ui_ribbon_blue_large: Handle<Image>,
    #[asset(path = "ui/tiny_swords/Ribbon_Blue_3Slides.png")]
    pub ui_ribbon_blue: Handle<Image>,
    #[asset(path = "ui/avatars/archer.png")]
    pub actor_avatar_archer: Handle<Image>,
    #[asset(path = "ui/avatars/lancer.png")]
    pub actor_avatar_lancer: Handle<Image>,
    #[asset(path = "ui/avatars/monk.png")]
    pub actor_avatar_monk: Handle<Image>,
    #[asset(path = "ui/avatars/pawn.png")]
    pub actor_avatar_pawn: Handle<Image>,
    #[asset(path = "ui/avatars/warrior.png")]
    pub actor_avatar_warrior: Handle<Image>,
    #[asset(path = "cursors/kenney/look_b.png")]
    pub actor_focus_camera_icon: Handle<Image>,
    #[asset(path = "hud/Meat_Resource.png")]
    pub hud_meat: Handle<Image>,
    #[asset(path = "hud/Wood_Resource.png")]
    pub hud_wood: Handle<Image>,
    #[asset(path = "hud/Stone_Resource.png")]
    pub hud_stone: Handle<Image>,
    #[asset(path = "hud/Gold_Resource.png")]
    pub hud_gold: Handle<Image>,
    #[asset(path = "hud/Gold_Resource_Highlight.png")]
    pub hud_gold_highlight: Handle<Image>,
}

#[derive(AssetCollection, Resource)]
pub struct UiAudioCollection {
    #[asset(path = "ui/sounds/select_001.ogg")]
    pub hover: Handle<KiraAudioSource>,
    #[asset(path = "ui/sounds/click_001.ogg")]
    pub click: Handle<KiraAudioSource>,
    #[asset(path = "ui/sounds/close_001.ogg")]
    pub close: Handle<KiraAudioSource>,
}

#[derive(AssetCollection, Resource)]
pub struct GameplayAudioCollection {
    #[asset(path = "sounds/rpg/handleCoins.ogg")]
    pub handle_coins: Handle<KiraAudioSource>,
    #[asset(path = "sounds/rpg/handleCoins2.ogg")]
    pub handle_coins2: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactPunch_medium_000.ogg")]
    pub punch_medium_000: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactPunch_medium_001.ogg")]
    pub punch_medium_001: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactPunch_medium_002.ogg")]
    pub punch_medium_002: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactPunch_medium_003.ogg")]
    pub punch_medium_003: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactPunch_medium_004.ogg")]
    pub punch_medium_004: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactPlank_medium_000.ogg")]
    pub plank_medium_000: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactPlank_medium_001.ogg")]
    pub plank_medium_001: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactPlank_medium_002.ogg")]
    pub plank_medium_002: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactPlank_medium_003.ogg")]
    pub plank_medium_003: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactPlank_medium_004.ogg")]
    pub plank_medium_004: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactMining_000.ogg")]
    pub mining_000: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactMining_001.ogg")]
    pub mining_001: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactMining_002.ogg")]
    pub mining_002: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactMining_003.ogg")]
    pub mining_003: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactMining_004.ogg")]
    pub mining_004: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactWood_light_000.ogg")]
    pub wood_light_000: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactWood_light_001.ogg")]
    pub wood_light_001: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactWood_light_002.ogg")]
    pub wood_light_002: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactWood_light_003.ogg")]
    pub wood_light_003: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactWood_light_004.ogg")]
    pub wood_light_004: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactWood_medium_000.ogg")]
    pub wood_medium_000: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactWood_medium_001.ogg")]
    pub wood_medium_001: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactWood_medium_002.ogg")]
    pub wood_medium_002: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactWood_medium_003.ogg")]
    pub wood_medium_003: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactWood_medium_004.ogg")]
    pub wood_medium_004: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactWood_heavy_000.ogg")]
    pub wood_heavy_000: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactWood_heavy_001.ogg")]
    pub wood_heavy_001: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactWood_heavy_002.ogg")]
    pub wood_heavy_002: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactWood_heavy_003.ogg")]
    pub wood_heavy_003: Handle<KiraAudioSource>,
    #[asset(path = "sounds/impact/impactWood_heavy_004.ogg")]
    pub wood_heavy_004: Handle<KiraAudioSource>,
}

#[derive(AssetCollection, Resource)]
pub struct MusicAudioCollection {
    #[asset(path = "music/Sunlight_on_the_Pond.mp3")]
    pub sunlight_on_the_pond: Handle<KiraAudioSource>,
    #[asset(path = "music/Tea_in_the_Orchard.mp3")]
    pub tea_in_the_orchard: Handle<KiraAudioSource>,
    #[asset(path = "music/Orchard_Path_at_Dawn.mp3")]
    pub orchard_path_at_dawn: Handle<KiraAudioSource>,
}

#[derive(AssetCollection, Resource)]
pub struct BuildingImageCollection {
    #[asset(path = "buildings/Archery.png")]
    pub archery: Handle<Image>,
    #[asset(path = "buildings/Barracks.png")]
    pub barracks: Handle<Image>,
    #[asset(path = "buildings/Campfire.png")]
    pub campfire: Handle<Image>,
    #[asset(path = "buildings/Castle.png")]
    pub castle: Handle<Image>,
    #[asset(path = "buildings/Castle_Destroyed.png")]
    pub castle_destroyed: Handle<Image>,
    #[asset(path = "buildings/Castle_Construction.png")]
    pub castle_construction: Handle<Image>,
    #[asset(path = "farming/crops_dense_fall_48x48.png")]
    pub garden_preview: Handle<Image>,
    #[asset(path = "buildings/House_Construction.png")]
    pub house_construction: Handle<Image>,
    #[asset(path = "buildings/House_Destroyed.png")]
    pub house_destroyed: Handle<Image>,
    #[asset(path = "buildings/House1.png")]
    pub house1: Handle<Image>,
    #[asset(path = "buildings/House2.png")]
    pub house2: Handle<Image>,
    #[asset(path = "buildings/House3.png")]
    pub house3: Handle<Image>,
    #[asset(path = "buildings/OrcHouse.png")]
    pub orc_house: Handle<Image>,
    #[asset(path = "buildings/OrcHouse_Destroyed.png")]
    pub orc_house_destroyed: Handle<Image>,
    #[asset(path = "buildings/OrcTower.png")]
    pub orc_tower: Handle<Image>,
    #[asset(path = "buildings/OrcTower_Destroyed.png")]
    pub orc_tower_destroyed: Handle<Image>,
    #[asset(path = "buildings/OrcTower_InConstruction.png")]
    pub orc_tower_construction: Handle<Image>,
    #[asset(path = "buildings/Monastery.png")]
    pub monastery: Handle<Image>,
    #[asset(path = "buildings/Tower.png")]
    pub tower: Handle<Image>,
    #[asset(path = "buildings/Tower_Construction.png")]
    pub tower_construction: Handle<Image>,
    #[asset(path = "buildings/Tower_Destroyed.png")]
    pub tower_destroyed: Handle<Image>,
    #[asset(path = "terrain/roguelikeSheet_transparent.png")]
    pub tent_sheet: Handle<Image>,
}

#[derive(AssetCollection, Resource)]
pub struct CombatImageCollection {
    #[asset(path = "loot/Arrow.png")]
    pub arrow: Handle<Image>,
    #[asset(path = "fx_water_splash.png")]
    pub water_splash: Handle<Image>,
    #[asset(path = "fx_fire_01.png")]
    pub fire_01: Handle<Image>,
    #[asset(path = "fx_fire_02.png")]
    pub fire_02: Handle<Image>,
    #[asset(path = "fx_fire_03.png")]
    pub fire_03: Handle<Image>,
    #[asset(path = "loot/Dynamite.png")]
    pub dynamite: Handle<Image>,
}

#[derive(AssetCollection, Resource)]
pub struct WorldItemImageCollection {
    #[asset(path = "loot/Meat_Resource.png")]
    pub food: Handle<Image>,
    #[asset(path = "loot/Wood_Resource.png")]
    pub wood: Handle<Image>,
    #[asset(path = "loot/Stone_Resource.png")]
    pub stone: Handle<Image>,
    #[asset(path = "loot/Gold_Resource.png")]
    pub gold: Handle<Image>,
    #[asset(path = "loot/Goblin_Skull.png")]
    pub skull: Handle<Image>,
    #[asset(path = "loot/Arrow.png")]
    pub arrow: Handle<Image>,
    #[asset(path = "loot/Dynamite.png")]
    pub dynamite: Handle<Image>,
    #[asset(path = "loot/Tool_01.png")]
    pub hammer: Handle<Image>,
    #[asset(path = "loot/Tool_02.png")]
    pub axe: Handle<Image>,
    #[asset(path = "loot/Tool_03.png")]
    pub sword: Handle<Image>,
    #[asset(path = "loot/Tool_04.png")]
    pub pickaxe: Handle<Image>,
}

#[derive(AssetCollection, Resource)]
pub struct CropImageCollection {
    #[asset(path = "farming/crops_dense_fall_48x48.png")]
    pub image: Handle<Image>,
}

#[derive(AssetCollection, Resource)]
pub struct TerrainImageCollection {
    #[asset(path = "terrain/roguelikeSheet_transparent.png")]
    pub texture: Handle<Image>,
    #[asset(path = "terrain/tinywar/Water_Background_color.png")]
    pub tinywar_water: Handle<Image>,
    #[asset(path = "terrain/tinywar/Water_Foam.png")]
    pub tinywar_foam: Handle<Image>,
    #[asset(path = "terrain/tinywar/Tilemap_color3.png")]
    pub tinywar_shore_tiles: Handle<Image>,
}

#[derive(AssetCollection, Resource)]
pub struct GoldImageCollection {
    #[asset(path = "gold/Gold Stone 1.png")]
    pub gold_stone_1: Handle<Image>,
    #[asset(path = "gold/Gold Stone 2.png")]
    pub gold_stone_2: Handle<Image>,
    #[asset(path = "gold/Gold Stone 3.png")]
    pub gold_stone_3: Handle<Image>,
    #[asset(path = "gold/Gold Stone 4.png")]
    pub gold_stone_4: Handle<Image>,
    #[asset(path = "gold/Gold Stone 1_Highlight.png")]
    pub gold_stone_1_highlight: Handle<Image>,
    #[asset(path = "gold/Gold Stone 2_Highlight.png")]
    pub gold_stone_2_highlight: Handle<Image>,
    #[asset(path = "gold/Gold Stone 3_Highlight.png")]
    pub gold_stone_3_highlight: Handle<Image>,
    #[asset(path = "gold/Gold Stone 4_Highlight.png")]
    pub gold_stone_4_highlight: Handle<Image>,
    #[asset(path = "gold/GoldMine_Active.png")]
    pub mine_active: Handle<Image>,
    #[asset(path = "gold/GoldMine_Inactive.png")]
    pub mine_inactive: Handle<Image>,
    #[asset(path = "gold/GoldMine_Destroyed.png")]
    pub mine_destroyed: Handle<Image>,
}

/// Собирает ресурсы игры из загруженных коллекций (атласы и слайсеры — здесь же).
pub fn merge_loaded_asset_resources(
    mut commands: Commands,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
    ui: Option<Res<UiAssetCollection>>,
    building: Option<Res<BuildingImageCollection>>,
    combat: Option<Res<CombatImageCollection>>,
    world: Option<Res<WorldItemImageCollection>>,
    crop: Option<Res<CropImageCollection>>,
    terrain: Option<Res<TerrainImageCollection>>,
    gold: Option<Res<GoldImageCollection>>,
    ui_audio: Option<Res<UiAudioCollection>>,
    gameplay_audio: Option<Res<GameplayAudioCollection>>,
    music_audio: Option<Res<MusicAudioCollection>>,
) {
    let (
        Some(ui),
        Some(building),
        Some(combat),
        Some(world),
        Some(crop),
        Some(terrain),
        Some(gold),
        Some(ui_audio),
        Some(gameplay_audio),
        Some(music_audio),
    ) = (
        ui,
        building,
        combat,
        world,
        crop,
        terrain,
        gold,
        ui_audio,
        gameplay_audio,
        music_audio,
    )
    else {
        return;
    };

    debug_assert!(
        !UI_FONT_GAME_TITLE_PATH.is_empty(),
        "UI_FONT_GAME_TITLE_PATH must match UiAssetCollection font_game_title #[asset(path = …)]"
    );
    // Удерживаем константу «используемой» и в release (derive выше не может ссылаться на неё).
    let _ = UI_FONT_GAME_TITLE_PATH.len();

    // --- UiAssets ---
    commands.insert_resource(UiAssets {
        font: ui.font.clone(),
        font_display: ui.font_display.clone(),
        font_mono: ui.font_mono.clone(),
        font_game_title: ui.font_game_title.clone(),
        ui_banner_connection_left: ui.ui_banner_connection_left.clone(),
        ui_banner_connection_down: ui.ui_banner_connection_down.clone(),
        ui_button_blue: ui.ui_button_blue.clone(),
        ui_button_blue_pressed: ui.ui_button_blue_pressed.clone(),
        ui_ribbon_yellow: ui.ui_ribbon_yellow.clone(),
        ui_ribbon_blue_large: ui.ui_ribbon_blue_large.clone(),
        ui_ribbon_blue: ui.ui_ribbon_blue.clone(),
        slicer_button_blue: ts_slicer_3slides_192x64(),
        slicer_banner_left: ts_slicer_banner_connection_left(),
        slicer_banner_down: ts_slicer_banner_connection_down(),
        slicer_ribbon_256: ts_slicer_3slides_256x64(),
        slicer_ribbon_192: ts_slicer_3slides_192x64(),
        actor_avatar_archer: ui.actor_avatar_archer.clone(),
        actor_avatar_lancer: ui.actor_avatar_lancer.clone(),
        actor_avatar_monk: ui.actor_avatar_monk.clone(),
        actor_avatar_pawn: ui.actor_avatar_pawn.clone(),
        actor_avatar_warrior: ui.actor_avatar_warrior.clone(),
        actor_focus_camera_icon: ui.actor_focus_camera_icon.clone(),
        hud_meat: ui.hud_meat.clone(),
        hud_wood: ui.hud_wood.clone(),
        hud_stone: ui.hud_stone.clone(),
        hud_gold: ui.hud_gold.clone(),
        hud_gold_highlight: ui.hud_gold_highlight.clone(),
    });
    commands.insert_resource(UiAudioAssets {
        hover: ui_audio.hover.clone(),
        click: ui_audio.click.clone(),
        close: ui_audio.close.clone(),
    });
    commands.insert_resource(GameplayAudioAssets {
        coins: [
            gameplay_audio.handle_coins.clone(),
            gameplay_audio.handle_coins2.clone(),
        ],
        punch_medium: [
            gameplay_audio.punch_medium_000.clone(),
            gameplay_audio.punch_medium_001.clone(),
            gameplay_audio.punch_medium_002.clone(),
            gameplay_audio.punch_medium_003.clone(),
            gameplay_audio.punch_medium_004.clone(),
        ],
        plank_medium: [
            gameplay_audio.plank_medium_000.clone(),
            gameplay_audio.plank_medium_001.clone(),
            gameplay_audio.plank_medium_002.clone(),
            gameplay_audio.plank_medium_003.clone(),
            gameplay_audio.plank_medium_004.clone(),
        ],
        mining: [
            gameplay_audio.mining_000.clone(),
            gameplay_audio.mining_001.clone(),
            gameplay_audio.mining_002.clone(),
            gameplay_audio.mining_003.clone(),
            gameplay_audio.mining_004.clone(),
        ],
        wood_light: [
            gameplay_audio.wood_light_000.clone(),
            gameplay_audio.wood_light_001.clone(),
            gameplay_audio.wood_light_002.clone(),
            gameplay_audio.wood_light_003.clone(),
            gameplay_audio.wood_light_004.clone(),
        ],
        wood_medium: [
            gameplay_audio.wood_medium_000.clone(),
            gameplay_audio.wood_medium_001.clone(),
            gameplay_audio.wood_medium_002.clone(),
            gameplay_audio.wood_medium_003.clone(),
            gameplay_audio.wood_medium_004.clone(),
        ],
        wood_heavy: [
            gameplay_audio.wood_heavy_000.clone(),
            gameplay_audio.wood_heavy_001.clone(),
            gameplay_audio.wood_heavy_002.clone(),
            gameplay_audio.wood_heavy_003.clone(),
            gameplay_audio.wood_heavy_004.clone(),
        ],
    });
    commands.insert_resource(MusicAudioAssets {
        playlist: vec![
            music_audio.sunlight_on_the_pond.clone(),
            music_audio.tea_in_the_orchard.clone(),
            music_audio.orchard_path_at_dawn.clone(),
        ],
    });

    // --- BuildingAssets ---
    commands.init_resource::<SelectedBuilding>();
    commands.init_resource::<ConstructionPlacementState>();
    commands.init_resource::<ConstructionPlacementPreview>();
    commands.insert_resource(BuildingAssets {
        archery: building.archery.clone(),
        barracks: building.barracks.clone(),
        campfire: building.campfire.clone(),
        campfire_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(640, 640),
            24,
            1,
            None,
            None,
        )),
        castle: building.castle.clone(),
        castle_destroyed: building.castle_destroyed.clone(),
        castle_construction: building.castle_construction.clone(),
        garden_preview: building.garden_preview.clone(),
        house_construction: building.house_construction.clone(),
        house_destroyed: building.house_destroyed.clone(),
        house1: building.house1.clone(),
        house2: building.house2.clone(),
        house3: building.house3.clone(),
        orc_house: building.orc_house.clone(),
        orc_house_destroyed: building.orc_house_destroyed.clone(),
        orc_tower: building.orc_tower.clone(),
        orc_tower_destroyed: building.orc_tower_destroyed.clone(),
        orc_tower_construction: building.orc_tower_construction.clone(),
        orc_tower_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(128, 192),
            4,
            1,
            None,
            None,
        )),
        monastery: building.monastery.clone(),
        tower: building.tower.clone(),
        tower_construction: building.tower_construction.clone(),
        tower_destroyed: building.tower_destroyed.clone(),
        tent_sheet: building.tent_sheet.clone(),
        tent_layout: atlas_layouts.add(tent_tile_atlas_layout()),
    });

    // --- CombatAssets ---
    use crate::combat::{
        DYNAMITE_FRAMES, FIRE_01_FRAMES, FIRE_02_FRAMES, FIRE_03_FRAMES, WATER_SPLASH_FRAMES,
    };
    const WATER_SPLASH_FRAME_PX: u32 = 192;
    const FIRE_01_FRAME_PX: u32 = 64;
    const FIRE_02_FRAME_PX: u32 = 64;
    const FIRE_03_FRAME_PX: u32 = 64;
    const DYNAMITE_FRAME_PX: u32 = 64;
    commands.insert_resource(CombatAssets {
        arrow: combat.arrow.clone(),
        water_splash: combat.water_splash.clone(),
        water_splash_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(WATER_SPLASH_FRAME_PX),
            WATER_SPLASH_FRAMES as u32,
            1,
            None,
            None,
        )),
        fire_01: combat.fire_01.clone(),
        fire_01_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FIRE_01_FRAME_PX),
            FIRE_01_FRAMES as u32,
            1,
            None,
            None,
        )),
        fire_02: combat.fire_02.clone(),
        fire_02_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FIRE_02_FRAME_PX),
            FIRE_02_FRAMES as u32,
            1,
            None,
            None,
        )),
        fire_03: combat.fire_03.clone(),
        fire_03_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FIRE_03_FRAME_PX),
            FIRE_03_FRAMES as u32,
            1,
            None,
            None,
        )),
        dynamite: combat.dynamite.clone(),
        dynamite_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(DYNAMITE_FRAME_PX, DYNAMITE_FRAME_PX),
            DYNAMITE_FRAMES as u32,
            1,
            None,
            None,
        )),
    });

    // --- WorldItemAssets ---
    commands.insert_resource(WorldItemAssets {
        food: world.food.clone(),
        wood: world.wood.clone(),
        stone: world.stone.clone(),
        gold: world.gold.clone(),
        skull: world.skull.clone(),
        arrow: world.arrow.clone(),
        dynamite: world.dynamite.clone(),
        dynamite_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(64, 64),
            DYNAMITE_FRAMES as u32,
            1,
            None,
            None,
        )),
        hammer: world.hammer.clone(),
        axe: world.axe.clone(),
        sword: world.sword.clone(),
        pickaxe: world.pickaxe.clone(),
    });

    // --- CropAssets ---
    const CROP_TILE_SIZE: UVec2 = UVec2::new(48, 96);
    const CROP_TILE_COLUMNS: u32 = 16;
    const CROP_TILE_ROWS: u32 = 8;
    commands.insert_resource(CropAssets {
        image: crop.image.clone(),
        layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            CROP_TILE_SIZE,
            CROP_TILE_COLUMNS,
            CROP_TILE_ROWS,
            None,
            None,
        )),
    });
    commands.init_resource::<crate::farming::WildCropSproutState>();

    // --- Terrain ---
    commands.insert_resource(TerrainTilemapAssets {
        texture: terrain.texture.clone(),
        tinywar_water_texture: terrain.tinywar_water.clone(),
        tinywar_foam_texture: terrain.tinywar_foam.clone(),
        tinywar_foam_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(192),
            16,
            1,
            None,
            None,
        )),
        tinywar_shore_texture: terrain.tinywar_shore_tiles.clone(),
    });
    commands.insert_resource(TerrainTextureFilterApplied::default());

    // --- GoldAssets ---
    commands.insert_resource(GoldAssets::from_loaded_handles(
        [
            gold.gold_stone_1.clone(),
            gold.gold_stone_2.clone(),
            gold.gold_stone_3.clone(),
            gold.gold_stone_4.clone(),
        ],
        [
            gold.gold_stone_1_highlight.clone(),
            gold.gold_stone_2_highlight.clone(),
            gold.gold_stone_3_highlight.clone(),
            gold.gold_stone_4_highlight.clone(),
        ],
        gold.mine_active.clone(),
        gold.mine_inactive.clone(),
        gold.mine_destroyed.clone(),
        &mut atlas_layouts,
    ));

    // Удаляем промежуточные коллекции, оставляем только игровые ресурсы.
    commands.remove_resource::<UiAssetCollection>();
    commands.remove_resource::<UiAudioCollection>();
    commands.remove_resource::<GameplayAudioCollection>();
    commands.remove_resource::<MusicAudioCollection>();
    commands.remove_resource::<BuildingImageCollection>();
    commands.remove_resource::<CombatImageCollection>();
    commands.remove_resource::<WorldItemImageCollection>();
    commands.remove_resource::<CropImageCollection>();
    commands.remove_resource::<TerrainImageCollection>();
    commands.remove_resource::<GoldImageCollection>();
}

fn build_loading_tracker(asset_server: &AssetServer) -> LoadingProgressTracker {
    let mut groups = Vec::new();
    for (label, paths) in [
        ("UI", UI_ASSET_PATHS),
        ("UI Audio", UI_AUDIO_PATHS),
        ("Gameplay Audio", GAMEPLAY_AUDIO_PATHS),
        ("Music", MUSIC_AUDIO_PATHS),
        ("Buildings", BUILDING_IMAGE_PATHS),
        ("Combat FX", COMBAT_IMAGE_PATHS),
        ("World Items", WORLD_ITEM_IMAGE_PATHS),
        ("Crops", CROP_IMAGE_PATHS),
        ("Terrain", TERRAIN_IMAGE_PATHS),
        ("Gold", GOLD_IMAGE_PATHS),
    ] {
        groups.push(LoadingProgressGroup {
            label,
            handles: paths
                .iter()
                .map(|path| asset_server.load_untyped(*path))
                .collect(),
        });
    }
    LoadingProgressTracker { groups }
}

fn setup_loading_screen(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load("fonts/Roboto.ttf");
    let loading_cat = asset_server.load("loading/loader_cat.json");
    commands.insert_resource(build_loading_tracker(&asset_server));

    commands.spawn((Camera2d, LoadingScreenCamera, VelloView));
    commands.spawn((
        Name::new("LoadingScreenCat"),
        LoadingScreenCat,
        VelloLottie2d(loading_cat),
        Transform::from_translation(Vec3::new(0.0, 88.0, 10.0)).with_scale(Vec3::splat(1.2)),
    ));

    commands
        .spawn((
            Name::new("LoadingScreenRoot"),
            LoadingScreenRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(24.0)),
                row_gap: Val::Px(14.0),
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|root| {
            root.spawn((
                LoadingStageText,
                Text::new("Подготавливаем загрузку…"),
                TextFont {
                    font: font.clone(),
                    font_size: 20.0,
                    ..default()
                },
                hud_text_shadow_light_fg(),
                TextColor(LOADING_TEXT_MAIN),
                Node {
                    margin: UiRect::top(Val::Px(220.0)),
                    ..default()
                },
            ));
            root.spawn((
                LoadingPercentText,
                Text::new("0%"),
                TextFont {
                    font: font.clone(),
                    font_size: 16.0,
                    ..default()
                },
                hud_text_shadow_light_fg(),
                TextColor(LOADING_TEXT_MUTED),
            ));
            root.spawn((
                Node {
                    width: Val::Px(360.0),
                    max_width: Val::Percent(92.0),
                    height: Val::Px(22.0),
                    padding: UiRect::all(Val::Px(3.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(LOADING_TRACK),
                BorderColor::all(LOADING_PANEL_BORDER),
            ))
            .with_children(|track| {
                track.spawn((
                    LoadingProgressFill,
                    Node {
                        width: Val::Percent(2.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(LOADING_FILL_START.mix(&LOADING_FILL_END, 0.35)),
                ));
            });
        });
}

fn update_loading_screen(
    _time: Res<Time>,
    app_state: Res<State<AppState>>,
    pipelines_ready: Res<PipelinesReady>,
    asset_server: Res<AssetServer>,
    tracker: Res<LoadingProgressTracker>,
    mut fill_q: Query<&mut Node, With<LoadingProgressFill>>,
    mut stage_q: Query<&mut Text, (With<LoadingStageText>, Without<LoadingPercentText>)>,
    mut percent_q: Query<&mut Text, (With<LoadingPercentText>, Without<LoadingStageText>)>,
) {
    let mut total = 0usize;
    let mut loaded = 0usize;
    let mut current_stage = "Финализируем...".to_string();

    for group in &tracker.groups {
        let mut group_loaded = 0usize;
        for handle in &group.handles {
            total += 1;
            match asset_server.get_load_state(handle.id()) {
                Some(bevy::asset::LoadState::Loaded) => {
                    loaded += 1;
                    group_loaded += 1;
                }
                Some(bevy::asset::LoadState::Failed(_)) => {
                    current_stage = format!("Ошибка загрузки: {}", group.label);
                }
                _ => {}
            }
        }
        if group_loaded < group.handles.len() {
            current_stage = format!(
                "Загрузка: {} ({}/{})",
                group.label,
                group_loaded,
                group.handles.len()
            );
            break;
        }
    }

    let base_progress = if total == 0 {
        0.0
    } else {
        loaded as f32 / total as f32
    };
    let (progress, stage_label) = if matches!(*app_state.get(), AppState::AssetWarmup) {
        (
            1.0,
            if !pipelines_ready.0 {
                "Компиляция шейдеров…".to_string()
            } else {
                "Финализация…".to_string()
            },
        )
    } else {
        (base_progress, current_stage)
    };
    let percent = (progress * 100.0).round() as i32;

    if let Ok(mut node) = fill_q.single_mut() {
        node.width = Val::Percent(progress.clamp(0.0, 1.0) * 100.0);
    }
    if let Ok(mut text) = stage_q.single_mut() {
        **text = stage_label;
    }
    if let Ok(mut text) = percent_q.single_mut() {
        **text = format!("{percent}%");
    }
}

fn cleanup_loading_screen(
    mut commands: Commands,
    roots: Query<Entity, With<LoadingScreenRoot>>,
    cameras: Query<Entity, With<LoadingScreenCamera>>,
    cats: Query<Entity, With<LoadingScreenCat>>,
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
    commands.remove_resource::<LoadingProgressTracker>();
}

fn reset_asset_warmup_progress(mut progress: ResMut<AssetWarmupProgress>) {
    progress.confirmation_frames_count = 0;
}

fn advance_to_main_menu_after_warmup(
    mut next: ResMut<NextState<AppState>>,
    pipelines_ready: Res<PipelinesReady>,
    mut progress: ResMut<AssetWarmupProgress>,
) {
    if !pipelines_ready.0 {
        progress.confirmation_frames_count = 0;
        return;
    }
    progress.confirmation_frames_count += 1;
    if progress.confirmation_frames_count >= progress.confirmation_frames_target {
        next.set(AppState::MainMenu);
    }
}

/// Подключение загрузки и перехода в состояние игры.
pub struct AssetLoadingPlugin;

impl Plugin for AssetLoadingPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(PipelinesReadyPlugin)
            .init_resource::<AssetWarmupProgress>()
            .init_state::<AppState>()
            .add_systems(OnEnter(AppState::AssetLoading), setup_loading_screen)
            .add_systems(OnEnter(AppState::AssetWarmup), reset_asset_warmup_progress)
            .add_systems(
                Update,
                (
                    update_loading_screen.run_if(in_asset_loading_or_warmup),
                    advance_to_main_menu_after_warmup.run_if(in_state(AppState::AssetWarmup)),
                ),
            )
            .add_systems(OnExit(AppState::AssetLoading), merge_loaded_asset_resources)
            .add_systems(OnExit(AppState::AssetWarmup), cleanup_loading_screen)
            .add_loading_state(
                LoadingState::new(AppState::AssetLoading)
                    .continue_to_state(AppState::AssetWarmup)
                    .load_collection::<UiAssetCollection>()
                    .load_collection::<UiAudioCollection>()
                    .load_collection::<GameplayAudioCollection>()
                    .load_collection::<MusicAudioCollection>()
                    .load_collection::<BuildingImageCollection>()
                    .load_collection::<CombatImageCollection>()
                    .load_collection::<WorldItemImageCollection>()
                    .load_collection::<CropImageCollection>()
                    .load_collection::<TerrainImageCollection>()
                    .load_collection::<GoldImageCollection>(),
            );
    }
}
