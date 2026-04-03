//! Avian 2D: коллайдеры для боевых попаданий и общие настройки симуляции.

use avian2d::{math::Dir, prelude::*};
use bevy::prelude::*;

use crate::animals::Animal;
use crate::buildings::{
    Building, BuildingFootprint, ConstructionSite, DestroyedBuilding,
};
use crate::map::CELL_SIZE;
use crate::npcs::Npc;

/// Гравитация для баллистики снарядов (пиксели/с²; стандартные 9.81 слишком малы для пиксельной сцены).
pub const COMBAT_GRAVITY: Vec2 = Vec2::new(0.0, -3200.0);

const HITBOX_RADIUS: f32 = CELL_SIZE.x * 0.45;

/// Слой статических препятствий (здания, стройплощадки) для move-and-slide NPC.
pub(crate) const GAME_LAYER_WORLD_BLOCK: LayerMask = LayerMask(1 << 1);
/// Твёрдый коллайдер персонажа: взаимодействует только с [`GAME_LAYER_WORLD_BLOCK`], не с другими NPC.
pub(crate) const GAME_LAYER_CHARACTER_SOLID: LayerMask = LayerMask(1 << 2);

/// Маркер кинематического триггера попадания (NPC, здание, животное).
#[derive(Component, Clone, Copy, Debug)]
pub struct CombatHitbox;

/// Дочерний не-sensor коллайдер для скольжения по статике (родитель — NPC с `RigidBody`).
#[derive(Component, Clone, Copy, Debug)]
pub struct NpcMovementSlideCollider;

/// Ссылка на дочерний коллайдер [`NpcMovementSlideCollider`].
#[derive(Component, Clone, Copy, Debug)]
pub struct NpcMovementSlideChild(pub Entity);

/// Маркер: на здание/стройплощадку уже добавлен статический блок для NPC.
#[derive(Component, Clone, Copy, Debug)]
pub struct BuildingPhysicsBlock;

#[derive(Component, Clone, Copy, Debug)]
struct MapStaticBlock;

pub fn combat_hitbox_bundle() -> impl Bundle {
    (
        CombatHitbox,
        RigidBody::Kinematic,
        Collider::circle(HITBOX_RADIUS),
        Sensor,
        CollisionEventsEnabled,
    )
}

fn npc_movement_slide_bundle() -> impl Bundle {
    (
        NpcMovementSlideCollider,
        Collider::circle(HITBOX_RADIUS),
        CollisionLayers::new(GAME_LAYER_CHARACTER_SOLID, GAME_LAYER_WORLD_BLOCK),
        Transform::default(),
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
        let child = commands.spawn(npc_movement_slide_bundle()).id();
        commands.entity(e).add_child(child);
        commands.entity(e).insert(NpcMovementSlideChild(child));
    }
    for e in &buildings {
        commands.entity(e).insert(combat_hitbox_bundle());
    }
    for e in &animals {
        commands.entity(e).insert(combat_hitbox_bundle());
    }
}

/// Прямоугольные статические коллайдеры по отпечатку зданий и стройплощадок (для скольжения NPC).
pub fn sync_building_block_colliders(
    mut commands: Commands,
    q: Query<
        (Entity, &BuildingFootprint),
        (
            Or<(With<Building>, With<ConstructionSite>)>,
            With<Transform>,
            Without<BuildingPhysicsBlock>,
            Without<DestroyedBuilding>,
        ),
    >,
) {
    for (entity, footprint) in &q {
        let size = footprint.size.as_vec2() * CELL_SIZE;
        let child = commands
            .spawn((
                MapStaticBlock,
                RigidBody::Static,
                Collider::rectangle(size.x, size.y),
                CollisionLayers::new(GAME_LAYER_WORLD_BLOCK, GAME_LAYER_CHARACTER_SOLID),
                Transform::default(),
            ))
            .id();
        commands.entity(entity).add_child(child);
        commands.entity(entity).insert(BuildingPhysicsBlock);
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
