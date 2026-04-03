use avian2d::prelude::SpatialQuery;
use bevy::prelude::*;
use game_types::{LookDirection, Vision};

use crate::{
    animals::{Animal, AnimalKind},
    hud::HudPointerBlock,
    map::{HoveredCell, MapGridDimensions, cell_center_local, world_pos_to_cell},
    npcs::{MapCell, Npc},
    physics::line_of_sight_clear,
};

const VISION_ARC_SEGMENTS: usize = 18;

#[derive(Resource, Default)]
pub struct HoveredActor(pub Option<Entity>);

pub fn can_see_point(origin: Vec2, vision: &Vision, look: &LookDirection, target: Vec2) -> bool {
    let to_target = target - origin;
    let distance_sq = to_target.length_squared();
    if distance_sq <= 0.0001 {
        return true;
    }
    if distance_sq > vision.radius * vision.radius {
        return false;
    }

    let forward = look.normalized_or(Vec2::Y);
    let direction = to_target.normalize_or_zero();
    let half_fov_cos = (vision.fov_deg.to_radians() * 0.5).cos();
    forward.dot(direction) >= half_fov_cos
}

/// Дальность и FOV как в [`can_see_point`], плюс проверка луча по коллайдерам Avian (стены, здания, другие акторы).
pub fn can_see_target(
    spatial: &SpatialQuery,
    origin: Vec2,
    vision: &Vision,
    look: &LookDirection,
    target: Vec2,
    viewer: Entity,
    target_entity: Entity,
) -> bool {
    if !can_see_point(origin, vision, look, target) {
        return false;
    }
    line_of_sight_clear(spatial, origin, target, viewer, target_entity)
}

pub fn clear_invalid_hovered_actor(
    mut hovered_actor: ResMut<HoveredActor>,
    npcs: Query<(), With<Npc>>,
    animals: Query<(), With<Animal>>,
) {
    if let Some(entity) = hovered_actor.0
        && npcs.get(entity).is_err()
        && animals.get(entity).is_err()
    {
        hovered_actor.0 = None;
    }
}

pub fn update_hovered_actor(
    hud_block: Res<HudPointerBlock>,
    hovered: Res<HoveredCell>,
    grid: Res<MapGridDimensions>,
    mut hovered_actor: ResMut<HoveredActor>,
    npcs: Query<(Entity, &MapCell), With<Npc>>,
    animals: Query<(Entity, &Transform), (With<Animal>, Without<Npc>)>,
) {
    if hud_block.0 {
        hovered_actor.0 = None;
        return;
    }

    let Some(cell) = hovered.0 else {
        hovered_actor.0 = None;
        return;
    };

    // Пока клетка под курсором и блок HUD не менялись, достаточно проверить прошлый актор (O(1)).
    // Полный перебор нужен при смене клетки/блока или если актор ушёл с клетки.
    if !hovered.is_changed() && !hud_block.is_changed() {
        if let Some(prev) = hovered_actor.0 {
            if npcs
                .get(prev)
                .is_ok_and(|(_, npc_cell)| npc_cell.0 == cell)
            {
                return;
            }
            if animals
                .get(prev)
                .is_ok_and(|(_, tf)| {
                    world_pos_to_cell(tf.translation.truncate(), &grid) == Some(cell)
                })
            {
                return;
            }
        }
    }

    let hovered_world = cell_center_local(cell, &grid);
    let npc_hit = npcs
        .iter()
        .find(|(_, npc_cell)| npc_cell.0 == cell)
        .map(|(entity, _)| entity);
    let animal_hit = animals
        .iter()
        .filter(|(_, tf)| world_pos_to_cell(tf.translation.truncate(), &grid) == Some(cell))
        .min_by(|(_, a), (_, b)| {
            hovered_world
                .distance_squared(a.translation.truncate())
                .total_cmp(&hovered_world.distance_squared(b.translation.truncate()))
        })
        .map(|(entity, _)| entity);

    hovered_actor.0 = npc_hit.or(animal_hit);
}

pub fn draw_hovered_actor_vision(
    hovered_actor: Res<HoveredActor>,
    mut gizmos: Gizmos,
    q: Query<(
        &Transform,
        &Vision,
        &LookDirection,
        Option<&Npc>,
        Option<&AnimalKind>,
    )>,
) {
    let Some(entity) = hovered_actor.0 else {
        return;
    };
    let Ok((tf, vision, look, npc, animal_kind)) = q.get(entity) else {
        return;
    };

    let center = tf.translation.truncate();
    let forward = look.normalized_or(Vec2::Y);
    let base_angle = forward.y.atan2(forward.x);
    let half_angle = vision.fov_deg.to_radians() * 0.5;
    let color = if npc.is_some() {
        Color::srgba(1.0, 0.84, 0.35, 0.95)
    } else if matches!(animal_kind, Some(AnimalKind::Duck)) {
        Color::srgba(0.55, 0.92, 1.0, 0.95)
    } else if matches!(animal_kind, Some(AnimalKind::Cat)) {
        Color::srgba(1.0, 0.76, 0.46, 0.95)
    } else if matches!(animal_kind, Some(AnimalKind::Rat)) {
        Color::srgba(0.82, 0.76, 0.66, 0.95)
    } else if matches!(animal_kind, Some(AnimalKind::Mouse)) {
        Color::srgba(0.74, 0.84, 0.92, 0.95)
    } else if matches!(animal_kind, Some(AnimalKind::Bird)) {
        Color::srgba(0.98, 0.92, 0.56, 0.95)
    } else if matches!(animal_kind, Some(AnimalKind::Sheep)) {
        Color::srgba(0.78, 1.0, 0.72, 0.95)
    } else {
        Color::WHITE
    };

    gizmos.circle_2d(center, 6.0, color);
    let left_dir = Vec2::from_angle(base_angle - half_angle);
    let right_dir = Vec2::from_angle(base_angle + half_angle);
    gizmos.line_2d(center, center + forward * vision.radius, color);
    gizmos.line_2d(center, center + left_dir * vision.radius, color);
    gizmos.line_2d(center, center + right_dir * vision.radius, color);

    let mut previous = center + left_dir * vision.radius;
    for step in 1..=VISION_ARC_SEGMENTS {
        let t = step as f32 / VISION_ARC_SEGMENTS as f32;
        let angle = base_angle - half_angle + t * (half_angle * 2.0);
        let point = center + Vec2::from_angle(angle) * vision.radius;
        gizmos.line_2d(previous, point, color);
        previous = point;
    }
}
