use bevy::prelude::*;
use strum::EnumMessage;
use strum_macros::{EnumIter, EnumMessage};

use crate::map::{CELL_SIZE, MapGridDimensions, cell_center_local};
use crate::resources::{FactionKind, PlayerId, Stockpile};

use super::constants::*;

#[derive(Resource, Default, Clone, Copy)]
pub struct SelectedBuilding(pub Option<Entity>);

#[derive(Resource, Default, Clone, Copy)]
pub struct ConstructionPlacementState {
    pub selected_kind: Option<BuildingKind>,
}

#[derive(Resource, Clone, Copy, Debug)]
pub struct ConstructionPlacementPreview {
    pub active: bool,
    pub footprint: UVec2,
    pub valid: bool,
}

impl Default for ConstructionPlacementPreview {
    fn default() -> Self {
        Self {
            active: false,
            footprint: UVec2::ONE,
            valid: false,
        }
    }
}

#[derive(Message, Clone, Copy, Debug)]
pub struct RequestConstructionSite {
    pub owner: PlayerId,
    pub kind: BuildingKind,
    pub origin: IVec2,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, EnumMessage, EnumIter, serde::Serialize, serde::Deserialize,
)]
pub enum BuildingKind {
    #[strum(message = "Archery")]
    Archery,
    #[strum(message = "Barracks")]
    Barracks,
    #[strum(message = "Bed")]
    Bed,
    #[strum(message = "Campfire")]
    Campfire,
    #[strum(message = "Castle")]
    Castle,
    #[strum(message = "Garden")]
    Garden,
    #[strum(message = "House")]
    House,
    #[strum(message = "Orc House")]
    OrcHouse,
    #[strum(message = "Orc Tower")]
    OrcTower,
    #[strum(message = "Monastery")]
    Monastery,
    #[strum(message = "Tent")]
    Tent,
    #[strum(message = "Tower")]
    Tower,
}

impl BuildingKind {
    pub fn label(self) -> &'static str {
        self.get_message()
            .expect("BuildingKind message must be defined")
    }
}

pub const fn building_faction_kind(kind: BuildingKind) -> FactionKind {
    match kind {
        BuildingKind::Archery
        | BuildingKind::Barracks
        | BuildingKind::Bed
        | BuildingKind::Campfire
        | BuildingKind::Castle
        | BuildingKind::Garden
        | BuildingKind::House
        | BuildingKind::Monastery
        | BuildingKind::Tent
        | BuildingKind::Tower => FactionKind::Human,
        BuildingKind::OrcHouse | BuildingKind::OrcTower => FactionKind::Orc,
    }
}

pub const fn can_faction_building(kind: BuildingKind, faction_kind: FactionKind) -> bool {
    match kind {
        BuildingKind::Campfire => matches!(faction_kind, FactionKind::Human | FactionKind::Orc),
        BuildingKind::Archery
        | BuildingKind::Barracks
        | BuildingKind::Bed
        | BuildingKind::Castle
        | BuildingKind::House
        | BuildingKind::Monastery
        | BuildingKind::Tower => matches!(faction_kind, FactionKind::Human),
        BuildingKind::Garden => matches!(faction_kind, FactionKind::Human | FactionKind::Orc),
        BuildingKind::Tent => matches!(faction_kind, FactionKind::Human | FactionKind::Orc),
        BuildingKind::OrcHouse | BuildingKind::OrcTower => matches!(faction_kind, FactionKind::Orc),
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BuildCost {
    pub food: u32,
    pub wood: u32,
    pub stone: u32,
    pub gold: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct BuildingDefinition {
    pub kind: BuildingKind,
    pub name: &'static str,
    pub description: &'static str,
    pub footprint: UVec2,
    pub build_cost: BuildCost,
    pub build_time_secs: f32,
    pub min_level: u8,
    pub max_level: u8,
}

impl BuildingDefinition {
    pub const fn archery() -> Self {
        Self {
            kind: BuildingKind::Archery,
            name: "Archery",
            description: "Легкая тренировочная площадка с мишенями и стойками для оружия. Позволяет в будущем производить лучников и уже сейчас развивает навык дальнего боя. Чем выше уровень здания, тем быстрее идет обучение и тем выше потолок профильного навыка.",
            footprint: UVec2::new(3, 3),
            build_cost: BuildCost {
                food: 0,
                wood: 140,
                stone: 60,
                gold: 10,
            },
            build_time_secs: ARCHERY_BUILD_TIME_SECS,
            min_level: 0,
            max_level: 10,
        }
    }

    pub const fn barracks() -> Self {
        Self {
            kind: BuildingKind::Barracks,
            name: "Barracks",
            description: "Военное здание для размещения и подготовки солдат. Позволяет в будущем производить бойцов ближнего боя и уже сейчас ускоряет тренировку melee-навыка. Чем выше уровень здания, тем быстрее идет подготовка и тем выше потолок профильного навыка.",
            footprint: UVec2::new(3, 3),
            build_cost: BuildCost {
                food: 0,
                wood: 170,
                stone: 80,
                gold: 16,
            },
            build_time_secs: BARRACKS_BUILD_TIME_SECS,
            min_level: 0,
            max_level: 10,
        }
    }

    pub const fn bed() -> Self {
        Self {
            kind: BuildingKind::Bed,
            name: "Bed",
            description: "Деревянная кровать для отдыха поселенцев. Улучшает восстановление и комфорт при отдыхе.",
            footprint: UVec2::ONE,
            build_cost: BuildCost {
                food: 0,
                wood: 20,
                stone: 0,
                gold: 0,
            },
            build_time_secs: 5.0,
            min_level: 0,
            max_level: 1,
        }
    }

    pub const fn castle() -> Self {
        Self {
            kind: BuildingKind::Castle,
            name: "Castle",
            description: "Главная крепость поселения. Выступает центральным складом, задает максимальный уровень военных зданий и определяет общий уровень развития базы. С ростом уровня крепость становится прочнее и расширяет вместимость ресурсов.",
            footprint: UVec2::new(5, 4),
            build_cost: BuildCost {
                food: 0,
                wood: 320,
                stone: 240,
                gold: 80,
            },
            build_time_secs: CASTLE_BUILD_TIME_SECS,
            min_level: 0,
            max_level: CASTLE_MAX_LEVEL,
        }
    }

    pub const fn house() -> Self {
        Self {
            kind: BuildingKind::House,
            name: "House",
            description: "Жилой дом для поселенцев. Вмещает до пяти жителей, дает место для сна и усиливает восстановление во время отдыха. Пока не имеет апгрейдов и служит базовой жилой ячейкой поселения.",
            footprint: UVec2::ONE,
            build_cost: BuildCost {
                food: 0,
                wood: 90,
                stone: 24,
                gold: 0,
            },
            build_time_secs: HOUSE_BUILD_TIME_SECS,
            min_level: 0,
            max_level: 1,
        }
    }

    pub const fn tent() -> Self {
        Self {
            kind: BuildingKind::Tent,
            name: "Tent",
            description: "Полевая палатка на одного поселенца. Занимает одну клетку; спрайт собран из четырёх тайлов (анимация). Дешевле дома, без апгрейдов.",
            footprint: UVec2::ONE,
            build_cost: BuildCost {
                food: 0,
                wood: 36,
                stone: 6,
                gold: 0,
            },
            build_time_secs: TENT_BUILD_TIME_SECS,
            min_level: 0,
            max_level: 1,
        }
    }

    pub const fn garden() -> Self {
        Self {
            kind: BuildingKind::Garden,
            name: "Garden",
            description: "Огороженный огород 4x4 для выращивания культур и пересадки найденных побегов. Даёт устойчивый источник еды и оставляет клетки внутри под посадку и повторный сбор урожая.",
            footprint: UVec2::new(4, 4),
            build_cost: BuildCost {
                food: 0,
                wood: 36,
                stone: 4,
                gold: 0,
            },
            build_time_secs: CAMPFIRE_BUILD_TIME_SECS * 1.35,
            min_level: 0,
            max_level: 1,
        }
    }

    pub const fn orc_house() -> Self {
        Self {
            kind: BuildingKind::OrcHouse,
            name: "Orc House",
            description: "Грубый деревянный дом орков из досок и трофеев. Работает как базовое жильё, но при разрушении остаётся на карте в виде разбитой хижины, а не исчезает сразу.",
            footprint: UVec2::ONE,
            build_cost: BuildCost {
                food: 0,
                wood: 110,
                stone: 18,
                gold: 0,
            },
            build_time_secs: ORC_HOUSE_BUILD_TIME_SECS,
            min_level: 0,
            max_level: 1,
        }
    }

    pub const fn orc_tower() -> Self {
        Self {
            kind: BuildingKind::OrcTower,
            name: "Orc Tower",
            description: "Деревянная сторожевая вышка орков. Быстрее и дешевле человеческой башни, может быть занята одним дозорным и после разрушения остаётся на карте как руина.",
            footprint: UVec2::ONE,
            build_cost: BuildCost {
                food: 0,
                wood: 120,
                stone: 70,
                gold: 8,
            },
            build_time_secs: ORC_TOWER_BUILD_TIME_SECS,
            min_level: 0,
            max_level: 1,
        }
    }

    pub const fn tower() -> Self {
        Self {
            kind: BuildingKind::Tower,
            name: "Tower",
            description: "Крепкая наблюдательная башня для одного дозорного. Гарнизонный NPC получает +150% к дальности обзора. Башня медленно строится, очень прочна и требует много камня для возведения и апгрейдов.",
            footprint: UVec2::ONE,
            build_cost: BuildCost {
                food: 0,
                wood: 70,
                stone: 260,
                gold: 20,
            },
            build_time_secs: TOWER_BUILD_TIME_SECS,
            min_level: 0,
            max_level: TOWER_MAX_LEVEL,
        }
    }

    pub const fn monastery() -> Self {
        Self {
            kind: BuildingKind::Monastery,
            name: "Monastery",
            description: "Тихий каменный монастырь с кельями и внутренним двором. Нужен для будущего производства монахов и стоит заметно дороже обычных военных зданий. Это тяжелое опорное строение без апгрейдов: строится долго, занимает 3x3 клетки и требует солидный запас ресурсов.",
            footprint: UVec2::new(3, 3),
            build_cost: BuildCost {
                food: 0,
                wood: 220,
                stone: 180,
                gold: 42,
            },
            build_time_secs: MONASTERY_BUILD_TIME_SECS,
            min_level: 0,
            max_level: 1,
        }
    }

    pub const fn campfire() -> Self {
        Self {
            kind: BuildingKind::Campfire,
            name: "Campfire",
            description: "Простой костёр поселения. Даёт локальный свет ночью, будет использоваться для приготовления пищи и в будущем станет источником тепла. Базовая утилитарная постройка без апгрейдов.",
            footprint: UVec2::ONE,
            build_cost: BuildCost {
                food: 0,
                wood: 24,
                stone: 6,
                gold: 0,
            },
            build_time_secs: CAMPFIRE_BUILD_TIME_SECS,
            min_level: 0,
            max_level: 1,
        }
    }
}

impl BuildCost {
    pub fn can_afford(&self, stockpile: &Stockpile) -> bool {
        stockpile.food >= self.food
            && stockpile.wood >= self.wood
            && stockpile.stone >= self.stone
            && stockpile.gold >= self.gold
    }

    pub fn subtract_from(&self, stockpile: &mut Stockpile) {
        stockpile.food -= self.food;
        stockpile.wood -= self.wood;
        stockpile.stone -= self.stone;
        stockpile.gold -= self.gold;
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct Building {
    pub kind: BuildingKind,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct BuildingLevel(pub u8);

#[derive(Component, Clone, Copy, Debug)]
pub struct BuildingUpgrade {
    pub target_level: u8,
    pub progress_secs: f32,
    pub required_secs: f32,
}

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct AncientArtifact;

#[derive(Component, Clone, Copy, Debug)]
pub struct BuildingFootprint {
    pub origin: IVec2,
    pub size: UVec2,
}

impl BuildingFootprint {
    pub fn cells(self) -> impl Iterator<Item = IVec2> {
        let origin = self.origin;
        let size = self.size;
        (0..size.y as i32)
            .flat_map(move |dy| (0..size.x as i32).map(move |dx| origin + IVec2::new(dx, dy)))
    }

    pub fn center_world(self, grid: &MapGridDimensions) -> Vec2 {
        let min = cell_center_local(self.origin, grid) - CELL_SIZE * 0.5;
        min + self.size.as_vec2() * CELL_SIZE * 0.5
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct ConstructionSite {
    pub kind: BuildingKind,
    pub owner: PlayerId,
    pub progress_secs: f32,
    pub resources_reserved: bool,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct ArcheryRangeTraining;

#[derive(Component, Clone, Copy, Debug)]
pub struct BarracksTraining;

#[derive(Component, Clone, Copy, Debug)]
pub struct CastleCore;

#[derive(Component, Clone, Copy, Debug)]
pub struct GardenPlot;

#[derive(Component, Clone, Copy, Debug)]
pub struct HouseResidence {
    pub capacity: u8,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct MonasteryResidence {
    pub capacity: u8,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct TowerWatchpost {
    pub capacity: u8,
}

#[derive(Component, Debug)]
pub struct OrcTowerAnimation {
    pub timer: Timer,
}

#[derive(Component, Debug)]
pub struct CampfireAnimation {
    pub timer: Timer,
}

/// Часть визуала палатки: один из четырёх тайлов 2×2 (см. main_tiles kind=tent, position 1–4).
#[derive(Component, Debug, Clone, Copy)]
pub struct TentTilePart;

#[derive(Component, Clone, Copy, Debug)]
pub struct CampfireLightSource {
    pub radius: f32,
}

#[derive(Component, Debug)]
pub struct CampfireLightVisual;

#[derive(Component, Clone, Copy, Debug)]
pub struct StationedAt(pub Entity);

#[derive(Component, Clone, Copy, Debug)]
pub struct AssignedBarracks(pub Entity);

#[derive(Component, Clone, Copy, Debug)]
pub struct AssignedArcheryRange(pub Entity);

#[derive(Component, Clone, Debug)]
pub struct BuildingBurning {
    pub damage_per_tick: u32,
    pub tick_timer: Timer,
    pub duration: Timer,
}

impl BuildingBurning {
    pub fn new() -> Self {
        Self {
            damage_per_tick: BUILDING_BURN_DAMAGE_PER_TICK,
            tick_timer: Timer::from_seconds(BUILDING_BURN_TICK_SECS, TimerMode::Repeating),
            duration: Timer::from_seconds(BUILDING_BURN_DURATION_SECS, TimerMode::Once),
        }
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct HouseVariant(pub u8);

#[derive(Component)]
pub struct BuildingPanelRoot;

#[derive(Component)]
pub struct ConstructionPlacementGhost;

#[derive(Component)]
pub struct BuildingTitleText;

#[derive(Component)]
pub struct BuildingDescriptionText;

#[derive(Component)]
pub struct BuildingLevelText;

#[derive(Component)]
pub struct BuildingUpgradeCostList;

#[derive(Component)]
pub struct BuildingUpgradeButton;

#[derive(Component)]
pub struct BuildingUpgradeButtonLabel;

#[derive(Component)]
pub struct BuildingUpgradeButtonStatus;

#[derive(Component)]
pub struct BuildingUpgradeFoodCostText;

#[derive(Component)]
pub struct BuildingUpgradeWoodCostText;

#[derive(Component)]
pub struct BuildingUpgradeStoneCostText;

#[derive(Component)]
pub struct BuildingUpgradeGoldCostText;
