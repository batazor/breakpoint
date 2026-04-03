use std::collections::{HashMap, HashSet};
use std::time::Duration;

use bevy::prelude::*;
use rand::{Rng, SeedableRng, rngs::StdRng, seq::SliceRandom};
use sheep::MoverOccupancy;
use strum::EnumMessage;
use strum_macros::EnumMessage;

use crate::{
    buildings::{
        Building, BuildingFootprint, BuildingUpgrade, ConstructionPlacementState, GardenPlot,
        SelectedBuilding,
    },
    bushes::Bush,
    gold::SelectedGoldMine,
    hud::{HudPointerBlock, HudScrollArea, SelectedActor, UiPointerBlocker},
    inventory::{Inventory, ItemKind, spawn_world_item},
    map::{
        CELL_SIZE, MapGridDimensions, MapRootEntity, TileKind, TileMap, YSort, cell_center_local,
        grass_cells, world_pos_to_cell,
    },
    npc_ai::{NpcUtilityIntent, NpcUtilityIntentKind},
    npcs::{
        MapCell, Npc, NpcKind, NpcMotion, NpcMotionGoal, NpcRole, NpcWorkFx, ScheduleActivity,
        Sleep, WorkSchedule,
    },
    resources::PlayerId,
    rocks::Rock,
    time_of_day::GameClock,
    trees::Tree,
    ui_assets::UiAssets,
};

const CROP_WORLD_WIDTH: f32 = CELL_SIZE.x * 1.0;
const CROP_WORLD_HEIGHT: f32 = CROP_WORLD_WIDTH * 2.0;
const CROP_WORLD_Z: f32 = 1.08;
pub const CROP_MAX_STAGE: u8 = 3;
const CROP_REGROW_STAGE_AFTER_HARVEST: u8 = 1;
const CROP_GROWTH_SECS_MIN: f32 = 28.0;
const CROP_GROWTH_SECS_MAX: f32 = 44.0;
const CROP_HARVEST_COOLDOWN_SECS: f32 = 1.6;
const CROP_DIG_UP_COOLDOWN_SECS: f32 = 3.2;
const CROP_PLANT_COOLDOWN_SECS: f32 = 1.1;
const CROP_WATER_COOLDOWN_SECS: f32 = 2.4;
const CROP_WATER_GROWTH_BOOST_SECS: f32 = 12.0;
const GOBLIN_FISHING_COOLDOWN_SECS: f32 = 4.8;
const INITIAL_WILD_CROP_DENSITY: f32 = 0.004;
const INITIAL_WILD_CROP_MIN: usize = 18;
const WILD_CROP_SPROUT_INTERVAL_SECS: f32 = 22.0;
const WILD_CROP_SPROUT_CHANCE: f32 = 0.48;
const WILD_CROP_STAGE_CHANCE: f32 = 0.22;
const CROP_PANEL_WIDTH: f32 = 320.0;

#[derive(Resource, Default, Clone, Copy)]
pub struct SelectedCrop(pub Option<Entity>);

#[derive(Component)]
pub struct CropPanelRoot;

#[derive(Component)]
pub struct CropPanelTitle;

#[derive(Component)]
pub struct CropPanelBody;

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Hash, EnumMessage, serde::Serialize, serde::Deserialize,
)]
pub enum CropKind {
    #[strum(message = "Carrot")]
    Carrot,
    #[strum(message = "Eggplant")]
    Eggplant,
    #[strum(message = "Pumpkin")]
    Pumpkin,
    #[strum(message = "Tomato")]
    Tomato,
    #[strum(message = "Pepper")]
    Pepper,
    #[strum(message = "Cabbage")]
    Cabbage,
    #[strum(message = "Lettuce")]
    Lettuce,
}

impl CropKind {
    pub fn label(self) -> &'static str {
        self.get_message()
            .expect("CropKind message must be defined")
    }

    pub const fn base_tile_index(self) -> usize {
        match self {
            Self::Carrot => 0,
            Self::Eggplant => 4,
            Self::Pumpkin => 16,
            Self::Tomato => 20,
            Self::Pepper => 32,
            Self::Cabbage => 36,
            Self::Lettuce => 48,
        }
    }

    pub const fn sapling_item(self) -> ItemKind {
        match self {
            Self::Carrot => ItemKind::CarrotSapling,
            Self::Eggplant => ItemKind::EggplantSapling,
            Self::Pumpkin => ItemKind::PumpkinSapling,
            Self::Tomato => ItemKind::TomatoSapling,
            Self::Pepper => ItemKind::PepperSapling,
            Self::Cabbage => ItemKind::CabbageSapling,
            Self::Lettuce => ItemKind::LettuceSapling,
        }
    }

    pub const fn yield_range(self) -> std::ops::RangeInclusive<u32> {
        match self {
            Self::Pumpkin | Self::Cabbage => 2..=3,
            Self::Carrot | Self::Tomato | Self::Pepper | Self::Lettuce | Self::Eggplant => 1..=2,
        }
    }

    pub const fn all() -> [Self; 7] {
        [
            Self::Carrot,
            Self::Eggplant,
            Self::Pumpkin,
            Self::Tomato,
            Self::Pepper,
            Self::Cabbage,
            Self::Lettuce,
        ]
    }

    pub const fn from_sapling_item(item: ItemKind) -> Option<Self> {
        match item {
            ItemKind::CarrotSapling => Some(Self::Carrot),
            ItemKind::EggplantSapling => Some(Self::Eggplant),
            ItemKind::PumpkinSapling => Some(Self::Pumpkin),
            ItemKind::TomatoSapling => Some(Self::Tomato),
            ItemKind::PepperSapling => Some(Self::Pepper),
            ItemKind::CabbageSapling => Some(Self::Cabbage),
            ItemKind::LettuceSapling => Some(Self::Lettuce),
            _ => None,
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::Carrot => {
                "Быстрый корнеплод для стабильной еды. Даёт ровный, предсказуемый урожай."
            }
            Self::Eggplant => {
                "Медленнее, но надёжно держит грядки занятыми и возвращает еду без резких провалов."
            }
            Self::Pumpkin => {
                "Тяжёлый урожай для больших сборов. Созревает дольше, но отдаёт больше еды за раз."
            }
            Self::Tomato => {
                "Универсальная культура для частого оборота грядок и постоянного пополнения запасов."
            }
            Self::Pepper => {
                "Компактная культура для огорода, хорошо подходит для плотной смешанной посадки."
            }
            Self::Cabbage => {
                "Плотный и сытный урожай. Хорошо окупает занятый слот, когда нужен запас еды."
            }
            Self::Lettuce => {
                "Лёгкая и быстрая зелень, полезна для заполнения грядок без долгого ожидания."
            }
        }
    }
}

#[derive(Component, Clone, Debug)]
pub struct CropPlot {
    pub owner: Option<PlayerId>,
    pub crop: CropKind,
    pub cell: IVec2,
    pub stage: u8,
    pub growth_timer: Timer,
    pub yield_amount: u32,
    pub planted_in_garden: Option<Entity>,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct NpcFarmingTask {
    pub kind: NpcFarmingTaskKind,
    pub target_cell: IVec2,
    pub crop: Option<CropKind>,
    pub garden: Option<Entity>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcFarmingTaskKind {
    Harvest,
    DigUpWild,
    Plant,
    Water,
    Fish,
}

#[derive(Resource, Clone)]
pub struct CropAssets {
    pub image: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
}

#[derive(Resource, Debug)]
pub struct WildCropSproutState {
    pub timer: Timer,
    pub rng: StdRng,
}

impl Default for WildCropSproutState {
    fn default() -> Self {
        Self {
            timer: Timer::from_seconds(WILD_CROP_SPROUT_INTERVAL_SECS, TimerMode::Repeating),
            rng: StdRng::seed_from_u64(0xC6A5_77A1),
        }
    }
}

pub fn setup_crop_hud(mut commands: Commands, ui_assets: Res<UiAssets>) {
    commands
        .spawn((
            Name::new("CropPanel"),
            CropPanelRoot,
            UiPointerBlocker,
            Visibility::Hidden,
            Interaction::default(),
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(12.0),
                bottom: Val::Px(176.0),
                width: Val::Px(CROP_PANEL_WIDTH),
                max_height: Val::Vh(30.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                padding: UiRect::all(Val::Px(12.0)),
                border: UiRect::all(Val::Px(2.0)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
            HudScrollArea,
            BackgroundColor(Color::srgba(0.08, 0.10, 0.06, 0.96)),
            BorderColor::all(Color::srgb(0.48, 0.63, 0.24)),
        ))
        .with_children(|parent| {
            parent.spawn((
                CropPanelTitle,
                Text::new("Crop"),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 22.0,
                    ..default()
                },
                TextColor(Color::srgb(0.92, 0.97, 0.72)),
            ));
            parent.spawn((
                CropPanelBody,
                Text::new(""),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgb(0.84, 0.87, 0.76)),
            ));
        });
}

pub fn setup_wild_crops(
    mut commands: Commands,
    map_root: Res<MapRootEntity>,
    tilemap: Res<TileMap>,
    occupancy: Res<MoverOccupancy>,
    from_save: Res<crate::save_game::PlayingFromSave>,
    grid: Res<MapGridDimensions>,
    buildings: Query<&BuildingFootprint, With<Building>>,
    trees: Query<&Transform, With<Tree>>,
    bushes: Query<&Transform, With<Bush>>,
    rocks: Query<&Transform, With<Rock>>,
) {
    if from_save.0 {
        return;
    }

    let mut blocked = buildings
        .iter()
        .flat_map(|footprint| footprint.cells())
        .collect::<HashSet<_>>();
    blocked.extend(
        trees
            .iter()
            .filter_map(|tf| world_pos_to_cell(tf.translation.truncate(), &grid)),
    );
    blocked.extend(
        bushes
            .iter()
            .filter_map(|tf| world_pos_to_cell(tf.translation.truncate(), &grid)),
    );
    blocked.extend(
        rocks
            .iter()
            .filter_map(|tf| world_pos_to_cell(tf.translation.truncate(), &grid)),
    );

    let mut candidates = grass_cells(&tilemap);
    candidates.retain(|cell| !blocked.contains(cell) && occupancy.is_free(*cell));

    let desired = ((candidates.len() as f32) * INITIAL_WILD_CROP_DENSITY).round() as usize;
    let count = desired.max(INITIAL_WILD_CROP_MIN).min(candidates.len());
    let mut rng = StdRng::seed_from_u64(0xFA12_6C0F);
    candidates.shuffle(&mut rng);

    for (index, cell) in candidates.into_iter().take(count).enumerate() {
        let crop = CropKind::all()[index % CropKind::all().len()];
        let stage = if rng.random_bool(WILD_CROP_STAGE_CHANCE as f64) {
            rng.random_range(1..=CROP_MAX_STAGE)
        } else {
            0
        };
        spawn_crop_plot(
            &mut commands,
            map_root.0,
            None,
            crop,
            cell,
            stage,
            None,
            &mut rng,
        );
    }
}

pub fn advance_crop_growth(time: Res<Time>, mut crops: Query<&mut CropPlot>) {
    for mut crop in &mut crops {
        if crop.stage >= CROP_MAX_STAGE {
            continue;
        }
        crop.growth_timer.tick(time.delta());
        if crop.growth_timer.just_finished() {
            crop.stage = (crop.stage + 1).min(CROP_MAX_STAGE);
            if crop.stage < CROP_MAX_STAGE {
                crop.growth_timer = growth_timer_for_stage(crop.stage, crop.cell);
            }
        }
    }
}

pub fn sync_crop_visuals(
    assets: Option<Res<CropAssets>>,
    grid: Res<MapGridDimensions>,
    mut commands: Commands,
    q: Query<(Entity, &CropPlot), Or<(Added<CropPlot>, Changed<CropPlot>)>>,
) {
    let Some(assets) = assets else {
        return;
    };

    for (entity, crop) in &q {
        let prefix = if crop.planted_in_garden.is_some() {
            "Garden"
        } else {
            "Wild"
        };
        commands.entity(entity).insert((
            Name::new(format!("{prefix} {} Crop", crop.crop.label())),
            Sprite {
                image: assets.image.clone(),
                texture_atlas: Some(TextureAtlas {
                    layout: assets.layout.clone(),
                    index: crop.crop.base_tile_index() + crop.stage as usize,
                }),
                custom_size: Some(Vec2::new(CROP_WORLD_WIDTH, CROP_WORLD_HEIGHT)),
                ..default()
            },
            Transform::from_translation(
                (cell_center_local(crop.cell, &grid) + Vec2::new(0.0, CELL_SIZE.y * 0.44))
                    .extend(CROP_WORLD_Z),
            ),
            YSort {
                base_z: CROP_WORLD_Z,
            },
        ));
    }
}

pub fn clear_invalid_selected_crop(
    mut selected: ResMut<SelectedCrop>,
    crops: Query<(), With<CropPlot>>,
) {
    if let Some(entity) = selected.0
        && crops.get(entity).is_err()
    {
        selected.0 = None;
    }
}

pub fn select_crop_on_click(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    hud_block: Res<HudPointerBlock>,
    hovered: Res<crate::map::HoveredCell>,
    placement: Res<ConstructionPlacementState>,
    mut selected_crop: ResMut<SelectedCrop>,
    selected_actor: Res<SelectedActor>,
    mut selected_gold_mine: ResMut<SelectedGoldMine>,
    mut selected_building: ResMut<SelectedBuilding>,
    crops: Query<(Entity, &CropPlot)>,
) {
    if !mouse_buttons.just_pressed(MouseButton::Left)
        || hud_block.0
        || placement.selected_kind.is_some()
    {
        return;
    }

    let Some(cell) = hovered.0 else {
        selected_crop.0 = None;
        return;
    };

    let hit = crops
        .iter()
        .find(|(_, crop)| crop.cell == cell)
        .map(|(entity, _)| entity);

    selected_crop.0 = hit;
    if hit.is_some() && selected_actor.0.is_none() {
        selected_gold_mine.0 = None;
        selected_building.0 = None;
    }
}

pub fn update_crop_panel(
    selected: Res<SelectedCrop>,
    mut vis_q: Query<(&mut Visibility, &mut Node), With<CropPanelRoot>>,
    mut text_q: ParamSet<(
        Query<&mut Text, With<CropPanelTitle>>,
        Query<&mut Text, With<CropPanelBody>>,
    )>,
    crops: Query<&CropPlot>,
) {
    let Ok((mut vis, mut node)) = vis_q.single_mut() else {
        return;
    };

    let Some(entity) = selected.0 else {
        node.display = Display::None;
        *vis = Visibility::Hidden;
        return;
    };

    let Ok(crop) = crops.get(entity) else {
        node.display = Display::None;
        *vis = Visibility::Hidden;
        return;
    };

    node.display = Display::Flex;
    *vis = Visibility::Inherited;

    if let Ok(mut title) = text_q.p0().single_mut() {
        **title = crop.crop.label().to_string();
    }
    if let Ok(mut body) = text_q.p1().single_mut() {
        let stage_label = match crop.stage {
            0 => "Seedling",
            1 => "Growing",
            2 => "Nearly ready",
            _ => "Mature",
        };
        let placement_label = if crop.planted_in_garden.is_some() {
            "Planted in garden"
        } else {
            "Wild plant"
        };
        let owner_label = crop
            .owner
            .map(|owner| format!("Faction {}", owner.0))
            .unwrap_or_else(|| "Unclaimed".to_string());
        **body = format!(
            "Стадия: {} / {} ({stage_label})\nУрожай: {} food\nПроисхождение: {}\nВладелец: {}\nКлетка: {}, {}\n\n{}",
            crop.stage,
            CROP_MAX_STAGE,
            crop.yield_amount.max(1),
            placement_label,
            owner_label,
            crop.cell.x,
            crop.cell.y,
            crop.crop.description(),
        );
    }
}

pub fn assign_npc_farming_tasks(
    mut commands: Commands,
    clock: Res<GameClock>,
    tilemap: Res<TileMap>,
    npcs: Query<
        (
            Entity,
            &PlayerId,
            &MapCell,
            &NpcRole,
            &Sleep,
            &WorkSchedule,
            Option<&NpcMotion>,
            &Inventory,
            Option<&NpcUtilityIntent>,
            Option<&NpcFarmingTask>,
        ),
        With<Npc>,
    >,
    gardens: Query<
        (Entity, &PlayerId, &BuildingFootprint),
        (With<Building>, With<GardenPlot>, Without<BuildingUpgrade>),
    >,
    crops: Query<(Entity, &CropPlot)>,
) {
    let occupied = crops
        .iter()
        .filter_map(|(_, crop)| crop.planted_in_garden.map(|garden| (garden, crop.cell)))
        .collect::<HashSet<_>>();
    let garden_capacity = garden_free_cells_by_owner(&gardens, &occupied);
    let owner_crop_counts = owned_crop_counts(&crops);

    for (
        entity,
        owner,
        cell,
        role,
        sleep,
        schedule,
        motion,
        inventory,
        utility_intent,
        current_task,
    ) in &npcs
    {
        if !can_npc_farm(
            role,
            utility_intent,
            sleep,
            schedule,
            motion,
            clock.current_hour_slot(),
        ) {
            if current_task.is_some() {
                commands.entity(entity).remove::<NpcFarmingTask>();
            }
            continue;
        }

        let desired_task = choose_farming_task(
            *owner,
            cell.0,
            *role,
            inventory,
            utility_intent.map(|intent| intent.kind),
            &tilemap,
            &garden_capacity,
            &owner_crop_counts,
            &crops,
        );

        if desired_task == current_task.copied() {
            continue;
        }

        let mut entity_cmd = commands.entity(entity);
        if let Some(task) = desired_task {
            entity_cmd.insert(task);
        } else {
            entity_cmd.remove::<NpcFarmingTask>();
        }
    }
}

pub fn harvest_mature_crops(
    mut commands: Commands,
    time: Res<Time>,
    _clock: Res<GameClock>,
    map_root: Res<MapRootEntity>,
    npcs: Query<(Entity, &NpcKind, &MapCell, &NpcFarmingTask), With<Npc>>,
    mut crops: Query<(Entity, &Transform, &mut CropPlot)>,
    mut harvest_cooldowns: Local<HashMap<Entity, f32>>,
) {
    for cooldown in harvest_cooldowns.values_mut() {
        *cooldown = (*cooldown - time.delta_secs()).max(0.0);
    }
    harvest_cooldowns.retain(|entity, cooldown| *cooldown > 0.0 && npcs.get(*entity).is_ok());

    for (npc_entity, npc_kind, cell, task) in &npcs {
        if !matches!(task.kind, NpcFarmingTaskKind::Harvest) || cell.0 != task.target_cell {
            continue;
        }
        if harvest_cooldowns
            .get(&npc_entity)
            .copied()
            .unwrap_or_default()
            > 0.0
        {
            continue;
        }

        let Some((crop_entity, _, _)) = crops
            .iter()
            .find(|(_, _, crop)| crop.cell == task.target_cell && crop.stage >= CROP_MAX_STAGE)
        else {
            continue;
        };
        let Ok((_, crop_tf, mut crop)) = crops.get_mut(crop_entity) else {
            continue;
        };

        let amount = crop.yield_amount.max(1);
        crop.stage = CROP_REGROW_STAGE_AFTER_HARVEST;
        crop.growth_timer = growth_timer_for_stage(crop.stage, crop.cell);
        crop.yield_amount = next_yield(crop.crop, crop.cell);

        spawn_world_item(
            &mut commands,
            map_root.0,
            ItemKind::Food,
            amount,
            crop_tf.translation + Vec3::new(0.0, -CELL_SIZE.y * 0.15, 0.0),
        );
        commands.entity(npc_entity).insert(match npc_kind {
            crate::npcs::NpcKind::Goblin => NpcWorkFx::new_goblin_dig(),
            _ => NpcWorkFx::new_settler(),
        });
        harvest_cooldowns.insert(npc_entity, CROP_HARVEST_COOLDOWN_SECS);
    }
}

pub fn dig_up_wild_crops(
    mut commands: Commands,
    time: Res<Time>,
    _clock: Res<GameClock>,
    mut npcs: Query<(Entity, &NpcKind, &MapCell, &NpcFarmingTask, &mut Inventory), With<Npc>>,
    crops: Query<(Entity, &CropPlot)>,
    mut dig_up_cooldowns: Local<HashMap<Entity, f32>>,
) {
    for cooldown in dig_up_cooldowns.values_mut() {
        *cooldown = (*cooldown - time.delta_secs()).max(0.0);
    }
    dig_up_cooldowns.retain(|entity, cooldown| *cooldown > 0.0 && npcs.get(*entity).is_ok());

    for (npc_entity, npc_kind, cell, task, mut inventory) in &mut npcs {
        if !matches!(task.kind, NpcFarmingTaskKind::DigUpWild) || cell.0 != task.target_cell {
            continue;
        }
        if dig_up_cooldowns
            .get(&npc_entity)
            .copied()
            .unwrap_or_default()
            > 0.0
        {
            continue;
        }
        if count_crop_saplings(&inventory) >= 3 {
            continue;
        }
        let Some((crop_entity, crop)) = crops
            .iter()
            .find(|(_, crop)| crop.cell == task.target_cell && crop.planted_in_garden.is_none())
        else {
            continue;
        };
        if inventory.add_item(crop.crop.sapling_item(), 1) != 0 {
            continue;
        }

        commands.entity(crop_entity).despawn();
        commands.entity(npc_entity).insert(match npc_kind {
            crate::npcs::NpcKind::Goblin => NpcWorkFx::new_goblin_dig(),
            _ => NpcWorkFx::new_settler(),
        });
        dig_up_cooldowns.insert(npc_entity, CROP_DIG_UP_COOLDOWN_SECS);
    }
}

pub fn plant_saplings_in_gardens(
    mut commands: Commands,
    time: Res<Time>,
    clock: Res<GameClock>,
    map_root: Res<MapRootEntity>,
    mut npcs: Query<
        (
            Entity,
            &PlayerId,
            &NpcKind,
            &MapCell,
            &NpcFarmingTask,
            &mut Inventory,
        ),
        With<Npc>,
    >,
    gardens: Query<
        (Entity, &PlayerId, &BuildingFootprint),
        (With<Building>, With<GardenPlot>, Without<BuildingUpgrade>),
    >,
    crops: Query<&CropPlot>,
    mut plant_cooldowns: Local<HashMap<Entity, f32>>,
) {
    for cooldown in plant_cooldowns.values_mut() {
        *cooldown = (*cooldown - time.delta_secs()).max(0.0);
    }
    plant_cooldowns.retain(|entity, cooldown| *cooldown > 0.0 && npcs.get(*entity).is_ok());

    let mut rng = StdRng::seed_from_u64(clock.current_hour_slot() as u64 ^ 0x7719_AA35);
    let occupied = crops
        .iter()
        .filter_map(|crop| crop.planted_in_garden.map(|garden| (garden, crop.cell)))
        .collect::<HashSet<_>>();
    let garden_capacity = garden_free_cells_by_owner(&gardens, &occupied);

    for (npc_entity, owner, npc_kind, cell, task, mut inventory) in &mut npcs {
        if !matches!(task.kind, NpcFarmingTaskKind::Plant) || cell.0 != task.target_cell {
            continue;
        }
        if plant_cooldowns
            .get(&npc_entity)
            .copied()
            .unwrap_or_default()
            > 0.0
        {
            continue;
        }
        let Some(garden_entity) = task.garden else {
            continue;
        };
        if !garden_capacity
            .values()
            .flatten()
            .any(|(garden, target_cell)| {
                *garden == garden_entity && *target_cell == task.target_cell
            })
        {
            continue;
        }
        let Some(crop_kind) = task.crop else {
            continue;
        };
        let item_kind = crop_kind.sapling_item();
        if inventory.remove_item(item_kind, 1) != 0 {
            continue;
        }

        spawn_crop_plot(
            &mut commands,
            map_root.0,
            Some(*owner),
            crop_kind,
            task.target_cell,
            0,
            Some(garden_entity),
            &mut rng,
        );
        commands.entity(npc_entity).insert(match npc_kind {
            crate::npcs::NpcKind::Goblin => NpcWorkFx::new_goblin_dig(),
            _ => NpcWorkFx::new_settler(),
        });
        plant_cooldowns.insert(npc_entity, CROP_PLANT_COOLDOWN_SECS);
    }
}

pub fn water_garden_crops(
    mut commands: Commands,
    time: Res<Time>,
    mut npcs: Query<(Entity, &crate::npcs::NpcKind, &MapCell, &NpcFarmingTask), With<Npc>>,
    mut crops: Query<&mut CropPlot>,
    mut water_cooldowns: Local<HashMap<Entity, f32>>,
) {
    for cooldown in water_cooldowns.values_mut() {
        *cooldown = (*cooldown - time.delta_secs()).max(0.0);
    }
    water_cooldowns.retain(|entity, cooldown| *cooldown > 0.0 && npcs.get(*entity).is_ok());

    for (npc_entity, npc_kind, cell, task) in &mut npcs {
        if !matches!(task.kind, NpcFarmingTaskKind::Water) || cell.0 != task.target_cell {
            continue;
        }
        if water_cooldowns
            .get(&npc_entity)
            .copied()
            .unwrap_or_default()
            > 0.0
        {
            continue;
        }
        let Some(mut crop) = crops
            .iter_mut()
            .find(|crop| crop.cell == task.target_cell && crop.stage < CROP_MAX_STAGE)
        else {
            continue;
        };

        crop.growth_timer
            .tick(Duration::from_secs_f32(CROP_WATER_GROWTH_BOOST_SECS));
        commands.entity(npc_entity).insert(match npc_kind {
            crate::npcs::NpcKind::Goblin => NpcWorkFx::new_goblin_water(),
            _ => NpcWorkFx::new_settler(),
        });
        water_cooldowns.insert(npc_entity, CROP_WATER_COOLDOWN_SECS);
    }
}

pub fn goblin_fish_from_shore(
    mut commands: Commands,
    time: Res<Time>,
    map_root: Res<MapRootEntity>,
    tilemap: Res<TileMap>,
    grid: Res<MapGridDimensions>,
    npcs: Query<
        (
            Entity,
            &crate::npcs::NpcKind,
            &MapCell,
            Option<&NpcUtilityIntent>,
            Option<&NpcFarmingTask>,
        ),
        With<Npc>,
    >,
    mut fish_cooldowns: Local<HashMap<Entity, f32>>,
) {
    for cooldown in fish_cooldowns.values_mut() {
        *cooldown = (*cooldown - time.delta_secs()).max(0.0);
    }
    fish_cooldowns.retain(|entity, cooldown| *cooldown > 0.0 && npcs.get(*entity).is_ok());

    for (npc_entity, npc_kind, cell, utility_intent, task) in &npcs {
        if !matches!(npc_kind, crate::npcs::NpcKind::Goblin) {
            continue;
        }
        let fishing_target = if matches!(
            utility_intent.map(|intent| intent.kind),
            Some(NpcUtilityIntentKind::ForageFood)
        ) {
            Some(cell.0)
        } else {
            task.filter(|task| matches!(task.kind, NpcFarmingTaskKind::Fish))
                .map(|task| task.target_cell)
        };
        let Some(target_cell) = fishing_target else {
            continue;
        };
        if cell.0 != target_cell || tilemap.get(target_cell) != Some(TileKind::Shore) {
            continue;
        }
        if fish_cooldowns.get(&npc_entity).copied().unwrap_or_default() > 0.0 {
            continue;
        }

        spawn_world_item(
            &mut commands,
            map_root.0,
            ItemKind::Food,
            1,
            cell_center_local(target_cell, &grid).extend(1.0),
        );
        commands
            .entity(npc_entity)
            .insert(NpcWorkFx::new_goblin_fish_cast());
        fish_cooldowns.insert(npc_entity, GOBLIN_FISHING_COOLDOWN_SECS);
    }
}

pub fn sprout_wild_crops_over_time(
    mut commands: Commands,
    time: Res<Time>,
    map_root: Res<MapRootEntity>,
    tilemap: Res<TileMap>,
    occupancy: Res<MoverOccupancy>,
    grid: Res<MapGridDimensions>,
    buildings: Query<&BuildingFootprint, With<Building>>,
    trees: Query<&Transform, With<Tree>>,
    bushes: Query<&Transform, With<Bush>>,
    rocks: Query<&Transform, With<Rock>>,
    crops: Query<&CropPlot>,
    mut state: ResMut<WildCropSproutState>,
) {
    state.timer.tick(time.delta());
    if !state.timer.just_finished() || !state.rng.random_bool(WILD_CROP_SPROUT_CHANCE as f64) {
        return;
    }

    let mut blocked = buildings
        .iter()
        .flat_map(|footprint| footprint.cells())
        .collect::<HashSet<_>>();
    blocked.extend(
        trees
            .iter()
            .filter_map(|tf| world_pos_to_cell(tf.translation.truncate(), &grid)),
    );
    blocked.extend(
        bushes
            .iter()
            .filter_map(|tf| world_pos_to_cell(tf.translation.truncate(), &grid)),
    );
    blocked.extend(
        rocks
            .iter()
            .filter_map(|tf| world_pos_to_cell(tf.translation.truncate(), &grid)),
    );
    blocked.extend(crops.iter().map(|crop| crop.cell));

    let mut candidates = grass_cells(&tilemap);
    candidates.retain(|cell| !blocked.contains(cell) && occupancy.is_free(*cell));
    let Some(cell) =
        (!candidates.is_empty()).then(|| candidates[state.rng.random_range(0..candidates.len())])
    else {
        return;
    };

    let crops = CropKind::all();
    let crop = crops[state.rng.random_range(0..crops.len())];
    spawn_crop_plot(
        &mut commands,
        map_root.0,
        None,
        crop,
        cell,
        0,
        None,
        &mut state.rng,
    );
}

pub fn despawn_crops_inside_new_construction(
    mut commands: Commands,
    sites: Query<&BuildingFootprint, Added<crate::buildings::ConstructionSite>>,
    crops: Query<(Entity, &CropPlot)>,
) {
    let site_cells = sites
        .iter()
        .flat_map(|footprint| footprint.cells())
        .collect::<HashSet<_>>();
    if site_cells.is_empty() {
        return;
    }
    for (entity, crop) in &crops {
        if site_cells.contains(&crop.cell) {
            commands.entity(entity).despawn();
        }
    }
}

fn can_npc_farm(
    role: &NpcRole,
    utility_intent: Option<&NpcUtilityIntent>,
    sleep: &Sleep,
    schedule: &WorkSchedule,
    motion: Option<&NpcMotion>,
    current_hour: usize,
) -> bool {
    if sleep.sleeping {
        return false;
    }
    if !matches!(schedule.activity_at(current_hour), ScheduleActivity::Work) {
        return false;
    }
    if motion.is_some_and(|motion| {
        matches!(
            motion.goal,
            NpcMotionGoal::Raid | NpcMotionGoal::Tactical | NpcMotionGoal::AcquireFood
        )
    }) {
        return false;
    }
    match role {
        NpcRole::Goblin => utility_intent.is_some_and(|intent| {
            matches!(
                intent.kind,
                NpcUtilityIntentKind::WorkEconomy | NpcUtilityIntentKind::ForageFood
            )
        }),
        NpcRole::Settler
        | NpcRole::Farmer
        | NpcRole::Builder
        | NpcRole::AnimalKeeper => true,
        _ => false,
    }
}

fn garden_free_cells_by_owner<Q>(
    gardens: &Query<(Entity, &PlayerId, &BuildingFootprint), Q>,
    occupied: &HashSet<(Entity, IVec2)>,
) -> HashMap<PlayerId, Vec<(Entity, IVec2)>>
where
    Q: bevy::ecs::query::QueryFilter,
{
    let mut result = HashMap::<PlayerId, Vec<(Entity, IVec2)>>::new();

    for (garden, owner, footprint) in gardens.iter() {
        for cell in footprint.cells() {
            if occupied.contains(&(garden, cell)) {
                continue;
            }
            result.entry(*owner).or_default().push((garden, cell));
        }
    }

    result
}

fn count_crop_saplings(inventory: &Inventory) -> u32 {
    inventory
        .stacks
        .iter()
        .filter(|stack| CropKind::from_sapling_item(stack.kind).is_some())
        .map(|stack| stack.amount)
        .sum()
}

fn choose_farming_task(
    owner: PlayerId,
    from: IVec2,
    role: NpcRole,
    inventory: &Inventory,
    utility_intent: Option<NpcUtilityIntentKind>,
    tilemap: &TileMap,
    garden_capacity: &HashMap<PlayerId, Vec<(Entity, IVec2)>>,
    owner_crop_counts: &HashMap<PlayerId, HashMap<CropKind, usize>>,
    crops: &Query<(Entity, &CropPlot)>,
) -> Option<NpcFarmingTask> {
    if matches!(role, NpcRole::Goblin)
        && matches!(utility_intent, Some(NpcUtilityIntentKind::ForageFood))
    {
        return Some(NpcFarmingTask {
            kind: NpcFarmingTaskKind::Fish,
            target_cell: nearest_tile_of_kind(tilemap, from, TileKind::Shore)?,
            crop: None,
            garden: None,
        });
    }

    if let Some(entries) = garden_capacity.get(&owner)
        && let Some(crop_kind) = preferred_crop_to_plant(inventory, owner, owner_crop_counts)
    {
        let target = entries
            .iter()
            .min_by_key(|(_, cell)| manhattan_distance(*cell, from))
            .copied()?;
        return Some(NpcFarmingTask {
            kind: NpcFarmingTaskKind::Plant,
            target_cell: target.1,
            crop: Some(crop_kind),
            garden: Some(target.0),
        });
    }

    if let Some((_, crop)) = crops
        .iter()
        .filter(|(_, crop)| crop.stage >= CROP_MAX_STAGE)
        .filter(|(_, crop)| crop.owner.is_none_or(|crop_owner| crop_owner == owner))
        .min_by_key(|(_, crop)| manhattan_distance(crop.cell, from))
    {
        return Some(NpcFarmingTask {
            kind: NpcFarmingTaskKind::Harvest,
            target_cell: crop.cell,
            crop: Some(crop.crop),
            garden: crop.planted_in_garden,
        });
    }

    if matches!(role, NpcRole::Goblin)
        && let Some((_, crop)) = crops
            .iter()
            .filter(|(_, crop)| crop.planted_in_garden.is_some() && crop.stage < CROP_MAX_STAGE)
            .filter(|(_, crop)| crop.owner == Some(owner))
            .min_by_key(|(_, crop)| manhattan_distance(crop.cell, from))
    {
        return Some(NpcFarmingTask {
            kind: NpcFarmingTaskKind::Water,
            target_cell: crop.cell,
            crop: Some(crop.crop),
            garden: crop.planted_in_garden,
        });
    }

    if count_crop_saplings(inventory) < 3
        && garden_capacity
            .get(&owner)
            .is_some_and(|entries| !entries.is_empty())
        && let Some((_, crop)) = crops
            .iter()
            .filter(|(_, crop)| crop.planted_in_garden.is_none())
            .min_by_key(|(_, crop)| manhattan_distance(crop.cell, from))
    {
        return Some(NpcFarmingTask {
            kind: NpcFarmingTaskKind::DigUpWild,
            target_cell: crop.cell,
            crop: Some(crop.crop),
            garden: None,
        });
    }

    if matches!(role, NpcRole::Goblin)
        && let Some(target_cell) = nearest_tile_of_kind(tilemap, from, TileKind::Shore)
    {
        return Some(NpcFarmingTask {
            kind: NpcFarmingTaskKind::Fish,
            target_cell,
            crop: None,
            garden: None,
        });
    }

    None
}

fn preferred_crop_to_plant(
    inventory: &Inventory,
    owner: PlayerId,
    owner_crop_counts: &HashMap<PlayerId, HashMap<CropKind, usize>>,
) -> Option<CropKind> {
    CropKind::all()
        .into_iter()
        .filter(|crop| inventory.count(crop.sapling_item()) > 0)
        .min_by_key(|crop| {
            owner_crop_counts
                .get(&owner)
                .and_then(|counts| counts.get(crop).copied())
                .unwrap_or(0)
        })
}

fn owned_crop_counts(
    crops: &Query<(Entity, &CropPlot)>,
) -> HashMap<PlayerId, HashMap<CropKind, usize>> {
    let mut result = HashMap::<PlayerId, HashMap<CropKind, usize>>::new();
    for (_, crop) in crops.iter() {
        let Some(owner) = crop.owner else {
            continue;
        };
        let counts = result.entry(owner).or_default();
        *counts.entry(crop.crop).or_default() += 1;
    }
    result
}

fn manhattan_distance(a: IVec2, b: IVec2) -> i32 {
    let delta = a - b;
    delta.x.abs() + delta.y.abs()
}

fn nearest_tile_of_kind(tilemap: &TileMap, from: IVec2, kind: TileKind) -> Option<IVec2> {
    let mut best = None;
    let mut best_dist = i32::MAX;
    for y in 0..tilemap.height as i32 {
        for x in 0..tilemap.width as i32 {
            let cell = IVec2::new(x, y);
            if tilemap.get(cell) != Some(kind) {
                continue;
            }
            let dist = manhattan_distance(cell, from);
            if dist < best_dist {
                best_dist = dist;
                best = Some(cell);
            }
        }
    }
    best
}

fn next_yield(crop: CropKind, cell: IVec2) -> u32 {
    let mut rng =
        StdRng::seed_from_u64(((cell.x as i64 as u64) << 32) ^ (cell.y as i64 as u64) ^ 0xBEEFu64);
    rng.random_range(crop.yield_range())
}

fn spawn_crop_plot(
    commands: &mut Commands,
    map_root: Entity,
    owner: Option<PlayerId>,
    crop: CropKind,
    cell: IVec2,
    stage: u8,
    planted_in_garden: Option<Entity>,
    rng: &mut StdRng,
) {
    let entity = commands
        .spawn(CropPlot {
            owner,
            crop,
            cell,
            stage,
            growth_timer: growth_timer_for_stage(stage, cell),
            yield_amount: rng.random_range(crop.yield_range()),
            planted_in_garden,
        })
        .id();
    commands.entity(map_root).add_child(entity);
}

fn growth_timer_for_stage(stage: u8, cell: IVec2) -> Timer {
    let seed = ((cell.x as i64 as u64) << 32) ^ (cell.y as i64 as u64) ^ (stage as u64 * 0x9E37);
    let mut rng = StdRng::seed_from_u64(seed);
    let secs = rng.random_range(CROP_GROWTH_SECS_MIN..=CROP_GROWTH_SECS_MAX) + stage as f32 * 3.0;
    Timer::new(Duration::from_secs_f32(secs), TimerMode::Once)
}

pub(crate) fn spawn_saved_crop_plot(
    commands: &mut Commands,
    map_root: Entity,
    owner: Option<PlayerId>,
    crop: CropKind,
    cell: IVec2,
    stage: u8,
    yield_amount: u32,
    planted_in_garden: Option<Entity>,
    growth_elapsed_secs: f32,
) -> Entity {
    let mut growth_timer = growth_timer_for_stage(stage, cell);
    growth_timer.tick(Duration::from_secs_f32(
        growth_elapsed_secs.clamp(0.0, growth_timer.duration().as_secs_f32()),
    ));
    let entity = commands
        .spawn(CropPlot {
            owner,
            crop,
            cell,
            stage,
            growth_timer,
            yield_amount,
            planted_in_garden,
        })
        .id();
    commands.entity(map_root).add_child(entity);
    entity
}
