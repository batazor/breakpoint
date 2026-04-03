//! Овца: Bevy-плагин, спрайт-листы Idle / Move / Grazing и utility-AI на `big-brain`.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy_northstar::prelude::*;
use big_brain::prelude::*;
use game_types::{
    DeathDrops, GameBalance, GeneratedNameKind, Hp, LookDirection, MoveSpeed, RelationClass,
    Relations, Vision, YSort, apply_y_sort_from_translation, generated_display_name,
};
use rand::Rng;
use std::collections::HashSet;

/// Клетки, где спрайт кроны перекрывает проход (см. `register_tree_canopy_cell` в игре).
#[derive(Resource, Default, Clone)]
pub struct SheepTreeCanopyCells(pub HashSet<IVec2>);

/// Размер одного кадра в пикселях (полосы 128px по высоте).
pub const FRAME_PX: u32 = 128;
pub const IDLE_FRAMES: u32 = 6;
pub const MOVE_FRAMES: u32 = 4;
pub const GRAZE_FRAMES: u32 = 12;

/// Сколько овец создаёт `SheepSpawnPending` из игры.
pub const INITIAL_SHEEP: usize = 7;

const ANIM_FPS: f32 = 10.0;
const IDLE_DWELL: (f32, f32) = (1.2, 3.0);
const MOVE_STEP_SECS: f32 = 0.45;
const GRAZE_SECS: f32 = 3.2;
const GRAZE_CHANCE: f32 = 0.35;
/// Должен совпадать с `YSort::base_z` деревьев (`trees.rs`, 1.7). Раньше было 1.72 — из‑за +0.02
/// овцы почти всегда рисовались поверх кроны, даже когда по Y должны быть «сзади» дерева.
const SHEEP_Y_SORT_BASE_Z: f32 = 1.7 + 0.00003;
const SHEEP_WORLD_SCALE: f32 = 1.84;
const SHEEP_Y_OFFSET_FACTOR: f32 = 0.18;
const SHEEP_WOBBLE_RADIUS_FACTOR: f32 = 0.12;
const SHEEP_WOBBLE_TWEEN_SECS: f32 = 0.55;
const SHEEP_WOBBLE_HOLD_MIN: f32 = 0.8;
const SHEEP_WOBBLE_HOLD_MAX: f32 = 1.9;
const SHEEP_FLOCK_RADIUS: i32 = 3;
const SHEEP_NPC_AVOID_RADIUS: i32 = 5;
const SHEEP_NPC_PANIC_RADIUS: i32 = 2;

// --- Terrain bridge ---

pub trait SheepTerrain: Send + Sync {
    fn is_grass(&self, cell: IVec2) -> bool;
    fn try_random_grass_neighbor(&self, from: IVec2) -> Option<IVec2>;
}

#[derive(Resource)]
pub struct SheepTerrainRes(pub Box<dyn SheepTerrain + Send + Sync>);

/// Локальный центр клетки как в `map::cell_center_local` (дочерние узлы под `MapRoot`).
#[derive(Resource, Clone)]
pub struct SheepGridLayout {
    pub grid_cells: UVec2,
    pub cell_size: Vec2,
}

impl SheepGridLayout {
    pub fn cell_center_local(&self, cell: IVec2) -> Vec2 {
        let half = self.grid_cells.as_vec2() * self.cell_size * 0.5;
        -half + (cell.as_vec2() + Vec2::splat(0.5)) * self.cell_size
    }

    pub fn cell_visual_center_local(&self, cell: IVec2) -> Vec2 {
        self.cell_center_local(cell) + Vec2::new(0.0, self.cell_size.y * SHEEP_Y_OFFSET_FACTOR)
    }
}

/// Клетки для спавна; игре задаёт список, плагин за один кадр создаёт всех и очищает вектор.
#[derive(Resource, Default)]
pub struct SheepSpawnPending(pub Vec<IVec2>);

/// Родитель в иерархии (корень карты).
#[derive(Resource)]
pub struct SheepMapParent(pub Entity);

/// Базовая занятость клеток для подвижных сущностей: не более одного mover на клетку.
#[derive(Resource, Default)]
pub struct MoverOccupancy {
    occupied: HashSet<IVec2>,
}

impl MoverOccupancy {
    pub fn is_free(&self, cell: IVec2) -> bool {
        !self.occupied.contains(&cell)
    }

    pub fn try_occupy(&mut self, cell: IVec2) -> bool {
        self.occupied.insert(cell)
    }

    /// Занять клетку при загрузке сохранения (перезапись, если уже занята).
    pub fn force_occupy(&mut self, cell: IVec2) {
        self.occupied.insert(cell);
    }

    pub fn move_occupant(&mut self, from: IVec2, to: IVec2) -> bool {
        if from == to {
            return true;
        }
        if !self.is_free(to) {
            return false;
        }
        self.occupied.remove(&from);
        self.occupied.insert(to);
        true
    }

    pub fn vacate(&mut self, cell: IVec2) {
        self.occupied.remove(&cell);
    }
}

// --- ECS ---

#[derive(Component)]
pub struct Sheep;

#[derive(Component)]
pub struct SheepRam {
    pub damage: u32,
    pub range_cells: f32,
    pub cooldown: Timer,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SheepGridCell(pub IVec2);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheepBehavior {
    Idle,
    Moving { from: IVec2, to: IVec2 },
    Grazing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheepIntent {
    Idle,
    Wander,
    Graze,
}

#[derive(Component)]
pub struct SheepBrain {
    pub behavior: SheepBehavior,
    pub pending_intent: SheepIntent,
    pub behavior_timer: Timer,
    pub anim_frame: usize,
    pub anim_timer: Timer,
}

#[derive(Component, Clone, Copy, Debug)]
struct SheepMotion {
    start: Vec2,
    end: Vec2,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct SheepPathGoal(IVec2);

#[derive(Component, Clone, Copy, Debug)]
struct SheepFacing {
    facing_right: bool,
}

#[derive(Component, Clone, Debug)]
struct SheepGrazeHeal {
    timer: Timer,
}

#[derive(Component, Clone, Debug)]
struct SheepWobble {
    offset: Vec2,
    target: Vec2,
    tween: Timer,
    hold: Timer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SheepClip {
    Idle,
    Move,
    Graze,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
struct SheepDisplayClip(SheepClip);

#[derive(Resource, Default)]
struct SheepSpriteKit {
    idle_img: Handle<Image>,
    move_img: Handle<Image>,
    grass_img: Handle<Image>,
    idle_layout: Handle<TextureAtlasLayout>,
    move_layout: Handle<TextureAtlasLayout>,
    grass_layout: Handle<TextureAtlasLayout>,
    started_load: bool,
    layouts_done: bool,
    ready: bool,
}

#[derive(Clone, Component, Debug, ActionBuilder)]
struct IdleAction {
    min_secs: f32,
    max_secs: f32,
}

#[derive(Clone, Component, Debug, ActionBuilder)]
struct WanderAction {
    move_secs: f32,
}

#[derive(Clone, Component, Debug, ActionBuilder)]
struct GrazeAction {
    graze_secs: f32,
}

#[derive(Clone, Component, Debug, ScorerBuilder)]
struct WantWander;

#[derive(Clone, Component, Debug, ScorerBuilder)]
struct WantGraze;

/// Системы овец до общего `sync_y_sort` в игре (анимация → спрайт → wobble).
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SheepBeforeGlobalYSort;

pub struct SheepPlugin;

impl Plugin for SheepPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MoverOccupancy>()
            .init_resource::<SheepSpawnPending>()
            .init_resource::<SheepSpriteKit>()
            .init_resource::<SheepTreeCanopyCells>()
            .add_systems(Update, (sheep_prepare_assets, sheep_spawn).chain())
            .add_systems(
                PreUpdate,
                (
                    sheep_want_wander_scorer_system.in_set(BigBrainSet::Scorers),
                    sheep_want_graze_scorer_system.in_set(BigBrainSet::Scorers),
                    sheep_idle_action_system.in_set(BigBrainSet::Actions),
                    sheep_wander_action_system.in_set(BigBrainSet::Actions),
                    sheep_graze_action_system.in_set(BigBrainSet::Actions),
                ),
            )
            .add_systems(
                Update,
                (
                    sheep_advance_animation,
                    sheep_sync_sprite,
                    sheep_wobble_in_place,
                )
                    .chain()
                    .in_set(SheepBeforeGlobalYSort),
            )
            .add_systems(Update, sheep_canopy_occlusion_visuals);
    }
}

fn sheep_prepare_assets(
    mut kit: ResMut<SheepSpriteKit>,
    server: Res<AssetServer>,
    images: Res<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    if kit.ready {
        return;
    }

    if !kit.started_load {
        kit.idle_img = server.load("sheep/Sheep_Idle.png");
        kit.move_img = server.load("sheep/Sheep_Move.png");
        kit.grass_img = server.load("sheep/Sheep_Grass.png");
        kit.started_load = true;
    }

    let imgs_ready = images.get(&kit.idle_img).is_some()
        && images.get(&kit.move_img).is_some()
        && images.get(&kit.grass_img).is_some();

    if !imgs_ready {
        return;
    }

    if !kit.layouts_done {
        kit.idle_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            IDLE_FRAMES,
            1,
            None,
            None,
        ));
        kit.move_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            MOVE_FRAMES,
            1,
            None,
            None,
        ));
        kit.grass_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FRAME_PX),
            GRAZE_FRAMES,
            1,
            None,
            None,
        ));
        kit.layouts_done = true;
    }

    kit.ready = true;
}

fn sheep_spawn(
    mut commands: Commands,
    balance: Res<GameBalance>,
    kit: Res<SheepSpriteKit>,
    mut pending: ResMut<SheepSpawnPending>,
    layout: Res<SheepGridLayout>,
    mut occupancy: ResMut<MoverOccupancy>,
    parent: Option<Res<SheepMapParent>>,
) {
    if !kit.ready || pending.0.is_empty() {
        return;
    }
    let Some(parent) = parent else {
        return;
    };

    let cells: Vec<IVec2> = std::mem::take(&mut pending.0);
    let scale = layout.cell_size.x / FRAME_PX as f32 * SHEEP_WORLD_SCALE;

    for (i, cell) in cells.into_iter().enumerate() {
        if !occupancy.try_occupy(cell) {
            continue;
        }
        let food_drop =
            rand::rng().random_range(balance.sheep.food_drop_min..=balance.sheep.food_drop_max);
        let display_name = generated_display_name(
            GeneratedNameKind::Sheep,
            ((cell.x as u64) << 32)
                ^ ((cell.y as u64) << 16)
                ^ ((i as u64) << 8)
                ^ (food_drop as u64),
        );
        let z = 1.5 + i as f32 * 0.02;
        let local = layout.cell_visual_center_local(cell).extend(z);
        let atlas = TextureAtlas {
            layout: kit.idle_layout.clone(),
            index: 0,
        };

        let sheep = commands
            .spawn((
                (
                    Name::new(display_name),
                    Sheep,
                    Hp::full(balance.sheep.hp),
                    RelationClass::Animal,
                    Relations::neutral(),
                    MoveSpeed::new(balance.sheep.move_speed),
                    DeathDrops { food: food_drop },
                    SheepRam {
                        damage: balance.sheep.ram_damage,
                        range_cells: balance.sheep.ram_range_cells,
                        cooldown: Timer::from_seconds(
                            balance.sheep.ram_cooldown,
                            TimerMode::Repeating,
                        ),
                    },
                    SheepGridCell(cell),
                    SheepDisplayClip(SheepClip::Idle),
                    AgentPos(UVec3::new(cell.x as u32, cell.y as u32, 0)),
                    Blocking,
                ),
                (
                    SheepBrain {
                        behavior: SheepBehavior::Idle,
                        pending_intent: SheepIntent::Idle,
                        behavior_timer: Timer::from_seconds(
                            random_dwell(&mut rand::rng()),
                            TimerMode::Once,
                        ),
                        anim_frame: 0,
                        anim_timer: Timer::from_seconds(1.0 / ANIM_FPS, TimerMode::Repeating),
                    },
                    Thinker::build()
                        .label("SheepThinker")
                        .picker(FirstToScore { threshold: 0.8 })
                        .when(
                            WantGraze,
                            Steps::build()
                                .label("SheepMoveAndGraze")
                                .step(WanderAction {
                                    move_secs: MOVE_STEP_SECS,
                                })
                                .step(GrazeAction {
                                    graze_secs: GRAZE_SECS,
                                }),
                        )
                        .when(
                            WantWander,
                            WanderAction {
                                move_secs: MOVE_STEP_SECS,
                            },
                        )
                        .otherwise(IdleAction {
                            min_secs: IDLE_DWELL.0,
                            max_secs: IDLE_DWELL.1,
                        }),
                    Sprite::from_atlas_image(kit.idle_img.clone(), atlas),
                    YSort {
                        base_z: SHEEP_Y_SORT_BASE_Z,
                    },
                    SheepMotion {
                        start: local.truncate(),
                        end: local.truncate(),
                    },
                    SheepGrazeHeal {
                        timer: Timer::from_seconds(
                            balance.sheep.graze_heal_tick_secs,
                            TimerMode::Repeating,
                        ),
                    },
                    SheepFacing { facing_right: true },
                    SheepWobble {
                        offset: Vec2::ZERO,
                        target: Vec2::ZERO,
                        tween: Timer::from_seconds(SHEEP_WOBBLE_TWEEN_SECS, TimerMode::Once),
                        hold: Timer::from_seconds(
                            random_wobble_hold(&mut rand::rng()),
                            TimerMode::Once,
                        ),
                    },
                    Vision::new(balance.sheep.vision_radius, balance.sheep.vision_fov_deg),
                    LookDirection::new(Vec2::X),
                    Transform::from_translation(local).with_scale(Vec3::splat(scale)),
                ),
            ))
            .id();
        commands.entity(parent.0).add_child(sheep);
    }
}

fn random_dwell(rng: &mut impl Rng) -> f32 {
    rng.random_range(IDLE_DWELL.0..=IDLE_DWELL.1)
}

fn sheep_want_wander_scorer_system(
    terrain: Option<Res<SheepTerrainRes>>,
    occupancy: Res<MoverOccupancy>,
    npc_q: Query<&AgentPos, (With<RelationClass>, Without<Sheep>)>,
    sheep_q: Query<(&SheepBrain, &SheepGridCell), With<Sheep>>,
    mut scorer_q: Query<(&Actor, &mut Score), With<WantWander>>,
) {
    let Some(terrain) = terrain else {
        return;
    };
    let sheep_cells: Vec<IVec2> = sheep_q.iter().map(|(_, cell)| cell.0).collect();
    let npc_cells: Vec<IVec2> = npc_q
        .iter()
        .map(|pos| IVec2::new(pos.0.x as i32, pos.0.y as i32))
        .collect();

    for (Actor(actor), mut score) in &mut scorer_q {
        let Ok((brain, cell)) = sheep_q.get(*actor) else {
            score.set(0.0);
            continue;
        };

        let nearby_npc = nearest_npc_distance(cell.0, &npc_cells)
            .is_some_and(|dist| dist <= SHEEP_NPC_PANIC_RADIUS);
        let wants_wander = (brain.pending_intent == SheepIntent::Wander || nearby_npc)
            && pick_flocking_grass_destination(
                &terrain,
                &occupancy,
                &sheep_cells,
                &npc_cells,
                cell.0,
            )
            .is_some();
        score.set(if wants_wander { 1.0 } else { 0.0 });
    }
}

fn sheep_want_graze_scorer_system(
    terrain: Option<Res<SheepTerrainRes>>,
    occupancy: Res<MoverOccupancy>,
    npc_q: Query<&AgentPos, (With<RelationClass>, Without<Sheep>)>,
    sheep_q: Query<(&SheepBrain, &SheepGridCell), With<Sheep>>,
    mut scorer_q: Query<(&Actor, &mut Score), With<WantGraze>>,
) {
    let Some(terrain) = terrain else {
        return;
    };
    let sheep_cells: Vec<IVec2> = sheep_q.iter().map(|(_, cell)| cell.0).collect();
    let npc_cells: Vec<IVec2> = npc_q
        .iter()
        .map(|pos| IVec2::new(pos.0.x as i32, pos.0.y as i32))
        .collect();

    for (Actor(actor), mut score) in &mut scorer_q {
        let Ok((brain, cell)) = sheep_q.get(*actor) else {
            score.set(0.0);
            continue;
        };

        let wants_graze = brain.pending_intent == SheepIntent::Graze
            && (terrain.0.is_grass(cell.0)
                || pick_flocking_grass_destination(
                    &terrain,
                    &occupancy,
                    &sheep_cells,
                    &npc_cells,
                    cell.0,
                )
                .is_some());
        score.set(if wants_graze { 1.0 } else { 0.0 });
    }
}

fn sheep_idle_action_system(
    time: Res<Time>,
    terrain: Option<Res<SheepTerrainRes>>,
    npc_q: Query<&AgentPos, (With<RelationClass>, Without<Sheep>)>,
    mut sheep_q: Query<(&mut SheepBrain, &SheepGridCell), With<Sheep>>,
    mut action_q: Query<(&Actor, &mut ActionState, &IdleAction), With<IdleAction>>,
) {
    let Some(terrain) = terrain else {
        return;
    };
    let mut rng = rand::rng();
    let npc_cells: Vec<IVec2> = npc_q
        .iter()
        .map(|pos| IVec2::new(pos.0.x as i32, pos.0.y as i32))
        .collect();

    for (Actor(actor), mut state, idle) in &mut action_q {
        let Ok((mut brain, cell)) = sheep_q.get_mut(*actor) else {
            *state = ActionState::Failure;
            continue;
        };

        match *state {
            ActionState::Requested => {
                brain.behavior = SheepBehavior::Idle;
                brain.pending_intent = SheepIntent::Idle;
                brain.behavior_timer = Timer::from_seconds(
                    rng.random_range(idle.min_secs..=idle.max_secs),
                    TimerMode::Once,
                );
                brain.anim_frame = 0;
                *state = ActionState::Executing;
            }
            ActionState::Executing => {
                brain.behavior_timer.tick(time.delta());
                if brain.behavior_timer.just_finished() {
                    let nearby_npc = nearest_npc_distance(cell.0, &npc_cells)
                        .is_some_and(|dist| dist <= SHEEP_NPC_PANIC_RADIUS);
                    brain.pending_intent = if nearby_npc {
                        SheepIntent::Wander
                    } else if terrain.0.is_grass(cell.0) && rng.random::<f32>() < GRAZE_CHANCE {
                        SheepIntent::Graze
                    } else {
                        SheepIntent::Wander
                    };
                    *state = ActionState::Success;
                }
            }
            ActionState::Cancelled => {
                brain.pending_intent = SheepIntent::Idle;
                *state = ActionState::Failure;
            }
            _ => {}
        }
    }
}

fn sheep_wander_action_system(
    mut commands: Commands,
    time: Res<Time>,
    mut world: SheepWanderWorld,
    mut action_q: Query<(&Actor, &mut ActionState, &WanderAction), With<WanderAction>>,
) {
    let Some(terrain) = world.terrain.as_ref() else {
        return;
    };
    let Some(layout) = world.layout.as_ref() else {
        return;
    };
    let mut rng = rand::rng();
    let sheep_cells: Vec<IVec2> = world.sheep_q.p0().iter().map(|cell| cell.0).collect();
    let npc_cells: Vec<IVec2> = world
        .npc_q
        .iter()
        .map(|pos| IVec2::new(pos.0.x as i32, pos.0.y as i32))
        .collect();

    for (Actor(actor), mut state, wander) in &mut action_q {
        let mut sheep_entities = world.sheep_q.p1();
        let Ok((
            entity,
            mut brain,
            mut grid,
            mut motion,
            move_speed,
            mut facing,
            mut wobble,
            mut tf,
            mut look,
            mut agent_pos,
            path_goal,
            pathfind,
            next_pos,
        )) = sheep_entities.get_mut(*actor)
        else {
            *state = ActionState::Failure;
            continue;
        };

        match *state {
            ActionState::Requested => {
                if brain.pending_intent == SheepIntent::Graze && terrain.0.is_grass(grid.0) {
                    motion.start = layout.cell_visual_center_local(grid.0);
                    motion.end = motion.start;
                    wobble.offset = Vec2::ZERO;
                    wobble.target = Vec2::ZERO;
                    tf.translation.x = motion.start.x;
                    tf.translation.y = motion.start.y;
                    brain.behavior = SheepBehavior::Idle;
                    brain.anim_frame = 0;
                    *state = ActionState::Success;
                    continue;
                }

                let Some(goal) = pick_flocking_grass_destination(
                    terrain,
                    &world.occupancy,
                    &sheep_cells,
                    &npc_cells,
                    grid.0,
                ) else {
                    brain.pending_intent = SheepIntent::Idle;
                    *state = ActionState::Failure;
                    continue;
                };
                motion.start = layout.cell_visual_center_local(grid.0);
                motion.end = layout.cell_visual_center_local(grid.0);
                wobble.offset = Vec2::ZERO;
                wobble.target = Vec2::ZERO;
                tf.translation.x = motion.start.x;
                tf.translation.y = motion.start.y;
                brain.behavior = SheepBehavior::Moving {
                    from: grid.0,
                    to: grid.0,
                };
                brain.behavior_timer = Timer::from_seconds(wander.move_secs, TimerMode::Once);
                brain.anim_frame = 0;
                commands.entity(entity).insert((
                    SheepPathGoal(goal),
                    Pathfind::new_2d(goal.x as u32, goal.y as u32),
                ));
                *state = ActionState::Executing;
            }
            ActionState::Executing => {
                if motion.start != motion.end {
                    brain.behavior_timer.tick(time.delta());
                    let duration = brain
                        .behavior_timer
                        .duration()
                        .as_secs_f32()
                        .max(f32::EPSILON);
                    let progress = (brain.behavior_timer.elapsed_secs() / duration).clamp(0.0, 1.0);
                    let pos = motion.start.lerp(motion.end, progress);
                    tf.translation.x = pos.x;
                    tf.translation.y = pos.y;

                    if brain.behavior_timer.just_finished() {
                        let SheepBehavior::Moving { to, .. } = brain.behavior else {
                            brain.pending_intent = SheepIntent::Idle;
                            *state = ActionState::Failure;
                            continue;
                        };
                        grid.0 = to;
                        agent_pos.0 = UVec3::new(to.x as u32, to.y as u32, 0);
                        motion.start = motion.end;
                        tf.translation.x = motion.end.x;
                        tf.translation.y = motion.end.y;
                    }
                    continue;
                }

                let Some(goal) = path_goal.map(|goal| goal.0) else {
                    brain.pending_intent = SheepIntent::Idle;
                    *state = ActionState::Failure;
                    continue;
                };

                if grid.0 == goal {
                    commands
                        .entity(entity)
                        .remove::<SheepPathGoal>()
                        .remove::<Pathfind>()
                        .remove::<NextPos>();
                    brain.pending_intent =
                        if terrain.0.is_grass(goal) && rng.random::<f32>() < GRAZE_CHANCE {
                            SheepIntent::Graze
                        } else {
                            SheepIntent::Idle
                        };
                    *state = ActionState::Success;
                    continue;
                }

                if let Some(next_pos) = next_pos {
                    let next = IVec2::new(next_pos.0.x as i32, next_pos.0.y as i32);
                    if next == grid.0 {
                        commands
                            .entity(entity)
                            .remove::<NextPos>()
                            .remove::<Pathfind>();
                        continue;
                    }
                    if !world.occupancy.move_occupant(grid.0, next) {
                        commands
                            .entity(entity)
                            .remove::<NextPos>()
                            .remove::<Pathfind>();
                        continue;
                    }

                    motion.start = layout.cell_visual_center_local(grid.0);
                    motion.end = layout.cell_visual_center_local(next);
                    let travel = motion.end - motion.start;
                    if travel.length_squared() > 0.0001 {
                        look.value = travel.normalize_or_zero();
                    }
                    if next.x != grid.0.x {
                        facing.facing_right = next.x > grid.0.x;
                    }
                    brain.behavior = SheepBehavior::Moving {
                        from: grid.0,
                        to: next,
                    };
                    let distance = motion.start.distance(motion.end).max(1.0);
                    brain.behavior_timer = Timer::from_seconds(
                        (distance / move_speed.units_per_sec).max(wander.move_secs * 0.45),
                        TimerMode::Once,
                    );
                    commands
                        .entity(entity)
                        .remove::<NextPos>()
                        .remove::<Pathfind>();
                    continue;
                }

                if pathfind.is_none() {
                    commands
                        .entity(entity)
                        .insert(Pathfind::new_2d(goal.x as u32, goal.y as u32));
                }
            }
            ActionState::Cancelled => {
                if let SheepBehavior::Moving { from, to } = brain.behavior
                    && motion.start != motion.end
                {
                    let _ = world.occupancy.move_occupant(to, from);
                    grid.0 = from;
                    agent_pos.0 = UVec3::new(from.x as u32, from.y as u32, 0);
                    tf.translation.x = motion.start.x;
                    tf.translation.y = motion.start.y;
                }
                brain.behavior = SheepBehavior::Idle;
                brain.pending_intent = SheepIntent::Idle;
                motion.end = motion.start;
                commands
                    .entity(entity)
                    .remove::<SheepPathGoal>()
                    .remove::<Pathfind>()
                    .remove::<NextPos>();
                *state = ActionState::Failure;
            }
            _ => {}
        }
    }
}

type SheepWanderReadQuery<'w, 's> = Query<'w, 's, &'static SheepGridCell, With<Sheep>>;
type SheepWanderWriteQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut SheepBrain,
        &'static mut SheepGridCell,
        &'static mut SheepMotion,
        &'static MoveSpeed,
        &'static mut SheepFacing,
        &'static mut SheepWobble,
        &'static mut Transform,
        &'static mut LookDirection,
        &'static mut AgentPos,
        Option<&'static SheepPathGoal>,
        Option<&'static Pathfind>,
        Option<&'static NextPos>,
    ),
    With<Sheep>,
>;

#[derive(SystemParam)]
struct SheepWanderWorld<'w, 's> {
    terrain: Option<Res<'w, SheepTerrainRes>>,
    layout: Option<Res<'w, SheepGridLayout>>,
    occupancy: ResMut<'w, MoverOccupancy>,
    npc_q: Query<'w, 's, &'static AgentPos, (With<RelationClass>, Without<Sheep>)>,
    sheep_q: ParamSet<'w, 's, (SheepWanderReadQuery<'w, 's>, SheepWanderWriteQuery<'w, 's>)>,
}

fn pick_flocking_grass_destination(
    terrain: &SheepTerrainRes,
    occupancy: &MoverOccupancy,
    sheep_cells: &[IVec2],
    npc_cells: &[IVec2],
    from: IVec2,
) -> Option<IVec2> {
    let mut candidates = Vec::new();
    for dy in -SHEEP_FLOCK_RADIUS..=SHEEP_FLOCK_RADIUS {
        for dx in -SHEEP_FLOCK_RADIUS..=SHEEP_FLOCK_RADIUS {
            let candidate = from + IVec2::new(dx, dy);
            if candidate == from || !terrain.0.is_grass(candidate) || !occupancy.is_free(candidate)
            {
                continue;
            }
            candidates.push(candidate);
        }
    }

    let mut best = None;
    let mut best_score = i32::MIN;
    for candidate in candidates {
        let mut score = 0i32;
        for &other in sheep_cells {
            if other == from {
                continue;
            }
            let delta = other - candidate;
            let chebyshev = delta.x.abs().max(delta.y.abs());
            if chebyshev <= 1 {
                score -= 4;
            } else if chebyshev <= SHEEP_FLOCK_RADIUS {
                score += SHEEP_FLOCK_RADIUS + 1 - chebyshev;
            }
        }
        let delta = candidate - from;
        score -= delta.x.abs() + delta.y.abs();
        for &npc in npc_cells {
            let delta = npc - candidate;
            let chebyshev = delta.x.abs().max(delta.y.abs());
            if chebyshev <= SHEEP_NPC_PANIC_RADIUS {
                score -= 40;
            } else if chebyshev <= SHEEP_NPC_AVOID_RADIUS {
                score -= (SHEEP_NPC_AVOID_RADIUS + 1 - chebyshev) * 6;
            }
        }
        score += candidate.y & 1;
        if score > best_score {
            best_score = score;
            best = Some(candidate);
        }
    }
    best
}

fn nearest_npc_distance(from: IVec2, npc_cells: &[IVec2]) -> Option<i32> {
    npc_cells
        .iter()
        .map(|npc| {
            let delta = *npc - from;
            delta.x.abs().max(delta.y.abs())
        })
        .min()
}

fn sheep_graze_action_system(
    time: Res<Time>,
    balance: Res<GameBalance>,
    terrain: Option<Res<SheepTerrainRes>>,
    mut sheep_q: Query<
        (
            &mut SheepBrain,
            &SheepGridCell,
            &mut Hp,
            &mut SheepGrazeHeal,
        ),
        With<Sheep>,
    >,
    mut action_q: Query<(&Actor, &mut ActionState, &GrazeAction), With<GrazeAction>>,
) {
    let Some(terrain) = terrain else {
        return;
    };

    for (Actor(actor), mut state, graze) in &mut action_q {
        let Ok((mut brain, cell, mut hp, mut graze_heal)) = sheep_q.get_mut(*actor) else {
            *state = ActionState::Failure;
            continue;
        };

        match *state {
            ActionState::Requested => {
                if !terrain.0.is_grass(cell.0) {
                    brain.pending_intent = SheepIntent::Idle;
                    *state = ActionState::Failure;
                    continue;
                }

                brain.behavior = SheepBehavior::Grazing;
                brain.behavior_timer = Timer::from_seconds(graze.graze_secs, TimerMode::Once);
                graze_heal.timer =
                    Timer::from_seconds(balance.sheep.graze_heal_tick_secs, TimerMode::Repeating);
                brain.anim_frame = 0;
                *state = ActionState::Executing;
            }
            ActionState::Executing => {
                brain.behavior_timer.tick(time.delta());
                graze_heal.timer.tick(time.delta());
                if graze_heal.timer.just_finished() && hp.current < hp.max {
                    hp.current = (hp.current + balance.sheep.graze_heal_amount).min(hp.max);
                }
                if brain.behavior_timer.just_finished() {
                    brain.pending_intent = SheepIntent::Idle;
                    *state = ActionState::Success;
                }
            }
            ActionState::Cancelled => {
                brain.pending_intent = SheepIntent::Idle;
                *state = ActionState::Failure;
            }
            _ => {}
        }
    }
}

fn sheep_wobble_in_place(
    time: Res<Time>,
    layout: Res<SheepGridLayout>,
    mut q: Query<
        (
            &SheepBrain,
            &SheepGridCell,
            &mut SheepWobble,
            &mut Transform,
        ),
        With<Sheep>,
    >,
) {
    let mut rng = rand::rng();

    for (brain, cell, mut wobble, mut tf) in &mut q {
        let base = match brain.behavior {
            SheepBehavior::Idle | SheepBehavior::Grazing => layout.cell_visual_center_local(cell.0),
            SheepBehavior::Moving { .. } => {
                wobble.offset = Vec2::ZERO;
                wobble.target = Vec2::ZERO;
                continue;
            }
        };

        wobble.hold.tick(time.delta());
        if wobble.hold.just_finished() {
            wobble.target = Vec2::new(
                rng.random_range(
                    -layout.cell_size.x * SHEEP_WOBBLE_RADIUS_FACTOR
                        ..=layout.cell_size.x * SHEEP_WOBBLE_RADIUS_FACTOR,
                ),
                rng.random_range(
                    -layout.cell_size.y * SHEEP_WOBBLE_RADIUS_FACTOR * 0.55
                        ..=layout.cell_size.y * SHEEP_WOBBLE_RADIUS_FACTOR * 0.55,
                ),
            );
            wobble.tween = Timer::from_seconds(SHEEP_WOBBLE_TWEEN_SECS, TimerMode::Once);
            wobble.hold = Timer::from_seconds(random_wobble_hold(&mut rng), TimerMode::Once);
        }

        wobble.tween.tick(time.delta());
        let tween_secs = wobble.tween.duration().as_secs_f32().max(f32::EPSILON);
        let t = (wobble.tween.elapsed_secs() / tween_secs).clamp(0.0, 1.0);
        wobble.offset = wobble.offset.lerp(wobble.target, t * 0.18 + 0.08);
        tf.translation.x = base.x + wobble.offset.x;
        tf.translation.y = base.y + wobble.offset.y;
    }
}

fn random_wobble_hold(rng: &mut impl Rng) -> f32 {
    rng.random_range(SHEEP_WOBBLE_HOLD_MIN..=SHEEP_WOBBLE_HOLD_MAX)
}

/// Клетка «под кроной» (второй слот по высоте): овца остаётся видимой поверх дерева по Z,
/// но с пониженной альфой — читается, что крона её перекрывает.
/// Z из `game_types::YSort` пересчитывается здесь каждый кадр (овцы исключены из общего `sync_y_sort`).
pub fn sheep_canopy_occlusion_visuals(
    canopy: Res<SheepTreeCanopyCells>,
    mut q: Query<(&SheepGridCell, &YSort, &mut Transform, &mut Sprite), With<Sheep>>,
) {
    const UNDER_CANOPY_ALPHA: f32 = 0.58;
    /// Чуть вперёд по Z относительно чистого y-sort, чтобы спрайт не прятался за непрозрачной текстурой кроны.
    const Z_DRAW_IN_FRONT_OF_CANOPY: f32 = 0.014;

    for (cell, ysort, mut tf, mut sprite) in &mut q {
        if canopy.0.contains(&cell.0) {
            sprite.color = Color::srgba(1.0, 1.0, 1.0, UNDER_CANOPY_ALPHA);
            apply_y_sort_from_translation(ysort, &mut tf);
            tf.translation.z += Z_DRAW_IN_FRONT_OF_CANOPY;
        } else {
            sprite.color = Color::WHITE;
            apply_y_sort_from_translation(ysort, &mut tf);
        }
    }
}

fn clip_for(behavior: SheepBehavior) -> SheepClip {
    match behavior {
        SheepBehavior::Idle => SheepClip::Idle,
        SheepBehavior::Moving { .. } => SheepClip::Move,
        SheepBehavior::Grazing => SheepClip::Graze,
    }
}

fn frame_count(clip: SheepClip) -> usize {
    match clip {
        SheepClip::Idle => IDLE_FRAMES as usize,
        SheepClip::Move => MOVE_FRAMES as usize,
        SheepClip::Graze => GRAZE_FRAMES as usize,
    }
}

fn sheep_advance_animation(time: Res<Time>, mut q: Query<&mut SheepBrain, With<Sheep>>) {
    for mut brain in &mut q {
        let clip = clip_for(brain.behavior);
        let n = frame_count(clip).max(1);

        brain.anim_timer.tick(time.delta());
        if brain.anim_timer.just_finished() {
            brain.anim_frame = (brain.anim_frame + 1) % n;
        }
    }
}

fn sheep_sync_sprite(
    kit: Res<SheepSpriteKit>,
    mut q: Query<
        (
            &mut Sprite,
            &mut SheepDisplayClip,
            &SheepBrain,
            &SheepFacing,
        ),
        With<Sheep>,
    >,
) {
    if !kit.ready {
        return;
    }

    for (mut sprite, mut display, brain, facing) in &mut q {
        let want_clip = clip_for(brain.behavior);
        let n = frame_count(want_clip).max(1);
        let idx = brain.anim_frame.min(n - 1);

        if display.0 != want_clip {
            display.0 = want_clip;
            let (img, layout) = match want_clip {
                SheepClip::Idle => (kit.idle_img.clone(), kit.idle_layout.clone()),
                SheepClip::Move => (kit.move_img.clone(), kit.move_layout.clone()),
                SheepClip::Graze => (kit.grass_img.clone(), kit.grass_layout.clone()),
            };
            sprite.image = img;
            sprite.texture_atlas = Some(TextureAtlas { layout, index: idx });
        } else if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = idx;
        }
        sprite.flip_x = !facing.facing_right;
    }
}
