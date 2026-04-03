//! Золото в горах: базовый спрайт + анимированное мерцание.

use bevy::prelude::*;
use game_types::{GameBalance, Hp};
use rand::{Rng, SeedableRng, rngs::StdRng};

use crate::{
    buildings::{ConstructionPlacementState, SelectedBuilding},
    gatherables::{GoldSource, GoldSourceKind},
    hud::{HudPointerBlock, HudScrollArea, SelectedActor, UiPointerBlocker},
    inventory::EquippedTool,
    inventory::ItemKind,
    map::{
        CELL_SIZE, MapGridDimensions, MapRootEntity, TileKind, TileMap, WorldSeedCandidates, YSort,
        cell_center_local,
    },
    map_procgen::MapGenConfig,
    npcs::{Npc, NpcBuildPower, NpcKind, NpcMotion, NpcMotionGoal, Sleep},
    save_game::PlayingFromSave,
    time_of_day::GameClock,
    ui_assets::UiAssets,
};

const GOLD_FRAME_PX: u32 = 128;
const GOLD_HIGHLIGHT_FRAMES: usize = 6;
const GOLD_DENSITY: f32 = 0.08;
const GOLD_MIN_COUNT: usize = 10;
const GOLD_MINE_DENSITY: f32 = 0.010;
const GOLD_MINE_MIN_COUNT: usize = 2;
const GOLD_MINE_MIN_SPACING_CELLS: f32 = 10.0;
const GOLD_WORLD_WIDTH: f32 = CELL_SIZE.x * 1.05;
const GOLD_MINE_WORLD_WIDTH: f32 = CELL_SIZE.x * 1.9;
const GOLD_ANIM_FPS_MIN: f32 = 2.0;
const GOLD_ANIM_FPS_MAX: f32 = 3.4;
const GOLD_MINE_HP: u32 = 280;
const GOLD_MINE_RESTORE_RANGE: f32 = CELL_SIZE.x * 1.75;
const GOLD_MINE_RESTORE_BASE_SECS: f32 = 18.0;
const GOLD_MINE_PANEL_WIDTH: f32 = 320.0;

#[derive(Resource, Default, Clone, Copy)]
pub struct SelectedGoldMine(pub Option<Entity>);

#[derive(Component)]
pub struct GoldMinePanelRoot;

#[derive(Component)]
pub struct GoldMinePanelTitle;

#[derive(Component)]
pub struct GoldMinePanelBody;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum GoldVariant {
    Gold1,
    Gold2,
    Gold3,
    Gold4,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct GoldNode {
    pub(crate) variant: GoldVariant,
    pub(crate) frame: usize,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum GoldMineState {
    Active,
    Inactive,
    Destroyed,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct GoldMine {
    pub state: GoldMineState,
    pub restore_progress_secs: f32,
}

impl GoldMine {
    pub fn new_active() -> Self {
        Self {
            state: GoldMineState::Active,
            restore_progress_secs: 0.0,
        }
    }

    pub fn destroyed() -> Self {
        Self {
            state: GoldMineState::Destroyed,
            restore_progress_secs: 0.0,
        }
    }
}

#[derive(Component)]
pub struct GoldAnimation {
    timer: Timer,
}

#[derive(Component)]
pub struct GoldHighlight;

#[derive(Resource)]
pub(crate) struct GoldAssets {
    base_images: [Handle<Image>; 4],
    highlight_images: [Handle<Image>; 4],
    highlight_layout: Handle<TextureAtlasLayout>,
    mine_active: Handle<Image>,
    mine_inactive: Handle<Image>,
    mine_destroyed: Handle<Image>,
}

pub fn setup_gold_hud(mut commands: Commands, ui_assets: Res<UiAssets>) {
    commands
        .spawn((
            Name::new("GoldMinePanel"),
            GoldMinePanelRoot,
            UiPointerBlocker,
            Visibility::Hidden,
            Interaction::default(),
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(12.0),
                bottom: Val::Px(12.0),
                width: Val::Px(GOLD_MINE_PANEL_WIDTH),
                max_height: Val::Vh(34.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                padding: UiRect::all(Val::Px(12.0)),
                border: UiRect::all(Val::Px(2.0)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
            HudScrollArea,
            BackgroundColor(Color::srgba(0.10, 0.08, 0.05, 0.96)),
            BorderColor::all(Color::srgb(0.73, 0.61, 0.20)),
        ))
        .with_children(|parent| {
            parent.spawn((
                GoldMinePanelTitle,
                Text::new("Gold Mine"),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 22.0,
                    ..default()
                },
                TextColor(Color::srgb(0.98, 0.92, 0.72)),
            ));
            parent.spawn((
                GoldMinePanelBody,
                Text::new(""),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgb(0.84, 0.82, 0.76)),
            ));
        });
}

impl GoldAssets {
    pub(crate) fn from_loaded_handles(
        base_images: [Handle<Image>; 4],
        highlight_images: [Handle<Image>; 4],
        mine_active: Handle<Image>,
        mine_inactive: Handle<Image>,
        mine_destroyed: Handle<Image>,
        atlas_layouts: &mut Assets<TextureAtlasLayout>,
    ) -> Self {
        Self {
            base_images,
            highlight_images,
            highlight_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
                UVec2::splat(GOLD_FRAME_PX),
                GOLD_HIGHLIGHT_FRAMES as u32,
                1,
                None,
                None,
            )),
            mine_active,
            mine_inactive,
            mine_destroyed,
        }
    }

    fn base_image(&self, variant: GoldVariant) -> Handle<Image> {
        match variant {
            GoldVariant::Gold1 => self.base_images[0].clone(),
            GoldVariant::Gold2 => self.base_images[1].clone(),
            GoldVariant::Gold3 => self.base_images[2].clone(),
            GoldVariant::Gold4 => self.base_images[3].clone(),
        }
    }

    fn highlight_image(&self, variant: GoldVariant) -> Handle<Image> {
        match variant {
            GoldVariant::Gold1 => self.highlight_images[0].clone(),
            GoldVariant::Gold2 => self.highlight_images[1].clone(),
            GoldVariant::Gold3 => self.highlight_images[2].clone(),
            GoldVariant::Gold4 => self.highlight_images[3].clone(),
        }
    }

    fn mine_image(&self, state: GoldMineState) -> Handle<Image> {
        match state {
            GoldMineState::Active => self.mine_active.clone(),
            GoldMineState::Inactive => self.mine_inactive.clone(),
            GoldMineState::Destroyed => self.mine_destroyed.clone(),
        }
    }
}

pub fn setup_gold(
    mut commands: Commands,
    tilemap: Res<TileMap>,
    world_seed_candidates: Res<WorldSeedCandidates>,
    map_root: Res<MapRootEntity>,
    map_gen: Res<MapGenConfig>,
    balance: Res<GameBalance>,
    from_save: Res<PlayingFromSave>,
    grid: Res<MapGridDimensions>,
) {
    let seed = map_gen.seed.unwrap_or(0xD3ADB33Fu64) ^ 0x601D_CAFEu64;
    let mut rng = StdRng::seed_from_u64(seed);
    let mut candidates = Vec::new();

    for &cell in &world_seed_candidates.gold_cells {
        let score = mountain_gold_score(&tilemap, cell) * local_noise(seed, cell);
        if score <= 0.0 {
            continue;
        }
        candidates.push((score, cell));
    }

    candidates.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));

    let desired_mines = ((candidates.len() as f32) * GOLD_MINE_DENSITY).round() as usize;
    let mine_count = desired_mines.max(GOLD_MINE_MIN_COUNT).min(candidates.len());
    let mut mine_cells = Vec::new();
    for &(_, cell) in &candidates {
        if mine_cells.iter().any(|existing: &IVec2| {
            existing.as_vec2().distance(cell.as_vec2()) < GOLD_MINE_MIN_SPACING_CELLS
        }) {
            continue;
        }
        mine_cells.push(cell);
        if mine_cells.len() >= mine_count {
            break;
        }
    }

    if from_save.0 {
        return;
    }

    for cell in &mine_cells {
        spawn_gold_mine(&mut commands, map_root.0, &balance, &mut rng, *cell, &grid);
    }

    let desired = ((candidates.len() as f32) * GOLD_DENSITY).round() as usize;
    let gold_count = desired.max(GOLD_MIN_COUNT).min(candidates.len());
    for (_, cell) in candidates
        .into_iter()
        .filter(|(_, cell)| !mine_cells.contains(cell))
        .take(gold_count)
    {
        spawn_gold(&mut commands, map_root.0, &balance, &mut rng, cell, &grid);
    }
}

fn spawn_gold(
    commands: &mut Commands,
    map_root: Entity,
    balance: &GameBalance,
    rng: &mut StdRng,
    cell: IVec2,
    grid: &MapGridDimensions,
) {
    let variant = match rng.random_range(0..4) {
        0 => GoldVariant::Gold1,
        1 => GoldVariant::Gold2,
        2 => GoldVariant::Gold3,
        _ => GoldVariant::Gold4,
    };
    let gold_left = rng.random_range(balance.gold.amount_min..=balance.gold.amount_max);
    let frame = rng.random_range(0..GOLD_HIGHLIGHT_FRAMES);
    let translation = cell_center_local(cell, grid)
        + Vec2::new(
            rng.random_range(-CELL_SIZE.x * 0.12..=CELL_SIZE.x * 0.12),
            rng.random_range(-CELL_SIZE.y * 0.10..=CELL_SIZE.y * 0.08),
        );

    let node = commands
        .spawn((
            Name::new(format!("Gold {cell:?}")),
            GoldNode { variant, frame },
            GoldAnimation {
                timer: Timer::from_seconds(
                    1.0 / rng.random_range(GOLD_ANIM_FPS_MIN..=GOLD_ANIM_FPS_MAX),
                    TimerMode::Repeating,
                ),
            },
            GoldSource::new(GoldSourceKind::GoldStone, gold_left),
            YSort { base_z: 1.68 },
            Transform::from_translation(translation.extend(1.04)),
        ))
        .id();
    commands.entity(map_root).add_child(node);
}

pub(crate) fn spawn_saved_gold(
    commands: &mut Commands,
    map_root: Entity,
    variant: GoldVariant,
    frame: usize,
    gold_left: u32,
    translation: Vec3,
) -> Entity {
    let node = commands
        .spawn((
            Name::new("Gold Saved"),
            GoldNode { variant, frame },
            GoldAnimation {
                timer: Timer::from_seconds(
                    1.0 / GOLD_ANIM_FPS_MIN.max(f32::EPSILON),
                    TimerMode::Repeating,
                ),
            },
            GoldSource::new(GoldSourceKind::GoldStone, gold_left),
            YSort { base_z: 1.68 },
            Transform::from_translation(translation),
        ))
        .id();
    commands.entity(map_root).add_child(node);
    node
}

fn spawn_gold_mine(
    commands: &mut Commands,
    map_root: Entity,
    balance: &GameBalance,
    rng: &mut StdRng,
    cell: IVec2,
    grid: &MapGridDimensions,
) {
    let gold_left = rng.random_range(
        (balance.gold.amount_min * 4).max(balance.gold.amount_min)
            ..=(balance.gold.amount_max * 7).max(balance.gold.amount_min * 4),
    );
    let translation = cell_center_local(cell, grid)
        + Vec2::new(
            rng.random_range(-CELL_SIZE.x * 0.08..=CELL_SIZE.x * 0.08),
            rng.random_range(-CELL_SIZE.y * 0.04..=CELL_SIZE.y * 0.04),
        );

    let mine = commands
        .spawn((
            Name::new(format!("Gold Mine {cell:?}")),
            GoldMine::new_active(),
            GoldSource::new(GoldSourceKind::GoldMine, gold_left),
            Hp::new(GOLD_MINE_HP, GOLD_MINE_HP),
            YSort { base_z: 1.69 },
            Transform::from_translation(translation.extend(1.045)),
        ))
        .id();
    commands.entity(map_root).add_child(mine);
}

pub(crate) fn spawn_saved_gold_mine(
    commands: &mut Commands,
    map_root: Entity,
    gold_left: u32,
    state: GoldMineState,
    restore_progress_secs: f32,
    hp_current: u32,
    hp_max: u32,
    translation: Vec3,
) -> Entity {
    let mine = commands
        .spawn((
            Name::new("Gold Mine Saved"),
            GoldMine {
                state,
                restore_progress_secs,
            },
            GoldSource::new(GoldSourceKind::GoldMine, gold_left),
            Hp::new(hp_current, hp_max),
            YSort { base_z: 1.69 },
            Transform::from_translation(translation),
        ))
        .id();
    commands.entity(map_root).add_child(mine);
    mine
}

pub fn sync_gold_visuals(
    assets: Option<Res<GoldAssets>>,
    mut commands: Commands,
    gold_nodes: Query<(Entity, &GoldNode), Added<GoldNode>>,
    gold_mines: Query<(Entity, &GoldMine), Or<(Added<GoldMine>, Changed<GoldMine>)>>,
) {
    let Some(assets) = assets else {
        return;
    };

    for (entity, gold) in &gold_nodes {
        commands.entity(entity).insert(Sprite {
            image: assets.base_image(gold.variant),
            custom_size: Some(Vec2::splat(GOLD_WORLD_WIDTH)),
            ..default()
        });

        let highlight = commands
            .spawn((
                Name::new("GoldHighlight"),
                GoldHighlight,
                Sprite {
                    image: assets.highlight_image(gold.variant),
                    texture_atlas: Some(TextureAtlas {
                        layout: assets.highlight_layout.clone(),
                        index: gold.frame,
                    }),
                    color: Color::srgba(1.0, 1.0, 1.0, 0.9),
                    custom_size: Some(Vec2::splat(GOLD_WORLD_WIDTH)),
                    ..default()
                },
                Transform::from_translation(Vec3::new(0.0, 0.0, 0.01)),
            ))
            .id();
        commands.entity(entity).add_child(highlight);
    }

    for (entity, mine) in &gold_mines {
        commands.entity(entity).insert(Sprite {
            image: assets.mine_image(mine.state),
            custom_size: Some(Vec2::splat(GOLD_MINE_WORLD_WIDTH)),
            color: if matches!(mine.state, GoldMineState::Destroyed) {
                Color::srgb(0.88, 0.84, 0.80)
            } else {
                Color::WHITE
            },
            ..default()
        });
    }
}

pub fn animate_gold(
    time: Res<Time>,
    mut q: Query<(&mut GoldNode, &mut GoldAnimation, &Children)>,
    mut highlight_q: Query<&mut Sprite, With<GoldHighlight>>,
) {
    for (mut gold, mut anim, children) in &mut q {
        anim.timer.tick(time.delta());
        if !anim.timer.just_finished() {
            continue;
        }

        gold.frame = (gold.frame + 1) % GOLD_HIGHLIGHT_FRAMES;
        for child in children.iter() {
            let Ok(mut sprite) = highlight_q.get_mut(child) else {
                continue;
            };
            if let Some(atlas) = sprite.texture_atlas.as_mut() {
                atlas.index = gold.frame;
            }
        }
    }
}

pub fn restore_gold_mines(
    time: Res<Time>,
    clock: Res<GameClock>,
    mut mines: Query<(&Transform, &mut GoldMine, &GoldSource, &mut Hp)>,
    builders: Query<
        (
            &Transform,
            &NpcBuildPower,
            &Sleep,
            Option<&NpcMotion>,
            &NpcKind,
            Option<&EquippedTool>,
        ),
        With<Npc>,
    >,
) {
    for (mine_tf, mut mine, source, mut hp) in &mut mines {
        if !matches!(mine.state, GoldMineState::Destroyed) {
            mine.restore_progress_secs = 0.0;
            continue;
        }

        let mut build_power = 0.0;
        for (builder_tf, build_power_component, sleep, motion, kind, equipped) in &builders {
            if sleep.sleeping
                || motion.is_some_and(|motion| motion.goal == NpcMotionGoal::Raid)
                || !matches!(kind, NpcKind::Settler | NpcKind::Goblin)
                || equipped.is_none_or(|tool| tool.kind != ItemKind::Hammer)
                || builder_tf
                    .translation
                    .truncate()
                    .distance(mine_tf.translation.truncate())
                    > GOLD_MINE_RESTORE_RANGE
            {
                continue;
            }
            build_power +=
                build_power_component.speed_multiplier.max(0.1) * clock.work_multiplier();
        }

        if build_power <= f32::EPSILON {
            continue;
        }

        mine.restore_progress_secs += time.delta_secs() * build_power;
        if mine.restore_progress_secs < GOLD_MINE_RESTORE_BASE_SECS {
            continue;
        }

        mine.restore_progress_secs = 0.0;
        mine.state = if source.gold_left > 0 {
            GoldMineState::Active
        } else {
            GoldMineState::Inactive
        };
        hp.current = hp.max;
    }
}

pub fn clear_invalid_selected_gold_mine(
    mut selected: ResMut<SelectedGoldMine>,
    mines: Query<(), With<GoldMine>>,
) {
    if let Some(entity) = selected.0 {
        if mines.get(entity).is_err() {
            selected.0 = None;
        }
    }
}

pub fn select_gold_mine_on_click(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    hud_block: Res<HudPointerBlock>,
    hovered: Res<crate::map::HoveredCell>,
    placement: Res<ConstructionPlacementState>,
    mut selected_gold_mine: ResMut<SelectedGoldMine>,
    mut selected_actor: ResMut<SelectedActor>,
    mut selected_building: ResMut<SelectedBuilding>,
    grid: Res<MapGridDimensions>,
    gold_mines: Query<(Entity, &Transform), With<GoldMine>>,
) {
    if !mouse_buttons.just_pressed(MouseButton::Left)
        || hud_block.0
        || placement.selected_kind.is_some()
    {
        return;
    }

    let Some(cell) = hovered.0 else {
        selected_gold_mine.0 = None;
        return;
    };

    let hit = gold_mines
        .iter()
        .find(|(_, tf)| {
            crate::map::world_pos_to_cell(tf.translation.truncate(), &grid) == Some(cell)
        })
        .map(|(entity, _)| entity);

    selected_gold_mine.0 = hit;
    if hit.is_some() {
        selected_actor.0 = None;
        selected_building.0 = None;
    }
}

pub fn update_gold_mine_panel(
    selected: Res<SelectedGoldMine>,
    mut vis_q: Query<(&mut Visibility, &mut Node), With<GoldMinePanelRoot>>,
    mut text_q: ParamSet<(
        Query<&mut Text, With<GoldMinePanelTitle>>,
        Query<&mut Text, With<GoldMinePanelBody>>,
    )>,
    mines: Query<(&GoldMine, &GoldSource, &Hp)>,
) {
    let Ok((mut vis, mut node)) = vis_q.single_mut() else {
        return;
    };

    let Some(entity) = selected.0 else {
        node.display = Display::None;
        *vis = Visibility::Hidden;
        return;
    };

    let Ok((mine, source, hp)) = mines.get(entity) else {
        node.display = Display::None;
        *vis = Visibility::Hidden;
        return;
    };

    node.display = Display::Flex;
    *vis = Visibility::Inherited;

    if let Ok(mut title) = text_q.p0().single_mut() {
        **title = "Gold Mine".to_string();
    }
    if let Ok(mut body) = text_q.p1().single_mut() {
        let state = match mine.state {
            GoldMineState::Active => "Активна",
            GoldMineState::Inactive => "Истощена",
            GoldMineState::Destroyed => "Разрушена",
        };
        let restore = if matches!(mine.state, GoldMineState::Destroyed) {
            format!(
                "\nВосстановление: {:.0}%",
                (mine.restore_progress_secs / GOLD_MINE_RESTORE_BASE_SECS * 100.0)
                    .clamp(0.0, 100.0)
            )
        } else {
            String::new()
        };
        **body = format!(
            "Состояние: {state}\nЗолота осталось: {}\nПрочность: {}/{}{}\n\nСтарая горная шахта. Здесь добывают золото, пока жила не иссякнет. Даже разрушенную шахту можно восстановить.",
            source.gold_left, hp.current, hp.max, restore,
        );
    }
}

fn mountain_gold_score(tilemap: &TileMap, center: IVec2) -> f32 {
    let mut mountain_neighbors = 0.0;
    for dy in -1..=1 {
        for dx in -1..=1 {
            if let Some(TileKind::Mountains) = tilemap.get(center + IVec2::new(dx, dy)) {
                mountain_neighbors += 1.0;
            }
        }
    }
    mountain_neighbors / 9.0
}

fn local_noise(seed: u64, cell: IVec2) -> f32 {
    let mixed = splitmix64(seed ^ ((cell.x as u64) << 32) ^ cell.y as u64);
    0.82 + ((mixed >> 40) as f32 / (1u64 << 24) as f32) * 0.44
}

fn splitmix64(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}
