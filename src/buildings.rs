//! Первые здания и стройплощадки.

#![allow(dead_code)]

use bevy::{prelude::*, ui::FocusPolicy};
use game_types::{GameBalance, Hp, Vision};
use sheep::MoverOccupancy;

use crate::time_of_day::GameClock;
use crate::{
    bushes::Bush,
    hud::{
        DeveloperMode, HudPointerBlock, HudScrollArea, LocalPlayerId, SelectedActor,
        UiPointerBlocker,
    },
    inventory::{EquippedTool, ItemKind},
    map::{
        CELL_SIZE, GRID_CELLS, HoveredCell, MapRootEntity, TileKind, TileMap, YSort,
        cell_center_local, world_pos_to_cell,
    },
    npcs::{Npc, NpcBuildPower, NpcKind, NpcSkills, NpcWorkFx, ResidentOf, Sleep},
    npcs::{NpcMotion, NpcMotionGoal},
    resources::{
        FactionDiplomacy, FactionDiplomacyStatus, FactionPower, Player, PlayerId, Stockpile,
        effective_ai_status_between,
    },
    rocks::Rock,
    trees::Tree,
    ui_assets::UiAssets,
};

const ARCHERY_WORLD_WIDTH: f32 = CELL_SIZE.x * 3.0;
const ARCHERY_BUILD_TIME_SECS: f32 = 28.0;
const ARCHERY_UPGRADE_TIME_BASE_SECS: f32 = 18.0;
const ARCHERY_SITE_Z: f32 = 1.62;
const ARCHERY_BUILDING_Z: f32 = 1.69;
const ARCHERY_MIN_SHOOTING_CAP: u8 = 4;
const BARRACKS_BUILD_TIME_SECS: f32 = 34.0;
const BARRACKS_UPGRADE_TIME_BASE_SECS: f32 = 20.0;
const BARRACKS_MIN_MELEE_CAP: u8 = 4;
const MONASTERY_WORLD_WIDTH: f32 = CELL_SIZE.x * 3.0;
const MONASTERY_BUILD_TIME_SECS: f32 = 48.0;
const CASTLE_WORLD_WIDTH: f32 = CELL_SIZE.x * 5.0;
const HOUSE_WORLD_WIDTH: f32 = CELL_SIZE.x * 1.0;
const TOWER_WORLD_WIDTH: f32 = CELL_SIZE.x * 1.0;
const CASTLE_BUILD_TIME_SECS: f32 = 52.0;
const HOUSE_BUILD_TIME_SECS: f32 = 18.0;
const TOWER_BUILD_TIME_SECS: f32 = 42.0;
const CASTLE_UPGRADE_TIME_BASE_SECS: f32 = 28.0;
const TOWER_UPGRADE_TIME_BASE_SECS: f32 = 24.0;
const CASTLE_MAX_LEVEL: u8 = 5;
const TOWER_MAX_LEVEL: u8 = 5;
const HOUSE_CAPACITY: u8 = 5;
const MONASTERY_CAPACITY: u8 = 3;
const TOWER_GARRISON_CAPACITY: u8 = 1;
const TOWER_VISION_MULTIPLIER: f32 = 2.5;
const BUILDING_PANEL_WIDTH: f32 = 340.0;
const BUILDING_COST_ICON_SIZE: f32 = 28.0;
const BUILDING_COST_GOLD_ICON_SIZE: f32 = 84.0;
const CONSTRUCTION_SITE_HP: u32 = 220;
const ARCHERY_BUILDING_HP: u32 = 420;
const BARRACKS_BUILDING_HP: u32 = 480;
const MONASTERY_BUILDING_HP: u32 = 560;
const CASTLE_BUILDING_HP: u32 = 900;
const HOUSE_BUILDING_HP: u32 = 260;
const TOWER_BUILDING_HP: u32 = 1250;
const TOWER_HP_PER_LEVEL: u32 = 260;
const PLACEMENT_GHOST_Z: f32 = 2.3;
const BUILDING_BURN_DAMAGE_PER_TICK: u32 = 3;
const BUILDING_BURN_TICK_SECS: f32 = 1.0;
const BUILDING_BURN_DURATION_SECS: f32 = 7.0;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildingKind {
    Archery,
    Barracks,
    Castle,
    House,
    Monastery,
    Tower,
}

impl BuildingKind {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Archery => "Archery",
            Self::Barracks => "Barracks",
            Self::Castle => "Castle",
            Self::House => "House",
            Self::Monastery => "Monastery",
            Self::Tower => "Tower",
        }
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

    pub fn center_world(self) -> Vec2 {
        let min = cell_center_local(self.origin) - CELL_SIZE * 0.5;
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

#[derive(Resource, Clone)]
pub struct BuildingAssets {
    pub archery: Handle<Image>,
    pub barracks: Handle<Image>,
    pub castle: Handle<Image>,
    pub house1: Handle<Image>,
    pub house2: Handle<Image>,
    pub house3: Handle<Image>,
    pub monastery: Handle<Image>,
    pub tower: Handle<Image>,
}

fn building_world_size(kind: BuildingKind) -> Vec2 {
    match kind {
        BuildingKind::Archery => {
            Vec2::new(ARCHERY_WORLD_WIDTH, ARCHERY_WORLD_WIDTH * (256.0 / 192.0))
        }
        BuildingKind::Barracks => {
            Vec2::new(ARCHERY_WORLD_WIDTH, ARCHERY_WORLD_WIDTH * (256.0 / 192.0))
        }
        BuildingKind::Castle => Vec2::new(CASTLE_WORLD_WIDTH, CASTLE_WORLD_WIDTH * (256.0 / 320.0)),
        BuildingKind::House => Vec2::new(HOUSE_WORLD_WIDTH, HOUSE_WORLD_WIDTH * (192.0 / 128.0)),
        BuildingKind::Monastery => Vec2::new(
            MONASTERY_WORLD_WIDTH,
            MONASTERY_WORLD_WIDTH * (256.0 / 192.0),
        ),
        BuildingKind::Tower => Vec2::new(TOWER_WORLD_WIDTH, TOWER_WORLD_WIDTH * (192.0 / 128.0)),
    }
}

fn building_sprite(kind: BuildingKind, image: Handle<Image>, alpha: f32) -> Sprite {
    let mut sprite = Sprite {
        image,
        custom_size: Some(building_world_size(kind)),
        ..default()
    };
    sprite.color = Color::srgba(1.0, 1.0, 1.0, alpha);
    sprite
}

pub fn setup_building_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.init_resource::<SelectedBuilding>();
    commands.init_resource::<ConstructionPlacementState>();
    commands.init_resource::<ConstructionPlacementPreview>();
    commands.insert_resource(BuildingAssets {
        archery: asset_server.load("buildings/Archery.png"),
        barracks: asset_server.load("buildings/Barracks.png"),
        castle: asset_server.load("buildings/Castle.png"),
        house1: asset_server.load("buildings/House1.png"),
        house2: asset_server.load("buildings/House2.png"),
        house3: asset_server.load("buildings/House3.png"),
        monastery: asset_server.load("buildings/Monastery.png"),
        tower: asset_server.load("buildings/Tower.png"),
    });
}

pub fn setup_building_hud(
    mut commands: Commands,
    ui_assets: Res<UiAssets>,
    asset_server: Res<AssetServer>,
) {
    let food_icon = asset_server.load("hud/Meat_Resource.png");
    let wood_icon = asset_server.load("hud/Wood_Resource.png");
    let stone_icon = asset_server.load("hud/Stone_Resource.png");
    let gold_icon = asset_server.load("hud/Gold_Resource.png");

    commands
        .spawn((
            Name::new("BuildingPanel"),
            BuildingPanelRoot,
            UiPointerBlocker,
            Visibility::Hidden,
            Interaction::default(),
            FocusPolicy::Block,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                right: Val::Px(12.0),
                width: Val::Px(BUILDING_PANEL_WIDTH),
                max_height: Val::Vh(92.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                padding: UiRect::all(Val::Px(12.0)),
                border: UiRect::all(Val::Px(2.0)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
            HudScrollArea,
            BackgroundColor(Color::srgba(0.09, 0.08, 0.06, 0.95)),
            BorderColor::all(Color::srgb(0.70, 0.57, 0.20)),
        ))
        .with_children(|parent| {
            parent.spawn((
                BuildingTitleText,
                Text::new("Building"),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::srgb(0.98, 0.92, 0.72)),
            ));
            parent.spawn((
                BuildingLevelText,
                Text::new("Level"),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::srgb(0.90, 0.84, 0.68)),
            ));
            parent.spawn((
                BuildingDescriptionText,
                Text::new("Description"),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgb(0.84, 0.82, 0.76)),
            ));
            parent
                .spawn((
                    Name::new("BuildingUpgradeCostList"),
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.0),
                        margin: UiRect::top(Val::Px(4.0)),
                        ..default()
                    },
                ))
                .with_children(|list| {
                    spawn_building_cost_row(
                        list,
                        "Food",
                        food_icon,
                        ui_assets.font.clone(),
                        BUILDING_COST_ICON_SIZE,
                        BuildingUpgradeFoodCostText,
                    );
                    spawn_building_cost_row(
                        list,
                        "Wood",
                        wood_icon,
                        ui_assets.font.clone(),
                        BUILDING_COST_ICON_SIZE,
                        BuildingUpgradeWoodCostText,
                    );
                    spawn_building_cost_row(
                        list,
                        "Stone",
                        stone_icon,
                        ui_assets.font.clone(),
                        BUILDING_COST_ICON_SIZE,
                        BuildingUpgradeStoneCostText,
                    );
                    spawn_building_cost_row(
                        list,
                        "Gold",
                        gold_icon,
                        ui_assets.font.clone(),
                        BUILDING_COST_GOLD_ICON_SIZE,
                        BuildingUpgradeGoldCostText,
                    );
                });
            parent
                .spawn((
                    BuildingUpgradeButton,
                    UiPointerBlocker,
                    Button,
                    Node {
                        width: Val::Percent(100.0),
                        min_height: Val::Px(64.0),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::FlexStart,
                        border: UiRect::all(Val::Px(1.0)),
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                        margin: UiRect::top(Val::Px(8.0)),
                        row_gap: Val::Px(4.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.28, 0.22, 0.08, 0.96)),
                    BorderColor::all(Color::srgb(0.76, 0.63, 0.24)),
                ))
                .with_children(|button| {
                    button.spawn((
                        BuildingUpgradeButtonLabel,
                        Text::new("Upgrade"),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 20.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.98, 0.94, 0.80)),
                    ));
                    button.spawn((
                        BuildingUpgradeButtonStatus,
                        Text::new("Status"),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 14.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.84, 0.82, 0.76)),
                    ));
                });
        });
}

pub fn setup_construction_placement_ghost(mut commands: Commands, map_root: Res<MapRootEntity>) {
    let ghost = commands
        .spawn((
            Name::new("ConstructionPlacementGhost"),
            ConstructionPlacementGhost,
            Sprite {
                color: Color::srgba(1.0, 1.0, 1.0, 0.0),
                ..default()
            },
            Transform::from_translation(Vec3::new(0.0, 0.0, PLACEMENT_GHOST_Z)),
            Visibility::Hidden,
            YSort {
                base_z: PLACEMENT_GHOST_Z,
            },
        ))
        .id();
    commands.entity(map_root.0).add_child(ghost);
}

fn spawn_building_cost_row<T: Component>(
    parent: &mut ChildSpawnerCommands,
    label: &'static str,
    icon: Handle<Image>,
    font: Handle<Font>,
    icon_size: f32,
    marker: T,
) {
    parent
        .spawn((
            Name::new(format!("BuildingCostRow{label}")),
            Node {
                width: Val::Percent(100.0),
                min_height: Val::Px(icon_size.max(34.0) + 6.0),
                padding: UiRect::new(
                    Val::Px(icon_size + 14.0),
                    Val::Px(8.0),
                    Val::Px(4.0),
                    Val::Px(4.0),
                ),
                align_items: AlignItems::Center,
                position_type: PositionType::Relative,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.14, 0.12, 0.09, 0.86)),
            BorderColor::all(Color::srgb(0.36, 0.31, 0.24)),
        ))
        .with_children(|row| {
            row.spawn((
                Name::new(format!("BuildingCostIcon{label}")),
                ImageNode::new(icon),
                Node {
                    width: Val::Px(icon_size),
                    height: Val::Px(icon_size),
                    position_type: PositionType::Absolute,
                    left: Val::Px(4.0),
                    top: Val::Px(3.0),
                    ..default()
                },
            ));
            row.spawn((
                marker,
                Text::new(format!("{label}: 0 / 0")),
                TextFont {
                    font,
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgb(0.92, 0.90, 0.82)),
            ));
        });
}

pub fn setup_demo_building_sites(
    mut commands: Commands,
    assets: Res<BuildingAssets>,
    map_root: Res<MapRootEntity>,
    tilemap: Res<TileMap>,
    occupancy: Res<MoverOccupancy>,
    tree_q: Query<(Entity, &Transform), With<Tree>>,
    bush_q: Query<(Entity, &Transform), With<Bush>>,
    rock_q: Query<(Entity, &Transform), With<Rock>>,
) {
    let mut blocked = std::collections::HashSet::new();
    for kind in [
        BuildingKind::Castle,
        BuildingKind::Archery,
        BuildingKind::Barracks,
        BuildingKind::House,
        BuildingKind::Monastery,
        BuildingKind::Tower,
    ] {
        let definition = building_definition(kind);
        let Some(origin) =
            find_building_site_cell(&tilemap, &occupancy, definition.footprint, &blocked)
        else {
            continue;
        };
        let footprint = BuildingFootprint {
            origin,
            size: definition.footprint,
        };
        let footprint_cells: std::collections::HashSet<_> = footprint.cells().collect();
        blocked.extend(footprint_cells.iter().copied());

        for (entity, tf) in &tree_q {
            if world_pos_to_cell(tf.translation.truncate())
                .is_some_and(|cell| footprint_cells.contains(&cell))
            {
                commands.entity(entity).despawn();
            }
        }
        for (entity, tf) in &bush_q {
            if world_pos_to_cell(tf.translation.truncate())
                .is_some_and(|cell| footprint_cells.contains(&cell))
            {
                commands.entity(entity).despawn();
            }
        }
        for (entity, tf) in &rock_q {
            if world_pos_to_cell(tf.translation.truncate())
                .is_some_and(|cell| footprint_cells.contains(&cell))
            {
                commands.entity(entity).despawn();
            }
        }

        let center = footprint.center_world();
        let site = commands.spawn_empty().id();
        spawn_construction_site_components(
            &mut commands,
            site,
            PlayerId(0),
            kind,
            definition,
            footprint,
            center,
        );
        let house_variant = if matches!(kind, BuildingKind::House) {
            Some(HouseVariant(
                ((origin.x * 31 + origin.y * 17).rem_euclid(3) + 1) as u8,
            ))
        } else {
            None
        };
        if let Some(variant) = house_variant {
            commands.entity(site).insert(variant);
        }
        let ghost = commands
            .spawn((
                Name::new(format!("ConstructionSite {} Ghost", definition.name)),
                building_sprite(kind, building_image(kind, house_variant, &assets), 0.33),
            ))
            .id();
        commands.entity(site).add_child(ghost);
        commands.entity(map_root.0).add_child(site);
    }
}

pub fn handle_request_construction_sites(
    mut commands: Commands,
    mut requests: MessageReader<RequestConstructionSite>,
    assets: Res<BuildingAssets>,
    map_root: Res<MapRootEntity>,
    tilemap: Res<TileMap>,
    occupancy: Res<MoverOccupancy>,
    existing_buildings: Query<&BuildingFootprint, With<Building>>,
    existing_sites: Query<&BuildingFootprint, With<ConstructionSite>>,
    tree_q: Query<(Entity, &Transform), With<Tree>>,
    bush_q: Query<(Entity, &Transform), With<Bush>>,
    rock_q: Query<(Entity, &Transform), With<Rock>>,
) {
    for request in requests.read().copied() {
        let definition = building_definition(request.kind);
        if !can_place_building_at(
            &tilemap,
            &occupancy,
            request.origin,
            definition.footprint,
            &existing_buildings,
            &existing_sites,
        ) {
            continue;
        }
        let origin = request.origin;
        let footprint = BuildingFootprint {
            origin,
            size: definition.footprint,
        };
        let footprint_cells: std::collections::HashSet<_> = footprint.cells().collect();

        for (entity, tf) in &tree_q {
            if world_pos_to_cell(tf.translation.truncate())
                .is_some_and(|cell| footprint_cells.contains(&cell))
            {
                commands.entity(entity).despawn();
            }
        }
        for (entity, tf) in &bush_q {
            if world_pos_to_cell(tf.translation.truncate())
                .is_some_and(|cell| footprint_cells.contains(&cell))
            {
                commands.entity(entity).despawn();
            }
        }
        for (entity, tf) in &rock_q {
            if world_pos_to_cell(tf.translation.truncate())
                .is_some_and(|cell| footprint_cells.contains(&cell))
            {
                commands.entity(entity).despawn();
            }
        }

        let center = footprint.center_world();
        let site = commands.spawn_empty().id();
        spawn_construction_site_components(
            &mut commands,
            site,
            request.owner,
            request.kind,
            definition,
            footprint,
            center,
        );
        let house_variant = if matches!(request.kind, BuildingKind::House) {
            Some(HouseVariant(
                ((origin.x * 31 + origin.y * 17).rem_euclid(3) + 1) as u8,
            ))
        } else {
            None
        };
        if let Some(variant) = house_variant {
            commands.entity(site).insert(variant);
        }
        let ghost = commands
            .spawn((
                Name::new(format!("ConstructionSite {} Ghost", definition.name)),
                building_sprite(
                    request.kind,
                    building_image(request.kind, house_variant, &assets),
                    0.33,
                ),
            ))
            .id();
        commands.entity(site).add_child(ghost);
        commands.entity(map_root.0).add_child(site);
    }
}

fn spawn_construction_site_components(
    commands: &mut Commands,
    site: Entity,
    owner: PlayerId,
    kind: BuildingKind,
    definition: BuildingDefinition,
    footprint: BuildingFootprint,
    center: Vec2,
) {
    commands.entity(site).insert((
        Name::new(format!("ConstructionSite {}", definition.name)),
        ConstructionSite {
            kind,
            owner,
            progress_secs: 0.0,
            resources_reserved: false,
        },
        Hp::full(CONSTRUCTION_SITE_HP),
        footprint,
        Transform::from_translation(center.extend(ARCHERY_SITE_Z)),
        YSort {
            base_z: ARCHERY_SITE_Z,
        },
        Sprite::from_color(
            Color::srgba(0.76, 0.62, 0.26, 0.22),
            definition.footprint.as_vec2() * CELL_SIZE,
        ),
    ));
}

fn footprint_in_bounds(origin: IVec2, size: UVec2, tilemap: &TileMap) -> bool {
    origin.x >= 0
        && origin.y >= 0
        && origin.x + size.x as i32 <= tilemap.width as i32
        && origin.y + size.y as i32 <= tilemap.height as i32
}

pub fn can_place_building_at(
    tilemap: &TileMap,
    occupancy: &MoverOccupancy,
    origin: IVec2,
    size: UVec2,
    existing_buildings: &Query<&BuildingFootprint, With<Building>>,
    existing_sites: &Query<&BuildingFootprint, With<ConstructionSite>>,
) -> bool {
    if !footprint_in_bounds(origin, size, tilemap) {
        return false;
    }

    for dy in 0..size.y as i32 {
        for dx in 0..size.x as i32 {
            let cell = origin + IVec2::new(dx, dy);
            if tilemap.get(cell) != Some(TileKind::Grass) || !occupancy.is_free(cell) {
                return false;
            }
        }
    }

    for footprint in existing_buildings.iter().chain(existing_sites.iter()) {
        if footprint.cells().any(|occupied| {
            occupied.x >= origin.x
                && occupied.y >= origin.y
                && occupied.x < origin.x + size.x as i32
                && occupied.y < origin.y + size.y as i32
        }) {
            return false;
        }
    }

    true
}

fn find_building_site_cell(
    tilemap: &TileMap,
    occupancy: &MoverOccupancy,
    size: UVec2,
    blocked: &std::collections::HashSet<IVec2>,
) -> Option<IVec2> {
    let center = IVec2::new((GRID_CELLS.x / 2) as i32, (GRID_CELLS.y / 2) as i32);
    let mut candidates = Vec::new();

    for y in 0..=(tilemap.height as i32 - size.y as i32) {
        for x in 0..=(tilemap.width as i32 - size.x as i32) {
            let origin = IVec2::new(x, y);
            let mut valid = footprint_in_bounds(origin, size, tilemap);
            if valid {
                for dy in 0..size.y as i32 {
                    for dx in 0..size.x as i32 {
                        let cell = origin + IVec2::new(dx, dy);
                        if tilemap.get(cell) != Some(TileKind::Grass)
                            || !occupancy.is_free(cell)
                            || blocked.contains(&cell)
                        {
                            valid = false;
                            break;
                        }
                    }
                    if !valid {
                        break;
                    }
                }
            }
            if valid {
                candidates.push((origin.as_vec2().distance(center.as_vec2()), origin));
            }
        }
    }

    candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
    candidates.first().map(|(_, origin)| *origin)
}

pub fn sync_building_visuals(
    assets: Res<BuildingAssets>,
    mut commands: Commands,
    q: Query<
        (
            Entity,
            &Building,
            &BuildingFootprint,
            Option<&BuildingUpgrade>,
            Option<&HouseVariant>,
        ),
        Added<Building>,
    >,
) {
    for (entity, building, footprint, upgrade, house_variant) in &q {
        let mut sprite = building_sprite(
            building.kind,
            building_image(building.kind, house_variant.copied(), &assets),
            1.0,
        );
        if upgrade.is_some() {
            sprite.color = Color::srgba(1.0, 1.0, 1.0, 0.72);
        }
        commands.entity(entity).insert((
            sprite,
            Transform::from_translation(footprint.center_world().extend(ARCHERY_BUILDING_Z)),
            YSort {
                base_z: ARCHERY_BUILDING_Z,
            },
        ));
    }
}

pub fn advance_construction_sites(
    mut commands: Commands,
    time: Res<Time>,
    clock: Res<GameClock>,
    dev_mode: Res<DeveloperMode>,
    map_root: Res<MapRootEntity>,
    mut sites: Query<(
        Entity,
        &mut ConstructionSite,
        &BuildingFootprint,
        &mut Sprite,
        Option<&HouseVariant>,
    )>,
    diplomacy_q: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    power_q: Query<(&PlayerId, &FactionPower), With<Player>>,
    builders: Query<
        (
            Entity,
            &PlayerId,
            &NpcBuildPower,
            &Sleep,
            Option<&NpcMotion>,
            &NpcKind,
            Option<&EquippedTool>,
        ),
        With<Npc>,
    >,
    mut stockpiles: Query<(&PlayerId, &mut Stockpile)>,
) {
    for (entity, mut site, footprint, mut sprite, house_variant) in &mut sites {
        let definition = building_definition(site.kind);
        let Some((_, mut stockpile)) = stockpiles.iter_mut().find(|(id, _)| **id == site.owner)
        else {
            continue;
        };

        if !site.resources_reserved {
            let cost = definition.build_cost;
            if !dev_mode.0 {
                if stockpile.food < cost.food
                    || stockpile.wood < cost.wood
                    || stockpile.stone < cost.stone
                    || stockpile.gold < cost.gold
                {
                    continue;
                }

                stockpile.food -= cost.food;
                stockpile.wood -= cost.wood;
                stockpile.stone -= cost.stone;
                stockpile.gold -= cost.gold;
            }
            site.resources_reserved = true;
        }

        let mut build_power = 0.0;
        for (builder_entity, owner, npc_build_power, sleep, motion, kind, equipped) in &builders {
            let contributes = !sleep.sleeping
                && !motion.is_some_and(|motion| motion.goal == NpcMotionGoal::Raid)
                && matches!(
                    effective_ai_status_between(*owner, site.owner, &diplomacy_q, &power_q),
                    FactionDiplomacyStatus::Ally
                );
            if !contributes {
                continue;
            }
            build_power += npc_build_power.speed_multiplier.max(0.1) * clock.work_multiplier();
            if matches!(kind, NpcKind::Pawn)
                && equipped.is_some_and(|tool| tool.kind == ItemKind::Hammer)
            {
                commands.entity(builder_entity).insert(NpcWorkFx::new_pawn());
            }
        }
        if build_power <= f32::EPSILON {
            continue;
        }

        site.progress_secs += time.delta_secs() * build_power;
        let t = (site.progress_secs / definition.build_time_secs).clamp(0.0, 1.0);
        sprite.color = Color::srgba(0.76, 0.62, 0.26, 0.22 + t * 0.48);

        if site.progress_secs < definition.build_time_secs {
            continue;
        }

        let building = commands
            .spawn((
                Name::new(definition.name),
                Building { kind: site.kind },
                BuildingLevel(1),
                Hp::full(building_hp(site.kind)),
                site.owner,
                *footprint,
            ))
            .id();
        if matches!(site.kind, BuildingKind::Archery) {
            commands.entity(building).insert(ArcheryRangeTraining);
        }
        if matches!(site.kind, BuildingKind::Barracks) {
            commands.entity(building).insert(BarracksTraining);
        }
        if matches!(site.kind, BuildingKind::Castle) {
            commands.entity(building).insert(CastleCore);
        }
        if matches!(site.kind, BuildingKind::House) {
            commands.entity(building).insert(HouseResidence {
                capacity: HOUSE_CAPACITY,
            });
        }
        if matches!(site.kind, BuildingKind::Monastery) {
            commands.entity(building).insert(MonasteryResidence {
                capacity: MONASTERY_CAPACITY,
            });
        }
        if matches!(site.kind, BuildingKind::Tower) {
            commands.entity(building).insert(TowerWatchpost {
                capacity: TOWER_GARRISON_CAPACITY,
            });
        }
        if let Some(house_variant) = house_variant {
            commands.entity(building).insert(*house_variant);
        }
        commands.entity(map_root.0).add_child(building);
        commands.entity(entity).despawn();
    }
}

pub fn update_building_upgrade_visuals(mut q: Query<(&BuildingUpgrade, &mut Sprite)>) {
    for (upgrade, mut sprite) in &mut q {
        let t = (upgrade.progress_secs / upgrade.required_secs.max(f32::EPSILON)).clamp(0.0, 1.0);
        sprite.color = Color::srgba(1.0, 1.0, 1.0, 0.68 + t * 0.32);
    }
}

pub fn restore_idle_building_visuals(
    time: Res<Time>,
    mut q: Query<(&mut Sprite, Option<&BuildingBurning>), (With<Building>, Without<BuildingUpgrade>)>,
) {
    let pulse = 0.75 + 0.25 * (time.elapsed_secs() * 8.0).sin().abs();
    for (mut sprite, burning) in &mut q {
        sprite.color = if burning.is_some() {
            Color::srgba(1.0, 0.62 + pulse * 0.18, 0.42 + pulse * 0.12, 1.0)
        } else {
            Color::WHITE
        };
    }
}

pub fn advance_building_fires(
    mut commands: Commands,
    time: Res<Time>,
    mut buildings: Query<(Entity, &mut BuildingBurning, &mut Hp), (With<Building>, Without<BuildingUpgrade>)>,
) {
    for (entity, mut burning, mut hp) in &mut buildings {
        burning.duration.tick(time.delta());
        burning.tick_timer.tick(time.delta());
        if burning.tick_timer.just_finished() {
            hp.current = hp.current.saturating_sub(burning.damage_per_tick);
        }
        if burning.duration.is_finished() || hp.current == 0 {
            commands.entity(entity).remove::<BuildingBurning>();
        }
    }
}

fn archery_upgrade_cost(next_level: u8) -> BuildCost {
    let lvl = next_level.max(1) as u32;
    BuildCost {
        food: 0,
        wood: 50 + lvl * 22,
        stone: 20 + lvl * 12,
        gold: 4 + lvl * 3,
    }
}

fn archery_upgrade_time_secs(next_level: u8) -> f32 {
    ARCHERY_UPGRADE_TIME_BASE_SECS + next_level as f32 * 5.0
}

fn barracks_upgrade_cost(next_level: u8) -> BuildCost {
    let lvl = next_level.max(1) as u32;
    BuildCost {
        food: 0,
        wood: 62 + lvl * 24,
        stone: 28 + lvl * 14,
        gold: 6 + lvl * 3,
    }
}

fn barracks_upgrade_time_secs(next_level: u8) -> f32 {
    BARRACKS_UPGRADE_TIME_BASE_SECS + next_level as f32 * 5.5
}

fn castle_upgrade_cost(next_level: u8) -> BuildCost {
    let lvl = next_level.max(1) as u32;
    BuildCost {
        food: 0,
        wood: 180 + lvl * 60,
        stone: 140 + lvl * 46,
        gold: 40 + lvl * 18,
    }
}

fn castle_upgrade_time_secs(next_level: u8) -> f32 {
    CASTLE_UPGRADE_TIME_BASE_SECS + next_level as f32 * 8.0
}

fn tower_upgrade_cost(next_level: u8) -> BuildCost {
    let lvl = next_level.max(1) as u32;
    BuildCost {
        food: 0,
        wood: 24 + lvl * 12,
        stone: 160 + lvl * 70,
        gold: 12 + lvl * 6,
    }
}

fn tower_upgrade_time_secs(next_level: u8) -> f32 {
    TOWER_UPGRADE_TIME_BASE_SECS + next_level as f32 * 7.0
}

pub fn advance_building_upgrades(
    mut commands: Commands,
    time: Res<Time>,
    clock: Res<GameClock>,
    diplomacy_q: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    power_q: Query<(&PlayerId, &FactionPower), With<Player>>,
    builders: Query<
        (
            Entity,
            &PlayerId,
            &NpcBuildPower,
            &Sleep,
            Option<&NpcMotion>,
            &NpcKind,
            Option<&EquippedTool>,
        ),
        With<Npc>,
    >,
    mut q: Query<(&PlayerId, &mut BuildingLevel, &mut BuildingUpgrade), With<Building>>,
) {
    for (owner, mut level, mut upgrade) in &mut q {
        let mut build_power = 0.0;
        for (builder_entity, builder_owner, npc_build_power, sleep, motion, kind, equipped) in
            &builders
        {
            let contributes = !sleep.sleeping
                && !motion.is_some_and(|motion| motion.goal == NpcMotionGoal::Raid)
                && matches!(
                    effective_ai_status_between(*builder_owner, *owner, &diplomacy_q, &power_q),
                    FactionDiplomacyStatus::Ally
                );
            if !contributes {
                continue;
            }
            build_power += npc_build_power.speed_multiplier.max(0.1) * clock.work_multiplier();
            if matches!(kind, NpcKind::Pawn)
                && equipped.is_some_and(|tool| tool.kind == ItemKind::Hammer)
            {
                commands.entity(builder_entity).insert(NpcWorkFx::new_pawn());
            }
        }
        if build_power <= f32::EPSILON {
            continue;
        }

        upgrade.progress_secs += time.delta_secs() * build_power;
        if upgrade.progress_secs < upgrade.required_secs {
            continue;
        }

        level.0 = upgrade.target_level;
    }
}

pub fn cleanup_completed_building_upgrades(
    mut commands: Commands,
    q: Query<(Entity, &BuildingLevel, &BuildingUpgrade), With<Building>>,
) {
    for (entity, level, upgrade) in &q {
        if level.0 >= upgrade.target_level {
            commands.entity(entity).remove::<BuildingUpgrade>();
        }
    }
}

pub fn sync_building_level_hp(mut q: Query<(&Building, &BuildingLevel, &mut Hp), With<Building>>) {
    for (building, level, mut hp) in &mut q {
        let desired_max = building_hp_for_level(building.kind, level.0.max(1));
        if hp.max != desired_max {
            hp.max = desired_max;
            hp.current = hp.current.min(desired_max).max(desired_max);
        }
    }
}

pub fn assign_npc_towers(
    towers: Query<(Entity, &PlayerId, &TowerWatchpost), (With<Building>, Without<BuildingUpgrade>)>,
    npcs: Query<(Entity, &PlayerId, &NpcKind, Option<&StationedAt>), With<Npc>>,
    mut commands: Commands,
) {
    let mut tower_slots: std::collections::HashMap<Entity, (PlayerId, usize, usize)> = towers
        .iter()
        .map(|(entity, owner, tower)| (entity, (*owner, tower.capacity as usize, 0)))
        .collect();

    let mut npc_entries = npcs.iter().collect::<Vec<_>>();
    npc_entries.sort_by_key(|(_, _, kind, _)| !matches!(kind, NpcKind::Archer));

    let mut desired_assignments = Vec::new();
    for (npc_entity, owner, _, stationed_at) in npc_entries {
        let assigned = stationed_at.and_then(|stationed| {
            let (tower_owner, capacity, used) = tower_slots.get_mut(&stationed.0)?;
            if *tower_owner != *owner || *used >= *capacity {
                return None;
            }
            *used += 1;
            Some(stationed.0)
        });
        desired_assignments.push((npc_entity, *owner, assigned));
    }

    for (_, owner, assigned) in &mut desired_assignments {
        if assigned.is_some() {
            continue;
        }
        if let Some((&tower_entity, (_, _, used))) = tower_slots
            .iter_mut()
            .find(|(_, (tower_owner, capacity, used))| *tower_owner == *owner && *used < *capacity)
        {
            *used += 1;
            *assigned = Some(tower_entity);
        }
    }

    for (npc_entity, _, assigned) in desired_assignments {
        if let Some(tower_entity) = assigned {
            commands
                .entity(npc_entity)
                .insert(StationedAt(tower_entity));
        } else {
            commands.entity(npc_entity).remove::<StationedAt>();
        }
    }
}

fn military_training_capacity(level: u8) -> usize {
    usize::from(level.max(1).saturating_add(1) / 2)
}

pub fn assign_archers_to_archery_ranges(
    archery_q: Query<
        (Entity, &PlayerId, &BuildingFootprint, &BuildingLevel),
        (With<Building>, With<ArcheryRangeTraining>, Without<BuildingUpgrade>),
    >,
    archers: Query<
        (
            Entity,
            &PlayerId,
            &NpcKind,
            &crate::npcs::MapCell,
            Option<&AssignedArcheryRange>,
        ),
        With<Npc>,
    >,
    mut commands: Commands,
) {
    let mut slots = archery_q
        .iter()
        .map(|(entity, owner, footprint, level)| {
            (
                entity,
                *owner,
                footprint.center_world(),
                military_training_capacity(level.0),
            )
        })
        .collect::<Vec<_>>();

    for (npc_entity, owner, kind, npc_cell, assigned) in &archers {
        if !matches!(kind, NpcKind::Archer) {
            continue;
        }

        let from = crate::map::cell_center_local(npc_cell.0);
        let best = slots
            .iter_mut()
            .filter(|(_, building_owner, _, remaining)| *building_owner == *owner && *remaining > 0)
            .min_by_key(|(_, _, target, _)| {
                ((target.x - from.x).abs() + (target.y - from.y).abs()) as i32
            })
            .map(|(entity, _, _, remaining)| {
                *remaining -= 1;
                *entity
            });

        match (assigned.map(|building| building.0), best) {
            (Some(current), Some(next)) if current == next => {}
            (_, Some(next)) => {
                commands.entity(npc_entity).insert(AssignedArcheryRange(next));
            }
            (Some(_), None) => {
                commands.entity(npc_entity).remove::<AssignedArcheryRange>();
            }
            (None, None) => {}
        }
    }
}

pub fn assign_barracks_units(
    barracks_q: Query<
        (Entity, &PlayerId, &BuildingFootprint, &BuildingLevel),
        (With<Building>, With<BarracksTraining>, Without<BuildingUpgrade>),
    >,
    units: Query<
        (Entity, &PlayerId, &NpcKind, &crate::npcs::MapCell, Option<&AssignedBarracks>),
        With<Npc>,
    >,
    mut commands: Commands,
) {
    let mut slots = barracks_q
        .iter()
        .map(|(entity, owner, footprint, level)| {
            (
                entity,
                *owner,
                footprint.center_world(),
                military_training_capacity(level.0),
            )
        })
        .collect::<Vec<_>>();

    for (npc_entity, owner, kind, npc_cell, assigned) in &units {
        if !matches!(kind, NpcKind::Lancer | NpcKind::Warrior) {
            continue;
        }

        let from = crate::map::cell_center_local(npc_cell.0);
        let best = slots
            .iter_mut()
            .filter(|(_, barracks_owner, _, remaining)| *barracks_owner == *owner && *remaining > 0)
            .min_by_key(|(_, _, target, _)| {
                ((target.x - from.x).abs() + (target.y - from.y).abs()) as i32
            })
            .map(|(entity, _, _, remaining)| {
                *remaining -= 1;
                *entity
            });

        match (assigned.map(|b| b.0), best) {
            (Some(current), Some(next)) if current == next => {}
            (_, Some(next)) => {
                commands.entity(npc_entity).insert(AssignedBarracks(next));
            }
            (Some(_), None) => {
                commands.entity(npc_entity).remove::<AssignedBarracks>();
            }
            (None, None) => {}
        }
    }
}

pub fn sync_tower_watch_bonus(
    balance: Res<GameBalance>,
    towers: Query<
        (),
        (
            With<Building>,
            With<TowerWatchpost>,
            Without<BuildingUpgrade>,
        ),
    >,
    mut npcs: Query<(&mut Vision, Option<&StationedAt>), With<Npc>>,
) {
    for (mut vision, stationed_at) in &mut npcs {
        let stationed = stationed_at.is_some_and(|stationed| towers.get(stationed.0).is_ok());
        vision.radius = if stationed {
            balance.settler.vision_radius * TOWER_VISION_MULTIPLIER
        } else {
            balance.settler.vision_radius
        };
        vision.fov_deg = balance.settler.vision_fov_deg;
    }
}

pub fn train_npcs_at_archery_ranges(
    time: Res<Time>,
    ranges: Query<
        (Entity, &PlayerId, &BuildingLevel),
        (With<ArcheryRangeTraining>, Without<BuildingUpgrade>),
    >,
    mut npcs: Query<
        (&PlayerId, &NpcKind, Option<&AssignedArcheryRange>, &mut NpcSkills),
        With<Npc>,
    >,
    mut accum: Local<f32>,
) {
    *accum += time.delta_secs();
    if *accum < 1.0 {
        return;
    }
    *accum = 0.0;

    for (range_entity, owner, level) in &ranges {
        let level = level.0.clamp(0, 10);
        if level == 0 {
            continue;
        }
        let training_speed = 0.4 + level as f32 * 0.18;
        let training_cap = (ARCHERY_MIN_SHOOTING_CAP + level).min(10);
        let guaranteed_gain = training_speed.floor() as u8;
        let fractional = training_speed.fract();

        for (npc_owner, kind, assigned_range, mut skills) in &mut npcs {
            if *npc_owner != *owner
                || !matches!(kind, NpcKind::Archer)
                || assigned_range.is_none_or(|assigned| assigned.0 != range_entity)
                || skills.shooting >= training_cap
            {
                continue;
            }

            let mut gain = guaranteed_gain;
            if fractional > 0.0 {
                gain = gain.saturating_add(1);
            }
            let new_value = skills
                .shooting
                .saturating_add(gain)
                .min(training_cap)
                .min(10);
            skills.shooting = new_value;
        }
    }
}

pub fn train_npcs_at_barracks(
    time: Res<Time>,
    barracks_q: Query<
        (Entity, &PlayerId, &BuildingLevel),
        (With<BarracksTraining>, Without<BuildingUpgrade>),
    >,
    mut npcs: Query<(&PlayerId, &NpcKind, Option<&AssignedBarracks>, &mut NpcSkills), With<Npc>>,
    mut accum: Local<f32>,
) {
    *accum += time.delta_secs();
    if *accum < 1.0 {
        return;
    }
    *accum = 0.0;

    for (barracks_entity, owner, level) in &barracks_q {
        let level = level.0.clamp(0, 10);
        if level == 0 {
            continue;
        }
        let training_speed = 0.35 + level as f32 * 0.16;
        let training_cap = (BARRACKS_MIN_MELEE_CAP + level).min(10);
        let guaranteed_gain = training_speed.floor() as u8;
        let fractional = training_speed.fract();

        for (npc_owner, kind, assigned_barracks, mut skills) in &mut npcs {
            if *npc_owner != *owner
                || !matches!(kind, NpcKind::Lancer | NpcKind::Warrior)
                || assigned_barracks.is_none_or(|assigned| assigned.0 != barracks_entity)
                || skills.melee >= training_cap
            {
                continue;
            }

            let mut gain = guaranteed_gain;
            if fractional > 0.0 {
                gain = gain.saturating_add(1);
            }
            skills.melee = skills.melee.saturating_add(gain).min(training_cap).min(10);
        }
    }
}

fn building_definition(kind: BuildingKind) -> BuildingDefinition {
    match kind {
        BuildingKind::Archery => BuildingDefinition::archery(),
        BuildingKind::Barracks => BuildingDefinition::barracks(),
        BuildingKind::Castle => BuildingDefinition::castle(),
        BuildingKind::House => BuildingDefinition::house(),
        BuildingKind::Monastery => BuildingDefinition::monastery(),
        BuildingKind::Tower => BuildingDefinition::tower(),
    }
}

fn building_image(
    kind: BuildingKind,
    house_variant: Option<HouseVariant>,
    assets: &BuildingAssets,
) -> Handle<Image> {
    match kind {
        BuildingKind::Archery => assets.archery.clone(),
        BuildingKind::Barracks => assets.barracks.clone(),
        BuildingKind::Castle => assets.castle.clone(),
        BuildingKind::House => match house_variant.map(|variant| variant.0).unwrap_or(1) {
            2 => assets.house2.clone(),
            3 => assets.house3.clone(),
            _ => assets.house1.clone(),
        },
        BuildingKind::Monastery => assets.monastery.clone(),
        BuildingKind::Tower => assets.tower.clone(),
    }
}

fn building_hp(kind: BuildingKind) -> u32 {
    building_hp_for_level(kind, 1)
}

fn building_hp_for_level(kind: BuildingKind, level: u8) -> u32 {
    match kind {
        BuildingKind::Archery => ARCHERY_BUILDING_HP,
        BuildingKind::Barracks => BARRACKS_BUILDING_HP,
        BuildingKind::Castle => CASTLE_BUILDING_HP + level.saturating_sub(1) as u32 * 180,
        BuildingKind::House => HOUSE_BUILDING_HP,
        BuildingKind::Monastery => MONASTERY_BUILDING_HP,
        BuildingKind::Tower => {
            TOWER_BUILDING_HP + level.saturating_sub(1) as u32 * TOWER_HP_PER_LEVEL
        }
    }
}

fn building_upgrade_cost(kind: BuildingKind, next_level: u8) -> BuildCost {
    match kind {
        BuildingKind::Archery => archery_upgrade_cost(next_level),
        BuildingKind::Barracks => barracks_upgrade_cost(next_level),
        BuildingKind::Castle => castle_upgrade_cost(next_level),
        BuildingKind::House => BuildCost::default(),
        BuildingKind::Monastery => BuildCost::default(),
        BuildingKind::Tower => tower_upgrade_cost(next_level),
    }
}

fn building_upgrade_time_secs(kind: BuildingKind, next_level: u8) -> f32 {
    match kind {
        BuildingKind::Archery => archery_upgrade_time_secs(next_level),
        BuildingKind::Barracks => barracks_upgrade_time_secs(next_level),
        BuildingKind::Castle => castle_upgrade_time_secs(next_level),
        BuildingKind::House => 0.0,
        BuildingKind::Monastery => 0.0,
        BuildingKind::Tower => tower_upgrade_time_secs(next_level),
    }
}

fn building_stat_lines(
    kind: BuildingKind,
    level: u8,
    is_site: bool,
    next_level: u8,
) -> (String, String, u32, u32, f32, f32) {
    match kind {
        BuildingKind::Archery => {
            let current_speed = if is_site {
                0.0
            } else {
                0.4 + level as f32 * 0.18
            };
            let next_speed = if is_site {
                0.4 + 1.0 * 0.18
            } else {
                0.4 + next_level as f32 * 0.18
            };
            let current_cap = if is_site {
                ARCHERY_MIN_SHOOTING_CAP
            } else {
                (ARCHERY_MIN_SHOOTING_CAP + level).min(10)
            };
            let next_cap = if is_site {
                (ARCHERY_MIN_SHOOTING_CAP + 1).min(10)
            } else {
                (ARCHERY_MIN_SHOOTING_CAP + next_level).min(10)
            };
            (
                "Training cap".to_string(),
                "Training speed".to_string(),
                current_cap as u32,
                next_cap as u32,
                current_speed,
                next_speed,
            )
        }
        BuildingKind::Barracks => {
            let current_speed = if is_site {
                0.0
            } else {
                0.35 + level as f32 * 0.16
            };
            let next_speed = if is_site {
                0.35 + 1.0 * 0.16
            } else {
                0.35 + next_level as f32 * 0.16
            };
            let current_cap = if is_site {
                BARRACKS_MIN_MELEE_CAP
            } else {
                (BARRACKS_MIN_MELEE_CAP + level).min(10)
            };
            let next_cap = if is_site {
                (BARRACKS_MIN_MELEE_CAP + 1).min(10)
            } else {
                (BARRACKS_MIN_MELEE_CAP + next_level).min(10)
            };
            (
                "Melee cap".to_string(),
                "Melee training".to_string(),
                current_cap as u32,
                next_cap as u32,
                current_speed,
                next_speed,
            )
        }
        BuildingKind::Castle => {
            let current_cap = castle_storage_capacity(level);
            let next_cap = castle_storage_capacity(next_level);
            let current_gate = castle_building_level_cap(level) as f32;
            let next_gate = castle_building_level_cap(next_level) as f32;
            (
                "Storage per resource".to_string(),
                "Building level cap".to_string(),
                current_cap,
                next_cap,
                current_gate,
                next_gate,
            )
        }
        BuildingKind::House => {
            let current_capacity = if is_site { 0 } else { HOUSE_CAPACITY as u32 };
            let next_capacity = HOUSE_CAPACITY as u32;
            let current_regen = if is_site { 0.0 } else { 0.9 };
            let next_regen = 0.9;
            (
                "Residents".to_string(),
                "Sleep regen".to_string(),
                current_capacity,
                next_capacity,
                current_regen,
                next_regen,
            )
        }
        BuildingKind::Monastery => {
            let current_hp = if is_site {
                0
            } else {
                building_hp_for_level(BuildingKind::Monastery, level)
            };
            let next_hp = building_hp_for_level(BuildingKind::Monastery, next_level);
            let current_queue = if is_site { 0.0 } else { 1.0 };
            let next_queue = 1.0;
            (
                "Building HP".to_string(),
                "Monk queue".to_string(),
                current_hp,
                next_hp,
                current_queue,
                next_queue,
            )
        }
        BuildingKind::Tower => {
            let current_hp = if is_site {
                0
            } else {
                building_hp_for_level(BuildingKind::Tower, level)
            };
            let next_hp = building_hp_for_level(BuildingKind::Tower, next_level);
            let current_bonus = if is_site {
                0.0
            } else {
                TOWER_VISION_MULTIPLIER
            };
            let next_bonus = TOWER_VISION_MULTIPLIER;
            (
                "Building HP".to_string(),
                "Vision multiplier".to_string(),
                current_hp,
                next_hp,
                current_bonus,
                next_bonus,
            )
        }
    }
}

pub fn highest_castle_level_for_owner(
    owner: PlayerId,
    castles: &Query<(&PlayerId, &Building, &BuildingLevel), With<Building>>,
) -> u8 {
    castles
        .iter()
        .filter(|(castle_owner, building, _)| {
            **castle_owner == owner && matches!(building.kind, BuildingKind::Castle)
        })
        .map(|(_, _, level)| level.0)
        .max()
        .unwrap_or(0)
}

pub const fn castle_storage_capacity(level: u8) -> u32 {
    if level == 0 {
        0
    } else {
        300 + (level.saturating_sub(1) as u32) * 100
    }
}

pub const fn castle_building_level_cap(level: u8) -> u8 {
    if level == 0 {
        0
    } else if level > CASTLE_MAX_LEVEL {
        CASTLE_MAX_LEVEL * 2
    } else {
        level * 2
    }
}

pub const fn required_castle_level_for_building_level(building_level: u8) -> u8 {
    if building_level == 0 {
        0
    } else if building_level.div_ceil(2) > CASTLE_MAX_LEVEL {
        CASTLE_MAX_LEVEL
    } else {
        building_level.div_ceil(2)
    }
}

pub fn select_building_on_click(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    hud_block: Res<HudPointerBlock>,
    placement: Res<ConstructionPlacementState>,
    panel_root_q: Query<&Interaction, With<BuildingPanelRoot>>,
    panel_button_q: Query<&Interaction, With<BuildingUpgradeButton>>,
    hovered: Res<HoveredCell>,
    mut selected: ResMut<SelectedBuilding>,
    mut selected_actor: ResMut<SelectedActor>,
    building_q: Query<(Entity, &BuildingFootprint), With<Building>>,
    site_q: Query<(Entity, &BuildingFootprint), With<ConstructionSite>>,
) {
    let panel_blocks = panel_root_q
        .iter()
        .chain(panel_button_q.iter())
        .any(|interaction| matches!(*interaction, Interaction::Hovered | Interaction::Pressed));

    if !mouse_buttons.just_pressed(MouseButton::Left)
        || hud_block.0
        || panel_blocks
        || placement.selected_kind.is_some()
    {
        return;
    }

    let Some(cell) = hovered.0 else {
        selected.0 = None;
        return;
    };

    selected.0 = building_q
        .iter()
        .chain(site_q.iter())
        .find(|(_, footprint)| footprint.cells().any(|occupied| occupied == cell))
        .map(|(entity, _)| entity);
    if selected.0.is_some() {
        selected_actor.0 = None;
    }
}

pub fn update_construction_placement_preview(
    hovered: Res<HoveredCell>,
    tilemap: Res<TileMap>,
    occupancy: Res<MoverOccupancy>,
    placement: Res<ConstructionPlacementState>,
    mut preview: ResMut<ConstructionPlacementPreview>,
    existing_buildings: Query<&BuildingFootprint, With<Building>>,
    existing_sites: Query<&BuildingFootprint, With<ConstructionSite>>,
) {
    let Some(kind) = placement.selected_kind else {
        *preview = ConstructionPlacementPreview::default();
        return;
    };

    let footprint = building_definition(kind).footprint;
    let Some(origin) = hovered.0 else {
        *preview = ConstructionPlacementPreview {
            active: false,
            footprint,
            valid: false,
        };
        return;
    };

    *preview = ConstructionPlacementPreview {
        active: true,
        footprint,
        valid: can_place_building_at(
            &tilemap,
            &occupancy,
            origin,
            footprint,
            &existing_buildings,
            &existing_sites,
        ),
    };
}

pub fn sync_construction_placement_ghost(
    hovered: Res<HoveredCell>,
    placement: Res<ConstructionPlacementState>,
    placement_preview: Res<ConstructionPlacementPreview>,
    assets: Res<BuildingAssets>,
    mut q: Query<(&mut Transform, &mut Sprite, &mut Visibility), With<ConstructionPlacementGhost>>,
) {
    let Ok((mut tf, mut sprite, mut vis)) = q.single_mut() else {
        return;
    };

    let Some(kind) = placement.selected_kind else {
        *vis = Visibility::Hidden;
        return;
    };
    let Some(origin) = hovered.0 else {
        *vis = Visibility::Hidden;
        return;
    };
    if !placement_preview.active {
        *vis = Visibility::Hidden;
        return;
    }

    let footprint = building_definition(kind).footprint;
    let footprint_data = BuildingFootprint {
        origin,
        size: footprint,
    };
    let center = footprint_data.center_world();
    tf.translation = center.extend(PLACEMENT_GHOST_Z);

    let mut ghost = building_sprite(kind, building_image(kind, None, &assets), 0.38);
    ghost.color = if placement_preview.valid {
        Color::srgba(0.80, 1.0, 0.84, 0.42)
    } else {
        Color::srgba(1.0, 0.76, 0.76, 0.42)
    };
    *sprite = ghost;
    *vis = Visibility::Visible;
}

pub fn place_construction_site_on_click(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    hud_block: Res<HudPointerBlock>,
    local_player: Res<LocalPlayerId>,
    hovered: Res<HoveredCell>,
    placement: Res<ConstructionPlacementState>,
    tilemap: Res<TileMap>,
    occupancy: Res<MoverOccupancy>,
    mut requests: MessageWriter<RequestConstructionSite>,
    mut selected_building: ResMut<SelectedBuilding>,
    mut selected_actor: ResMut<SelectedActor>,
    existing_buildings: Query<&BuildingFootprint, With<Building>>,
    existing_sites: Query<&BuildingFootprint, With<ConstructionSite>>,
) {
    if !mouse_buttons.just_pressed(MouseButton::Left) || hud_block.0 {
        return;
    }

    let Some(kind) = placement.selected_kind else {
        return;
    };
    let Some(origin) = hovered.0 else {
        return;
    };
    let footprint = building_definition(kind).footprint;
    if !can_place_building_at(
        &tilemap,
        &occupancy,
        origin,
        footprint,
        &existing_buildings,
        &existing_sites,
    ) {
        return;
    }

    requests.write(RequestConstructionSite {
        owner: PlayerId(local_player.0),
        kind,
        origin,
    });
    selected_building.0 = None;
    selected_actor.0 = None;
}

pub fn cancel_construction_placement(
    keys: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut placement: ResMut<ConstructionPlacementState>,
) {
    if keys.just_pressed(KeyCode::Escape) || mouse_buttons.just_pressed(MouseButton::Right) {
        placement.selected_kind = None;
    }
}

pub fn clear_invalid_selected_building(
    mut selected: ResMut<SelectedBuilding>,
    building_q: Query<(), With<Building>>,
    site_q: Query<(), With<ConstructionSite>>,
) {
    if let Some(entity) = selected.0 {
        if building_q.get(entity).is_err() && site_q.get(entity).is_err() {
            selected.0 = None;
        }
    }
}

pub fn update_building_panel(
    selected: Res<SelectedBuilding>,
    dev_mode: Res<DeveloperMode>,
    stockpiles: Query<(&PlayerId, &Stockpile)>,
    all_buildings: Query<(&PlayerId, &Building, &BuildingLevel), With<Building>>,
    buildings: Query<
        (
            Entity,
            &Building,
            &PlayerId,
            &BuildingLevel,
            Option<&BuildingUpgrade>,
        ),
        With<Building>,
    >,
    sites: Query<(&ConstructionSite, &BuildingFootprint)>,
    house_q: Query<&HouseResidence, With<Building>>,
    tower_q: Query<&TowerWatchpost, With<Building>>,
    resident_q: Query<&ResidentOf, With<Npc>>,
    stationed_q: Query<&StationedAt, With<Npc>>,
    mut root_q: Query<&mut Visibility, With<BuildingPanelRoot>>,
    mut text_q: ParamSet<(
        Query<&mut Text, With<BuildingTitleText>>,
        Query<&mut Text, With<BuildingLevelText>>,
        Query<&mut Text, With<BuildingDescriptionText>>,
        Query<&mut Text, With<BuildingUpgradeFoodCostText>>,
        Query<&mut Text, With<BuildingUpgradeWoodCostText>>,
        Query<&mut Text, With<BuildingUpgradeStoneCostText>>,
        Query<&mut Text, With<BuildingUpgradeGoldCostText>>,
        Query<&mut Text, With<BuildingUpgradeButtonLabel>>,
    )>,
    mut button_q: Query<(&mut BackgroundColor, &mut BorderColor), With<BuildingUpgradeButton>>,
) {
    let Ok(mut root_vis) = root_q.single_mut() else {
        return;
    };

    let Some(entity) = selected.0 else {
        *root_vis = Visibility::Hidden;
        return;
    };

    *root_vis = Visibility::Inherited;

    let (
        definition,
        owner,
        level_value,
        next_level,
        upgrade,
        upgrade_cost,
        _upgrade_time,
        owner_stockpile,
        is_site,
        site_progress_secs,
        site_resources_reserved,
    ) = if let Ok((_, building, owner, level, upgrade)) = buildings.get(entity) {
        let definition = building_definition(building.kind);
        let next_level = level.0.saturating_add(1).min(definition.max_level);
        let owner_stockpile = stockpiles
            .iter()
            .find(|(id, _)| **id == *owner)
            .map(|(_, stockpile)| stockpile.clone())
            .unwrap_or_default();
        (
            definition,
            *owner,
            level.0,
            next_level,
            upgrade.copied(),
            building_upgrade_cost(building.kind, next_level),
            building_upgrade_time_secs(building.kind, next_level),
            owner_stockpile,
            false,
            0.0,
            false,
        )
    } else if let Ok((site, _)) = sites.get(entity) {
        let definition = building_definition(site.kind);
        let owner_stockpile = stockpiles
            .iter()
            .find(|(id, _)| **id == site.owner)
            .map(|(_, stockpile)| stockpile.clone())
            .unwrap_or_default();
        (
            definition,
            site.owner,
            0,
            1,
            None,
            definition.build_cost,
            definition.build_time_secs,
            owner_stockpile,
            true,
            site.progress_secs,
            site.resources_reserved,
        )
    } else {
        *root_vis = Visibility::Hidden;
        return;
    };
    let castle_level = highest_castle_level_for_owner(owner, &all_buildings);
    let building_level_cap = match definition.kind {
        BuildingKind::Castle => definition.max_level,
        BuildingKind::Archery | BuildingKind::Barracks => castle_building_level_cap(castle_level),
        BuildingKind::House | BuildingKind::Monastery | BuildingKind::Tower => definition.max_level,
    };
    let blocked_by_castle = matches!(
        definition.kind,
        BuildingKind::Archery | BuildingKind::Barracks
    ) && next_level > building_level_cap;
    let can_upgrade_level = !is_site && level_value < definition.max_level && !blocked_by_castle;
    let can_afford = dev_mode.0 || upgrade_cost.can_afford(&owner_stockpile);
    let (
        cap_label,
        speed_label,
        current_training_cap,
        _next_training_cap,
        current_training_speed,
        _next_training_speed,
    ) = building_stat_lines(definition.kind, level_value, is_site, next_level);

    if let Ok(mut text) = text_q.p0().single_mut() {
        **text = if is_site {
            format!("{} Site", definition.name)
        } else {
            definition.name.to_string()
        };
    }
    if let Ok(mut text) = text_q.p1().single_mut() {
        **text = if is_site {
            if site_resources_reserved {
                format!(
                    "Construction: {:.0}%",
                    (site_progress_secs / definition.build_time_secs.max(f32::EPSILON) * 100.0)
                        .clamp(0.0, 100.0)
                )
            } else {
                "Construction: waiting for resources".to_string()
            }
        } else if let Some(upgrade) = upgrade {
            format!(
                "Level: {} -> {} ({:.0}%)",
                level_value,
                upgrade.target_level,
                (upgrade.progress_secs / upgrade.required_secs.max(f32::EPSILON) * 100.0)
                    .clamp(0.0, 100.0)
            )
        } else {
            format!("Level: {}", level_value)
        };
    }
    if let Ok(mut text) = text_q.p2().single_mut() {
        let house_occupancy = house_q.get(entity).ok().map(|house| {
            let residents = resident_q
                .iter()
                .filter(|resident| resident.0 == entity)
                .count();
            (residents, house.capacity as usize)
        });
        **text = match definition.kind {
            BuildingKind::Castle => format!(
                "{}\n\nFootprint: {}x{}\n{}: {}\n{}: {}\nActs as the main stronghold and stockpile.{}",
                definition.description,
                definition.footprint.x,
                definition.footprint.y,
                cap_label,
                current_training_cap,
                speed_label,
                current_training_speed as u32,
                if is_site && !site_resources_reserved {
                    "\n\nProgress is paused until the required resources are available in the stockpile."
                } else {
                    ""
                }
            ),
            BuildingKind::House => {
                let (residents, capacity) = house_occupancy.unwrap_or((0, HOUSE_CAPACITY as usize));
                format!(
                    "{}\n\nFootprint: {}x{}\nCapacity: {} / {}\nSleep: restores rest and gives light HP regeneration.\nUnassigned NPCs can still sleep independently, but worse.{}",
                    definition.description,
                    definition.footprint.x,
                    definition.footprint.y,
                    residents,
                    capacity,
                    if is_site && !site_resources_reserved {
                        "\n\nProgress is paused until the required resources are available in the stockpile."
                    } else {
                        ""
                    }
                )
            }
            BuildingKind::Monastery => {
                format!(
                    "{}\n\nFootprint: {}x{}\nBuilding HP: {}\nProduction: reserved for future monk training.\nThis building has no upgrades yet and serves as an expensive tier-1 spiritual facility.{}",
                    definition.description,
                    definition.footprint.x,
                    definition.footprint.y,
                    building_hp_for_level(BuildingKind::Monastery, level_value.max(1)),
                    if is_site && !site_resources_reserved {
                        "\n\nProgress is paused until the required resources are available in the stockpile."
                    } else {
                        ""
                    }
                )
            }
            BuildingKind::Tower => {
                let (garrison, capacity) = tower_q
                    .get(entity)
                    .ok()
                    .map(|tower| {
                        let stationed = stationed_q
                            .iter()
                            .filter(|stationed| stationed.0 == entity)
                            .count();
                        (stationed, tower.capacity as usize)
                    })
                    .unwrap_or((0, TOWER_GARRISON_CAPACITY as usize));
                format!(
                    "{}\n\nFootprint: {}x{}\nGarrison: {} / {}\nObservation: +150% vision range for the stationed NPC.\nBuilding HP: {}{}",
                    definition.description,
                    definition.footprint.x,
                    definition.footprint.y,
                    garrison,
                    capacity,
                    building_hp_for_level(BuildingKind::Tower, level_value.max(1)),
                    if is_site && !site_resources_reserved {
                        "\n\nProgress is paused until the required resources are available in the stockpile."
                    } else {
                        ""
                    }
                )
            }
            _ => format!(
                "{}\n\nFootprint: {}x{}\n{}: {}\n{}: {:.2} / sec\n{}\nCastle gate: current cap {} (Castle lvl {}){}",
                definition.description,
                definition.footprint.x,
                definition.footprint.y,
                cap_label,
                current_training_cap,
                speed_label,
                current_training_speed,
                match definition.kind {
                    BuildingKind::Archery => "Allows future archer production.",
                    BuildingKind::Barracks => "Allows future soldier production.",
                    BuildingKind::Castle => unreachable!(),
                    BuildingKind::House => unreachable!(),
                    BuildingKind::Monastery => unreachable!(),
                    BuildingKind::Tower => unreachable!(),
                },
                building_level_cap,
                castle_level.max(1),
                if is_site && !site_resources_reserved {
                    "\n\nProgress is paused until the required resources are available in the stockpile."
                } else {
                    ""
                }
            ),
        };
    }
    update_cost_row_text(
        &mut text_q.p3(),
        "Food",
        upgrade_cost.food,
        owner_stockpile.food,
    );
    update_cost_row_text(
        &mut text_q.p4(),
        "Wood",
        upgrade_cost.wood,
        owner_stockpile.wood,
    );
    update_cost_row_text(
        &mut text_q.p5(),
        "Stone",
        upgrade_cost.stone,
        owner_stockpile.stone,
    );
    update_cost_row_text(
        &mut text_q.p6(),
        "Gold",
        upgrade_cost.gold,
        owner_stockpile.gold,
    );
    if let Ok((mut bg, mut border)) = button_q.single_mut() {
        let enabled = !is_site && can_upgrade_level && can_afford && upgrade.is_none();
        *bg = if upgrade.is_some() || (is_site && site_resources_reserved) {
            BackgroundColor(Color::srgba(0.22, 0.28, 0.12, 0.96))
        } else if enabled {
            BackgroundColor(Color::srgba(0.35, 0.26, 0.07, 0.98))
        } else {
            BackgroundColor(Color::srgba(0.14, 0.13, 0.11, 0.88))
        };
        *border = if upgrade.is_some() || (is_site && site_resources_reserved) {
            BorderColor::all(Color::srgb(0.62, 0.76, 0.30))
        } else if enabled {
            BorderColor::all(Color::srgb(0.92, 0.74, 0.20))
        } else {
            BorderColor::all(Color::srgb(0.34, 0.32, 0.28))
        };
    }
    if let Ok(mut text) = text_q.p7().single_mut() {
        **text = match definition.kind {
            BuildingKind::Castle => {
                if is_site {
                    if site_resources_reserved {
                        format!(
                            "Building Castle {:.0}%",
                            (site_progress_secs / definition.build_time_secs.max(f32::EPSILON)
                                * 100.0)
                                .clamp(0.0, 100.0)
                        )
                    } else {
                        "Start Construction".to_string()
                    }
                } else if let Some(upgrade) = upgrade {
                    format!("Upgrade Castle to {}", upgrade.target_level)
                } else if !can_upgrade_level {
                    "Max Level".to_string()
                } else if !can_afford {
                    format!("Upgrade Castle to {}", next_level)
                } else {
                    format!("Upgrade Castle to {}", next_level)
                }
            }
            _ => {
                if is_site {
                    if site_resources_reserved {
                        format!(
                            "Building {} {:.0}%",
                            definition.name,
                            (site_progress_secs / definition.build_time_secs.max(f32::EPSILON)
                                * 100.0)
                                .clamp(0.0, 100.0)
                        )
                    } else {
                        "Start Construction".to_string()
                    }
                } else if let Some(upgrade) = upgrade {
                    format!("Upgrade to Level {}", upgrade.target_level)
                } else if !can_upgrade_level {
                    if blocked_by_castle {
                        format!("Castle Gate: Level {}", next_level)
                    } else {
                        "Max Level".to_string()
                    }
                } else if !can_afford {
                    format!("Upgrade to Level {}", next_level)
                } else {
                    format!("Upgrade to Level {}", next_level)
                }
            }
        };
    }
}

pub fn update_building_upgrade_button_status(
    selected: Res<SelectedBuilding>,
    dev_mode: Res<DeveloperMode>,
    stockpiles: Query<(&PlayerId, &Stockpile)>,
    all_buildings: Query<(&PlayerId, &Building, &BuildingLevel), With<Building>>,
    buildings: Query<
        (
            Entity,
            &Building,
            &PlayerId,
            &BuildingLevel,
            Option<&BuildingUpgrade>,
        ),
        With<Building>,
    >,
    sites: Query<&ConstructionSite>,
    house_q: Query<&HouseResidence, With<Building>>,
    tower_q: Query<&TowerWatchpost, With<Building>>,
    resident_q: Query<&ResidentOf, With<Npc>>,
    stationed_q: Query<&StationedAt, With<Npc>>,
    mut status_q: Query<&mut Text, With<BuildingUpgradeButtonStatus>>,
) {
    let Ok(mut text) = status_q.single_mut() else {
        return;
    };
    let Some(entity) = selected.0 else {
        **text = String::new();
        return;
    };

    let (
        definition,
        owner,
        level_value,
        next_level,
        upgrade,
        upgrade_cost,
        upgrade_time,
        owner_stockpile,
        is_site,
        _site_progress_secs,
        site_resources_reserved,
    ) = if let Ok((_, building, owner, level, upgrade)) = buildings.get(entity) {
        let definition = building_definition(building.kind);
        let next_level = level.0.saturating_add(1).min(definition.max_level);
        let owner_stockpile = stockpiles
            .iter()
            .find(|(id, _)| **id == *owner)
            .map(|(_, stockpile)| stockpile.clone())
            .unwrap_or_default();
        (
            definition,
            *owner,
            level.0,
            next_level,
            upgrade.copied(),
            building_upgrade_cost(building.kind, next_level),
            building_upgrade_time_secs(building.kind, next_level),
            owner_stockpile,
            false,
            0.0,
            false,
        )
    } else if let Ok(site) = sites.get(entity) {
        let definition = building_definition(site.kind);
        let owner_stockpile = stockpiles
            .iter()
            .find(|(id, _)| **id == site.owner)
            .map(|(_, stockpile)| stockpile.clone())
            .unwrap_or_default();
        (
            definition,
            site.owner,
            0,
            1,
            None,
            definition.build_cost,
            definition.build_time_secs,
            owner_stockpile,
            true,
            site.progress_secs,
            site.resources_reserved,
        )
    } else {
        **text = String::new();
        return;
    };

    let castle_level = highest_castle_level_for_owner(owner, &all_buildings);
    let building_level_cap = match definition.kind {
        BuildingKind::Castle => definition.max_level,
        BuildingKind::Archery | BuildingKind::Barracks => castle_building_level_cap(castle_level),
        BuildingKind::House | BuildingKind::Monastery | BuildingKind::Tower => definition.max_level,
    };
    let blocked_by_castle = matches!(
        definition.kind,
        BuildingKind::Archery | BuildingKind::Barracks
    ) && next_level > building_level_cap;
    let can_upgrade_level = !is_site && level_value < definition.max_level && !blocked_by_castle;
    let can_afford = dev_mode.0 || upgrade_cost.can_afford(&owner_stockpile);
    let (cap_label, speed_label, current_cap, next_cap, current_speed, next_speed) =
        building_stat_lines(definition.kind, level_value, is_site, next_level);

    **text = match definition.kind {
        BuildingKind::Castle => {
            if is_site {
                if site_resources_reserved {
                    format!(
                        "{:.0}s total  |  On completion: {} {}, {} {}",
                        definition.build_time_secs,
                        cap_label,
                        next_cap,
                        speed_label,
                        next_speed as u32
                    )
                } else if dev_mode.0 {
                    "Dev Mode: free build".to_string()
                } else {
                    format!(
                        "Need W{} S{} G{}  |  On completion: {} {}, {} {}",
                        definition.build_cost.wood,
                        definition.build_cost.stone,
                        definition.build_cost.gold,
                        cap_label,
                        next_cap,
                        speed_label,
                        next_speed as u32
                    )
                }
            } else if upgrade.is_some() {
                format!(
                    "{} {} -> {}  |  {} {} -> {}",
                    cap_label,
                    current_cap,
                    next_cap,
                    speed_label,
                    current_speed as u32,
                    next_speed as u32
                )
            } else if !can_upgrade_level {
                "Highest available level reached".to_string()
            } else if !can_afford {
                format!(
                    "Need W{} S{} G{}  |  {:.0}s",
                    upgrade_cost.wood, upgrade_cost.stone, upgrade_cost.gold, upgrade_time
                )
            } else {
                format!(
                    "{} {} -> {}  |  {} {} -> {}  |  {:.0}s",
                    cap_label,
                    current_cap,
                    next_cap,
                    speed_label,
                    current_speed as u32,
                    next_speed as u32,
                    upgrade_time
                )
            }
        }
        BuildingKind::House => {
            let (residents, capacity) = house_q
                .get(entity)
                .ok()
                .map(|house| {
                    let residents = resident_q
                        .iter()
                        .filter(|resident| resident.0 == entity)
                        .count();
                    (residents as u32, house.capacity as u32)
                })
                .unwrap_or((0, HOUSE_CAPACITY as u32));
            if is_site {
                if site_resources_reserved {
                    format!(
                        "{:.0}s total  |  On completion: residents {}/{}",
                        definition.build_time_secs, residents, capacity
                    )
                } else if dev_mode.0 {
                    "Dev Mode: free build".to_string()
                } else {
                    format!(
                        "Need W{} S{}  |  On completion: residents 0/{}",
                        definition.build_cost.wood, definition.build_cost.stone, HOUSE_CAPACITY
                    )
                }
            } else {
                format!(
                    "Residents {}/{}  |  Sleep regen active",
                    residents, capacity
                )
            }
        }
        BuildingKind::Monastery => {
            if is_site {
                if site_resources_reserved {
                    format!(
                        "{:.0}s total  |  On completion: monk training unlocked",
                        definition.build_time_secs
                    )
                } else if dev_mode.0 {
                    "Dev Mode: free build".to_string()
                } else {
                    format!(
                        "Need W{} S{} G{}  |  On completion: monk training unlocked",
                        definition.build_cost.wood,
                        definition.build_cost.stone,
                        definition.build_cost.gold
                    )
                }
            } else {
                "Monk training building  |  No upgrades".to_string()
            }
        }
        BuildingKind::Tower => {
            let (garrison, capacity) = tower_q
                .get(entity)
                .ok()
                .map(|tower| {
                    let stationed = stationed_q
                        .iter()
                        .filter(|stationed| stationed.0 == entity)
                        .count();
                    (stationed as u32, tower.capacity as u32)
                })
                .unwrap_or((0, TOWER_GARRISON_CAPACITY as u32));
            if is_site {
                if site_resources_reserved {
                    format!(
                        "{:.0}s total  |  On completion: garrison {}/{}  |  vision x{:.1}",
                        definition.build_time_secs, garrison, capacity, TOWER_VISION_MULTIPLIER
                    )
                } else if dev_mode.0 {
                    "Dev Mode: free build".to_string()
                } else {
                    format!(
                        "Need W{} S{} G{}  |  On completion: vision x{:.1}",
                        definition.build_cost.wood,
                        definition.build_cost.stone,
                        definition.build_cost.gold,
                        TOWER_VISION_MULTIPLIER
                    )
                }
            } else if upgrade.is_some() {
                format!(
                    "HP {} -> {}  |  Vision x{:.1}",
                    current_cap, next_cap, next_speed
                )
            } else if !can_upgrade_level {
                "Highest available level reached".to_string()
            } else if !can_afford {
                format!(
                    "Need W{} S{} G{}  |  {:.0}s",
                    upgrade_cost.wood, upgrade_cost.stone, upgrade_cost.gold, upgrade_time
                )
            } else {
                format!(
                    "HP {} -> {}  |  Vision x{:.1}  |  {:.0}s",
                    current_cap, next_cap, next_speed, upgrade_time
                )
            }
        }
        _ => {
            if is_site {
                if site_resources_reserved {
                    format!(
                        "{:.0}s total  |  {} {:.2}/s  |  {} {}",
                        definition.build_time_secs, speed_label, next_speed, cap_label, next_cap
                    )
                } else if dev_mode.0 {
                    "Dev Mode: free build".to_string()
                } else {
                    format!(
                        "Need W{} S{} G{}",
                        definition.build_cost.wood,
                        definition.build_cost.stone,
                        definition.build_cost.gold
                    )
                }
            } else if upgrade.is_some() {
                format!(
                    "{} {:.2} -> {:.2}/s  |  {} {} -> {}",
                    speed_label, current_speed, next_speed, cap_label, current_cap, next_cap
                )
            } else if !can_upgrade_level {
                if blocked_by_castle {
                    format!(
                        "Requires Castle level {}  |  Current cap {}",
                        required_castle_level_for_building_level(next_level),
                        building_level_cap
                    )
                } else {
                    "Highest available level reached".to_string()
                }
            } else if !can_afford {
                format!(
                    "Need W{} S{} G{}  |  {:.0}s",
                    upgrade_cost.wood, upgrade_cost.stone, upgrade_cost.gold, upgrade_time
                )
            } else {
                format!(
                    "{} {:.2} -> {:.2}/s  |  {} {} -> {}  |  {:.0}s",
                    speed_label,
                    current_speed,
                    next_speed,
                    cap_label,
                    current_cap,
                    next_cap,
                    upgrade_time
                )
            }
        }
    };
}

fn update_cost_row_text<T: Component>(
    q: &mut Query<&mut Text, With<T>>,
    label: &str,
    required: u32,
    current: u32,
) {
    let Ok(mut text) = q.single_mut() else {
        return;
    };
    let status = if current >= required { "OK" } else { "Need" };
    **text = format!("{label}: {current} / {required}  {status}");
}

pub fn handle_building_upgrade_button(
    dev_mode: Res<DeveloperMode>,
    mut interaction_q: Query<&Interaction, (Changed<Interaction>, With<BuildingUpgradeButton>)>,
    selected: Res<SelectedBuilding>,
    all_buildings: Query<(&PlayerId, &Building, &BuildingLevel), With<Building>>,
    mut buildings: Query<(
        &PlayerId,
        &Building,
        &BuildingLevel,
        Option<&BuildingUpgrade>,
    )>,
    mut stockpiles: Query<(&PlayerId, &mut Stockpile)>,
    mut commands: Commands,
) {
    let Ok(interaction) = interaction_q.single_mut() else {
        return;
    };
    if *interaction != Interaction::Pressed {
        return;
    }

    let Some(entity) = selected.0 else {
        return;
    };
    let Ok((owner, building, level, upgrade)) = buildings.get_mut(entity) else {
        return;
    };
    if upgrade.is_some() {
        return;
    }

    let definition = building_definition(building.kind);
    if level.0 >= definition.max_level {
        return;
    }
    let next_level = level.0 + 1;
    let castle_level = highest_castle_level_for_owner(*owner, &all_buildings);
    if matches!(
        building.kind,
        BuildingKind::Archery | BuildingKind::Barracks
    ) && next_level > castle_building_level_cap(castle_level)
    {
        return;
    }
    let cost = building_upgrade_cost(building.kind, next_level);
    let required_secs = building_upgrade_time_secs(building.kind, next_level);

    let Some((_, mut stockpile)) = stockpiles.iter_mut().find(|(id, _)| **id == *owner) else {
        return;
    };
    if !dev_mode.0 && !cost.can_afford(&stockpile) {
        return;
    }
    if !dev_mode.0 {
        cost.subtract_from(&mut stockpile);
    }

    commands.entity(entity).insert(BuildingUpgrade {
        target_level: next_level,
        progress_secs: 0.0,
        required_secs,
    });
}
