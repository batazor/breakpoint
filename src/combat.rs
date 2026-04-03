//! Общий пайплайн урона и смерти для сущностей с `Hp`.

use avian2d::prelude::*;
use bevy::prelude::*;
use game_types::{DeathDrops, Hp, LookDirection, RelationClass, Relations, TamedBy, Vision};
use rand::Rng;
use sheep::{MoverOccupancy, Sheep, SheepBehavior, SheepBrain, SheepGridCell, SheepRam};
use std::collections::HashMap;

use crate::animals::Animal;
use crate::birds::Bird;
use crate::buildings::{
    Building, BuildingBurning, BuildingKind, BuildingUpgrade, CastleCore, DestroyedBuilding,
    HouseResidence, StationedAt, TowerWatchpost,
};
use crate::ducks::{Duck, DuckPeck};
use crate::fx::{SpriteFlash, SpriteFx, SpriteFxKind};
use crate::game_audio::GameplayAudioEvent;
use crate::gold::GoldMine;
use crate::inventory::{EquippedTool, Inventory, ItemKind, spawn_world_item};
use crate::map::{
    CELL_SIZE, MapGridDimensions, MapRootEntity, TileKind, TileMap, YSort, world_pos_to_cell,
};
use crate::npc_ai::{NpcMeleeAttackPlan, NpcRangedAttackPlan};
use crate::npcs::{
    GoblinDeathFx, Hunger, MapCell, Npc, NpcAnimation, NpcAnimationState, NpcAssets,
    NpcBarrelExploding, NpcHurtFx, NpcKind, NpcMeleeAttack, NpcMeleeFx, NpcMemoryEvent,
    NpcMemoryKind, NpcMemorySource, NpcPendingThrow, NpcRangedAttack, NpcShootFx, NpcSkills, Sleep,
};
use crate::resources::{
    FactionDiplomacy, FactionDiplomacyStatus, FactionPower, Player, PlayerId,
    effective_ai_status_between,
};
use crate::time_of_day::GameClock;
use crate::particles::GroundDustBurstEvent;
use crate::physics::CombatHitbox;
use crate::physics::COMBAT_GRAVITY;
use crate::vision::can_see_target;

#[derive(Message, Clone, Copy, Debug)]
pub struct DamageEvent {
    pub source: Option<Entity>,
    pub target: Entity,
    pub amount: u32,
}

const TOWER_ARCHER_DAMAGE_BONUS: u32 = 2;
const ARROW_PROJECTILE_WIDTH: f32 = 18.0;
const ARROW_PROJECTILE_BASE_Z: f32 = 1.92;
const ARROW_PROJECTILE_SPEED: f32 = CELL_SIZE.x * 11.0;
const ARROW_PROJECTILE_MIN_SECS: f32 = 0.16;
const ARROW_PROJECTILE_MAX_SECS: f32 = 0.42;
const ARROW_PROJECTILE_ARC_HEIGHT_MIN: f32 = 12.0;
const ARROW_PROJECTILE_ARC_HEIGHT_MAX: f32 = 34.0;
const IMPACT_FX_SIZE: f32 = 12.0;
const IMPACT_FX_BASE_Z: f32 = 1.94;
pub(crate) const WATER_SPLASH_FRAMES: usize = 9;
const WATER_SPLASH_FX_SIZE: f32 = CELL_SIZE.x * 1.5;
pub(crate) const FIRE_01_FRAMES: usize = 8;
pub(crate) const FIRE_02_FRAMES: usize = 10;
pub(crate) const FIRE_03_FRAMES: usize = 12;
const FIRE_IMPACT_FX_SIZE: f32 = CELL_SIZE.x * 1.35;
pub(crate) const DYNAMITE_FRAMES: usize = 6;
const GROUNDED_ARROW_BASE_Z: f32 = 1.91;
const GROUND_IMPACT_SPREAD: f32 = CELL_SIZE.x * 0.32;
const ARROW_HIT_RADIUS: f32 = CELL_SIZE.x * 0.42;
/// Радиус коллайдера снаряда (Avian), пиксели.
const PROJECTILE_COLLIDER_RADIUS: f32 = 7.0;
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
    pub dynamite: Handle<Image>,
    pub dynamite_layout: Handle<TextureAtlasLayout>,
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
    Dynamite,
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

/// Начальная скорость для попадания в `end` за время `flight_secs` при постоянной `gravity` (ускорение по Y).
fn ballistic_initial_velocity(start: Vec2, end: Vec2, flight_secs: f32, gravity: Vec2) -> Vec2 {
    let t = flight_secs.max(0.001);
    let g = gravity.y;
    let delta = end - start;
    let vx = delta.x / t;
    let vy = (delta.y - 0.5 * g * t * t) / t;
    Vec2::new(vx, vy)
}

#[allow(clippy::too_many_arguments)]
fn finalize_arrow_projectile(
    commands: &mut Commands,
    damage: &mut MessageWriter<DamageEvent>,
    dust: &mut MessageWriter<GroundDustBurstEvent>,
    combat_assets: &CombatAssets,
    tilemap: &TileMap,
    grid: &MapGridDimensions,
    npc_targets: &Query<(Entity, &PlayerId, &Transform), (With<Npc>, Without<ArrowProjectile>)>,
    building_targets: &Query<
        (Entity, &PlayerId, &Transform),
        (With<Building>, Without<ArrowProjectile>),
    >,
    animal_targets: &Query<(Entity, &Transform, Option<&TamedBy>), (With<Animal>, Without<Npc>)>,
    buildings_q: &Query<(), With<Building>>,
    projectile_entity: Entity,
    arrow: &ArrowProjectile,
    impact_pos: Vec3,
    velocity_dir: Vec2,
    hit_target: bool,
    // Прямой урон стрелой/огнём по сущности (не взрыв динамита).
    arrow_damage_target: Option<Entity>,
) {
    let impact_kind = if matches!(
        arrow.kind,
        ArrowProjectileKind::Fire | ArrowProjectileKind::Dynamite
    ) {
        let mut rng = rand::rng();
        let variant = match rng.random_range(0..3) {
            0 => FireImpactVariant::Fire01,
            1 => FireImpactVariant::Fire02,
            _ => FireImpactVariant::Fire03,
        };
        ImpactFxKind::Fire(variant)
    } else {
        world_pos_to_cell(impact_pos.truncate(), grid)
            .and_then(|cell| tilemap.get(cell))
            .filter(|kind| matches!(kind, TileKind::Water))
            .map(|_| ImpactFxKind::Water)
            .unwrap_or(ImpactFxKind::Ground)
    };

    if matches!(impact_kind, ImpactFxKind::Ground) {
        dust.write(GroundDustBurstEvent {
            position: impact_pos,
            spray_direction: velocity_dir,
        });
    }

    commands.spawn((
        Name::new("ArrowImpactFx"),
        SpriteFx::impact(match impact_kind {
            ImpactFxKind::Ground => SpriteFxKind::GroundImpact,
            ImpactFxKind::Water => SpriteFxKind::WaterSplash,
            ImpactFxKind::Fire(variant) => SpriteFxKind::FireImpact(variant),
        }),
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

    if !hit_target && !matches!(arrow.kind, ArrowProjectileKind::Dynamite) {
        let mut rng = rand::rng();
        let stuck_secs = rng.random_range(1.0..=2.0);
        let ground_rotation = if velocity_dir.length_squared() > 0.0001 {
            Quat::from_rotation_z(velocity_dir.y.atan2(velocity_dir.x))
        } else {
            Quat::IDENTITY
        };
        commands.spawn((
            Name::new("GroundedArrow"),
            SpriteFx::grounded_arrow(stuck_secs),
            Sprite {
                image: combat_assets.arrow.clone(),
                custom_size: Some(Vec2::new(
                    ARROW_PROJECTILE_WIDTH,
                    ARROW_PROJECTILE_WIDTH * 0.42,
                )),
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

    if matches!(arrow.kind, ArrowProjectileKind::Dynamite) {
        if let Some(impact_cell) = world_pos_to_cell(impact_pos.truncate(), grid) {
            for (target, target_owner, target_tf) in npc_targets.iter() {
                let _ = target_owner;
                let Some(target_cell) = world_pos_to_cell(target_tf.translation.truncate(), grid) else {
                    continue;
                };
                if let Some(amount) =
                    dynamite_damage_at_cell_distance(arrow.damage, impact_cell, target_cell)
                {
                    damage.write(DamageEvent {
                        source: arrow.source,
                        target,
                        amount,
                    });
                }
            }
            for (target, target_owner, target_tf) in building_targets.iter() {
                let _ = target_owner;
                let Some(target_cell) = world_pos_to_cell(target_tf.translation.truncate(), grid) else {
                    continue;
                };
                if let Some(amount) =
                    dynamite_damage_at_cell_distance(arrow.damage, impact_cell, target_cell)
                {
                    damage.write(DamageEvent {
                        source: arrow.source,
                        target,
                        amount,
                    });
                }
            }
            for (target, target_tf, tamed_by) in animal_targets.iter() {
                let _ = tamed_by;
                let Some(target_cell) = world_pos_to_cell(target_tf.translation.truncate(), grid) else {
                    continue;
                };
                if let Some(amount) =
                    dynamite_damage_at_cell_distance(arrow.damage, impact_cell, target_cell)
                {
                    damage.write(DamageEvent {
                        source: arrow.source,
                        target,
                        amount,
                    });
                }
            }
        }
    } else if let Some(target) = arrow_damage_target {
        if matches!(arrow.kind, ArrowProjectileKind::Fire) && buildings_q.get(target).is_ok() {
            commands.entity(target).insert(BuildingBurning::new());
        }
        damage.write(DamageEvent {
            source: arrow.source,
            target,
            amount: arrow.damage,
        });
    }

    commands.entity(projectile_entity).despawn();
}

pub fn animate_arrow_projectiles(
    mut commands: Commands,
    time: Res<Time>,
    tilemap: Res<TileMap>,
    grid: Res<MapGridDimensions>,
    combat_assets: Res<CombatAssets>,
    mut damage: MessageWriter<DamageEvent>,
    mut dust: MessageWriter<GroundDustBurstEvent>,
    mut arrows: Query<
        (
            Entity,
            &mut ArrowProjectile,
            &mut Transform,
            &mut Sprite,
            Option<&LinearVelocity>,
        ),
        (Without<Npc>, Without<Building>, Without<Animal>),
    >,
    target_state: Query<(&Transform, &Hp), Without<ArrowProjectile>>,
    buildings_q: Query<(), With<Building>>,
    npc_targets: Query<(Entity, &PlayerId, &Transform), (With<Npc>, Without<ArrowProjectile>)>,
    building_targets: Query<
        (Entity, &PlayerId, &Transform),
        (With<Building>, Without<ArrowProjectile>),
    >,
    animal_targets: Query<(Entity, &Transform, Option<&TamedBy>), (With<Animal>, Without<Npc>)>,
) {
    for (entity, mut arrow, mut tf, mut sprite, linvel) in &mut arrows {
        arrow.timer.tick(time.delta());
        let duration = arrow.timer.duration().as_secs_f32().max(f32::EPSILON);
        let t = (arrow.timer.elapsed_secs() / duration).clamp(0.0, 1.0);

        if linvel.is_some() {
            if matches!(arrow.kind, ArrowProjectileKind::Dynamite) {
                let frame = ((DYNAMITE_FRAMES - 1) as f32 * t).round() as usize;
                sprite.image = combat_assets.dynamite.clone();
                sprite.texture_atlas = Some(TextureAtlas {
                    layout: combat_assets.dynamite_layout.clone(),
                    index: frame.min(DYNAMITE_FRAMES - 1),
                });
            }
            if let Some(lv) = linvel {
                let v = lv.0;
                if v.length_squared() > 0.0001 {
                    tf.rotation = Quat::from_rotation_z(v.y.atan2(v.x));
                }
            }
        } else {
            let pos = arrow.start.lerp(arrow.end, t);
            let arc = (1.0 - (2.0 * t - 1.0).powi(2)).max(0.0) * arrow.arc_height;
            tf.translation = Vec3::new(pos.x, pos.y + arc, pos.z + arc * 0.002);

            if matches!(arrow.kind, ArrowProjectileKind::Dynamite) {
                let frame = ((DYNAMITE_FRAMES - 1) as f32 * t).round() as usize;
                sprite.image = combat_assets.dynamite.clone();
                sprite.texture_atlas = Some(TextureAtlas {
                    layout: combat_assets.dynamite_layout.clone(),
                    index: frame.min(DYNAMITE_FRAMES - 1),
                });
            }

            let velocity = arrow.end.truncate() - arrow.start.truncate();
            if velocity.length_squared() > 0.0001 {
                let angle = velocity.y.atan2(velocity.x);
                tf.rotation = Quat::from_rotation_z(angle);
            }
        }

        if arrow.timer.is_finished() {
            let impact_result = target_state
                .get(arrow.target)
                .ok()
                .and_then(|(target_tf, hp)| {
                    if hp.current == 0 {
                        return None;
                    }
                    let target_pos =
                        target_tf.translation + Vec3::new(0.0, CELL_SIZE.y * 0.18, 0.04);
                    (target_pos.truncate().distance(arrow.end.truncate()) <= ARROW_HIT_RADIUS)
                        .then_some(target_pos)
                });
            let hit_target = impact_result.is_some();
            let impact_pos = impact_result.unwrap_or(arrow.fallback_end);
            let velocity_dir = match linvel {
                Some(lv) if lv.0.length_squared() > 1e-8 => lv.0,
                _ => arrow.end.truncate() - arrow.start.truncate(),
            };
            let arrow_damage_target =
                if hit_target && !matches!(arrow.kind, ArrowProjectileKind::Dynamite) {
                    Some(arrow.target)
                } else {
                    None
                };
            finalize_arrow_projectile(
                &mut commands,
                &mut damage,
                &mut dust,
                &combat_assets,
                &tilemap,
                &grid,
                &npc_targets,
                &building_targets,
                &animal_targets,
                &buildings_q,
                entity,
                &arrow,
                impact_pos,
                velocity_dir,
                hit_target,
                arrow_damage_target,
            );
        }
    }
}

/// Столкновения снарядов с боевыми хитбоксами (Avian): ранний взрыв/попадание.
pub fn projectile_collision_outcomes(
    mut commands: Commands,
    mut collision_reader: MessageReader<CollisionStart>,
    mut damage: MessageWriter<DamageEvent>,
    mut dust: MessageWriter<GroundDustBurstEvent>,
    tilemap: Res<TileMap>,
    grid: Res<MapGridDimensions>,
    combat_assets: Res<CombatAssets>,
    projectiles: Query<(Entity, &ArrowProjectile, &Transform, &LinearVelocity), With<ArrowProjectile>>,
    hitboxes: Query<(), With<CombatHitbox>>,
    hp_q: Query<&Hp>,
    buildings_q: Query<(), With<Building>>,
    npc_targets: Query<(Entity, &PlayerId, &Transform), (With<Npc>, Without<ArrowProjectile>)>,
    building_targets: Query<
        (Entity, &PlayerId, &Transform),
        (With<Building>, Without<ArrowProjectile>),
    >,
    animal_targets: Query<(Entity, &Transform, Option<&TamedBy>), (With<Animal>, Without<Npc>)>,
) {
    for ev in collision_reader.read() {
        let (proj_e, other) =
            if projectiles.get(ev.collider1).is_ok() && hitboxes.get(ev.collider2).is_ok() {
                (ev.collider1, ev.collider2)
            } else if projectiles.get(ev.collider2).is_ok() && hitboxes.get(ev.collider1).is_ok() {
                (ev.collider2, ev.collider1)
            } else {
                continue;
            };

        let Ok((_, arrow, tf, lv)) = projectiles.get(proj_e) else {
            continue;
        };
        if arrow.source == Some(other) {
            continue;
        }
        if hp_q.get(other).is_err() {
            continue;
        }

        let impact_pos = tf.translation;
        let velocity_dir = lv.0;
        let hit_target = true;

        if matches!(arrow.kind, ArrowProjectileKind::Dynamite) {
            finalize_arrow_projectile(
                &mut commands,
                &mut damage,
                &mut dust,
                &combat_assets,
                &tilemap,
                &grid,
                &npc_targets,
                &building_targets,
                &animal_targets,
                &buildings_q,
                proj_e,
                arrow,
                impact_pos,
                velocity_dir,
                hit_target,
                None,
            );
            continue;
        }

        let arrow_damage_target = Some(other);
        finalize_arrow_projectile(
            &mut commands,
            &mut damage,
            &mut dust,
            &combat_assets,
            &tilemap,
            &grid,
            &npc_targets,
            &building_targets,
            &animal_targets,
            &buildings_q,
            proj_e,
            arrow,
            impact_pos,
            velocity_dir,
            hit_target,
            arrow_damage_target,
        );
    }
}

fn dynamite_damage_at_cell_distance(
    base_damage: u32,
    impact_cell: IVec2,
    target_cell: IVec2,
) -> Option<u32> {
    let delta = target_cell - impact_cell;
    let chebyshev_distance = delta.x.abs().max(delta.y.abs());
    match chebyshev_distance {
        0 => Some(base_damage),
        1 => Some((base_damage / 2).max(1)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Resource, Default)]
    struct CapturedDamageEvents(Vec<DamageEvent>);

    fn capture_damage_events(
        mut reader: MessageReader<DamageEvent>,
        mut captured: ResMut<CapturedDamageEvents>,
    ) {
        captured.0.extend(reader.read().copied());
    }

    fn test_combat_assets() -> CombatAssets {
        CombatAssets {
            arrow: Handle::default(),
            water_splash: Handle::default(),
            water_splash_layout: Handle::default(),
            fire_01: Handle::default(),
            fire_01_layout: Handle::default(),
            fire_02: Handle::default(),
            fire_02_layout: Handle::default(),
            fire_03: Handle::default(),
            fire_03_layout: Handle::default(),
            dynamite: Handle::default(),
            dynamite_layout: Handle::default(),
        }
    }

    #[test]
    fn dynamite_splash_hits_center_and_adjacent_cells_without_faction_filtering() {
        let mut app = App::new();
        app.insert_resource(Time::<()>::default());
        app.insert_resource(TileMap {
            width: 6,
            height: 6,
            tiles: vec![TileKind::Grass; 36],
        });
        app.insert_resource(test_combat_assets());
        app.init_resource::<CapturedDamageEvents>();
        app.add_message::<DamageEvent>();
        app.add_systems(
            Update,
            (animate_arrow_projectiles, capture_damage_events).chain(),
        );

        let owner = PlayerId(1);
        let source = app
            .world_mut()
            .spawn((
                Npc,
                owner,
                Transform::from_translation(Vec3::new(80.0, 80.0, 0.0)),
                Hp::full(100),
            ))
            .id();
        let center_target = app
            .world_mut()
            .spawn((
                Npc,
                PlayerId(2),
                Transform::from_translation(Vec3::new(88.0, 88.0, 0.0)),
                Hp::full(100),
            ))
            .id();
        let adjacent_target = app
            .world_mut()
            .spawn((
                Npc,
                owner,
                Transform::from_translation(Vec3::new(120.0, 88.0, 0.0)),
                Hp::full(100),
            ))
            .id();
        let far_target = app
            .world_mut()
            .spawn((
                Npc,
                PlayerId(3),
                Transform::from_translation(Vec3::new(152.0, 88.0, 0.0)),
                Hp::full(100),
            ))
            .id();

        let impact_pos = Vec3::new(88.0, 88.0, 0.04);
        let mut timer = Timer::from_seconds(0.01, TimerMode::Once);
        timer.tick(std::time::Duration::from_secs_f32(0.02));
        app.world_mut().spawn((
            ArrowProjectile {
                source: Some(source),
                target: center_target,
                damage: 8,
                start: Vec3::ZERO,
                end: impact_pos,
                fallback_end: impact_pos,
                arc_height: 0.0,
                kind: ArrowProjectileKind::Dynamite,
                timer,
            },
            Transform::default(),
            Sprite::default(),
        ));

        app.update();

        let captured = &app.world().resource::<CapturedDamageEvents>().0;
        let damage_by_target = captured
            .iter()
            .map(|event| (event.target, event.amount))
            .collect::<std::collections::HashMap<_, _>>();

        assert_eq!(damage_by_target.get(&source), Some(&8));
        assert_eq!(damage_by_target.get(&center_target), Some(&8));
        assert_eq!(damage_by_target.get(&adjacent_target), Some(&4));
        assert!(!damage_by_target.contains_key(&far_target));
    }
}

pub fn apply_damage(
    mut commands: Commands,
    mut damage: MessageReader<DamageEvent>,
    mut audio_events: MessageWriter<GameplayAudioEvent>,
    mut memory_events: MessageWriter<NpcMemoryEvent>,
    mut hp_q: Query<&mut Hp>,
    building_q: Query<(), With<Building>>,
    npc_state_q: Query<(&NpcKind, Option<&NpcAnimation>), With<Npc>>,
    classes_q: Query<&RelationClass>,
    mut relations_q: Query<&mut Relations>,
    mut flash_q: ParamSet<(Query<&mut SpriteFlash>, Query<&Sprite>)>,
) {
    for event in damage.read() {
        if event.amount == 0 {
            continue;
        }
        let Ok(mut hp) = hp_q.get_mut(event.target) else {
            continue;
        };
        let effective_damage = adjusted_incoming_damage(event.target, event.amount, &npc_state_q);
        hp.current = hp.current.saturating_sub(effective_damage);
        audio_events.write(if building_q.get(event.target).is_ok() {
            GameplayAudioEvent::WoodHit
        } else {
            GameplayAudioEvent::PunchHit
        });

        if let Ok(mut flash) = flash_q.p0().get_mut(event.target) {
            flash.timer.reset();
        } else if let Ok(sprite) = flash_q.p1().get(event.target) {
            commands
                .entity(event.target)
                .insert(SpriteFlash::damage(sprite.color));
        }

        if matches!(npc_state_q.get(event.target), Ok((NpcKind::Goblin, _))) {
            commands
                .entity(event.target)
                .insert(NpcHurtFx::new_goblin());
        }

        if let Some(source) = event.source {
            if source != event.target {
                if npc_state_q.get(event.target).is_ok() {
                    memory_events.write(NpcMemoryEvent {
                        target: event.target,
                        kind: NpcMemoryKind::WasAttacked,
                        subject: Some(source),
                        intensity: (effective_damage as f32 / 10.0).clamp(0.5, 2.5),
                        duration_hours: 18.0,
                        source: NpcMemorySource::Combat,
                    });
                }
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

pub fn despawn_dead(
    mut commands: Commands,
    mut audio_events: MessageWriter<GameplayAudioEvent>,
    mut occupancy: ResMut<MoverOccupancy>,
    map_root: Res<MapRootEntity>,
    npc_assets: Res<NpcAssets>,
    q: Query<(
        Entity,
        &Hp,
        Option<&Building>,
        Option<&GoldMine>,
        Option<&DeathDrops>,
        Option<&Transform>,
        Option<&MapCell>,
        Option<&SheepGridCell>,
        Option<&SheepBrain>,
        Has<Sheep>,
        Has<DestroyedBuilding>,
        Has<NpcBarrelExploding>,
        Option<&NpcKind>,
        Has<Bird>,
    )>,
) {
    for (
        entity,
        hp,
        building,
        gold_mine,
        death_drops,
        transform,
        npc_cell,
        sheep_cell,
        sheep_brain,
        is_sheep,
        destroyed,
        exploding,
        npc_kind,
        is_bird,
    ) in &q
    {
        if hp.current > 0 {
            continue;
        }

        if is_bird {
            continue;
        }

        if matches!(npc_kind, Some(NpcKind::Barrel)) {
            if let Some(cell) = npc_cell {
                occupancy.vacate(cell.0);
            }
            if !exploding {
                commands.entity(entity).insert(NpcBarrelExploding::new());
            }
            continue;
        }

        if let Some(gold_mine) = gold_mine {
            if !matches!(gold_mine.state, crate::gold::GoldMineState::Destroyed) {
                commands.entity(entity).insert(GoldMine::destroyed());
            }
            continue;
        }

        if let Some(building) = building {
            if matches!(
                building.kind,
                BuildingKind::Castle
                    | BuildingKind::House
                    | BuildingKind::Tent
                    | BuildingKind::OrcHouse
                    | BuildingKind::OrcTower
                    | BuildingKind::Tower
            ) {
                if !destroyed {
                    let mut entity_commands = commands.entity(entity);
                    entity_commands
                        .insert(DestroyedBuilding)
                        .remove::<BuildingBurning>();
                    audio_events.write(GameplayAudioEvent::BuildingCollapse);
                    if matches!(building.kind, BuildingKind::Castle) {
                        entity_commands.remove::<CastleCore>();
                    }
                    if matches!(
                        building.kind,
                        BuildingKind::House | BuildingKind::Tent | BuildingKind::OrcHouse
                    ) {
                        entity_commands.remove::<HouseResidence>();
                    }
                    if matches!(building.kind, BuildingKind::Tower | BuildingKind::OrcTower) {
                        entity_commands.remove::<TowerWatchpost>();
                    }
                }
                continue;
            }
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

        if matches!(npc_kind, Some(NpcKind::Goblin)) {
            if let Some(transform) = transform {
                let death_fx = commands
                    .spawn((
                        Name::new("GoblinDeathFx"),
                        GoblinDeathFx::new(),
                        crate::npcs::goblin::death_fx_sprite(&npc_assets),
                        YSort { base_z: 1.76 },
                        Transform::from_translation(transform.translation),
                    ))
                    .id();
                commands.entity(map_root.0).add_child(death_fx);
                spawn_world_item(
                    &mut commands,
                    map_root.0,
                    ItemKind::Skull,
                    1,
                    transform.translation + Vec3::new(0.0, -CELL_SIZE.y * 0.1, 0.0),
                );
            }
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
    spatial: SpatialQuery,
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
            if !can_see_target(
                &spatial,
                duck_pos,
                &effective_vision,
                duck_look,
                target_pos,
                duck_entity,
                entity,
            ) {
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
    spatial: SpatialQuery,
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
            if !can_see_target(
                &spatial,
                sheep_pos,
                &effective_vision,
                sheep_look,
                npc_pos,
                sheep_entity,
                entity,
            ) {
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
    _clock: Res<GameClock>,
    mut damage: MessageWriter<DamageEvent>,
    _faction_diplomacy: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    _faction_power: Query<(&PlayerId, &FactionPower), With<Player>>,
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
            Option<&Hunger>,
            &Sleep,
            &mut NpcMeleeAttack,
            Option<&EquippedTool>,
            Option<&NpcBarrelExploding>,
            Option<&NpcMeleeAttackPlan>,
        ),
        With<Npc>,
    >,
    buildings_q: Query<(Entity, &Transform, &PlayerId), With<Building>>,
) {
    for (
        npc_entity,
        _npc_tf,
        _npc_vision,
        npc_kind,
        _npc_look,
        _npc_owner,
        _npc_relations,
        skills,
        _hunger,
        sleep,
        mut attack,
        equipped,
        exploding,
        attack_plan,
    ) in &mut npcs
    {
        if sleep.sleeping
            || exploding.is_some()
            || matches!(npc_kind, NpcKind::Archer | NpcKind::Monk | NpcKind::Tnt)
        {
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
        if let Some(attack_plan) = attack_plan {
            let target = attack_plan.target;
            let melee_fx = match attack_plan.variant {
                crate::npcs::NpcMeleeFxVariant::BarrelOpen => NpcMeleeFx::new_barrel(),
                crate::npcs::NpcMeleeFxVariant::GoblinSword
                | crate::npcs::NpcMeleeFxVariant::GoblinAxe
                | crate::npcs::NpcMeleeFxVariant::GoblinHammer => {
                    NpcMeleeFx::new_goblin(attack_plan.variant)
                }
                crate::npcs::NpcMeleeFxVariant::Lancer => NpcMeleeFx::new_lancer(),
                crate::npcs::NpcMeleeFxVariant::Torch => NpcMeleeFx::new_torch(),
                crate::npcs::NpcMeleeFxVariant::WarriorAttack1
                | crate::npcs::NpcMeleeFxVariant::WarriorAttack2 => {
                    NpcMeleeFx::new_warrior(attack_plan.variant)
                }
            };
            commands.entity(npc_entity).insert(melee_fx);
            let building_bonus =
                if matches!(npc_kind, NpcKind::Torch) && buildings_q.get(target).is_ok() {
                    commands.entity(target).insert(BuildingBurning::new());
                    crate::npcs::torch_building_bonus_damage()
                } else {
                    0
                };
            damage.write(DamageEvent {
                source: Some(npc_entity),
                target,
                amount: damage_amount + building_bonus,
            });
        }
    }
}

pub fn release_pending_tnt_throws(
    mut commands: Commands,
    map_root: Res<MapRootEntity>,
    combat_assets: Res<CombatAssets>,
    mut q: Query<(Entity, &Transform, &NpcShootFx, &mut NpcPendingThrow), With<Npc>>,
) {
    for (entity, tf, shoot_fx, mut pending) in &mut q {
        if pending.released || shoot_fx.timer.elapsed_secs() < pending.release_after_secs {
            continue;
        }

        let start = tf.translation + Vec3::new(0.0, CELL_SIZE.y * 0.28, 0.04);
        let distance = start.truncate().distance(pending.end.truncate()).max(1.0);
        let flight_secs = (distance / ARROW_PROJECTILE_SPEED)
            .clamp(ARROW_PROJECTILE_MIN_SECS, ARROW_PROJECTILE_MAX_SECS);
        let arc_t = (distance / (CELL_SIZE.x * 6.0)).clamp(0.0, 1.0);
        let arc_height = ARROW_PROJECTILE_ARC_HEIGHT_MIN
            + (ARROW_PROJECTILE_ARC_HEIGHT_MAX - ARROW_PROJECTILE_ARC_HEIGHT_MIN)
                * arc_t.powf(0.85);
        let dir = (pending.end.truncate() - start.truncate()).normalize_or_zero();
        let rotation = if dir.length_squared() > 0.0001 {
            Quat::from_rotation_z(dir.y.atan2(dir.x))
        } else {
            Quat::IDENTITY
        };
        let v0 = ballistic_initial_velocity(
            start.truncate(),
            pending.end.truncate(),
            flight_secs,
            COMBAT_GRAVITY,
        );
        let projectile = commands
            .spawn((
                Name::new("DynamiteProjectile"),
                Sprite {
                    image: combat_assets.dynamite.clone(),
                    texture_atlas: Some(TextureAtlas {
                        layout: combat_assets.dynamite_layout.clone(),
                        index: 0,
                    }),
                    custom_size: Some(Vec2::splat(ARROW_PROJECTILE_WIDTH * 1.2)),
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
                RigidBody::Dynamic,
                Collider::circle(PROJECTILE_COLLIDER_RADIUS),
                CollisionEventsEnabled,
                LinearVelocity(v0),
                SweptCcd::default(),
                LockedAxes::ROTATION_LOCKED,
                ArrowProjectile {
                    source: Some(entity),
                    target: pending.target,
                    damage: pending.damage,
                    start,
                    end: pending.end,
                    fallback_end: pending.fallback_end,
                    arc_height,
                    kind: ArrowProjectileKind::Dynamite,
                    timer: Timer::from_seconds(flight_secs, TimerMode::Once),
                },
            ))
            .id();
        commands.entity(map_root.0).add_child(projectile);
        pending.released = true;
        commands.entity(entity).remove::<NpcPendingThrow>();
    }
}

pub fn npc_ranged_attack_targets(
    mut commands: Commands,
    time: Res<Time>,
    _clock: Res<GameClock>,
    map_root: Res<MapRootEntity>,
    combat_assets: Res<CombatAssets>,
    velocity_cache: Res<ProjectileVelocityCache>,
    _faction_diplomacy: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    _faction_power: Query<(&PlayerId, &FactionPower), With<Player>>,
    mut npcs: Query<
        (
            Entity,
            &Transform,
            &Vision,
            &LookDirection,
            &PlayerId,
            &NpcKind,
            &Relations,
            &NpcSkills,
            &Sleep,
            &mut Inventory,
            &mut NpcRangedAttack,
            Option<&StationedAt>,
            Option<&NpcRangedAttackPlan>,
        ),
        With<Npc>,
    >,
    active_towers: Query<
        (),
        (
            With<Building>,
            With<TowerWatchpost>,
            Without<BuildingUpgrade>,
        ),
    >,
    target_positions: Query<&Transform>,
) {
    for (
        npc_entity,
        npc_tf,
        _npc_vision,
        _npc_look,
        npc_owner,
        npc_kind,
        _npc_relations,
        skills,
        sleep,
        mut inventory,
        mut attack,
        stationed_at,
        attack_plan,
    ) in &mut npcs
    {
        if sleep.sleeping || inventory.count(attack.ammo_kind) < attack.ammo_per_shot {
            continue;
        }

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
        if let Some(attack_plan) = attack_plan {
            let target = attack_plan.target;
            let missing = inventory.remove_item(attack.ammo_kind, attack.ammo_per_shot);
            if missing == 0 {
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
                if matches!(npc_kind, NpcKind::Tnt) {
                    commands.entity(npc_entity).insert((
                        NpcShootFx::new_tnt(),
                        NpcPendingThrow {
                            target,
                            owner: *npc_owner,
                            damage: damage_amount,
                            end: tracked_end,
                            fallback_end,
                            release_after_secs: crate::npcs::tnt_throw_release_secs(),
                            released: false,
                        },
                    ));
                    continue;
                }
                commands.entity(npc_entity).insert(NpcShootFx::new_archer());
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
                let v0 = ballistic_initial_velocity(
                    start.truncate(),
                    tracked_end.truncate(),
                    flight_secs,
                    COMBAT_GRAVITY,
                );
                let arrow_entity = commands
                    .spawn((
                        Name::new("ArrowProjectile"),
                        Sprite {
                            image: combat_assets.arrow.clone(),
                            custom_size: Some(Vec2::new(
                                ARROW_PROJECTILE_WIDTH,
                                ARROW_PROJECTILE_WIDTH * 0.42,
                            )),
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
                        RigidBody::Dynamic,
                        Collider::circle(PROJECTILE_COLLIDER_RADIUS),
                        CollisionEventsEnabled,
                        LinearVelocity(v0),
                        SweptCcd::default(),
                        LockedAxes::ROTATION_LOCKED,
                        ArrowProjectile {
                            source: Some(npc_entity),
                            target,
                            damage: damage_amount,
                            start,
                            end: tracked_end,
                            fallback_end,
                            arc_height,
                            kind: attack_plan.projectile_kind,
                            timer: Timer::from_seconds(flight_secs, TimerMode::Once),
                        },
                    ))
                    .id();
                commands.entity(map_root.0).add_child(arrow_entity);
            }
        }
    }
}

pub(crate) fn ally_needs_help(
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
