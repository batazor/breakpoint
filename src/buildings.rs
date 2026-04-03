//! Первые здания и стройплощадки.

#![allow(dead_code)]

mod assets;
mod constants;
mod stats;
mod training;
mod types;

use bevy::{
    ecs::system::SystemParam,
    prelude::*,
    text::LineHeight,
    ui::{FocusPolicy, widget::NodeImageMode},
};
use game_types::Hp;
use rand::{Rng, SeedableRng, rngs::StdRng, seq::SliceRandom};
use crate::hud::tooltip::Tooltip;
use sheep::MoverOccupancy;
use std::collections::HashMap;

use crate::time_of_day::GameClock;
use crate::{
    bushes::Bush,
    farming::CropPlot,
    game_audio::GameplayAudioEvent,
    gold::SelectedGoldMine,
    hud::{
        DeveloperMode, HUD_PANEL_PADDING, HUD_TEXT_PARCHMENT_BODY, HUD_TEXT_PARCHMENT_MUTED,
        HUD_TEXT_PARCHMENT_TITLE, HUD_TEXT_STONE_BUTTON, HudPointerBlock, HudScrollArea,
        LocalPlayerId, SelectedActor, UiPointerBlocker, hud_parchment_padding,
    },
    inventory::{EquippedTool, ItemKind},
    map::{
        CELL_SIZE, HoveredCell, MapGridDimensions, MapRootEntity, TileKind, TileMap, YSort,
        grass_cells,
    },
    npc_ai::{NpcUtilityIntent, NpcUtilityIntentKind},
    npcs::{
        Npc, NpcBuildPower, NpcKind, NpcWorkFx, ResidentOf, ScheduleActivity, Sleep, WorkSchedule,
    },
    npcs::{NpcMotion, NpcMotionGoal},
    resources::{
        Faction, FactionDiplomacy, FactionDiplomacyStatus, FactionKind, FactionPower, Player,
        PlayerId, Stockpile, effective_ai_status_between, queue_despawn_if_exists,
    },
    rocks::Rock,
    trees::Tree,
    ui_assets::UiAssets,
};
pub use assets::{BuildingAssets, DestroyedBuilding};

pub(crate) use assets::tent_tile_atlas_layout;
use assets::{building_sprite, configure_building_sprite_visual, construction_image};
use constants::*;
pub(crate) use constants::CONSTRUCTION_SITE_WORK_RANGE;
pub(crate) use stats::building_definition;
use stats::{
    building_hp, building_hp_for_level, building_image, building_upgrade_cost,
    building_upgrade_time_secs,
};
pub use training::{
    assign_archers_to_archery_ranges, assign_barracks_units, assign_npc_towers,
    sync_tower_watch_bonus, train_npcs_at_archery_ranges, train_npcs_at_barracks,
};
pub use types::{
    AncientArtifact, ArcheryRangeTraining, AssignedBarracks, BarracksTraining, Building,
    BuildingBurning, BuildingDefinition, BuildingDescriptionText, BuildingFootprint, BuildingKind,
    BuildingLevel, BuildingLevelText, BuildingPanelRoot, BuildingTitleText, BuildingUpgrade,
    BuildingUpgradeButton, BuildingUpgradeButtonLabel, BuildingUpgradeButtonStatus,
    BuildingUpgradeCostList, BuildingUpgradeFoodCostText, BuildingUpgradeGoldCostText,
    BuildingUpgradeStoneCostText, BuildingUpgradeWoodCostText, CampfireAnimation,
    CampfireLightSource, CampfireLightVisual, CastleCore, ConstructionPlacementGhost,
    ConstructionPlacementPreview, ConstructionPlacementState, ConstructionSite, GardenPlot,
    HouseResidence, HouseVariant, MonasteryResidence, OrcTowerAnimation, RequestConstructionSite,
    SelectedBuilding, StationedAt, TentTilePart, TowerWatchpost, can_faction_building,
};

pub(crate) fn spawn_completed_building(
    commands: &mut Commands,
    map_root: Entity,
    kind: BuildingKind,
    level: u8,
    owner: PlayerId,
    footprint: BuildingFootprint,
    house_variant: Option<HouseVariant>,
) -> Entity {
    let definition = building_definition(kind);
    let building = commands
        .spawn((
            Name::new(definition.name),
            Building { kind },
            BuildingLevel(level.max(1)),
            Hp::full(building_hp_for_level(kind, level.max(1))),
            owner,
            footprint,
        ))
        .id();
    if matches!(kind, BuildingKind::Archery) {
        commands.entity(building).insert(ArcheryRangeTraining);
    }
    if matches!(kind, BuildingKind::Barracks) {
        commands.entity(building).insert(BarracksTraining);
    }
    if matches!(kind, BuildingKind::Campfire) {
        commands.entity(building).insert((
            CampfireAnimation {
                timer: Timer::from_seconds(1.0 / CAMPFIRE_IDLE_FPS, TimerMode::Repeating),
            },
            CampfireLightSource {
                radius: CAMPFIRE_LIGHT_RADIUS,
            },
        ));
    }
    if matches!(kind, BuildingKind::Castle) {
        commands.entity(building).insert(CastleCore);
    }
    if matches!(kind, BuildingKind::Garden) {
        commands.entity(building).insert(GardenPlot);
    }
    if matches!(kind, BuildingKind::House | BuildingKind::OrcHouse) {
        commands.entity(building).insert(HouseResidence {
            capacity: HOUSE_CAPACITY,
        });
    }
    if matches!(kind, BuildingKind::Tent) {
        commands.entity(building).insert(HouseResidence {
            capacity: TENT_CAPACITY,
        });
    }
    if matches!(kind, BuildingKind::Monastery) {
        commands.entity(building).insert(MonasteryResidence {
            capacity: MONASTERY_CAPACITY,
        });
    }
    if matches!(kind, BuildingKind::Tower | BuildingKind::OrcTower) {
        commands.entity(building).insert(TowerWatchpost {
            capacity: TOWER_GARRISON_CAPACITY,
        });
    }
    if let Some(house_variant) = house_variant {
        commands.entity(building).insert(house_variant);
    }
    commands.entity(map_root).add_child(building);
    building
}

pub fn setup_building_hud(mut commands: Commands, ui_assets: Res<UiAssets>) {
    let food_icon = ui_assets.hud_meat.clone();
    let wood_icon = ui_assets.hud_wood.clone();
    let stone_icon = ui_assets.hud_stone.clone();
    let gold_icon = ui_assets.hud_gold.clone();

    commands
        .spawn((
            Name::new("BuildingPanel"),
            BuildingPanelRoot,
            UiPointerBlocker,
            Visibility::Hidden,
            Interaction::default(),
            FocusPolicy::Block,
            ImageNode::new(ui_assets.ui_banner_connection_left.clone())
                .with_mode(NodeImageMode::Sliced(ui_assets.slicer_banner_left.clone())),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                right: Val::Px(12.0),
                width: Val::Px(BUILDING_PANEL_WIDTH),
                max_height: Val::Vh(92.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                padding: hud_parchment_padding(HUD_PANEL_PADDING + 8.0, HUD_PANEL_PADDING),
                border: UiRect::ZERO,
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
            HudScrollArea,
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
            BorderColor::all(Color::NONE),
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
                TextColor(HUD_TEXT_PARCHMENT_TITLE),
            ));
            parent.spawn((
                BuildingLevelText,
                Text::new("Level"),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 18.0,
                    ..default()
                },
                TextColor(HUD_TEXT_PARCHMENT_BODY),
            ));
            parent.spawn((
                BuildingDescriptionText,
                Text::new("Description"),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(HUD_TEXT_PARCHMENT_MUTED),
            ));
            parent
                .spawn((
                    Name::new("BuildingUpgradeCostList"),
                    BuildingUpgradeCostList,
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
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
                        BuildingUpgradeFoodCostText,
                        BUILDING_COST_ICON_SIZE,
                    );
                    spawn_building_cost_row(
                        list,
                        "Wood",
                        wood_icon,
                        ui_assets.font.clone(),
                        BuildingUpgradeWoodCostText,
                        BUILDING_COST_ICON_SIZE,
                    );
                    spawn_building_cost_row(
                        list,
                        "Stone",
                        stone_icon,
                        ui_assets.font.clone(),
                        BuildingUpgradeStoneCostText,
                        BUILDING_COST_ICON_SIZE,
                    );
                    spawn_building_cost_row(
                        list,
                        "Gold",
                        gold_icon,
                        ui_assets.font.clone(),
                        BuildingUpgradeGoldCostText,
                        BUILDING_COST_GOLD_ICON_SIZE,
                    );
                });
            parent
                .spawn((
                    BuildingUpgradeButton,
                    Tooltip::new("Улучшить здание до следующего уровня"),
                    UiPointerBlocker,
                    Button,
                    Node {
                        width: Val::Percent(100.0),
                        min_height: Val::Px(108.0),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::FlexStart,
                        align_items: AlignItems::FlexStart,
                        align_self: AlignSelf::Stretch,
                        border: UiRect::all(Val::Px(1.0)),
                        padding: UiRect::new(
                            Val::Px(12.0),
                            Val::Px(12.0),
                            Val::Px(12.0),
                            Val::Px(14.0),
                        ),
                        margin: UiRect::top(Val::Px(4.0)),
                        row_gap: Val::Px(6.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.28, 0.22, 0.08, 0.96)),
                    BorderColor::all(Color::NONE),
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
                        LineHeight::RelativeToFont(1.2),
                        TextColor(HUD_TEXT_STONE_BUTTON),
                    ));
                    button.spawn((
                        BuildingUpgradeButtonStatus,
                        Text::new("Status"),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 14.0,
                            ..default()
                        },
                        LineHeight::RelativeToFont(1.35),
                        TextColor(Color::srgba(0.93, 0.88, 0.78, 0.92)),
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
    marker: T,
    icon_size: f32,
) {
    let row_h = BUILDING_COST_ROW_HEIGHT.max(icon_size);
    let icon_top = (row_h - icon_size) * 0.5;
    parent
        .spawn((
            Name::new(format!("BuildingCostRow{label}")),
            Node {
                width: Val::Percent(100.0),
                min_height: Val::Px(row_h),
                max_height: Val::Px(row_h),
                padding: UiRect::new(
                    Val::Px(icon_size + 14.0),
                    Val::Px(10.0),
                    Val::Px(0.0),
                    Val::Px(0.0),
                ),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexStart,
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
                    top: Val::Px(icon_top),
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
                TextColor(HUD_TEXT_STONE_BUTTON),
            ));
        });
}

type FoliageEntityQuery<'w, 's, T> = Query<'w, 's, (Entity, &'static T), With<T>>;

#[derive(SystemParam)]
pub(crate) struct ConstructionSiteRequestWorld<'w, 's> {
    assets: Res<'w, BuildingAssets>,
    map_root: Res<'w, MapRootEntity>,
    tilemap: Res<'w, TileMap>,
    grid: Res<'w, crate::map::MapGridDimensions>,
    occupancy: Res<'w, MoverOccupancy>,
    players: Query<'w, 's, (&'static PlayerId, &'static Faction), With<Player>>,
    existing_buildings: Query<'w, 's, &'static BuildingFootprint, With<Building>>,
    existing_sites: Query<'w, 's, &'static BuildingFootprint, With<ConstructionSite>>,
    tree_q: FoliageEntityQuery<'w, 's, Tree>,
    bush_q: FoliageEntityQuery<'w, 's, Bush>,
    rock_q: FoliageEntityQuery<'w, 's, Rock>,
}

pub fn handle_request_construction_sites(
    mut commands: Commands,
    mut requests: MessageReader<RequestConstructionSite>,
    world: ConstructionSiteRequestWorld,
) {
    for request in requests.read().copied() {
        let Some((_, faction)) = world.players.iter().find(|(id, _)| **id == request.owner) else {
            continue;
        };
        if !can_faction_building(request.kind, faction.kind) {
            continue;
        }
        let definition = building_definition(request.kind);
        if !can_place_building_at(
            &world.tilemap,
            &world.occupancy,
            request.origin,
            definition.footprint,
            &world.existing_buildings,
            &world.existing_sites,
        ) {
            continue;
        }
        let origin = request.origin;
        let footprint = BuildingFootprint {
            origin,
            size: definition.footprint,
        };
        let footprint_cells: std::collections::HashSet<_> = footprint.cells().collect();

        for (entity, tree) in &world.tree_q {
            if footprint_cells.contains(&tree.cell) {
                queue_despawn_if_exists(&mut commands, entity);
            }
        }
        for (entity, bush) in &world.bush_q {
            if footprint_cells.contains(&bush.cell) {
                queue_despawn_if_exists(&mut commands, entity);
            }
        }
        for (entity, rock) in &world.rock_q {
            if footprint_cells.contains(&rock.cell) {
                queue_despawn_if_exists(&mut commands, entity);
            }
        }

        let center = footprint.center_world(&world.grid);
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
        let assets = &world.assets;
        let mut ghost_sprite = building_sprite(
            request.kind,
            construction_image(request.kind, house_variant, &assets),
            0.33,
        );
        configure_building_sprite_visual(
            &mut ghost_sprite,
            request.kind,
            house_variant,
            false,
            true,
            assets,
        );
        let ghost = commands
            .spawn((
                Name::new(format!("ConstructionSite {} Ghost", definition.name)),
                ghost_sprite,
            ))
            .id();
        commands.entity(site).add_child(ghost);
        commands.entity(world.map_root.0).add_child(site);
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

pub fn setup_world_ruins(
    mut commands: Commands,
    assets: Res<BuildingAssets>,
    map_root: Res<MapRootEntity>,
    tilemap: Res<TileMap>,
    grid: Res<MapGridDimensions>,
    occupancy: Res<MoverOccupancy>,
    players: Query<(&PlayerId, &Faction), With<Player>>,
    existing_buildings: Query<&BuildingFootprint, With<Building>>,
    existing_sites: Query<&BuildingFootprint, With<ConstructionSite>>,
) {
    let human_owner = players
        .iter()
        .find(|(_, faction)| faction.kind == FactionKind::Human)
        .map(|(id, _)| *id);
    let Some((orc_owner, _)) = players
        .iter()
        .find(|(_, faction)| faction.kind == FactionKind::Orc)
    else {
        return;
    };

    let mut blocked = existing_buildings
        .iter()
        .flat_map(|footprint| footprint.cells())
        .collect::<std::collections::HashSet<_>>();
    blocked.extend(
        existing_sites
            .iter()
            .flat_map(|footprint| footprint.cells()),
    );

    let mut rng = StdRng::seed_from_u64(0x0AC7_7004);
    let mut grass = grass_cells(&tilemap);
    grass.shuffle(&mut rng);

    let ruin_order = std::iter::repeat(BuildingKind::OrcHouse)
        .take(ORC_HOUSE_RUIN_COUNT)
        .chain(std::iter::repeat(BuildingKind::OrcTower).take(ORC_TOWER_RUIN_COUNT))
        .chain(std::iter::repeat(BuildingKind::Castle).take(CASTLE_RUIN_COUNT));

    for kind in ruin_order {
        let definition = building_definition(kind);
        let Some(origin) = grass.iter().copied().find(|origin| {
            let footprint = BuildingFootprint {
                origin: *origin,
                size: definition.footprint,
            };
            can_place_building_at(
                &tilemap,
                &occupancy,
                *origin,
                definition.footprint,
                &existing_buildings,
                &existing_sites,
            ) && footprint.cells().all(|cell| !blocked.contains(&cell))
        }) else {
            continue;
        };
        let footprint = BuildingFootprint {
            origin,
            size: definition.footprint,
        };
        blocked.extend(footprint.cells());

        let mut sprite = building_sprite(kind, building_image(kind, None, true, &assets), 1.0);
        configure_building_sprite_visual(&mut sprite, kind, None, true, false, &assets);
        sprite.color = Color::srgb(0.88, 0.84, 0.80);

        let ruin = commands
            .spawn((
                Name::new(format!("Ancient {}", definition.name)),
                Building { kind },
                BuildingLevel(1),
                Hp::new(0, building_hp(kind)),
                if matches!(kind, BuildingKind::Castle) {
                    human_owner.unwrap_or(*orc_owner)
                } else {
                    *orc_owner
                },
                footprint,
                AncientArtifact,
                DestroyedBuilding,
                sprite,
                Transform::from_translation(footprint.center_world(&grid).extend(ARCHERY_BUILDING_Z)),
                YSort {
                    base_z: ARCHERY_BUILDING_Z,
                },
            ))
            .id();
        commands.entity(map_root.0).add_child(ruin);

        if matches!(kind, BuildingKind::Castle) {
            let center = footprint.center_world(&grid).extend(1.02);
            let wood_amount = rng.random_range(CASTLE_RUIN_WOOD_MIN..=CASTLE_RUIN_WOOD_MAX);
            let stone_amount = rng.random_range(CASTLE_RUIN_STONE_MIN..=CASTLE_RUIN_STONE_MAX);
            crate::inventory::spawn_world_item(
                &mut commands,
                map_root.0,
                ItemKind::Wood,
                wood_amount,
                center + Vec3::new(-CELL_SIZE.x * 0.7, -CELL_SIZE.y * 0.2, 0.0),
            );
            crate::inventory::spawn_world_item(
                &mut commands,
                map_root.0,
                ItemKind::Stone,
                stone_amount,
                center + Vec3::new(CELL_SIZE.x * 0.7, CELL_SIZE.y * 0.15, 0.0),
            );
        }
    }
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

pub fn sync_building_visuals(
    assets: Res<BuildingAssets>,
    grid: Res<MapGridDimensions>,
    mut commands: Commands,
    q: Query<
        (
            Entity,
            &Building,
            &BuildingFootprint,
            Option<&BuildingUpgrade>,
            Option<&HouseVariant>,
            Has<DestroyedBuilding>,
        ),
        Added<Building>,
    >,
) {
    for (entity, building, footprint, upgrade, house_variant, destroyed) in &q {
        if matches!(building.kind, BuildingKind::Garden) {
            let mut sprite = Sprite::from_color(
                Color::srgba(0.42, 0.27, 0.14, 0.74),
                footprint.size.as_vec2() * CELL_SIZE * Vec2::new(0.94, 0.94),
            );
            if upgrade.is_some() {
                sprite.color = Color::srgba(0.50, 0.34, 0.18, 0.58);
            }
            commands.entity(entity).insert((
                sprite,
                Transform::from_translation(footprint.center_world(&grid).extend(ARCHERY_BUILDING_Z)),
                YSort {
                    base_z: ARCHERY_BUILDING_Z,
                },
            ));
            continue;
        }
        if matches!(building.kind, BuildingKind::Tent) {
            let half_x = CELL_SIZE.x * 0.25;
            let half_y = CELL_SIZE.y * 0.25;
            let quad = Vec2::new(CELL_SIZE.x * 0.5, CELL_SIZE.y * 0.5);
            let center = footprint.center_world(&grid).extend(ARCHERY_BUILDING_Z);
            let sheet = assets.tent_sheet.clone();
            let layout = assets.tent_layout.clone();
            let base_color = if destroyed {
                Color::srgb(0.88, 0.84, 0.80)
            } else if upgrade.is_some() {
                Color::srgba(1.0, 1.0, 1.0, 0.72)
            } else {
                Color::WHITE
            };
            commands.entity(entity).insert((
                Transform::from_translation(center),
                YSort {
                    base_z: ARCHERY_BUILDING_Z,
                },
            ));
            commands.entity(entity).with_children(|parent| {
                for (idx, offset) in [
                    (0u32, Vec3::new(-half_x, half_y, 0.0)),
                    (1u32, Vec3::new(half_x, half_y, 0.0)),
                    (2u32, Vec3::new(-half_x, -half_y, 0.0)),
                    (3u32, Vec3::new(half_x, -half_y, 0.0)),
                ] {
                    parent.spawn((
                        TentTilePart,
                        Sprite {
                            image: sheet.clone(),
                            custom_size: Some(quad),
                            color: base_color,
                            texture_atlas: Some(TextureAtlas {
                                layout: layout.clone(),
                                index: idx as usize,
                            }),
                            ..default()
                        },
                        Transform::from_translation(offset),
                    ));
                }
            });
            continue;
        }
        let mut sprite = building_sprite(
            building.kind,
            building_image(building.kind, house_variant.copied(), destroyed, &assets),
            1.0,
        );
        configure_building_sprite_visual(
            &mut sprite,
            building.kind,
            house_variant.copied(),
            destroyed,
            false,
            &assets,
        );
        if upgrade.is_some() {
            sprite.color = Color::srgba(1.0, 1.0, 1.0, 0.72);
        }
        let mut entity_commands = commands.entity(entity);
        entity_commands.insert((
            sprite,
            Transform::from_translation(footprint.center_world(&grid).extend(ARCHERY_BUILDING_Z)),
            YSort {
                base_z: ARCHERY_BUILDING_Z,
            },
        ));
        if matches!(building.kind, BuildingKind::OrcTower) && !destroyed {
            entity_commands.insert(OrcTowerAnimation {
                timer: Timer::from_seconds(1.0 / ORC_TOWER_IDLE_FPS, TimerMode::Repeating),
            });
        }
    }
}

type ConstructionSiteQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut ConstructionSite,
        &'static BuildingFootprint,
        &'static mut Sprite,
        Option<&'static HouseVariant>,
    ),
>;

type ConstructionBuilderQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static PlayerId,
        &'static Transform,
        &'static NpcBuildPower,
        &'static Sleep,
        &'static WorkSchedule,
        Option<&'static NpcMotion>,
        &'static NpcKind,
        Option<&'static EquippedTool>,
        Option<&'static NpcUtilityIntent>,
    ),
    With<Npc>,
>;

#[derive(SystemParam)]
pub(crate) struct ConstructionAdvanceWorld<'w, 's> {
    time: Res<'w, Time>,
    clock: Res<'w, GameClock>,
    dev_mode: Res<'w, DeveloperMode>,
    map_root: Res<'w, MapRootEntity>,
    map_grid: Res<'w, MapGridDimensions>,
    sites: ConstructionSiteQuery<'w, 's>,
    diplomacy_q: Query<'w, 's, (&'static PlayerId, &'static FactionDiplomacy), With<Player>>,
    power_q: Query<'w, 's, (&'static PlayerId, &'static FactionPower), With<Player>>,
    builders: ConstructionBuilderQuery<'w, 's>,
    stockpiles: Query<'w, 's, (&'static PlayerId, &'static mut Stockpile)>,
    audio_events: MessageWriter<'w, GameplayAudioEvent>,
    construction_audio_cooldowns: Local<'s, HashMap<Entity, f32>>,
}

pub fn advance_construction_sites(mut commands: Commands, mut world: ConstructionAdvanceWorld) {
    let current_hour = world.clock.current_hour_slot();
    for cooldown in world.construction_audio_cooldowns.values_mut() {
        *cooldown = (*cooldown - world.time.delta_secs()).max(0.0);
    }
    world
        .construction_audio_cooldowns
        .retain(|_, cooldown| *cooldown > 0.0);

    for (entity, mut site, footprint, mut sprite, house_variant) in &mut world.sites {
        let definition = building_definition(site.kind);
        let site_center = footprint.center_world(&world.map_grid);
        let work_range_sq = CONSTRUCTION_SITE_WORK_RANGE * CONSTRUCTION_SITE_WORK_RANGE;
        let Some((_, mut stockpile)) = world
            .stockpiles
            .iter_mut()
            .find(|(id, _)| **id == site.owner)
        else {
            continue;
        };

        if !site.resources_reserved {
            let cost = definition.build_cost;
            if !world.dev_mode.0 {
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
        for (
            builder_entity,
            owner,
            builder_tf,
            npc_build_power,
            sleep,
            schedule,
            motion,
            kind,
            equipped,
            utility_intent,
        ) in &world.builders
        {
            let contributes = !sleep.sleeping
                && matches!(schedule.activity_at(current_hour), ScheduleActivity::Work)
                && !motion.is_some_and(|motion| motion.goal == NpcMotionGoal::Raid)
                && (!matches!(kind, NpcKind::Goblin)
                    || utility_intent
                        .is_some_and(|intent| intent.kind == NpcUtilityIntentKind::WorkEconomy))
                && matches!(
                    effective_ai_status_between(
                        *owner,
                        site.owner,
                        &world.diplomacy_q,
                        &world.power_q
                    ),
                    FactionDiplomacyStatus::Ally
                );
            if !contributes {
                continue;
            }
            if builder_tf
                .translation
                .truncate()
                .distance_squared(site_center)
                > work_range_sq
            {
                continue;
            }
            build_power +=
                npc_build_power.speed_multiplier.max(0.1) * world.clock.work_multiplier();
            if matches!(kind, NpcKind::Settler | NpcKind::Goblin)
                && equipped.is_some_and(|tool| tool.kind == ItemKind::Hammer)
            {
                commands.entity(builder_entity).insert(match kind {
                    NpcKind::Goblin => NpcWorkFx::new_goblin_hammer(),
                    _ => NpcWorkFx::new_settler(),
                });
            }
        }
        if build_power <= f32::EPSILON {
            continue;
        }

        if world
            .construction_audio_cooldowns
            .get(&entity)
            .copied()
            .unwrap_or(0.0)
            <= 0.0
        {
            world
                .audio_events
                .write(GameplayAudioEvent::ConstructionTick);
            world.construction_audio_cooldowns.insert(entity, 0.45);
        }

        site.progress_secs += world.time.delta_secs() * build_power;
        let t = (site.progress_secs / definition.build_time_secs).clamp(0.0, 1.0);
        sprite.color = Color::srgba(0.76, 0.62, 0.26, 0.22 + t * 0.48);

        if site.progress_secs < definition.build_time_secs {
            continue;
        }

        let _building = spawn_completed_building(
            &mut commands,
            world.map_root.0,
            site.kind,
            1,
            site.owner,
            *footprint,
            house_variant.copied(),
        );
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
    assets: Res<BuildingAssets>,
    time: Res<Time>,
    mut sprite_queries: ParamSet<(
        Query<
            (
                Entity,
                &Building,
                Option<&HouseVariant>,
                Has<DestroyedBuilding>,
                Option<&mut Sprite>,
                Option<&BuildingBurning>,
            ),
            (With<Building>, Without<BuildingUpgrade>),
        >,
        Query<&mut Sprite, With<TentTilePart>>,
    )>,
    children_q: Query<&Children>,
) {
    let pulse = 0.75 + 0.25 * (time.elapsed_secs() * 8.0).sin().abs();
    let mut tent_color_updates = Vec::new();
    for (entity, building, house_variant, destroyed, sprite, burning) in &mut sprite_queries.p0() {
        if matches!(building.kind, BuildingKind::Garden) {
            let Some(mut sprite) = sprite else {
                continue;
            };
            sprite.image = Handle::default();
            sprite.texture_atlas = None;
            sprite.custom_size = sprite
                .custom_size
                .or(Some(CELL_SIZE * Vec2::new(3.76, 3.76)));
            sprite.color = if burning.is_some() {
                Color::srgba(0.92, 0.44 + pulse * 0.12, 0.22, 0.96)
            } else {
                Color::srgba(0.42, 0.27, 0.14, 0.74)
            };
            continue;
        }
        if matches!(building.kind, BuildingKind::Tent) {
            let color = if destroyed {
                Color::srgb(0.88, 0.84, 0.80)
            } else if burning.is_some() {
                Color::srgba(1.0, 0.62 + pulse * 0.18, 0.42 + pulse * 0.12, 1.0)
            } else {
                Color::WHITE
            };
            let Ok(children) = children_q.get(entity) else {
                continue;
            };
            for child in children.iter() {
                tent_color_updates.push((child, color));
            }
            continue;
        }
        let Some(mut sprite) = sprite else {
            continue;
        };
        configure_building_sprite_visual(
            &mut sprite,
            building.kind,
            house_variant.copied(),
            destroyed,
            false,
            &assets,
        );
        sprite.color = if destroyed {
            Color::srgb(0.88, 0.84, 0.80)
        } else if burning.is_some() {
            Color::srgba(1.0, 0.62 + pulse * 0.18, 0.42 + pulse * 0.12, 1.0)
        } else {
            Color::WHITE
        };
    }
    for (child, color) in tent_color_updates {
        if let Ok(mut sprite) = sprite_queries.p1().get_mut(child) {
            sprite.color = color;
        }
    }
}

pub fn animate_orc_towers(
    time: Res<Time>,
    mut towers: Query<
        (&mut OrcTowerAnimation, &mut Sprite),
        (
            With<Building>,
            Without<DestroyedBuilding>,
            Without<BuildingUpgrade>,
        ),
    >,
) {
    for (mut anim, mut sprite) in &mut towers {
        anim.timer.tick(time.delta());
        if anim.timer.just_finished() {
            let Some(atlas) = sprite.texture_atlas.as_mut() else {
                continue;
            };
            atlas.index = (atlas.index + 1) % 4;
        }
    }
}

pub fn animate_campfires(
    time: Res<Time>,
    mut campfires: Query<
        (&mut CampfireAnimation, &mut Sprite),
        (
            With<Building>,
            Without<DestroyedBuilding>,
            Without<BuildingUpgrade>,
        ),
    >,
) {
    for (mut anim, mut sprite) in &mut campfires {
        anim.timer.tick(time.delta());
        if anim.timer.just_finished() {
            let Some(atlas) = sprite.texture_atlas.as_mut() else {
                continue;
            };
            atlas.index = (atlas.index + 1) % 24;
        }
    }
}

pub fn sync_campfire_light_sources(
    mut commands: Commands,
    clock: Res<GameClock>,
    time: Res<Time>,
    campfires: Query<
        (Entity, &CampfireLightSource, Option<&Children>),
        (With<Building>, Without<DestroyedBuilding>),
    >,
    visuals: Query<(), With<CampfireLightVisual>>,
    mut light_sprites: Query<&mut Sprite>,
) {
    let darkness = 1.0 - clock.daylight_factor();
    for (campfire, light, children) in &campfires {
        let mut light_entity = None;
        if let Some(children) = children {
            for child in children {
                if visuals.get(*child).is_ok() {
                    light_entity = Some(*child);
                    break;
                }
            }
        }

        let entity = if let Some(entity) = light_entity {
            entity
        } else {
            let entity = commands
                .spawn((
                    Name::new("CampfireLight"),
                    CampfireLightVisual,
                    Sprite {
                        color: Color::srgba(1.0, 0.62, 0.22, 0.0),
                        custom_size: Some(Vec2::splat(light.radius * 2.0)),
                        ..default()
                    },
                    Transform::from_translation(Vec3::new(0.0, 0.0, -0.02)),
                ))
                .id();
            commands.entity(campfire).add_child(entity);
            entity
        };

        if let Ok(mut sprite) = light_sprites.get_mut(entity) {
            let pulse = 0.92 + 0.08 * (time.elapsed_secs() * 6.5).sin().abs();
            sprite.custom_size = Some(Vec2::splat(light.radius * 2.0 * pulse));
            sprite.color = Color::srgba(
                1.0,
                0.62 + pulse * 0.06,
                0.22,
                (darkness * 0.42).clamp(0.0, 0.42),
            );
        }
    }
}

pub fn advance_building_fires(
    mut commands: Commands,
    time: Res<Time>,
    mut buildings: Query<
        (Entity, &mut BuildingBurning, &mut Hp),
        (With<Building>, Without<BuildingUpgrade>),
    >,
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
            &WorkSchedule,
            Option<&NpcMotion>,
            &NpcKind,
            Option<&EquippedTool>,
            Option<&NpcUtilityIntent>,
        ),
        With<Npc>,
    >,
    mut q: Query<(&PlayerId, &mut BuildingLevel, &mut BuildingUpgrade), With<Building>>,
) {
    let current_hour = clock.current_hour_slot();
    for (owner, mut level, mut upgrade) in &mut q {
        let mut build_power = 0.0;
        for (
            builder_entity,
            builder_owner,
            npc_build_power,
            sleep,
            schedule,
            motion,
            kind,
            equipped,
            utility_intent,
        ) in &builders
        {
            let contributes = !sleep.sleeping
                && matches!(schedule.activity_at(current_hour), ScheduleActivity::Work)
                && !motion.is_some_and(|motion| motion.goal == NpcMotionGoal::Raid)
                && (!matches!(kind, NpcKind::Goblin)
                    || utility_intent
                        .is_some_and(|intent| intent.kind == NpcUtilityIntentKind::WorkEconomy))
                && matches!(
                    effective_ai_status_between(*builder_owner, *owner, &diplomacy_q, &power_q),
                    FactionDiplomacyStatus::Ally
                );
            if !contributes {
                continue;
            }
            build_power += npc_build_power.speed_multiplier.max(0.1) * clock.work_multiplier();
            if matches!(kind, NpcKind::Settler | NpcKind::Goblin)
                && equipped.is_some_and(|tool| tool.kind == ItemKind::Hammer)
            {
                commands.entity(builder_entity).insert(match kind {
                    NpcKind::Goblin => NpcWorkFx::new_goblin_hammer(),
                    _ => NpcWorkFx::new_settler(),
                });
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
        BuildingKind::Bed => {
            let current_capacity = if is_site { 0 } else { 2 };
            let next_capacity = 2;
            let current_regen = if is_site { 0.0 } else { 0.8 };
            let next_regen = 0.8;
            (
                "Residents".to_string(),
                "Sleep regen".to_string(),
                current_capacity,
                next_capacity,
                current_regen,
                next_regen,
            )
        }
        BuildingKind::Campfire => {
            let current_radius = if is_site {
                0
            } else {
                CAMPFIRE_LIGHT_RADIUS as u32
            };
            let next_radius = CAMPFIRE_LIGHT_RADIUS as u32;
            let current_heat = if is_site { 0.0 } else { 1.0 };
            let next_heat = 1.0;
            (
                "Light radius".to_string(),
                "Heat source".to_string(),
                current_radius,
                next_radius,
                current_heat,
                next_heat,
            )
        }
        BuildingKind::Garden => {
            let current_plots = if is_site { 0 } else { 16 };
            let next_plots = 16;
            let current_yield = if is_site { 0.0 } else { 1.0 };
            let next_yield = 1.0;
            (
                "Plant slots".to_string(),
                "Food cycle".to_string(),
                current_plots,
                next_plots,
                current_yield,
                next_yield,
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
        BuildingKind::Tent => {
            let current_capacity = if is_site { 0 } else { TENT_CAPACITY as u32 };
            let next_capacity = TENT_CAPACITY as u32;
            let current_regen = if is_site { 0.0 } else { 0.85 };
            let next_regen = 0.85;
            (
                "Residents".to_string(),
                "Sleep regen".to_string(),
                current_capacity,
                next_capacity,
                current_regen,
                next_regen,
            )
        }
        BuildingKind::OrcHouse => {
            let current_capacity = if is_site { 0 } else { HOUSE_CAPACITY as u32 };
            let next_capacity = HOUSE_CAPACITY as u32;
            let current_ruins = if is_site { 0.0 } else { 1.0 };
            let next_ruins = 1.0;
            (
                "Residents".to_string(),
                "Ruins on death".to_string(),
                current_capacity,
                next_capacity,
                current_ruins,
                next_ruins,
            )
        }
        BuildingKind::OrcTower => {
            let current_hp = if is_site {
                0
            } else {
                building_hp_for_level(BuildingKind::OrcTower, level)
            };
            let next_hp = building_hp_for_level(BuildingKind::OrcTower, next_level);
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
    context_menu: Res<crate::hud::NpcContextMenuState>,
    mut selected: ResMut<SelectedBuilding>,
    mut selected_actor: ResMut<SelectedActor>,
    mut selected_gold_mine: ResMut<SelectedGoldMine>,
    building_q: Query<(Entity, &BuildingFootprint), With<Building>>,
    site_q: Query<(Entity, &BuildingFootprint), With<ConstructionSite>>,
    crop_q: Query<&CropPlot>,
) {
    let panel_blocks = panel_root_q
        .iter()
        .chain(panel_button_q.iter())
        .any(|interaction| matches!(*interaction, Interaction::Hovered | Interaction::Pressed));

    if !mouse_buttons.just_pressed(MouseButton::Left)
        || hud_block.0
        || panel_blocks
        || placement.selected_kind.is_some()
        || context_menu.open
    {
        return;
    }

    let Some(cell) = hovered.0 else {
        selected.0 = None;
        return;
    };
    if crop_q.iter().any(|crop| crop.cell == cell) {
        return;
    }

    selected.0 = building_q
        .iter()
        .chain(site_q.iter())
        .find(|(_, footprint)| footprint.cells().any(|occupied| occupied == cell))
        .map(|(entity, _)| entity);
    if selected.0.is_some() {
        selected_actor.0 = None;
        selected_gold_mine.0 = None;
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
    grid: Res<MapGridDimensions>,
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
    let center = footprint_data.center_world(&grid);
    tf.translation = center.extend(PLACEMENT_GHOST_Z);

    let mut ghost = building_sprite(kind, construction_image(kind, None, &assets), 0.38);
    configure_building_sprite_visual(&mut ghost, kind, None, false, true, &assets);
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
    players: Query<(&PlayerId, &Faction), With<Player>>,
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
    let Some((_, faction)) = players.iter().find(|(id, _)| id.0 == local_player.0) else {
        return;
    };
    if !can_faction_building(kind, faction.kind) {
        return;
    }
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
            Has<AncientArtifact>,
        ),
        With<Building>,
    >,
    sites: Query<(&ConstructionSite, &BuildingFootprint)>,
    house_q: Query<&HouseResidence, With<Building>>,
    tower_q: Query<&TowerWatchpost, With<Building>>,
    resident_q: Query<&ResidentOf, With<Npc>>,
    stationed_q: Query<&StationedAt, With<Npc>>,
    mut vis_q: ParamSet<(
        Query<(&mut Visibility, &mut Node), With<BuildingPanelRoot>>,
        Query<&mut Visibility, With<BuildingUpgradeButton>>,
        Query<&mut Visibility, With<BuildingUpgradeCostList>>,
    )>,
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
    let mut root_vis_q = vis_q.p0();
    let Ok((mut root_vis, mut root_node)) = root_vis_q.single_mut() else {
        return;
    };

    let Some(entity) = selected.0 else {
        root_node.display = Display::None;
        *root_vis = Visibility::Hidden;
        return;
    };

    root_node.display = Display::Flex;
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
        is_ancient_artifact,
        site_progress_secs,
        site_resources_reserved,
    ) = if let Ok((_, building, owner, level, upgrade, ancient_artifact)) = buildings.get(entity) {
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
            ancient_artifact,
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
            false,
            site.progress_secs,
            site.resources_reserved,
        )
    } else {
        root_node.display = Display::None;
        *root_vis = Visibility::Hidden;
        return;
    };
    let castle_level = highest_castle_level_for_owner(owner, &all_buildings);
    let building_level_cap = match definition.kind {
        BuildingKind::Castle => definition.max_level,
        BuildingKind::Archery | BuildingKind::Barracks => castle_building_level_cap(castle_level),
        BuildingKind::Bed | BuildingKind::Campfire | BuildingKind::Garden => definition.max_level,
        BuildingKind::House
        | BuildingKind::Tent
        | BuildingKind::OrcHouse
        | BuildingKind::OrcTower
        | BuildingKind::Monastery
        | BuildingKind::Tower => definition.max_level,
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
        **text = if is_ancient_artifact {
            format!("Следы прошлого: {}", definition.name)
        } else if is_site {
            format!("{} Site", definition.name)
        } else {
            definition.name.to_string()
        };
    }
    if let Ok(mut text) = text_q.p1().single_mut() {
        **text = if is_ancient_artifact {
            "Заброшенный артефакт".to_string()
        } else if is_site {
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
        **text = if is_ancient_artifact {
            format!(
                "Размер: {}x{}\nСостояние: древние руины\n\nПеред нами следы тех, кто жил здесь задолго до нынешних фракций. Обугленные балки, осевшая кладка и разрушенные стены говорят о поселении, которое погибло много лет назад. Улучшать здесь нечего: это не действующее здание, а память о тех, кто был до нас.",
                definition.footprint.x, definition.footprint.y,
            )
        } else {
            match definition.kind {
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
                    let (residents, capacity) =
                        house_occupancy.unwrap_or((0, HOUSE_CAPACITY as usize));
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
                BuildingKind::OrcHouse => {
                    let (residents, capacity) =
                        house_occupancy.unwrap_or((0, HOUSE_CAPACITY as usize));
                    format!(
                        "{}\n\nFootprint: {}x{}\nCapacity: {} / {}\nDestroyed state: leaves a ruined hut on the map.\nWhile intact it works as normal housing for residents.{}",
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
                BuildingKind::Bed => {
                    let (residents, capacity) =
                        house_occupancy.unwrap_or((0, 2 as usize));
                    format!(
                        "{}\n\nFootprint: {}x{}\nCapacity: {} / {}\nCompact sleeping quarters for up to 2 residents.{}",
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
                BuildingKind::Tent => {
                    let (residents, capacity) =
                        house_occupancy.unwrap_or((0, TENT_CAPACITY as usize));
                    format!(
                        "{}\n\nFootprint: {}x{}\nCapacity: {} / {}\nLight shelter: one resident; 2×2 tile sprite, one map cell.{}",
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
                BuildingKind::OrcTower => {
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
                        "{}\n\nFootprint: {}x{}\nGarrison: {} / {}\nDestroyed state: leaves a ruined tower on the map.\nObservation: +150% vision range for the stationed NPC.{}",
                        definition.description,
                        definition.footprint.x,
                        definition.footprint.y,
                        garrison,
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
                BuildingKind::Garden => format!(
                    "{}\n\nFootprint: {}x{}\nPlant slots: 16\nUse: NPCs can transplant wild sprouts here, harvest mature crops, and keep food production cycling.{}",
                    definition.description,
                    definition.footprint.x,
                    definition.footprint.y,
                    if is_site && !site_resources_reserved {
                        "\n\nProgress is paused until the required resources are available in the stockpile."
                    } else {
                        ""
                    }
                ),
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
                        BuildingKind::Bed => unreachable!(),
                        BuildingKind::Campfire => "Provides light and supports future cooking.",
                        BuildingKind::Castle => unreachable!(),
                        BuildingKind::Garden => unreachable!(),
                        BuildingKind::House => unreachable!(),
                        BuildingKind::Tent => unreachable!(),
                        BuildingKind::OrcHouse => unreachable!(),
                        BuildingKind::OrcTower => unreachable!(),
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
            }
        };
    }
    if is_ancient_artifact {
        if let Ok(mut text) = text_q.p3().single_mut() {
            **text = String::new();
        }
        if let Ok(mut text) = text_q.p4().single_mut() {
            **text = String::new();
        }
        if let Ok(mut text) = text_q.p5().single_mut() {
            **text = String::new();
        }
        if let Ok(mut text) = text_q.p6().single_mut() {
            **text = String::new();
        }
    } else {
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
    }
    let mut button_vis_q = vis_q.p1();
    if let Ok(mut vis) = button_vis_q.single_mut() {
        *vis = if is_ancient_artifact {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
    let mut cost_list_vis_q = vis_q.p2();
    if let Ok(mut vis) = cost_list_vis_q.single_mut() {
        *vis = if is_ancient_artifact {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
    let mut cost_list_vis_q = vis_q.p2();
    if let Ok(mut vis) = cost_list_vis_q.single_mut() {
        *vis = if is_ancient_artifact {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
    if let Ok((mut bg, mut border)) = button_q.single_mut() {
        let enabled = !is_site && can_upgrade_level && can_afford && upgrade.is_none();
        *bg = if is_ancient_artifact {
            BackgroundColor(Color::srgba(0.14, 0.13, 0.11, 0.88))
        } else if upgrade.is_some() || (is_site && site_resources_reserved) {
            BackgroundColor(Color::srgba(0.22, 0.28, 0.12, 0.96))
        } else if enabled {
            BackgroundColor(Color::srgba(0.35, 0.26, 0.07, 0.98))
        } else {
            BackgroundColor(Color::srgba(0.14, 0.13, 0.11, 0.88))
        };
        *border = if is_ancient_artifact {
            BorderColor::all(Color::NONE)
        } else if upgrade.is_some() || (is_site && site_resources_reserved) {
            BorderColor::all(Color::srgb(0.38, 0.44, 0.34))
        } else if enabled {
            BorderColor::all(Color::srgb(0.40, 0.38, 0.34))
        } else {
            BorderColor::all(Color::NONE)
        };
    }
    if let Ok(mut text) = text_q.p7().single_mut() {
        **text = if is_ancient_artifact {
            String::new()
        } else {
            match definition.kind {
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
            Has<AncientArtifact>,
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
        is_ancient_artifact,
        _site_progress_secs,
        site_resources_reserved,
    ) = if let Ok((_, building, owner, level, upgrade, ancient_artifact)) = buildings.get(entity) {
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
            ancient_artifact,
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
            false,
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
        BuildingKind::Bed | BuildingKind::Campfire | BuildingKind::Garden => definition.max_level,
        BuildingKind::House
        | BuildingKind::Tent
        | BuildingKind::OrcHouse
        | BuildingKind::OrcTower
        | BuildingKind::Monastery
        | BuildingKind::Tower => definition.max_level,
    };
    let blocked_by_castle = matches!(
        definition.kind,
        BuildingKind::Archery | BuildingKind::Barracks
    ) && next_level > building_level_cap;
    let can_upgrade_level = !is_site && level_value < definition.max_level && !blocked_by_castle;
    let can_afford = dev_mode.0 || upgrade_cost.can_afford(&owner_stockpile);
    let (cap_label, speed_label, current_cap, next_cap, current_speed, next_speed) =
        building_stat_lines(definition.kind, level_value, is_site, next_level);

    **text = if is_ancient_artifact {
        "Руины давно исчезнувшего поселения".to_string()
    } else {
        match definition.kind {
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
            BuildingKind::Garden => {
                if is_site {
                    if site_resources_reserved {
                        format!(
                            "{:.0}s total  |  On completion: 16 crop slots",
                            definition.build_time_secs
                        )
                    } else if dev_mode.0 {
                        "Dev Mode: free build".to_string()
                    } else {
                        format!(
                            "Need W{} S{}  |  On completion: 16 crop slots",
                            definition.build_cost.wood, definition.build_cost.stone
                        )
                    }
                } else {
                    "Garden ready  |  Wild sprouts can be transplanted here".to_string()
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
            BuildingKind::Tent => {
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
                    .unwrap_or((0, TENT_CAPACITY as u32));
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
                            definition.build_cost.wood, definition.build_cost.stone, TENT_CAPACITY
                        )
                    }
                } else {
                    format!(
                        "Residents {}/{}  |  Tent (2×2 tiles, one cell)",
                        residents, capacity
                    )
                }
            }
            BuildingKind::OrcHouse => {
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
                        "Residents {}/{}  |  Leaves ruins on destruction",
                        residents, capacity
                    )
                }
            }
            BuildingKind::OrcTower => {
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
                            "Need W{} S{} G{}  |  On completion: ruined tower capable",
                            definition.build_cost.wood,
                            definition.build_cost.stone,
                            definition.build_cost.gold
                        )
                    }
                } else {
                    format!(
                        "Garrison {}/{}  |  Leaves ruins on destruction",
                        garrison, capacity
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
                            definition.build_time_secs,
                            speed_label,
                            next_speed,
                            cap_label,
                            next_cap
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
        Has<AncientArtifact>,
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
    let Ok((owner, building, level, upgrade, ancient_artifact)) = buildings.get_mut(entity) else {
        return;
    };
    if ancient_artifact {
        return;
    }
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
