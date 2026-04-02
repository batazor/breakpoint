//! Avian 2D: коллайдеры для боевых попаданий и общие настройки симуляции.

use avian2d::prelude::*;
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
