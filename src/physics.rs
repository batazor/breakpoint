//! Avian 2D: коллайдеры для боевых попаданий и общие настройки симуляции.

use avian2d::{math::Dir, prelude::*};
use bevy::prelude::*;

use crate::animals::Animal;
use crate::buildings::Building;
use crate::map::CELL_SIZE;
use crate::npcs::Npc;

/// Гравитация для баллистики снарядов (пиксели/с²; стандартные 9.81 слишком малы для пиксельной сцены).
pub const COMBAT_GRAVITY: Vec2 = Vec2::new(0.0, -3200.0);

const HITBOX_RADIUS: f32 = CELL_SIZE.x * 0.45;

/// Маркер кинематического триггера попадания (NPC, здание, животное).
#[derive(Component, Clone, Copy, Debug)]
pub struct CombatHitbox;

pub fn combat_hitbox_bundle() -> impl Bundle {
    (
        CombatHitbox,
        RigidBody::Kinematic,
        Collider::circle(HITBOX_RADIUS),
        Sensor,
        CollisionEventsEnabled,
    )
}

/// Вешает боевые хитбоксы на сущности без физики (идемпотентно по `CombatHitbox`).
pub fn attach_combat_hitboxes(
    mut commands: Commands,
    npcs: Query<Entity, (With<Npc>, Without<CombatHitbox>)>,
    buildings: Query<Entity, (With<Building>, Without<CombatHitbox>)>,
    animals: Query<Entity, (With<Animal>, Without<CombatHitbox>)>,
) {
    for e in &npcs {
        commands.entity(e).insert(combat_hitbox_bundle());
    }
    for e in &buildings {
        commands.entity(e).insert(combat_hitbox_bundle());
    }
    for e in &animals {
        commands.entity(e).insert(combat_hitbox_bundle());
    }
}

/// Луч из `origin` к `target` (длина — расстояние до точки). Исключаем только наблюдателя.
/// Видимость: первое попадание должно быть коллайдером цели (боевой хитбокс здания/NPC/животного).
pub fn line_of_sight_clear(
    spatial: &SpatialQuery,
    origin: Vec2,
    target: Vec2,
    viewer: Entity,
    target_entity: Entity,
) -> bool {
    let delta = target - origin;
    let dist_sq = delta.length_squared();
    if dist_sq <= 1e-6 {
        return true;
    }
    let dist = delta.length();
    let dir = delta / dist;
    let Ok(direction) = Dir::from_xy(dir.x, dir.y) else {
        return true;
    };
    let filter = SpatialQueryFilter::from_excluded_entities([viewer]);
    match spatial.cast_ray(origin, direction, dist, true, &filter) {
        None => true,
        Some(hit) => hit.entity == target_entity,
    }
}
