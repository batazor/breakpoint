use crate::map::CELL_SIZE;

pub(crate) const ARCHERY_WORLD_WIDTH: f32 = CELL_SIZE.x * 3.0;
pub(crate) const ARCHERY_BUILD_TIME_SECS: f32 = 28.0;
pub(crate) const ARCHERY_UPGRADE_TIME_BASE_SECS: f32 = 18.0;
pub(crate) const ARCHERY_SITE_Z: f32 = 1.62;
pub(crate) const ARCHERY_BUILDING_Z: f32 = 1.69;
pub(crate) const ARCHERY_MIN_SHOOTING_CAP: u8 = 4;
pub(crate) const BARRACKS_BUILD_TIME_SECS: f32 = 34.0;
pub(crate) const BARRACKS_UPGRADE_TIME_BASE_SECS: f32 = 20.0;
pub(crate) const BARRACKS_MIN_MELEE_CAP: u8 = 4;
pub(crate) const MONASTERY_WORLD_WIDTH: f32 = CELL_SIZE.x * 3.0;
pub(crate) const CAMPFIRE_WORLD_WIDTH: f32 = CELL_SIZE.x * 1.2;
pub(crate) const MONASTERY_BUILD_TIME_SECS: f32 = 48.0;
pub(crate) const CAMPFIRE_BUILD_TIME_SECS: f32 = 10.0;
pub(crate) const CASTLE_WORLD_WIDTH: f32 = CELL_SIZE.x * 5.0;
pub(crate) const HOUSE_WORLD_WIDTH: f32 = CELL_SIZE.x * 1.0;
pub(crate) const ORC_HOUSE_WORLD_WIDTH: f32 = CELL_SIZE.x * 1.0;
pub(crate) const TENT_WORLD_WIDTH: f32 = CELL_SIZE.x * 1.0;
pub(crate) const TOWER_WORLD_WIDTH: f32 = CELL_SIZE.x * 1.0;
pub(crate) const ORC_TOWER_WORLD_WIDTH: f32 = CELL_SIZE.x * 1.0;
pub(crate) const CASTLE_BUILD_TIME_SECS: f32 = 52.0;
pub(crate) const HOUSE_BUILD_TIME_SECS: f32 = 18.0;
pub(crate) const TENT_BUILD_TIME_SECS: f32 = 12.0;
pub(crate) const ORC_HOUSE_BUILD_TIME_SECS: f32 = 20.0;
pub(crate) const TOWER_BUILD_TIME_SECS: f32 = 42.0;
pub(crate) const ORC_TOWER_BUILD_TIME_SECS: f32 = 34.0;
pub(crate) const CASTLE_UPGRADE_TIME_BASE_SECS: f32 = 28.0;
pub(crate) const TOWER_UPGRADE_TIME_BASE_SECS: f32 = 24.0;
pub(crate) const CASTLE_MAX_LEVEL: u8 = 5;
pub(crate) const TOWER_MAX_LEVEL: u8 = 5;
pub(crate) const HOUSE_CAPACITY: u8 = 5;
/// Вместимость палатки (одна клетка, один житель).
pub(crate) const TENT_CAPACITY: u8 = 1;
pub(crate) const MONASTERY_CAPACITY: u8 = 3;
pub(crate) const TOWER_GARRISON_CAPACITY: u8 = 1;
pub(crate) const TOWER_VISION_MULTIPLIER: f32 = 2.5;
pub(crate) const BUILDING_PANEL_WIDTH: f32 = 340.0;
/// Размер иконки ресурса в плашке стоимости апгрейда (еда/дерево/камень).
pub(crate) const BUILDING_COST_ICON_SIZE: f32 = 28.0;
/// Золото — тот же ассет, что в HUD; в строке стоимости показываем в 3×.
pub(crate) const BUILDING_COST_GOLD_ICON_SIZE: f32 = BUILDING_COST_ICON_SIZE * 3.0;
/// Минимальная высота строки «Food/Wood/Stone/Gold» (строка с золотом выше из‑за крупной иконки).
pub(crate) const BUILDING_COST_ROW_HEIGHT: f32 = 40.0;
pub(crate) const CONSTRUCTION_SITE_HP: u32 = 220;
pub(crate) const ARCHERY_BUILDING_HP: u32 = 420;
pub(crate) const BARRACKS_BUILDING_HP: u32 = 480;
pub(crate) const MONASTERY_BUILDING_HP: u32 = 560;
pub(crate) const CAMPFIRE_BUILDING_HP: u32 = 120;
pub(crate) const CASTLE_BUILDING_HP: u32 = 900;
pub(crate) const HOUSE_BUILDING_HP: u32 = 260;
pub(crate) const TENT_BUILDING_HP: u32 = 180;
pub(crate) const ORC_HOUSE_BUILDING_HP: u32 = 280;
pub(crate) const TOWER_BUILDING_HP: u32 = 1250;
pub(crate) const ORC_TOWER_BUILDING_HP: u32 = 820;
pub(crate) const TOWER_HP_PER_LEVEL: u32 = 260;
pub(crate) const ORC_TOWER_IDLE_FPS: f32 = 5.0;
pub(crate) const CAMPFIRE_IDLE_FPS: f32 = 10.0;
pub(crate) const CAMPFIRE_LIGHT_RADIUS: f32 = CELL_SIZE.x * 3.2;
pub(crate) const ORC_TOWER_RUIN_COUNT: usize = 4;
pub(crate) const ORC_HOUSE_RUIN_COUNT: usize = 5;
pub(crate) const CASTLE_RUIN_COUNT: usize = 2;
pub(crate) const CASTLE_RUIN_WOOD_MIN: u32 = 50;
pub(crate) const CASTLE_RUIN_WOOD_MAX: u32 = 90;
pub(crate) const CASTLE_RUIN_STONE_MIN: u32 = 80;
pub(crate) const CASTLE_RUIN_STONE_MAX: u32 = 140;
/// Мировой радиус: NPC вносит вклад в стройку только рядом с площадкой (как у шахты в `gold.rs`).
pub(crate) const CONSTRUCTION_SITE_WORK_RANGE: f32 = CELL_SIZE.x * 2.0;

pub(crate) const PLACEMENT_GHOST_Z: f32 = 2.3;
pub(crate) const BUILDING_BURN_DAMAGE_PER_TICK: u32 = 3;
pub(crate) const BUILDING_BURN_TICK_SECS: f32 = 1.0;
pub(crate) const BUILDING_BURN_DURATION_SECS: f32 = 7.0;
