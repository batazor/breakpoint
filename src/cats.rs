mod prey;

use bevy::prelude::*;
use game_types::{DeathDrops, Hp, LookDirection, MoveSpeed, RelationClass, Relations, Vision};
use rand::Rng;
use std::time::Duration;

use crate::{
    animals::{Animal, AnimalKind},
    asset_loading::{AppState, in_playing_state},
    birds::{Bird, BirdBrain, BirdDeathDay},
    buildings::{Building, BuildingFootprint},
    hud::{DeveloperMode, HudPointerBlock, LocalPlayerId, NpcContextMenuState, SelectedActor},
    inventory::{Inventory, ItemKind, ItemStack, WorldItem},
    map::{
        CELL_SIZE, MapGridDimensions, MapRootEntity, WorldSeedCandidates, cell_center_local,
        world_pos_to_cell,
    },
    mice::{Mouse, MouseDeathDay},
    navigation::{ManualMoveOrder, NpcNavTarget},
    npcs::{Npc, NpcMotionGoal},
    quests::CatPetStatus,
    rats::{Rat, RatDeathDay},
    resources::{Player, PlayerId, Stockpile},
    vision::HoveredActor,
};
use prey::{cats_hunt_prey, live_prey_position, nearest_live_prey};

const CAT_FRAME_WIDTH: u32 = 80;
const CAT_FRAME_HEIGHT: u32 = 64;
const CAT_IDLE_FRAMES: u32 = 8;
const CAT_WALK_FRAMES: u32 = 12;
const CAT_RUN_FRAMES: u32 = 8;
const CAT_ATTACK_FRAMES: u32 = 8;
const CAT_HURT_FRAMES: u32 = 4;
const CAT_JUMP_FRAMES: u32 = 3;
const CAT_RUNNING_JUMP_FRAMES: u32 = 3;
/// Визуальный размер модели относительно клетки (~2× от исходного 1.08).
const CAT_WORLD_SCALE: f32 = 1.08 * 2.0;
const CAT_BASE_Z: f32 = 1.76;
const CAT_PERCH_Z: f32 = 2.48;
const CAT_IDLE_MIN_SECS: f32 = 1.8;
const CAT_IDLE_MAX_SECS: f32 = 4.2;
const CAT_PERCH_MIN_SECS: f32 = 3.2;
const CAT_PERCH_MAX_SECS: f32 = 6.4;
const CAT_MOVE_EPSILON: f32 = 6.0;
const CAT_STEAL_RANGE: f32 = 18.0;
/// На сколько дальше порога держим «в зоне» удара/кражи, чтобы не дёргаться на границе.
const CAT_DISTANCE_HYSTERESIS_EXTRA: f32 = 4.0;
const CAT_FOOD_SEARCH_RADIUS: f32 = CELL_SIZE.x * 7.5;
const CAT_BUILDING_PERCH_RADIUS: f32 = CELL_SIZE.x * 5.5;
const CAT_RESPAWN_DELAY_SECS: f32 = 2.2;
const CAT_FEED_RANGE: f32 = CELL_SIZE.x * 1.25;
const CAT_FEED_RELATION_DELTA: i16 = 14;
const CAT_HP: u32 = 10;
const CAT_MOVE_SPEED: f32 = 52.0;
const CAT_RUN_SPEED_MULTIPLIER: f32 = 1.34;
const CAT_HUNGER_DECAY_PER_SEC: f32 = 0.85;
const CAT_HUNGER_HUNT_THRESHOLD: f32 = 42.0;
const CAT_HUNGER_RESTORE_FOOD: f32 = 34.0;
const CAT_ATTACK_RANGE: f32 = 18.0;
const CAT_ATTACK_COOLDOWN_SECS: f32 = 0.7;
const CAT_ATTACK_ANIM_SECS: f32 = 0.33;
const CAT_HURT_ANIM_SECS: f32 = 0.38;

pub struct CatPlugin;

impl Plugin for CatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CatAssets>()
            .init_resource::<CatRespawnState>()
            .add_systems(
                Update,
                (prepare_cat_assets, ensure_cat_exists)
                    .chain()
                    .run_if(in_playing_state),
            )
            .add_systems(
                Update,
                (
                    issue_feed_cat_order,
                    sync_feed_cat_orders,
                    execute_feed_cat_orders,
                    update_cat_ai,
                    move_cats,
                    cats_hunt_prey,
                    cats_steal_food,
                    animate_cats,
                    sync_cat_sprite_clip,
                )
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

#[derive(Component)]
pub struct Cat;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatClip {
    Idle,
    Walk,
    Run,
    Attack,
    Hurt,
    Jump,
    RunningJump,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatState {
    Idle,
    Wander,
    ChaseFood,
    Attack,
    Hurt,
    JumpToPerch,
    Perched,
    ReturnToGround,
}

#[derive(Component, Clone, Debug)]
pub struct CatBrain {
    pub state: CatState,
    pub clip: CatClip,
    pub frame: usize,
    pub target: Vec2,
    pub ground_target: Vec2,
    pub food_target: Option<Entity>,
    pub prey_target: Option<Entity>,
    /// Гистерезис дистанции удара по добыче (см. `range_hysteresis_in_range`).
    pub prey_strike_latched: bool,
    /// Гистерезис дистанции кражи еды с земли.
    pub food_pickup_latched: bool,
    pub perch_building: Option<Entity>,
    pub idle_timer: Timer,
    pub perch_timer: Timer,
    pub animation_timer: Timer,
    pub attack_cooldown: Timer,
    pub attack_timer: Timer,
    pub hurt_timer: Timer,
    pub hunger: f32,
    pub last_hp: u32,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct NpcFeedCatOrder {
    pub target: Entity,
}

/// Вход в зону при `dist <= enter`, выход только при `dist > release` (`release >= enter`).
pub(super) fn range_hysteresis_in_range(
    latched: &mut bool,
    dist: f32,
    enter: f32,
    release: f32,
) -> bool {
    debug_assert!(release >= enter);
    if *latched {
        if dist > release {
            *latched = false;
        }
    } else if dist <= enter {
        *latched = true;
    }
    if *latched {
        dist <= release
    } else {
        dist <= enter
    }
}

#[derive(Resource, Default)]
pub(crate) struct CatAssets {
    idle_img: Handle<Image>,
    walk_img: Handle<Image>,
    run_img: Handle<Image>,
    attack_img: Handle<Image>,
    hurt_img: Handle<Image>,
    jump_img: Handle<Image>,
    running_jump_img: Handle<Image>,
    idle_layout: Handle<TextureAtlasLayout>,
    walk_layout: Handle<TextureAtlasLayout>,
    run_layout: Handle<TextureAtlasLayout>,
    attack_layout: Handle<TextureAtlasLayout>,
    hurt_layout: Handle<TextureAtlasLayout>,
    jump_layout: Handle<TextureAtlasLayout>,
    running_jump_layout: Handle<TextureAtlasLayout>,
    started_load: bool,
    layouts_done: bool,
    ready: bool,
}

#[derive(Resource)]
struct CatRespawnState {
    missing_secs: f32,
    last_spawn_cell: Option<IVec2>,
}

impl Default for CatRespawnState {
    fn default() -> Self {
        Self {
            missing_secs: CAT_RESPAWN_DELAY_SECS + 1.0,
            last_spawn_cell: None,
        }
    }
}

fn prepare_cat_assets(
    mut assets: ResMut<CatAssets>,
    asset_server: Res<AssetServer>,
    images: Res<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    if assets.ready {
        return;
    }

    if !assets.started_load {
        assets.idle_img = asset_server.load("cat/Cat_Idle.png");
        assets.walk_img = asset_server.load("cat/Cat_Walk.png");
        assets.run_img = asset_server.load("cat/Cat_Run.png");
        assets.attack_img = asset_server.load("cat/Cat_Attack.png");
        assets.hurt_img = asset_server.load("cat/Cat_Hurt.png");
        assets.jump_img = asset_server.load("cat/Cat_Jump.png");
        assets.running_jump_img = asset_server.load("cat/Cat_RunningJump.png");
        assets.started_load = true;
    }

    let loaded = images.get(&assets.idle_img).is_some()
        && images.get(&assets.walk_img).is_some()
        && images.get(&assets.run_img).is_some()
        && images.get(&assets.attack_img).is_some()
        && images.get(&assets.hurt_img).is_some()
        && images.get(&assets.jump_img).is_some()
        && images.get(&assets.running_jump_img).is_some();
    if !loaded {
        return;
    }

    if !assets.layouts_done {
        assets.idle_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(CAT_FRAME_WIDTH, CAT_FRAME_HEIGHT),
            CAT_IDLE_FRAMES,
            1,
            None,
            None,
        ));
        assets.walk_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(CAT_FRAME_WIDTH, CAT_FRAME_HEIGHT),
            CAT_WALK_FRAMES,
            1,
            None,
            None,
        ));
        assets.run_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(CAT_FRAME_WIDTH, CAT_FRAME_HEIGHT),
            CAT_RUN_FRAMES,
            1,
            None,
            None,
        ));
        assets.attack_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(CAT_FRAME_WIDTH, CAT_FRAME_HEIGHT),
            CAT_ATTACK_FRAMES,
            1,
            None,
            None,
        ));
        assets.hurt_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(CAT_FRAME_WIDTH, CAT_FRAME_HEIGHT),
            CAT_HURT_FRAMES,
            1,
            None,
            None,
        ));
        assets.jump_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(CAT_FRAME_WIDTH, CAT_FRAME_HEIGHT),
            CAT_JUMP_FRAMES,
            1,
            None,
            None,
        ));
        assets.running_jump_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(CAT_FRAME_WIDTH, CAT_FRAME_HEIGHT),
            CAT_RUNNING_JUMP_FRAMES,
            1,
            None,
            None,
        ));
        assets.layouts_done = true;
    }

    assets.ready = true;
}

fn ensure_cat_exists(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<CatAssets>,
    mut respawn: ResMut<CatRespawnState>,
    candidates: Res<WorldSeedCandidates>,
    map_root: Res<MapRootEntity>,
    grid: Res<MapGridDimensions>,
    existing: Query<Entity, With<Cat>>,
) {
    if !assets.ready {
        return;
    }
    if !existing.is_empty() {
        respawn.missing_secs = 0.0;
        return;
    }

    respawn.missing_secs += time.delta_secs();
    if respawn.missing_secs < CAT_RESPAWN_DELAY_SECS {
        return;
    }

    let Some(cell) = pick_cat_spawn_cell(&candidates, respawn.last_spawn_cell) else {
        return;
    };
    spawn_cat(&mut commands, map_root.0, &assets, cell, &grid);
    respawn.last_spawn_cell = Some(cell);
    respawn.missing_secs = 0.0;
}

pub(crate) fn spawn_cat(
    commands: &mut Commands,
    map_root: Entity,
    assets: &CatAssets,
    cell: IVec2,
    grid: &MapGridDimensions,
) -> Entity {
    let pos = cell_center_local(cell, grid) + Vec2::new(0.0, CELL_SIZE.y * 0.12);
    let cat = commands
        .spawn((
            Name::new("Stray Cat"),
            Cat,
            Animal,
            AnimalKind::Cat,
            CatBrain {
                state: CatState::Idle,
                clip: CatClip::Idle,
                frame: 0,
                target: pos,
                ground_target: pos,
                food_target: None,
                prey_target: None,
                prey_strike_latched: false,
                food_pickup_latched: false,
                perch_building: None,
                idle_timer: Timer::from_seconds(random_idle_secs(), TimerMode::Once),
                perch_timer: Timer::from_seconds(random_perch_secs(), TimerMode::Once),
                animation_timer: Timer::from_seconds(1.0 / 10.0, TimerMode::Repeating),
                attack_cooldown: Timer::from_seconds(
                    CAT_ATTACK_COOLDOWN_SECS,
                    TimerMode::Repeating,
                ),
                attack_timer: Timer::from_seconds(CAT_ATTACK_ANIM_SECS, TimerMode::Once),
                hurt_timer: Timer::from_seconds(CAT_HURT_ANIM_SECS, TimerMode::Once),
                hunger: 82.0,
                last_hp: CAT_HP,
            },
            Hp::full(CAT_HP),
            DeathDrops { food: 1 },
            RelationClass::Animal,
            Relations::neutral(),
            MoveSpeed::new(CAT_MOVE_SPEED),
            Vision::new(CAT_FOOD_SEARCH_RADIUS, 220.0),
            LookDirection::new(Vec2::X),
            Sprite::from_atlas_image(
                assets.idle_img.clone(),
                TextureAtlas {
                    layout: assets.idle_layout.clone(),
                    index: 0,
                },
            ),
            Transform::from_translation(pos.extend(CAT_BASE_Z)).with_scale(Vec3::splat(
                CELL_SIZE.x / CAT_FRAME_WIDTH as f32 * CAT_WORLD_SCALE,
            )),
        ))
        .id();
    commands.entity(map_root).add_child(cat);
    cat
}

fn update_cat_ai(
    time: Res<Time>,
    candidates: Res<WorldSeedCandidates>,
    grid: Res<MapGridDimensions>,
    buildings: Query<(Entity, &BuildingFootprint), With<Building>>,
    items: Query<(Entity, &Transform, &ItemStack), With<WorldItem>>,
    rats: Query<(Entity, &Transform, &Hp, Option<&RatDeathDay>), With<Rat>>,
    mice: Query<(Entity, &Transform, &Hp, Option<&MouseDeathDay>), With<Mouse>>,
    birds: Query<(Entity, &Transform, &Hp, &BirdBrain, Option<&BirdDeathDay>), With<Bird>>,
    mut cats: Query<(&Transform, &Vision, &Hp, &mut CatBrain), With<Cat>>,
) {
    for (tf, vision, hp, mut brain) in &mut cats {
        let pos = tf.translation.truncate();
        brain.hunger = (brain.hunger - time.delta_secs() * CAT_HUNGER_DECAY_PER_SEC).max(0.0);
        if handle_cat_damage_reaction(&mut brain, hp.current) {
            continue;
        }
        brain.last_hp = hp.current;

        if tick_cat_reaction_state(&mut brain, time.delta(), pos) {
            continue;
        }

        if sync_food_chase(&mut brain, pos, &items)
            || sync_prey_chase(&mut brain, &rats, &mice, &birds)
        {
            continue;
        }

        if matches!(
            brain.state,
            CatState::Wander | CatState::JumpToPerch | CatState::ReturnToGround
        ) {
            continue;
        }

        brain.idle_timer.tick(time.delta());
        if !brain.idle_timer.just_finished() {
            continue;
        }

        if try_start_prey_hunt(&mut brain, pos, vision.radius, &rats, &mice, &birds) {
            continue;
        }

        if try_start_food_chase(&mut brain, pos, vision.radius, &items) {
            continue;
        }

        if try_start_perch(&mut brain, pos, &buildings, &grid) {
            continue;
        }

        start_random_wander_or_idle(&mut brain, pos, &candidates, &grid);
    }
}

fn move_cats(
    time: Res<Time>,
    mut cats: Query<
        (
            &MoveSpeed,
            &mut LookDirection,
            &mut Transform,
            &mut CatBrain,
            &mut Sprite,
        ),
        With<Cat>,
    >,
) {
    for (move_speed, mut look, mut tf, mut brain, mut sprite) in &mut cats {
        brain.attack_cooldown.tick(time.delta());
        let pos = tf.translation.truncate();
        let delta = brain.target - pos;
        let dist = delta.length();
        let wants_move = matches!(
            brain.state,
            CatState::Wander
                | CatState::ChaseFood
                | CatState::JumpToPerch
                | CatState::ReturnToGround
        ) && dist > CAT_MOVE_EPSILON;

        if wants_move {
            let dir = delta.normalize_or_zero();
            let speed = move_speed.units_per_sec
                * if brain.state == CatState::ChaseFood {
                    CAT_RUN_SPEED_MULTIPLIER
                } else {
                    1.0
                };
            let step = speed * time.delta_secs();
            let next = if step >= dist {
                brain.target
            } else {
                pos + dir * step
            };
            tf.translation.x = next.x;
            tf.translation.y = next.y;
            look.value = dir;
            sprite.flip_x = dir.x < 0.0;
        } else if matches!(
            brain.state,
            CatState::Wander | CatState::JumpToPerch | CatState::ReturnToGround
        ) {
            match brain.state {
                CatState::JumpToPerch => {
                    set_cat_pose(&mut brain, CatState::Perched, CatClip::Idle);
                    brain.perch_timer = Timer::from_seconds(random_perch_secs(), TimerMode::Once);
                }
                CatState::Wander | CatState::ReturnToGround => {
                    reset_cat_to_idle(&mut brain, pos);
                }
                _ => {}
            }
        }

        let target_z = if matches!(brain.state, CatState::JumpToPerch | CatState::Perched) {
            CAT_PERCH_Z
        } else {
            CAT_BASE_Z
        };
        tf.translation.z +=
            (target_z - tf.translation.z) * (time.delta_secs() * 5.5).clamp(0.0, 1.0);
    }
}

fn cats_steal_food(
    mut cats: Query<(&Transform, &mut CatBrain, &mut Hp), With<Cat>>,
    mut items: Query<(Entity, &Transform, &mut ItemStack), With<WorldItem>>,
    candidates: Res<WorldSeedCandidates>,
    grid: Res<MapGridDimensions>,
) {
    for (tf, mut brain, mut hp) in &mut cats {
        if brain.state != CatState::ChaseFood {
            continue;
        }
        let Some(target) = brain.food_target else {
            continue;
        };
        let Ok((_, item_tf, mut stack)) = items.get_mut(target) else {
            reset_cat_to_idle(&mut brain, tf.translation.truncate());
            continue;
        };
        if stack.kind != ItemKind::Food || stack.amount == 0 {
            reset_cat_to_idle(&mut brain, tf.translation.truncate());
            continue;
        }
        let steal_dist = tf
            .translation
            .truncate()
            .distance(item_tf.translation.truncate());
        if !range_hysteresis_in_range(
            &mut brain.food_pickup_latched,
            steal_dist,
            CAT_STEAL_RANGE,
            CAT_STEAL_RANGE + CAT_DISTANCE_HYSTERESIS_EXTRA,
        ) {
            continue;
        }

        stack.amount = stack.amount.saturating_sub(1);
        hp.current = (hp.current + 1).min(hp.max);
        brain.hunger = (brain.hunger + CAT_HUNGER_RESTORE_FOOD).min(100.0);
        brain.food_target = None;
        brain.food_pickup_latched = false;
        brain.perch_building = None;
        if let Some(target) = random_ground_target(tf.translation.truncate(), &candidates, &grid) {
            set_cat_pose(&mut brain, CatState::Wander, CatClip::Run);
            brain.target = target;
        } else {
            reset_cat_to_idle(&mut brain, tf.translation.truncate());
        }
    }
}

fn animate_cats(time: Res<Time>, mut cats: Query<(&mut CatBrain, &mut Sprite), With<Cat>>) {
    for (mut brain, mut sprite) in &mut cats {
        brain.animation_timer.tick(time.delta());
        if !brain.animation_timer.just_finished() {
            continue;
        }
        let frames = match brain.clip {
            CatClip::Idle => CAT_IDLE_FRAMES as usize,
            CatClip::Walk => CAT_WALK_FRAMES as usize,
            CatClip::Run => CAT_RUN_FRAMES as usize,
            CatClip::Attack => CAT_ATTACK_FRAMES as usize,
            CatClip::Hurt => CAT_HURT_FRAMES as usize,
            CatClip::Jump => CAT_JUMP_FRAMES as usize,
            CatClip::RunningJump => CAT_RUNNING_JUMP_FRAMES as usize,
        };
        brain.frame = (brain.frame + 1) % frames.max(1);
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = brain.frame;
        }
    }
}

fn sync_cat_sprite_clip(
    assets: Res<CatAssets>,
    mut cats: Query<(&CatBrain, &mut Sprite), (With<Cat>, Changed<CatBrain>)>,
) {
    if !assets.ready {
        return;
    }
    for (brain, mut sprite) in &mut cats {
        let (image, layout) = match brain.clip {
            CatClip::Idle => (assets.idle_img.clone(), assets.idle_layout.clone()),
            CatClip::Walk => (assets.walk_img.clone(), assets.walk_layout.clone()),
            CatClip::Run => (assets.run_img.clone(), assets.run_layout.clone()),
            CatClip::Attack => (assets.attack_img.clone(), assets.attack_layout.clone()),
            CatClip::Hurt => (assets.hurt_img.clone(), assets.hurt_layout.clone()),
            CatClip::Jump => (assets.jump_img.clone(), assets.jump_layout.clone()),
            CatClip::RunningJump => (
                assets.running_jump_img.clone(),
                assets.running_jump_layout.clone(),
            ),
        };
        let frame = brain
            .frame
            .min(cat_clip_frame_count(brain.clip).saturating_sub(1));
        sprite.image = image;
        sprite.texture_atlas = Some(TextureAtlas {
            layout,
            index: frame,
        });
        sprite.custom_size = Some(Vec2::new(CELL_SIZE.x * 1.2, CELL_SIZE.y * 0.96));
    }
}

pub fn issue_feed_cat_order(
    mut commands: Commands,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    hud_block: Res<HudPointerBlock>,
    placement: Res<crate::buildings::ConstructionPlacementState>,
    context_menu: Res<NpcContextMenuState>,
    selected_actor: Res<SelectedActor>,
    local_player: Res<LocalPlayerId>,
    dev_mode: Res<DeveloperMode>,
    hovered_actor: Res<HoveredActor>,
    npcs: Query<&PlayerId, With<Npc>>,
    cats: Query<&Transform, With<Cat>>,
) {
    if !mouse_buttons.just_pressed(MouseButton::Right)
        || hud_block.0
        || placement.selected_kind.is_some()
        || context_menu.open
    {
        return;
    }

    let (Some(npc_entity), Some(cat_entity)) = (selected_actor.0, hovered_actor.0) else {
        return;
    };
    let Ok(owner) = npcs.get(npc_entity) else {
        return;
    };
    if owner.0 != local_player.0 && !dev_mode.0 {
        return;
    }
    let Ok(cat_tf) = cats.get(cat_entity) else {
        return;
    };

    commands.entity(npc_entity).insert((
        NpcFeedCatOrder { target: cat_entity },
        ManualMoveOrder,
        NpcNavTarget {
            position: cat_tf.translation.truncate(),
            goal: NpcMotionGoal::ManualOrder,
        },
    ));
}

pub fn sync_feed_cat_orders(
    mut commands: Commands,
    cats: Query<&Transform, With<Cat>>,
    npcs: Query<(Entity, &NpcFeedCatOrder), With<Npc>>,
) {
    for (entity, order) in &npcs {
        let Ok(cat_tf) = cats.get(order.target) else {
            commands
                .entity(entity)
                .remove::<NpcFeedCatOrder>()
                .remove::<ManualMoveOrder>()
                .remove::<NpcNavTarget>();
            continue;
        };
        commands.entity(entity).insert(NpcNavTarget {
            position: cat_tf.translation.truncate(),
            goal: NpcMotionGoal::ManualOrder,
        });
    }
}

pub fn execute_feed_cat_orders(
    mut commands: Commands,
    mut cat_pet: ResMut<CatPetStatus>,
    mut npcs: Query<
        (
            Entity,
            &Transform,
            &PlayerId,
            &mut Inventory,
            &mut Relations,
            &NpcFeedCatOrder,
        ),
        (With<Npc>, Without<Cat>),
    >,
    mut cats: Query<(&Transform, &mut Hp, &mut Relations), (With<Cat>, Without<Npc>)>,
    mut stockpiles: Query<(&PlayerId, &mut Stockpile), With<Player>>,
) {
    for (npc_entity, npc_tf, owner, mut inventory, mut npc_relations, order) in &mut npcs {
        let Ok((cat_tf, mut cat_hp, mut cat_relations)) = cats.get_mut(order.target) else {
            commands
                .entity(npc_entity)
                .remove::<NpcFeedCatOrder>()
                .remove::<ManualMoveOrder>()
                .remove::<NpcNavTarget>();
            continue;
        };
        if npc_tf
            .translation
            .truncate()
            .distance(cat_tf.translation.truncate())
            > CAT_FEED_RANGE
        {
            continue;
        }

        let mut fed = inventory.remove_item(ItemKind::Food, 1) == 0;
        if !fed
            && let Some((_, mut stockpile)) = stockpiles.iter_mut().find(|(id, _)| **id == *owner)
            && stockpile.food > 0
        {
            stockpile.food -= 1;
            fed = true;
        }
        if !fed {
            commands
                .entity(npc_entity)
                .remove::<NpcFeedCatOrder>()
                .remove::<ManualMoveOrder>();
            continue;
        }

        cat_hp.current = (cat_hp.current + 3).min(cat_hp.max);
        npc_relations.add_score_to_entity(
            order.target,
            CAT_FEED_RELATION_DELTA,
            RelationClass::Animal,
        );
        cat_relations.add_score_to_entity(npc_entity, CAT_FEED_RELATION_DELTA, RelationClass::Npc);
        cat_pet.mark_cat_interaction(owner.0);
        commands
            .entity(npc_entity)
            .remove::<NpcFeedCatOrder>()
            .remove::<ManualMoveOrder>()
            .remove::<NpcNavTarget>();
    }
}

fn random_idle_secs() -> f32 {
    rand::rng().random_range(CAT_IDLE_MIN_SECS..=CAT_IDLE_MAX_SECS)
}

fn random_perch_secs() -> f32 {
    rand::rng().random_range(CAT_PERCH_MIN_SECS..=CAT_PERCH_MAX_SECS)
}

fn reset_cat_to_idle(brain: &mut CatBrain, pos: Vec2) {
    set_cat_pose(brain, CatState::Idle, CatClip::Idle);
    brain.target = pos;
    brain.ground_target = pos;
    brain.food_target = None;
    brain.prey_target = None;
    brain.prey_strike_latched = false;
    brain.food_pickup_latched = false;
    brain.perch_building = None;
    brain.idle_timer = Timer::from_seconds(random_idle_secs(), TimerMode::Once);
    brain.attack_timer = Timer::from_seconds(CAT_ATTACK_ANIM_SECS, TimerMode::Once);
    brain.hurt_timer = Timer::from_seconds(CAT_HURT_ANIM_SECS, TimerMode::Once);
}

fn handle_cat_damage_reaction(brain: &mut CatBrain, current_hp: u32) -> bool {
    if current_hp < brain.last_hp && current_hp > 0 {
        set_cat_pose(brain, CatState::Hurt, CatClip::Hurt);
        brain.hurt_timer = Timer::from_seconds(CAT_HURT_ANIM_SECS, TimerMode::Once);
        brain.last_hp = current_hp;
        return true;
    }
    false
}

fn tick_cat_reaction_state(brain: &mut CatBrain, delta: Duration, pos: Vec2) -> bool {
    if brain.state == CatState::Hurt {
        brain.hurt_timer.tick(delta);
        if brain.hurt_timer.just_finished() {
            resume_cat_activity(brain, pos);
        }
        return true;
    }
    if brain.state == CatState::Attack {
        brain.attack_timer.tick(delta);
        if brain.attack_timer.just_finished() {
            resume_cat_activity(brain, pos);
        }
        return true;
    }
    if brain.state == CatState::Perched {
        brain.perch_timer.tick(delta);
        if brain.perch_timer.just_finished() {
            set_cat_pose(brain, CatState::ReturnToGround, CatClip::Jump);
            brain.target = brain.ground_target;
            brain.perch_building = None;
        }
        return true;
    }
    false
}

fn resume_cat_activity(brain: &mut CatBrain, pos: Vec2) {
    if brain.prey_target.is_some() || brain.food_target.is_some() {
        set_cat_pose(brain, CatState::ChaseFood, CatClip::Run);
        return;
    }
    if matches!(
        brain.state,
        CatState::JumpToPerch | CatState::ReturnToGround
    ) {
        return;
    }
    reset_cat_to_idle(brain, pos);
}

fn set_cat_pose(brain: &mut CatBrain, state: CatState, clip: CatClip) {
    brain.state = state;
    set_cat_clip(brain, clip);
}

fn set_cat_clip(brain: &mut CatBrain, clip: CatClip) {
    if brain.clip != clip {
        brain.clip = clip;
        brain.frame = 0;
    }
}

fn cat_clip_frame_count(clip: CatClip) -> usize {
    match clip {
        CatClip::Idle => CAT_IDLE_FRAMES as usize,
        CatClip::Walk => CAT_WALK_FRAMES as usize,
        CatClip::Run => CAT_RUN_FRAMES as usize,
        CatClip::Attack => CAT_ATTACK_FRAMES as usize,
        CatClip::Hurt => CAT_HURT_FRAMES as usize,
        CatClip::Jump => CAT_JUMP_FRAMES as usize,
        CatClip::RunningJump => CAT_RUNNING_JUMP_FRAMES as usize,
    }
}

fn sync_food_chase(
    brain: &mut CatBrain,
    pos: Vec2,
    items: &Query<(Entity, &Transform, &ItemStack), With<WorldItem>>,
) -> bool {
    if brain.state != CatState::ChaseFood {
        return false;
    }
    if let Some(target) = brain.food_target
        && let Ok((_, item_tf, stack)) = items.get(target)
        && stack.kind == ItemKind::Food
        && stack.amount > 0
    {
        brain.target = item_tf.translation.truncate();
        set_cat_clip(brain, CatClip::Run);
        return true;
    }
    // Нет предмета еды на земле — но может быть охота на добычу (`prey_target`).
    if brain.food_target.is_none() {
        return false;
    }
    reset_cat_to_idle(brain, pos);
    false
}

fn sync_prey_chase(
    brain: &mut CatBrain,
    rats: &Query<(Entity, &Transform, &Hp, Option<&RatDeathDay>), With<Rat>>,
    mice: &Query<(Entity, &Transform, &Hp, Option<&MouseDeathDay>), With<Mouse>>,
    birds: &Query<(Entity, &Transform, &Hp, &BirdBrain, Option<&BirdDeathDay>), With<Bird>>,
) -> bool {
    if brain.state == CatState::ChaseFood && brain.food_target.is_some() {
        brain.prey_target = None;
        brain.prey_strike_latched = false;
        return false;
    }
    let Some(target) = brain.prey_target else {
        return false;
    };
    let Some(prey_pos) = live_prey_position(target, rats, mice, birds) else {
        brain.prey_target = None;
        brain.prey_strike_latched = false;
        return false;
    };
    set_cat_pose(brain, CatState::ChaseFood, CatClip::Run);
    brain.target = prey_pos;
    true
}

fn try_start_prey_hunt(
    brain: &mut CatBrain,
    pos: Vec2,
    radius: f32,
    rats: &Query<(Entity, &Transform, &Hp, Option<&RatDeathDay>), With<Rat>>,
    mice: &Query<(Entity, &Transform, &Hp, Option<&MouseDeathDay>), With<Mouse>>,
    birds: &Query<(Entity, &Transform, &Hp, &BirdBrain, Option<&BirdDeathDay>), With<Bird>>,
) -> bool {
    if brain.hunger > CAT_HUNGER_HUNT_THRESHOLD {
        return false;
    }
    let Some((prey_entity, prey_pos)) = nearest_live_prey(pos, radius, rats, mice, birds) else {
        return false;
    };
    set_cat_pose(brain, CatState::ChaseFood, CatClip::Run);
    brain.prey_target = Some(prey_entity);
    brain.prey_strike_latched = false;
    brain.food_target = None;
    brain.food_pickup_latched = false;
    brain.target = prey_pos;
    true
}

fn try_start_food_chase(
    brain: &mut CatBrain,
    pos: Vec2,
    radius: f32,
    items: &Query<(Entity, &Transform, &ItemStack), With<WorldItem>>,
) -> bool {
    let Some((food_entity, food_pos)) = nearest_meat_item(pos, radius, items) else {
        return false;
    };
    set_cat_pose(brain, CatState::ChaseFood, CatClip::Run);
    brain.food_target = Some(food_entity);
    brain.food_pickup_latched = false;
    brain.prey_target = None;
    brain.prey_strike_latched = false;
    brain.target = food_pos;
    true
}

fn try_start_perch(
    brain: &mut CatBrain,
    pos: Vec2,
    buildings: &Query<(Entity, &BuildingFootprint), With<Building>>,
    grid: &MapGridDimensions,
) -> bool {
    if rand::rng().random::<f32>() >= 0.34 {
        return false;
    }
    let Some((building_entity, perch_pos, ground_target)) = nearby_perch(pos, buildings, grid) else {
        return false;
    };
    set_cat_pose(brain, CatState::JumpToPerch, CatClip::RunningJump);
    brain.target = perch_pos;
    brain.ground_target = ground_target;
    brain.perch_building = Some(building_entity);
    true
}

fn start_random_wander_or_idle(
    brain: &mut CatBrain,
    pos: Vec2,
    candidates: &WorldSeedCandidates,
    grid: &MapGridDimensions,
) {
    if let Some(target) = random_ground_target(pos, candidates, grid) {
        set_cat_pose(brain, CatState::Wander, CatClip::Walk);
        brain.target = target;
    } else {
        reset_cat_to_idle(brain, pos);
    }
}

fn pick_cat_spawn_cell(
    candidates: &WorldSeedCandidates,
    last_spawn: Option<IVec2>,
) -> Option<IVec2> {
    let cells = &candidates.sheep_cells;
    if cells.is_empty() {
        return None;
    }
    let mut rng = rand::rng();
    if let Some(last) = last_spawn {
        let mut far_cells = cells
            .iter()
            .copied()
            .filter(|cell| cell.distance_squared(last) >= 144)
            .collect::<Vec<_>>();
        if !far_cells.is_empty() {
            return Some(far_cells.swap_remove(rng.random_range(0..far_cells.len())));
        }
    }
    Some(cells[rng.random_range(0..cells.len())])
}

fn random_ground_target(
    origin: Vec2,
    candidates: &WorldSeedCandidates,
    grid: &MapGridDimensions,
) -> Option<Vec2> {
    let origin_cell = world_pos_to_cell(origin, grid)?;
    let mut options = candidates
        .sheep_cells
        .iter()
        .copied()
        .filter(|cell| {
            let dist_sq = cell.distance_squared(origin_cell);
            (4..=64).contains(&dist_sq)
        })
        .collect::<Vec<_>>();
    if options.is_empty() {
        return None;
    }
    let mut rng = rand::rng();
    let cell = options.swap_remove(rng.random_range(0..options.len()));
    Some(cell_center_local(cell, grid) + Vec2::new(0.0, CELL_SIZE.y * 0.12))
}

fn nearest_meat_item(
    origin: Vec2,
    radius: f32,
    items: &Query<(Entity, &Transform, &ItemStack), With<WorldItem>>,
) -> Option<(Entity, Vec2)> {
    let mut best = None;
    let mut best_dist_sq = radius * radius;
    for (entity, tf, stack) in items {
        if stack.kind != ItemKind::Food || stack.amount == 0 {
            continue;
        }
        let pos = tf.translation.truncate();
        let dist_sq = origin.distance_squared(pos);
        if dist_sq <= best_dist_sq {
            best_dist_sq = dist_sq;
            best = Some((entity, pos));
        }
    }
    best
}

fn nearby_perch(
    origin: Vec2,
    buildings: &Query<(Entity, &BuildingFootprint), With<Building>>,
    grid: &MapGridDimensions,
) -> Option<(Entity, Vec2, Vec2)> {
    let mut best = None;
    let mut best_dist_sq = CAT_BUILDING_PERCH_RADIUS * CAT_BUILDING_PERCH_RADIUS;
    for (entity, footprint) in buildings {
        let center = footprint.center_world(grid);
        let dist_sq = origin.distance_squared(center);
        if dist_sq > best_dist_sq {
            continue;
        }
        best_dist_sq = dist_sq;
        let perch_y = center.y + CELL_SIZE.y * (0.35 + footprint.size.y as f32 * 0.18);
        let perch = Vec2::new(center.x, perch_y);
        let ground = Vec2::new(center.x, center.y + CELL_SIZE.y * 0.1);
        best = Some((entity, perch, ground));
    }
    best
}
