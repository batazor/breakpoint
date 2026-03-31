//! Общий пайплайн урона и смерти для сущностей с `Hp`.

use bevy::prelude::*;
use game_types::{DeathDrops, Hp, LookDirection, RelationClass, Relations, TamedBy, Vision};
use rand::Rng;
use sheep::{MoverOccupancy, Sheep, SheepBehavior, SheepBrain, SheepGridCell, SheepRam};
use std::collections::HashMap;

use crate::animals::{Animal, AnimalKind};
use crate::ducks::{Duck, DuckPeck};
use crate::buildings::{Building, BuildingBurning, BuildingUpgrade, StationedAt, TowerWatchpost};
use crate::inventory::{EquippedTool, Inventory, ItemKind, spawn_world_item};
use crate::map::{CELL_SIZE, MapRootEntity, TileKind, TileMap, YSort, world_pos_to_cell};
use crate::npcs::{
    MapCell, Npc, NpcAnimation, NpcAnimationState, NpcKind, NpcMeleeAttack, NpcMeleeFx,
    NpcFireArrowSkill, NpcMeleeFxVariant, NpcRangedAttack, NpcShootFx, NpcSkills, Sleep,
    NPC_ARCHER_LOW_AMMO_THRESHOLD,
};
use crate::resources::{
    FactionDiplomacy, FactionDiplomacyStatus, FactionPower, Player, PlayerId, effective_ai_status_between,
};
use crate::time_of_day::GameClock;
use crate::vision::can_see_point;

#[derive(Message, Clone, Copy, Debug)]
pub struct DamageEvent {
    pub source: Option<Entity>,
    pub target: Entity,
    pub amount: u32,
}

#[derive(Component, Debug)]
pub struct DamageFlash {
    pub timer: Timer,
    pub base_color: Color,
}

const DAMAGE_FLASH_SECS: f32 = 0.18;
const TOWER_ARCHER_DAMAGE_BONUS: u32 = 2;
const ARROW_PROJECTILE_WIDTH: f32 = 18.0;
const ARROW_PROJECTILE_BASE_Z: f32 = 1.92;
const ARROW_PROJECTILE_SPEED: f32 = CELL_SIZE.x * 11.0;
const ARROW_PROJECTILE_MIN_SECS: f32 = 0.16;
const ARROW_PROJECTILE_MAX_SECS: f32 = 0.42;
const ARROW_PROJECTILE_ARC_HEIGHT_MIN: f32 = 12.0;
const ARROW_PROJECTILE_ARC_HEIGHT_MAX: f32 = 34.0;
const IMPACT_FX_SECS: f32 = 0.16;
const IMPACT_FX_SIZE: f32 = 12.0;
const IMPACT_FX_BASE_Z: f32 = 1.94;
const WATER_SPLASH_FRAME_PX: u32 = 192;
const WATER_SPLASH_FRAMES: usize = 9;
const WATER_SPLASH_FX_SECS: f32 = 0.34;
const WATER_SPLASH_FX_SIZE: f32 = CELL_SIZE.x * 1.5;
const FIRE_01_FRAME_PX: u32 = 64;
const FIRE_01_FRAMES: usize = 8;
const FIRE_02_FRAME_PX: u32 = 64;
const FIRE_02_FRAMES: usize = 10;
const FIRE_03_FRAME_PX: u32 = 64;
const FIRE_03_FRAMES: usize = 12;
const FIRE_IMPACT_FX_SECS: f32 = 0.42;
const FIRE_IMPACT_FX_SIZE: f32 = CELL_SIZE.x * 1.35;
const GROUNDED_ARROW_SECS_MIN: f32 = 1.0;
const GROUNDED_ARROW_SECS_MAX: f32 = 2.0;
const GROUNDED_ARROW_BASE_Z: f32 = 1.91;
const GROUND_IMPACT_SPREAD: f32 = CELL_SIZE.x * 0.32;
const ARROW_HIT_RADIUS: f32 = CELL_SIZE.x * 0.42;
const LANCER_ATTACK_INCOMING_DAMAGE_MULTIPLIER: f32 = 1.25;
const LANCER_DEFEND_INCOMING_DAMAGE_MULTIPLIER: f32 = 0.65;

#[derive(Resource, Clone)]
pub struct CombatAssets {
    pub arrow: Handle<Image>,
    pub water_splash: Handle<Image>,
    pub water_splash_layout: Handle<TextureAtlasLayout>,
    pub fire_01: Handle<Image>,
    pub fire_01_layout: Handle<TextureAtlasLayout>,
    pub fire_02: Handle<Image>,
    pub fire_02_layout: Handle<TextureAtlasLayout>,
    pub fire_03: Handle<Image>,
    pub fire_03_layout: Handle<TextureAtlasLayout>,
}

#[derive(Resource, Default)]
pub struct ProjectileVelocityCache {
    pub positions: HashMap<Entity, Vec2>,
    pub velocities: HashMap<Entity, Vec2>,
}

#[derive(Component, Debug)]
pub struct ArrowProjectile {
    pub source: Option<Entity>,
    pub target: Entity,
    pub damage: u32,
    pub start: Vec3,
    pub end: Vec3,
    pub fallback_end: Vec3,
    pub arc_height: f32,
    pub kind: ArrowProjectileKind,
    pub timer: Timer,
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrowProjectileKind {
    Normal,
    Fire,
}

#[derive(Component, Debug)]
pub struct ImpactFx {
    pub timer: Timer,
    pub kind: ImpactFxKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImpactFxKind {
    Ground,
    Water,
    Fire(FireImpactVariant),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FireImpactVariant {
    Fire01,
    Fire02,
    Fire03,
}

#[derive(Component, Debug)]
pub struct GroundedArrow {
    pub timer: Timer,
}

pub fn setup_combat_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    commands.insert_resource(CombatAssets {
        arrow: asset_server.load("loot/Arrow.png"),
        water_splash: asset_server.load("fx_water_splash.png"),
        water_splash_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(WATER_SPLASH_FRAME_PX),
            WATER_SPLASH_FRAMES as u32,
            1,
            None,
            None,
        )),
        fire_01: asset_server.load("fx_fire_01.png"),
        fire_01_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FIRE_01_FRAME_PX),
            FIRE_01_FRAMES as u32,
            1,
            None,
            None,
        )),
        fire_02: asset_server.load("fx_fire_02.png"),
        fire_02_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FIRE_02_FRAME_PX),
            FIRE_02_FRAMES as u32,
            1,
            None,
            None,
        )),
        fire_03: asset_server.load("fx_fire_03.png"),
        fire_03_layout: atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(FIRE_03_FRAME_PX),
            FIRE_03_FRAMES as u32,
            1,
            None,
            None,
        )),
    });
}

pub fn update_projectile_velocity_cache(
    time: Res<Time>,
    mut cache: ResMut<ProjectileVelocityCache>,
    tracked: Query<(Entity, &Transform), Or<(With<Npc>, With<Animal>)>>,
) {
    let dt = time.delta_secs().max(f32::EPSILON);
    let mut next_positions = HashMap::with_capacity(tracked.iter().len());
    let mut next_velocities = HashMap::with_capacity(tracked.iter().len());

    for (entity, tf) in &tracked {
        let current = tf.translation.truncate();
        let velocity = cache
            .positions
            .get(&entity)
            .map(|previous| (current - *previous) / dt)
            .unwrap_or(Vec2::ZERO);
        next_positions.insert(entity, current);
        next_velocities.insert(entity, velocity);
    }

    cache.positions = next_positions;
    cache.velocities = next_velocities;
}

pub fn animate_arrow_projectiles(
    mut commands: Commands,
    time: Res<Time>,
    tilemap: Res<TileMap>,
    combat_assets: Res<CombatAssets>,
    mut damage: MessageWriter<DamageEvent>,
    mut arrows: Query<(Entity, &mut ArrowProjectile, &mut Transform)>,
    target_state: Query<(&Transform, &Hp), Without<ArrowProjectile>>,
    buildings_q: Query<(), With<Building>>,
) {
    for (entity, mut arrow, mut tf) in &mut arrows {
        arrow.timer.tick(time.delta());
        let duration = arrow.timer.duration().as_secs_f32().max(f32::EPSILON);
        let t = (arrow.timer.elapsed_secs() / duration).clamp(0.0, 1.0);
        let pos = arrow.start.lerp(arrow.end, t);
        let arc = (1.0 - (2.0 * t - 1.0).powi(2)).max(0.0) * arrow.arc_height;
        tf.translation = Vec3::new(pos.x, pos.y + arc, pos.z + arc * 0.002);

        let velocity = arrow.end.truncate() - arrow.start.truncate();
        if velocity.length_squared() > 0.0001 {
            let angle = velocity.y.atan2(velocity.x);
            tf.rotation = Quat::from_rotation_z(angle);
        }

        if arrow.timer.is_finished() {
            let impact_result = target_state
                .get(arrow.target)
                .ok()
                .and_then(|(target_tf, hp)| {
                    if hp.current == 0 {
                        return None;
                    }
                    let target_pos = target_tf.translation + Vec3::new(0.0, CELL_SIZE.y * 0.18, 0.04);
                    (target_pos.truncate().distance(arrow.end.truncate()) <= ARROW_HIT_RADIUS)
                        .then_some(target_pos)
                });
            let hit_target = impact_result.is_some();
            let impact_pos = impact_result.unwrap_or(arrow.fallback_end);
            let impact_kind = if matches!(arrow.kind, ArrowProjectileKind::Fire) {
                let mut rng = rand::rng();
                let variant = match rng.random_range(0..3) {
                    0 => FireImpactVariant::Fire01,
                    1 => FireImpactVariant::Fire02,
                    _ => FireImpactVariant::Fire03,
                };
                ImpactFxKind::Fire(variant)
            } else {
                world_pos_to_cell(impact_pos.truncate())
                    .and_then(|cell| tilemap.get(cell))
                    .filter(|kind| matches!(kind, TileKind::Water))
                    .map(|_| ImpactFxKind::Water)
                    .unwrap_or(ImpactFxKind::Ground)
            };

            commands.spawn((
                Name::new("ArrowImpactFx"),
                ImpactFx {
                    timer: Timer::from_seconds(
                        if matches!(impact_kind, ImpactFxKind::Water) {
                            WATER_SPLASH_FX_SECS
                        } else if matches!(impact_kind, ImpactFxKind::Fire(_)) {
                            FIRE_IMPACT_FX_SECS
                        } else {
                            IMPACT_FX_SECS
                        },
                        TimerMode::Once,
                    ),
                    kind: impact_kind,
                },
                Sprite {
                    image: match impact_kind {
                        ImpactFxKind::Ground => Handle::default(),
                        ImpactFxKind::Water => combat_assets.water_splash.clone(),
                        ImpactFxKind::Fire(FireImpactVariant::Fire01) => combat_assets.fire_01.clone(),
                        ImpactFxKind::Fire(FireImpactVariant::Fire02) => combat_assets.fire_02.clone(),
                        ImpactFxKind::Fire(FireImpactVariant::Fire03) => combat_assets.fire_03.clone(),
                    },
                    texture_atlas: match impact_kind {
                        ImpactFxKind::Ground => None,
                        ImpactFxKind::Water => Some(TextureAtlas {
                            layout: combat_assets.water_splash_layout.clone(),
                            index: 0,
                        }),
                        ImpactFxKind::Fire(FireImpactVariant::Fire01) => Some(TextureAtlas {
                            layout: combat_assets.fire_01_layout.clone(),
                            index: 0,
                        }),
                        ImpactFxKind::Fire(FireImpactVariant::Fire02) => Some(TextureAtlas {
                            layout: combat_assets.fire_02_layout.clone(),
                            index: 0,
                        }),
                        ImpactFxKind::Fire(FireImpactVariant::Fire03) => Some(TextureAtlas {
                            layout: combat_assets.fire_03_layout.clone(),
                            index: 0,
                        }),
                    },
                    color: if hit_target {
                        Color::srgba(1.0, 0.92, 0.68, 0.9)
                    } else if matches!(impact_kind, ImpactFxKind::Water) {
                        Color::WHITE
                    } else if matches!(impact_kind, ImpactFxKind::Fire(_)) {
                        Color::WHITE
                    } else {
                        Color::srgba(0.82, 0.74, 0.62, 0.72)
                    },
                    custom_size: Some(match impact_kind {
                        ImpactFxKind::Ground => Vec2::splat(IMPACT_FX_SIZE),
                        ImpactFxKind::Water => Vec2::splat(WATER_SPLASH_FX_SIZE),
                        ImpactFxKind::Fire(_) => Vec2::splat(FIRE_IMPACT_FX_SIZE),
                    }),
                    ..default()
                },
                YSort {
                    base_z: IMPACT_FX_BASE_Z,
                },
                Transform::from_translation(impact_pos),
            ));

            if !hit_target {
                let mut rng = rand::rng();
                let stuck_secs = rng.random_range(GROUNDED_ARROW_SECS_MIN..=GROUNDED_ARROW_SECS_MAX);
                let ground_rotation = if velocity.length_squared() > 0.0001 {
                    Quat::from_rotation_z(velocity.y.atan2(velocity.x))
                } else {
                    Quat::IDENTITY
                };
                commands.spawn((
                    Name::new("GroundedArrow"),
                    GroundedArrow {
                        timer: Timer::from_seconds(stuck_secs, TimerMode::Once),
                    },
                    Sprite {
                        image: combat_assets.arrow.clone(),
                        custom_size: Some(Vec2::new(ARROW_PROJECTILE_WIDTH, ARROW_PROJECTILE_WIDTH * 0.42)),
                        ..default()
                    },
                    YSort {
                        base_z: GROUNDED_ARROW_BASE_Z,
                    },
                    Transform {
                        translation: impact_pos,
                        rotation: ground_rotation,
                        ..default()
                    },
                ));
            }

            if hit_target {
                if matches!(arrow.kind, ArrowProjectileKind::Fire) && buildings_q.get(arrow.target).is_ok() {
                    commands.entity(arrow.target).insert(BuildingBurning::new());
                }
                damage.write(DamageEvent {
                    source: arrow.source,
                    target: arrow.target,
                    amount: arrow.damage,
                });
            }
            commands.entity(entity).despawn();
        }
    }
}

pub fn animate_grounded_arrows(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut GroundedArrow, &mut Sprite)>,
) {
    for (entity, mut grounded, mut sprite) in &mut q {
        grounded.timer.tick(time.delta());
        let duration = grounded.timer.duration().as_secs_f32().max(f32::EPSILON);
        let t = (grounded.timer.elapsed_secs() / duration).clamp(0.0, 1.0);
        sprite.color = sprite.color.with_alpha((1.0 - t).max(0.0));
        if grounded.timer.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

pub fn animate_impact_fx(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut ImpactFx, &mut Sprite, &mut Transform)>,
) {
    for (entity, mut fx, mut sprite, mut tf) in &mut q {
        fx.timer.tick(time.delta());
        let duration = fx.timer.duration().as_secs_f32().max(f32::EPSILON);
        let t = (fx.timer.elapsed_secs() / duration).clamp(0.0, 1.0);
        match fx.kind {
            ImpactFxKind::Ground => {
                let grow = 0.65 + t * 1.3;
                tf.scale = Vec3::splat(grow);
                sprite.color = sprite.color.with_alpha((1.0 - t) * 0.9);
            }
            ImpactFxKind::Water => {
                let grow = 0.82 + t * 0.7;
                tf.scale = Vec3::splat(grow);
                if let Some(atlas) = sprite.texture_atlas.as_mut() {
                    atlas.index = ((WATER_SPLASH_FRAMES - 1) as f32 * t).round() as usize;
                }
                sprite.color = sprite.color.with_alpha((1.0 - t * 0.45).max(0.0));
            }
            ImpactFxKind::Fire(variant) => {
                let grow = 0.9 + t * 0.45;
                tf.scale = Vec3::splat(grow);
                let frames = match variant {
                    FireImpactVariant::Fire01 => FIRE_01_FRAMES,
                    FireImpactVariant::Fire02 => FIRE_02_FRAMES,
                    FireImpactVariant::Fire03 => FIRE_03_FRAMES,
                };
                if let Some(atlas) = sprite.texture_atlas.as_mut() {
                    atlas.index = ((frames - 1) as f32 * t).round() as usize;
                }
                sprite.color = sprite.color.with_alpha((1.0 - t * 0.3).max(0.0));
            }
        }
        if fx.timer.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}
pub fn apply_damage(
    mut commands: Commands,
    mut damage: MessageReader<DamageEvent>,
    mut hp_q: Query<&mut Hp>,
    npc_state_q: Query<(&NpcKind, Option<&NpcAnimation>), With<Npc>>,
    classes_q: Query<&RelationClass>,
    mut relations_q: Query<&mut Relations>,
    mut flash_q: ParamSet<(Query<&mut DamageFlash>, Query<&Sprite>)>,
) {
    for event in damage.read() {
        if event.amount == 0 {
            continue;
        }
        let Ok(mut hp) = hp_q.get_mut(event.target) else {
            continue;
        };
        let effective_damage =
            adjusted_incoming_damage(event.target, event.amount, &npc_state_q);
        hp.current = hp.current.saturating_sub(effective_damage);

        if let Ok(mut flash) = flash_q.p0().get_mut(event.target) {
            flash.timer = Timer::from_seconds(DAMAGE_FLASH_SECS, TimerMode::Once);
        } else if let Ok(sprite) = flash_q.p1().get(event.target) {
            commands.entity(event.target).insert(DamageFlash {
                timer: Timer::from_seconds(DAMAGE_FLASH_SECS, TimerMode::Once),
                base_color: sprite.color,
            });
        }

        if let Some(source) = event.source {
            if source != event.target {
                let source_class = classes_q.get(source).copied().ok();
                let target_class = classes_q.get(event.target).copied().ok();
                if let (Some(source_class), Some(target_class)) = (source_class, target_class) {
                    if let Ok([mut source_rel, mut target_rel]) =
                        relations_q.get_many_mut([source, event.target])
                    {
                        source_rel.set(event.target, -65);
                        target_rel.set(source, -85);
                        if matches!(source_class, RelationClass::Npc)
                            && matches!(target_class, RelationClass::Animal)
                        {
                            target_rel.npc_default = target_rel.npc_default.min(-25);
                        }
                    }
                }
            }
        }
    }
}

fn adjusted_incoming_damage(
    target: Entity,
    amount: u32,
    npc_state_q: &Query<(&NpcKind, Option<&NpcAnimation>), With<Npc>>,
) -> u32 {
    let Ok((kind, animation)) = npc_state_q.get(target) else {
        return amount;
    };
    if !matches!(kind, NpcKind::Lancer) {
        return amount;
    }

    let multiplier = match animation.map(|animation| animation.state) {
        Some(NpcAnimationState::Attack) => LANCER_ATTACK_INCOMING_DAMAGE_MULTIPLIER,
        Some(NpcAnimationState::Defend) => LANCER_DEFEND_INCOMING_DAMAGE_MULTIPLIER,
        _ => 1.0,
    };

    ((amount as f32 * multiplier).round() as u32).max(1)
}

pub fn animate_damage_flash(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut DamageFlash, &mut Sprite)>,
) {
    for (entity, mut flash, mut sprite) in &mut q {
        flash.timer.tick(time.delta());
        let t = 1.0
            - (flash.timer.elapsed_secs() / flash.timer.duration().as_secs_f32().max(f32::EPSILON))
                .clamp(0.0, 1.0);
        if flash.timer.is_finished() {
            sprite.color = flash.base_color;
            commands.entity(entity).remove::<DamageFlash>();
            continue;
        }

        let pulse = 0.55 + 0.45 * (t * std::f32::consts::PI * 3.0).sin().abs();
        sprite.color = Color::srgb(1.0, 0.25 + pulse * 0.35, 0.25 + pulse * 0.25);
    }
}

pub fn despawn_dead(
    mut commands: Commands,
    mut occupancy: ResMut<MoverOccupancy>,
    map_root: Res<MapRootEntity>,
    q: Query<(
        Entity,
        &Hp,
        Option<&DeathDrops>,
        Option<&Transform>,
        Option<&MapCell>,
        Option<&SheepGridCell>,
        Option<&SheepBrain>,
        Has<Sheep>,
    )>,
) {
    for (entity, hp, death_drops, transform, npc_cell, sheep_cell, sheep_brain, is_sheep) in &q {
        if hp.current > 0 {
            continue;
        }

        if is_sheep {
            if let (Some(cell), Some(brain)) = (sheep_cell, sheep_brain) {
                let occupied = match brain.behavior {
                    SheepBehavior::Moving { to, .. } => to,
                    SheepBehavior::Idle | SheepBehavior::Grazing => cell.0,
                };
                occupancy.vacate(occupied);
            }
        } else if let Some(cell) = npc_cell {
            occupancy.vacate(cell.0);
        }

        if let (Some(death_drops), Some(transform)) = (death_drops, transform) {
            if death_drops.food > 0 {
                spawn_world_item(
                    &mut commands,
                    map_root.0,
                    ItemKind::Food,
                    death_drops.food,
                    transform.translation,
                );
            }
        }

        commands.entity(entity).despawn();
    }
}

pub fn ducks_peck_npcs(
    time: Res<Time>,
    clock: Res<GameClock>,
    mut damage: MessageWriter<DamageEvent>,
    mut ducks: Query<
        (
            Entity,
            &Transform,
            &Vision,
            &LookDirection,
            &Relations,
            &mut DuckPeck,
        ),
        With<Duck>,
    >,
    npcs: Query<(Entity, &Transform, &RelationClass), With<MapCell>>,
) {
    for (duck_entity, duck_tf, duck_vision, duck_look, duck_relations, mut peck) in &mut ducks {
        peck.cooldown.tick(time.delta());
        if !peck.cooldown.just_finished() {
            continue;
        }

        let duck_pos = duck_tf.translation.truncate();
        let mut best_target = None;
        let mut best_dist_sq = peck.range * peck.range;

        for (entity, npc_tf, npc_class) in &npcs {
            if !duck_relations
                .tier_to_entity(entity, *npc_class)
                .is_hostile()
            {
                continue;
            }
            let target_pos = npc_tf.translation.truncate();
            let effective_vision = Vision::new(
                duck_vision.radius * clock.vision_multiplier(),
                duck_vision.fov_deg,
            );
            if !can_see_point(duck_pos, &effective_vision, duck_look, target_pos) {
                continue;
            }
            let dist_sq = duck_pos.distance_squared(target_pos);
            if dist_sq <= best_dist_sq {
                best_dist_sq = dist_sq;
                best_target = Some(entity);
            }
        }

        if let Some(target) = best_target {
            damage.write(DamageEvent {
                source: Some(duck_entity),
                target,
                amount: peck.damage,
            });
        }
    }
}

pub fn sheep_ram_npcs(
    time: Res<Time>,
    clock: Res<GameClock>,
    mut damage: MessageWriter<DamageEvent>,
    mut sheep_q: Query<
        (
            Entity,
            &SheepGridCell,
            &Transform,
            &Vision,
            &LookDirection,
            &Relations,
            &mut SheepRam,
        ),
        With<Sheep>,
    >,
    npcs: Query<(Entity, &MapCell, &Transform, &RelationClass)>,
) {
    for (sheep_entity, sheep_cell, sheep_tf, sheep_vision, sheep_look, sheep_relations, mut ram) in
        &mut sheep_q
    {
        ram.cooldown.tick(time.delta());
        if !ram.cooldown.just_finished() {
            continue;
        }

        let sheep_pos = sheep_tf.translation.truncate();
        let mut best_target = None;
        let mut best_dist = f32::MAX;

        for (entity, npc_cell, npc_tf, npc_class) in &npcs {
            if !sheep_relations
                .tier_to_entity(entity, *npc_class)
                .is_hostile()
            {
                continue;
            }
            let npc_pos = npc_tf.translation.truncate();
            let effective_vision = Vision::new(
                sheep_vision.radius * clock.vision_multiplier(),
                sheep_vision.fov_deg,
            );
            if !can_see_point(sheep_pos, &effective_vision, sheep_look, npc_pos) {
                continue;
            }
            let delta = npc_cell.0 - sheep_cell.0;
            let dist_cells = delta.as_vec2().length();
            if dist_cells <= ram.range_cells && dist_cells < best_dist {
                best_dist = dist_cells;
                best_target = Some(entity);
            }
        }

        if let Some(target) = best_target {
            damage.write(DamageEvent {
                source: Some(sheep_entity),
                target,
                amount: ram.damage,
            });
        }
    }
}

pub fn npcs_attack_animals(
    mut commands: Commands,
    time: Res<Time>,
    clock: Res<GameClock>,
    mut damage: MessageWriter<DamageEvent>,
    faction_diplomacy: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: Query<(&PlayerId, &FactionPower), With<Player>>,
    mut npcs: Query<
        (
            Entity,
            &Transform,
            &Vision,
            &NpcKind,
            &LookDirection,
            &PlayerId,
            &Relations,
            &NpcSkills,
            &Sleep,
            &mut NpcMeleeAttack,
            Option<&EquippedTool>,
        ),
        With<Npc>,
    >,
    npc_support_q: Query<(Entity, &Transform, &Relations, &PlayerId), With<Npc>>,
    other_npcs: Query<(Entity, &Transform, &PlayerId), With<Npc>>,
    buildings_q: Query<(Entity, &Transform, &PlayerId), With<Building>>,
    animals_q: Query<
        (Entity, &AnimalKind, &Transform, &Relations, Option<&TamedBy>),
        (With<Animal>, Without<Npc>),
    >,
) {
    for (
        npc_entity,
        npc_tf,
        npc_vision,
        npc_kind,
        npc_look,
        npc_owner,
        npc_relations,
        skills,
        sleep,
        mut attack,
        equipped,
    ) in &mut npcs
    {
        if sleep.sleeping || matches!(npc_kind, NpcKind::Archer | NpcKind::Monk) {
            continue;
        }
        let (damage_amount, cooldown_secs) = equipped
            .and_then(|tool| tool.kind.tool_spec())
            .map(|spec| (spec.combat_damage, spec.cooldown_secs))
            .unwrap_or((attack.base_damage, attack.base_cooldown_secs));
        let damage_amount = damage_amount + skills.melee_damage_bonus();

        if (attack.cooldown.duration().as_secs_f32() - cooldown_secs).abs() > 0.001 {
            attack.cooldown = Timer::from_seconds(cooldown_secs, TimerMode::Repeating);
        }

        attack.cooldown.tick(time.delta());
        if !attack.cooldown.just_finished() {
            continue;
        }

        let npc_pos = npc_tf.translation.truncate();
        let mut best_target = None;
        let mut best_dist_sq = attack.range * attack.range;

        for (entity, _, tf, animal_relations, tamed_by) in &animals_q {
            if entity == npc_entity {
                continue;
            }
            if tamed_by.is_some_and(|tamed| tamed.0 == npc_entity) {
                continue;
            }
            let animal_pos = tf.translation.truncate();
            let effective_vision = Vision::new(
                npc_vision.radius * clock.vision_multiplier(),
                npc_vision.fov_deg,
            );
            if !can_see_point(npc_pos, &effective_vision, npc_look, animal_pos) {
                continue;
            }
            let directly_hostile = npc_relations
                .tier_to_entity(entity, RelationClass::Animal)
                .is_hostile();
            let supports_ally = ally_needs_help(
                npc_entity,
                *npc_owner,
                npc_pos,
                animal_pos,
                animal_relations,
                &npc_support_q,
                &faction_diplomacy,
                &faction_power,
            );
            if !directly_hostile && !supports_ally {
                continue;
            }
            let dist_sq = npc_pos.distance_squared(animal_pos);
            if dist_sq <= best_dist_sq {
                best_dist_sq = dist_sq;
                best_target = Some(entity);
            }
        }

        for (entity, tf, target_owner) in &other_npcs {
            if entity == npc_entity || target_owner == npc_owner {
                continue;
            }
            let status = effective_ai_status_between(
                *npc_owner,
                *target_owner,
                &faction_diplomacy,
                &faction_power,
            );
            if !matches!(status, FactionDiplomacyStatus::Enemy) {
                continue;
            }
            let target_pos = tf.translation.truncate();
            let effective_vision = Vision::new(
                npc_vision.radius * clock.vision_multiplier(),
                npc_vision.fov_deg,
            );
            if !can_see_point(npc_pos, &effective_vision, npc_look, target_pos) {
                continue;
            }
            let dist_sq = npc_pos.distance_squared(target_pos);
            if dist_sq <= best_dist_sq {
                best_dist_sq = dist_sq;
                best_target = Some(entity);
            }
        }

        for (entity, tf, target_owner) in &buildings_q {
            if target_owner == npc_owner {
                continue;
            }
            let status = effective_ai_status_between(
                *npc_owner,
                *target_owner,
                &faction_diplomacy,
                &faction_power,
            );
            if !matches!(status, FactionDiplomacyStatus::Enemy) {
                continue;
            }
            let target_pos = tf.translation.truncate();
            let effective_vision = Vision::new(
                npc_vision.radius * clock.vision_multiplier(),
                npc_vision.fov_deg,
            );
            if !can_see_point(npc_pos, &effective_vision, npc_look, target_pos) {
                continue;
            }
            let dist_sq = npc_pos.distance_squared(target_pos);
            if dist_sq <= best_dist_sq {
                best_dist_sq = dist_sq;
                best_target = Some(entity);
            }
        }

        if let Some(target) = best_target {
            if matches!(npc_kind, NpcKind::Lancer) {
                commands.entity(npc_entity).insert(NpcMeleeFx::new_lancer());
            } else if matches!(npc_kind, NpcKind::Warrior) {
                let variant = if rand::rng().random_bool(0.5) {
                    NpcMeleeFxVariant::WarriorAttack1
                } else {
                    NpcMeleeFxVariant::WarriorAttack2
                };
                commands
                    .entity(npc_entity)
                    .insert(NpcMeleeFx::new_warrior(variant));
            }
            damage.write(DamageEvent {
                source: Some(npc_entity),
                target,
                amount: damage_amount,
            });
        }
    }
}

pub fn npc_ranged_attack_targets(
    mut commands: Commands,
    time: Res<Time>,
    clock: Res<GameClock>,
    map_root: Res<MapRootEntity>,
    combat_assets: Res<CombatAssets>,
    velocity_cache: Res<ProjectileVelocityCache>,
    faction_diplomacy: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: Query<(&PlayerId, &FactionPower), With<Player>>,
    mut npcs: Query<
        (
            Entity,
            &Transform,
            &Vision,
            &LookDirection,
            &PlayerId,
            &Relations,
            &NpcSkills,
            &Sleep,
            &mut Inventory,
            &mut NpcRangedAttack,
            Option<&NpcFireArrowSkill>,
            Option<&StationedAt>,
        ),
        With<Npc>,
    >,
    npc_support_q: Query<(Entity, &Transform, &Relations, &PlayerId), With<Npc>>,
    other_npcs: Query<(Entity, &Transform, &PlayerId, &NpcKind), With<Npc>>,
    buildings_q: Query<(Entity, &Transform, &PlayerId), With<Building>>,
    animals_q: Query<
        (Entity, &AnimalKind, &Transform, &Relations, Option<&TamedBy>),
        (With<Animal>, Without<Npc>),
    >,
    active_towers: Query<(), (With<Building>, With<TowerWatchpost>, Without<BuildingUpgrade>)>,
    target_positions: Query<&Transform>,
) {
    for (
        npc_entity,
        npc_tf,
        npc_vision,
        npc_look,
        npc_owner,
        npc_relations,
        skills,
        sleep,
        mut inventory,
        mut attack,
        fire_arrow_skill,
        stationed_at,
    ) in &mut npcs
    {
        if sleep.sleeping || inventory.count(attack.ammo_kind) < attack.ammo_per_shot {
            continue;
        }

        let low_ammo = inventory.count(attack.ammo_kind) <= NPC_ARCHER_LOW_AMMO_THRESHOLD;
        let cooldown_secs =
            (attack.base_cooldown_secs / (1.0 + skills.shooting as f32 * 0.04)).max(0.3);
        let tower_bonus = stationed_at
            .filter(|stationed| active_towers.get(stationed.0).is_ok())
            .map(|_| TOWER_ARCHER_DAMAGE_BONUS)
            .unwrap_or(0);
        let damage_amount = attack.base_damage + skills.shooting as u32 + tower_bonus;
        if (attack.cooldown.duration().as_secs_f32() - cooldown_secs).abs() > 0.001 {
            attack.cooldown = Timer::from_seconds(cooldown_secs, TimerMode::Repeating);
        }

        attack.cooldown.tick(time.delta());
        if !attack.cooldown.just_finished() {
            continue;
        }

        let npc_pos = npc_tf.translation.truncate();
        let effective_vision = Vision::new(
            npc_vision.radius * clock.vision_multiplier(),
            npc_vision.fov_deg,
        );
        let mut best_target = None;
        let mut best_score: Option<(u8, u32, i32)> = None;

        for (entity, animal_kind, tf, animal_relations, tamed_by) in &animals_q {
            if entity == npc_entity || tamed_by.is_some_and(|tamed| tamed.0 == npc_entity) {
                continue;
            }
            let animal_pos = tf.translation.truncate();
            if !can_see_point(npc_pos, &effective_vision, npc_look, animal_pos) {
                continue;
            }
            let directly_hostile = npc_relations
                .tier_to_entity(entity, RelationClass::Animal)
                .is_hostile();
            let supports_ally = ally_needs_help(
                npc_entity,
                *npc_owner,
                npc_pos,
                animal_pos,
                animal_relations,
                &npc_support_q,
                &faction_diplomacy,
                &faction_power,
            );
            if !directly_hostile && !supports_ally {
                continue;
            }
            let dist_sq = npc_pos.distance_squared(animal_pos);
            let score = (
                2,
                match animal_kind {
                    AnimalKind::Sheep => 0,
                    AnimalKind::Duck => 1,
                },
                dist_sq.round() as i32,
            );
            if dist_sq <= attack.range * attack.range
                && best_score.is_none_or(|best| score < best)
            {
                best_score = Some(score);
                best_target = Some(entity);
            }
        }

        for (entity, tf, target_owner, target_kind) in &other_npcs {
            if entity == npc_entity || target_owner == npc_owner {
                continue;
            }
            if !matches!(
                effective_ai_status_between(*npc_owner, *target_owner, &faction_diplomacy, &faction_power),
                FactionDiplomacyStatus::Enemy
            ) {
                continue;
            }
            let target_pos = tf.translation.truncate();
            if !can_see_point(npc_pos, &effective_vision, npc_look, target_pos) {
                continue;
            }
            let dist_sq = npc_pos.distance_squared(target_pos);
            let priority = if matches!(target_kind, NpcKind::Archer) { 1 } else { 0 };
            let close_bonus = if dist_sq <= (CELL_SIZE.x * 2.4).powi(2) { 0 } else { 1 };
            let score = (priority, close_bonus, dist_sq.round() as i32);
            if dist_sq <= attack.range * attack.range
                && best_score.is_none_or(|best| score < best)
            {
                best_score = Some(score);
                best_target = Some(entity);
            }
        }

        if !low_ammo {
            for (entity, tf, target_owner) in &buildings_q {
            if target_owner == npc_owner {
                continue;
            }
            if !matches!(
                effective_ai_status_between(*npc_owner, *target_owner, &faction_diplomacy, &faction_power),
                FactionDiplomacyStatus::Enemy
            ) {
                continue;
            }
            let target_pos = tf.translation.truncate();
            if !can_see_point(npc_pos, &effective_vision, npc_look, target_pos) {
                continue;
            }
            let dist_sq = npc_pos.distance_squared(target_pos);
                let score = (4, 0, dist_sq.round() as i32);
                if dist_sq <= attack.range * attack.range
                    && best_score.is_none_or(|best| score < best)
                {
                    best_score = Some(score);
                    best_target = Some(entity);
                }
            }
        }

        if let Some(target) = best_target {
            let missing = inventory.remove_item(attack.ammo_kind, attack.ammo_per_shot);
            if missing == 0 {
                commands.entity(npc_entity).insert(NpcShootFx::new_archer());
                let Ok(target_tf) = target_positions.get(target) else {
                    continue;
                };
                let mut rng = rand::rng();
                let start = npc_tf.translation + Vec3::new(0.0, CELL_SIZE.y * 0.28, 0.04);
                let target_offset = Vec2::new(0.0, CELL_SIZE.y * 0.18);
                let mut aimed_end = target_tf.translation.truncate() + target_offset;
                let target_velocity = velocity_cache
                    .velocities
                    .get(&target)
                    .copied()
                    .unwrap_or(Vec2::ZERO);
                for _ in 0..2 {
                    let estimate_distance = start.truncate().distance(aimed_end).max(1.0);
                    let estimate_flight_secs = (estimate_distance / ARROW_PROJECTILE_SPEED)
                        .clamp(ARROW_PROJECTILE_MIN_SECS, ARROW_PROJECTILE_MAX_SECS);
                    aimed_end = target_tf.translation.truncate()
                        + target_offset
                        + target_velocity * estimate_flight_secs;
                }
                let tracked_end = aimed_end.extend(0.04);
                let fallback_end = tracked_end
                    + Vec3::new(
                        rng.random_range(-GROUND_IMPACT_SPREAD..=GROUND_IMPACT_SPREAD),
                        rng.random_range(-GROUND_IMPACT_SPREAD..=GROUND_IMPACT_SPREAD),
                        0.0,
                    );
                let distance = start.truncate().distance(tracked_end.truncate()).max(1.0);
                let flight_secs = (distance / ARROW_PROJECTILE_SPEED)
                    .clamp(ARROW_PROJECTILE_MIN_SECS, ARROW_PROJECTILE_MAX_SECS);
                let arc_t = (distance / (CELL_SIZE.x * 6.0)).clamp(0.0, 1.0);
                let arc_height = ARROW_PROJECTILE_ARC_HEIGHT_MIN
                    + (ARROW_PROJECTILE_ARC_HEIGHT_MAX - ARROW_PROJECTILE_ARC_HEIGHT_MIN)
                        * arc_t.powf(0.85);
                let dir = (tracked_end.truncate() - start.truncate()).normalize_or_zero();
                let rotation = if dir.length_squared() > 0.0001 {
                    Quat::from_rotation_z(dir.y.atan2(dir.x))
                } else {
                    Quat::IDENTITY
                };
                let arrow_entity = commands
                    .spawn((
                        Name::new("ArrowProjectile"),
                        Sprite {
                            image: combat_assets.arrow.clone(),
                            custom_size: Some(Vec2::new(ARROW_PROJECTILE_WIDTH, ARROW_PROJECTILE_WIDTH * 0.42)),
                            ..default()
                        },
                        YSort {
                            base_z: ARROW_PROJECTILE_BASE_Z,
                        },
                        Transform {
                            translation: start,
                            rotation,
                            ..default()
                        },
                        ArrowProjectile {
                            source: Some(npc_entity),
                            target,
                            damage: damage_amount,
                            start,
                            end: tracked_end,
                            fallback_end,
                            arc_height,
                            kind: if matches!(attack.projectile_kind, ArrowProjectileKind::Fire)
                                && fire_arrow_skill.is_some()
                            {
                                ArrowProjectileKind::Fire
                            } else {
                                ArrowProjectileKind::Normal
                            },
                            timer: Timer::from_seconds(flight_secs, TimerMode::Once),
                        },
                    ))
                    .id();
                commands.entity(map_root.0).add_child(arrow_entity);
            }
        }
    }
}

fn ally_needs_help(
    self_entity: Entity,
    self_owner: PlayerId,
    self_pos: Vec2,
    animal_pos: Vec2,
    animal_relations: &Relations,
    allies: &Query<(Entity, &Transform, &Relations, &PlayerId), With<Npc>>,
    faction_diplomacy: &Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: &Query<(&PlayerId, &FactionPower), With<Player>>,
) -> bool {
    for (ally_entity, ally_tf, ally_relations, ally_owner) in allies.iter() {
        if ally_entity == self_entity {
            continue;
        }
        let personal_support = ally_relations
            .tier_to_entity(self_entity, RelationClass::Npc)
            .is_good();
        let faction_support = matches!(
            effective_ai_status_between(self_owner, *ally_owner, faction_diplomacy, faction_power),
            FactionDiplomacyStatus::Ally
        );
        if !personal_support && !faction_support {
            continue;
        }
        if !animal_relations
            .tier_to_entity(ally_entity, RelationClass::Npc)
            .is_hostile()
        {
            continue;
        }
        if self_pos.distance_squared(ally_tf.translation.truncate()) > (CELL_SIZE.x * 4.0).powi(2) {
            continue;
        }
        if animal_pos.distance_squared(ally_tf.translation.truncate()) > (CELL_SIZE.x * 2.6).powi(2)
        {
            continue;
        }
        return true;
    }
    false
}
