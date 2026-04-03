use bevy::prelude::*;
use game_types::{DeathDrops, Hp, LookDirection, MoveSpeed, RelationClass, Relations, Vision};
use rand::Rng;

use crate::{
    animals::{Animal, AnimalKind},
    asset_loading::{AppState, in_playing_state},
    cats::Cat,
    map::{CELL_SIZE, MapRootEntity},
    npcs::Npc,
    time_of_day::GameClock,
    trees::Tree,
};

const BIRD_FRAME_PX: u32 = 32;
const BIRD_IDLE_FRAMES: u32 = 4;
const BIRD_WALK_FRAMES: u32 = 6;
const BIRD_HURT_FRAMES: u32 = 2;
const BIRD_DEAD_FRAMES: u32 = 4;
const BIRD_WORLD_SCALE: f32 = 0.74;
const BIRD_GROUND_Z: f32 = 1.08;
const BIRD_PERCH_Z: f32 = 2.92;
const BIRD_GROUND_IDLE_MIN_SECS: f32 = 0.7;
const BIRD_GROUND_IDLE_MAX_SECS: f32 = 1.8;
const BIRD_TREE_IDLE_MIN_SECS: f32 = 2.4;
const BIRD_TREE_IDLE_MAX_SECS: f32 = 5.2;
const BIRD_GROUND_VISIT_MIN_SECS: f32 = 1.8;
const BIRD_GROUND_VISIT_MAX_SECS: f32 = 4.0;
const BIRD_GROUND_VISIT_CHANCE: f32 = 0.24;
const BIRD_WANDER_RADIUS: f32 = CELL_SIZE.x * 1.8;
const BIRD_MOVE_EPSILON: f32 = 4.0;
const BIRD_FLEE_RANGE: f32 = CELL_SIZE.x * 3.1;
const BIRD_RESPAWN_DELAY_SECS: f32 = 1.2;
const BIRD_HURT_SECS: f32 = 0.34;
const BIRD_HP: u32 = 3;
const BIRD_SPEED: f32 = 44.0;
const BIRD_FOOD_DROPS: u32 = 1;

pub struct BirdPlugin;

impl Plugin for BirdPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BirdAssets>()
            .init_resource::<BirdColonyState>()
            .add_systems(
                Update,
                (prepare_bird_assets, maintain_bird_colony)
                    .chain()
                    .run_if(in_playing_state),
            )
            .add_systems(
                Update,
                (
                    update_birds,
                    move_birds,
                    sync_bird_flight_shadows,
                    animate_birds,
                    sync_bird_sprite_clip,
                )
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

#[derive(Component)]
pub struct Bird;

/// Дочерний спрайт тени на земле, виден только в полёте (`!on_ground`).
#[derive(Component)]
struct BirdFlightShadow;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum BirdClip {
    Idle,
    Walk,
    Hurt,
    Dead,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum BirdState {
    Idle,
    Walk,
    Hurt,
    Dead,
}

#[derive(Component, Clone, Debug)]
pub struct BirdBrain {
    pub state: BirdState,
    pub clip: BirdClip,
    pub frame: usize,
    pub home_tree: Option<Entity>,
    pub perch_pos: Vec2,
    pub ground_anchor: Vec2,
    pub target: Vec2,
    pub on_ground: bool,
    pub idle_timer: Timer,
    pub ground_timer: Timer,
    pub hurt_timer: Timer,
    pub anim_timer: Timer,
    pub last_hp: u32,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct BirdDeathDay {
    pub day: u32,
}

#[derive(Resource, Default)]
struct BirdAssets {
    idle_img: Handle<Image>,
    walk_img: Handle<Image>,
    hurt_img: Handle<Image>,
    dead_img: Handle<Image>,
    idle_layout: Handle<TextureAtlasLayout>,
    walk_layout: Handle<TextureAtlasLayout>,
    hurt_layout: Handle<TextureAtlasLayout>,
    dead_layout: Handle<TextureAtlasLayout>,
    started_load: bool,
    layouts_done: bool,
    ready: bool,
}

#[derive(Resource)]
struct BirdColonyState {
    desired_count: usize,
    respawn_timer: Timer,
}

impl Default for BirdColonyState {
    fn default() -> Self {
        Self {
            desired_count: rand::rng().random_range(5..=9),
            respawn_timer: Timer::from_seconds(BIRD_RESPAWN_DELAY_SECS, TimerMode::Repeating),
        }
    }
}

fn prepare_bird_assets(
    mut assets: ResMut<BirdAssets>,
    asset_server: Res<AssetServer>,
    images: Res<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    if assets.ready {
        return;
    }
    if !assets.started_load {
        assets.idle_img = asset_server.load("bird/Bird_Idle.png");
        assets.walk_img = asset_server.load("bird/Bird_Walk.png");
        assets.hurt_img = asset_server.load("bird/Bird_Hurt.png");
        assets.dead_img = asset_server.load("bird/Bird_Death.png");
        assets.started_load = true;
    }
    let loaded = images.get(&assets.idle_img).is_some()
        && images.get(&assets.walk_img).is_some()
        && images.get(&assets.hurt_img).is_some()
        && images.get(&assets.dead_img).is_some();
    if !loaded {
        return;
    }
    if !assets.layouts_done {
        assets.idle_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(BIRD_FRAME_PX),
            BIRD_IDLE_FRAMES,
            1,
            None,
            None,
        ));
        assets.walk_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(BIRD_FRAME_PX),
            BIRD_WALK_FRAMES,
            1,
            None,
            None,
        ));
        assets.hurt_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(BIRD_FRAME_PX),
            BIRD_HURT_FRAMES,
            1,
            None,
            None,
        ));
        assets.dead_layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(BIRD_FRAME_PX),
            BIRD_DEAD_FRAMES,
            1,
            None,
            None,
        ));
        assets.layouts_done = true;
    }
    assets.ready = true;
}

fn maintain_bird_colony(
    mut commands: Commands,
    time: Res<Time>,
    clock: Res<GameClock>,
    assets: Res<BirdAssets>,
    map_root: Res<MapRootEntity>,
    mut colony: ResMut<BirdColonyState>,
    trees: Query<(Entity, &Transform), (With<Tree>, Without<Bird>)>,
    birds: Query<(Entity, &BirdBrain, Option<&BirdDeathDay>), With<Bird>>,
) {
    if !assets.ready {
        return;
    }

    for (entity, _, death_day) in &birds {
        if let Some(death_day) = death_day
            && clock.day > death_day.day
        {
            commands.entity(entity).despawn();
        }
    }

    let live_count = birds
        .iter()
        .filter(|(_, brain, death_day)| brain.state != BirdState::Dead && death_day.is_none())
        .count();
    if live_count >= colony.desired_count {
        colony.respawn_timer.reset();
        return;
    }

    colony.respawn_timer.tick(time.delta());
    if !colony.respawn_timer.just_finished() {
        return;
    }

    let Some((tree_entity, perch_pos, ground_anchor)) = choose_bird_home(&trees) else {
        return;
    };
    for _ in 0..colony.desired_count.saturating_sub(live_count) {
        spawn_bird(
            &mut commands,
            map_root.0,
            &assets,
            tree_entity,
            perch_pos,
            ground_anchor,
        );
    }
}

fn update_birds(
    time: Res<Time>,
    clock: Res<GameClock>,
    trees: Query<(Entity, &Transform), (With<Tree>, Without<Bird>)>,
    cats: Query<&Transform, (With<Cat>, Without<Bird>)>,
    npcs: Query<&Transform, (With<Npc>, Without<Bird>)>,
    mut birds: Query<
        (&mut Transform, &Hp, &mut BirdBrain, Option<&BirdDeathDay>),
        (With<Bird>, Without<Tree>, Without<Cat>, Without<Npc>),
    >,
) {
    for (mut tf, hp, mut brain, death_day) in &mut birds {
        if hp.current == 0 || death_day.is_some() || brain.state == BirdState::Dead {
            brain.state = BirdState::Dead;
            brain.clip = BirdClip::Dead;
            brain.on_ground = true;
            brain.target = brain.ground_anchor;
            tf.translation.z +=
                (BIRD_GROUND_Z - tf.translation.z) * (time.delta_secs() * 6.0).clamp(0.0, 1.0);
            tf.translation.y += (brain.ground_anchor.y - tf.translation.y)
                * (time.delta_secs() * 5.0).clamp(0.0, 1.0);
            continue;
        }

        if hp.current < brain.last_hp {
            brain.state = BirdState::Hurt;
            brain.clip = BirdClip::Hurt;
            brain.hurt_timer = Timer::from_seconds(BIRD_HURT_SECS, TimerMode::Once);
            brain.on_ground = true;
            brain.target = brain.ground_anchor;
            brain.last_hp = hp.current;
            continue;
        }
        brain.last_hp = hp.current;

        refresh_bird_home(&mut brain, &trees);

        if brain.state == BirdState::Hurt {
            brain.hurt_timer.tick(time.delta());
            if brain.hurt_timer.just_finished() {
                brain.state = BirdState::Idle;
                brain.clip = BirdClip::Idle;
                brain.idle_timer = Timer::from_seconds(random_tree_idle_secs(), TimerMode::Once);
            }
            continue;
        }

        if brain.on_ground {
            if bird_should_flee(tf.translation.truncate(), &cats, &npcs) {
                brain.on_ground = false;
                brain.state = BirdState::Walk;
                brain.clip = BirdClip::Walk;
                brain.target = brain.perch_pos;
                continue;
            }
            brain.ground_timer.tick(time.delta());
            if brain.ground_timer.just_finished() {
                brain.on_ground = false;
                brain.state = BirdState::Walk;
                brain.clip = BirdClip::Walk;
                brain.target = brain.perch_pos;
                continue;
            }
        }

        if brain.state == BirdState::Walk {
            continue;
        }

        brain.idle_timer.tick(time.delta());
        if !brain.idle_timer.just_finished() {
            continue;
        }

        if !brain.on_ground && rand::rng().random::<f32>() < BIRD_GROUND_VISIT_CHANCE {
            brain.on_ground = true;
            brain.state = BirdState::Walk;
            brain.clip = BirdClip::Walk;
            brain.target = random_ground_target(brain.ground_anchor);
            brain.ground_timer = Timer::from_seconds(random_ground_visit_secs(), TimerMode::Once);
            continue;
        }

        if brain.on_ground {
            brain.state = BirdState::Walk;
            brain.clip = BirdClip::Walk;
            brain.target = random_ground_target(brain.ground_anchor);
        } else {
            brain.idle_timer = Timer::from_seconds(random_tree_idle_secs(), TimerMode::Once);
        }

        let _ = clock.day;
    }
}

fn sync_bird_flight_shadows(
    birds: Query<(&Transform, &BirdBrain), (With<Bird>, Without<BirdFlightShadow>)>,
    mut shadows: Query<
        (&ChildOf, &mut Transform, &mut Visibility),
        (With<BirdFlightShadow>, Without<Bird>),
    >,
) {
    const SHADOW_XY: Vec2 = Vec2::new(3.0, -5.0);
    let ground_z = BIRD_GROUND_Z - 0.05;

    for (child_of, mut stf, mut vis) in &mut shadows {
        let Ok((bird_tf, brain)) = birds.get(child_of.parent()) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let flying =
            !brain.on_ground && brain.state != BirdState::Dead && brain.clip != BirdClip::Dead;
        if flying {
            *vis = Visibility::Inherited;
            stf.translation.x = SHADOW_XY.x;
            stf.translation.y = SHADOW_XY.y;
            // Чтобы тень лежала на слое земли при любом Z птицы в полёте.
            stf.translation.z = ground_z - bird_tf.translation.z;
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

fn move_birds(
    time: Res<Time>,
    mut birds: Query<
        (
            &MoveSpeed,
            &mut LookDirection,
            &mut Transform,
            &mut BirdBrain,
        ),
        With<Bird>,
    >,
) {
    for (speed, mut look, mut tf, mut brain) in &mut birds {
        if brain.state != BirdState::Walk {
            continue;
        }
        let pos = tf.translation.truncate();
        let delta = brain.target - pos;
        let dist = delta.length();
        if dist <= BIRD_MOVE_EPSILON {
            brain.state = BirdState::Idle;
            brain.clip = BirdClip::Idle;
            brain.idle_timer = Timer::from_seconds(
                if brain.on_ground {
                    random_ground_idle_secs()
                } else {
                    random_tree_idle_secs()
                },
                TimerMode::Once,
            );
            continue;
        }
        let dir = delta.normalize_or_zero();
        let step = speed.units_per_sec * time.delta_secs();
        let next = if step >= dist {
            brain.target
        } else {
            pos + dir * step
        };
        tf.translation.x = next.x;
        tf.translation.y = next.y;
        tf.translation.z += (if brain.on_ground {
            BIRD_GROUND_Z
        } else {
            BIRD_PERCH_Z
        } - tf.translation.z)
            * (time.delta_secs() * 7.0).clamp(0.0, 1.0);
        look.value = dir;
    }
}

fn animate_birds(
    time: Res<Time>,
    clock: Res<GameClock>,
    mut commands: Commands,
    mut birds: Query<
        (
            Entity,
            &mut BirdBrain,
            &mut Sprite,
            &Hp,
            Option<&BirdDeathDay>,
        ),
        With<Bird>,
    >,
) {
    for (entity, mut brain, mut sprite, hp, death_day) in &mut birds {
        if hp.current == 0 && death_day.is_none() {
            brain.state = BirdState::Dead;
            brain.clip = BirdClip::Dead;
            brain.on_ground = true;
            commands
                .entity(entity)
                .insert(BirdDeathDay { day: clock.day });
        }

        brain.anim_timer.tick(time.delta());
        if !brain.anim_timer.just_finished() {
            continue;
        }
        let frames = match brain.clip {
            BirdClip::Idle => BIRD_IDLE_FRAMES as usize,
            BirdClip::Walk => BIRD_WALK_FRAMES as usize,
            BirdClip::Hurt => BIRD_HURT_FRAMES as usize,
            BirdClip::Dead => BIRD_DEAD_FRAMES as usize,
        };
        brain.frame = if matches!(brain.clip, BirdClip::Dead) {
            (brain.frame + 1).min(frames.saturating_sub(1))
        } else {
            (brain.frame + 1) % frames.max(1)
        };
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = brain.frame;
        }
    }
}

fn sync_bird_sprite_clip(
    assets: Res<BirdAssets>,
    mut birds: Query<(&BirdBrain, &mut Sprite), (With<Bird>, Changed<BirdBrain>)>,
) {
    if !assets.ready {
        return;
    }
    for (brain, mut sprite) in &mut birds {
        let (image, layout) = match brain.clip {
            BirdClip::Idle => (assets.idle_img.clone(), assets.idle_layout.clone()),
            BirdClip::Walk => (assets.walk_img.clone(), assets.walk_layout.clone()),
            BirdClip::Hurt => (assets.hurt_img.clone(), assets.hurt_layout.clone()),
            BirdClip::Dead => (assets.dead_img.clone(), assets.dead_layout.clone()),
        };
        sprite.image = image;
        sprite.texture_atlas = Some(TextureAtlas {
            layout,
            index: brain.frame,
        });
        sprite.custom_size = Some(Vec2::splat(CELL_SIZE.x * 0.58));
    }
}

fn spawn_bird(
    commands: &mut Commands,
    map_root: Entity,
    assets: &BirdAssets,
    tree_entity: Entity,
    perch_pos: Vec2,
    ground_anchor: Vec2,
) {
    let bird = commands
        .spawn((
            Name::new("Tree Bird"),
            Bird,
            Animal,
            AnimalKind::Bird,
            BirdBrain {
                state: BirdState::Idle,
                clip: BirdClip::Idle,
                frame: 0,
                home_tree: Some(tree_entity),
                perch_pos,
                ground_anchor,
                target: perch_pos,
                on_ground: false,
                idle_timer: Timer::from_seconds(random_tree_idle_secs(), TimerMode::Once),
                ground_timer: Timer::from_seconds(random_ground_visit_secs(), TimerMode::Once),
                hurt_timer: Timer::from_seconds(BIRD_HURT_SECS, TimerMode::Once),
                anim_timer: Timer::from_seconds(1.0 / 8.0, TimerMode::Repeating),
                last_hp: BIRD_HP,
            },
            Hp::full(BIRD_HP),
            DeathDrops {
                food: BIRD_FOOD_DROPS,
            },
            RelationClass::Animal,
            Relations::neutral(),
            MoveSpeed::new(BIRD_SPEED),
            Vision::new(CELL_SIZE.x * 5.0, 260.0),
            LookDirection::new(Vec2::X),
            Sprite::from_atlas_image(
                assets.idle_img.clone(),
                TextureAtlas {
                    layout: assets.idle_layout.clone(),
                    index: 0,
                },
            ),
            Transform::from_translation(perch_pos.extend(BIRD_PERCH_Z)).with_scale(Vec3::splat(
                CELL_SIZE.x / BIRD_FRAME_PX as f32 * BIRD_WORLD_SCALE,
            )),
        ))
        .with_children(|parent| {
            parent.spawn((
                Name::new("BirdFlightShadow"),
                BirdFlightShadow,
                Sprite {
                    color: Color::srgba(0.06, 0.08, 0.12, 0.48),
                    custom_size: Some(Vec2::new(
                        CELL_SIZE.x * 0.44,
                        CELL_SIZE.y * 0.28,
                    )),
                    ..default()
                },
                Transform::from_translation(Vec3::new(3.0, -5.0, 0.0)),
                Visibility::Hidden,
            ));
        })
        .id();
    commands.entity(map_root).add_child(bird);
}

fn choose_bird_home(
    trees: &Query<(Entity, &Transform), (With<Tree>, Without<Bird>)>,
) -> Option<(Entity, Vec2, Vec2)> {
    let mut options = trees
        .iter()
        .map(|(entity, tf)| {
            let perch = tf.translation.truncate() + Vec2::new(0.0, CELL_SIZE.y * 0.55);
            let ground = tf.translation.truncate() + Vec2::new(0.0, -CELL_SIZE.y * 0.22);
            (entity, perch, ground)
        })
        .collect::<Vec<_>>();
    if options.is_empty() {
        return None;
    }
    Some(options.swap_remove(rand::rng().random_range(0..options.len())))
}

fn refresh_bird_home(
    brain: &mut BirdBrain,
    trees: &Query<(Entity, &Transform), (With<Tree>, Without<Bird>)>,
) {
    if let Some(home_tree) = brain.home_tree
        && let Ok((_, tf)) = trees.get(home_tree)
    {
        brain.perch_pos = tf.translation.truncate() + Vec2::new(0.0, CELL_SIZE.y * 0.55);
        brain.ground_anchor = tf.translation.truncate() + Vec2::new(0.0, -CELL_SIZE.y * 0.22);
        return;
    }
    if let Some((tree_entity, perch, ground)) = choose_bird_home(trees) {
        brain.home_tree = Some(tree_entity);
        brain.perch_pos = perch;
        brain.ground_anchor = ground;
    }
}

fn random_tree_idle_secs() -> f32 {
    rand::rng().random_range(BIRD_TREE_IDLE_MIN_SECS..=BIRD_TREE_IDLE_MAX_SECS)
}

fn random_ground_idle_secs() -> f32 {
    rand::rng().random_range(BIRD_GROUND_IDLE_MIN_SECS..=BIRD_GROUND_IDLE_MAX_SECS)
}

fn random_ground_visit_secs() -> f32 {
    rand::rng().random_range(BIRD_GROUND_VISIT_MIN_SECS..=BIRD_GROUND_VISIT_MAX_SECS)
}

fn random_ground_target(anchor: Vec2) -> Vec2 {
    anchor
        + Vec2::new(
            rand::rng().random_range(-BIRD_WANDER_RADIUS..=BIRD_WANDER_RADIUS),
            rand::rng().random_range(-BIRD_WANDER_RADIUS * 0.65..=BIRD_WANDER_RADIUS * 0.65),
        )
}

fn bird_should_flee(
    bird_pos: Vec2,
    cats: &Query<&Transform, (With<Cat>, Without<Bird>)>,
    npcs: &Query<&Transform, (With<Npc>, Without<Bird>)>,
) -> bool {
    let flee_dist_sq = BIRD_FLEE_RANGE * BIRD_FLEE_RANGE;
    cats.iter()
        .any(|tf| bird_pos.distance_squared(tf.translation.truncate()) <= flee_dist_sq)
        || npcs
            .iter()
            .any(|tf| bird_pos.distance_squared(tf.translation.truncate()) <= flee_dist_sq)
}
