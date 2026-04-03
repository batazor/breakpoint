//! Подсветка клеток пути выбранного NPC (`NpcWaypointPath`).

use bevy::prelude::*;

use crate::grid_highlight::GridHighlightHandles;
use crate::hud::SelectedActor;
use crate::map::{MapGridDimensions, MapRootEntity, cell_center_local, world_pos_to_cell};
use crate::navigation::{NpcWaypointPath, path_cell_line};

#[derive(Component)]
pub struct PathHighlightTile;

/// Клетки вдоль линий между waypoints + цель.
fn collect_path_cells(path: &NpcWaypointPath, grid: &MapGridDimensions) -> Vec<IVec2> {
    use std::collections::HashSet;

    let mut set: HashSet<IVec2> = HashSet::new();
    let wps: Vec<Vec2> = path.waypoints.iter().copied().collect();
    if wps.is_empty() {
        if let Some(c) = world_pos_to_cell(path.goal_position, grid) {
            set.insert(c);
        }
        return set.into_iter().collect();
    }

    let mut prev = world_pos_to_cell(wps[0], grid);
    if let Some(c) = prev {
        set.insert(c);
    }
    for i in 1..wps.len() {
        let next = world_pos_to_cell(wps[i], grid);
        if let (Some(a), Some(b)) = (prev, next) {
            for c in path_cell_line(a, b) {
                set.insert(c);
            }
        }
        prev = next;
    }
    if let Some(c) = world_pos_to_cell(path.goal_position, grid) {
        set.insert(c);
    }
    set.into_iter().collect()
}

pub fn sync_unit_path_highlights(
    mut commands: Commands,
    map_root: Res<MapRootEntity>,
    handles: Option<Res<GridHighlightHandles>>,
    selected: Res<SelectedActor>,
    grid: Res<MapGridDimensions>,
    path_q: Query<&NpcWaypointPath>,
    mut prev: Local<Vec<Entity>>,
) {
    for e in prev.iter() {
        commands.entity(*e).despawn();
    }
    prev.clear();

    let Some(handles) = handles.as_ref() else {
        return;
    };

    let Some(actor) = selected.0 else {
        return;
    };
    let Ok(path) = path_q.get(actor) else {
        return;
    };

    let cells = collect_path_cells(path, &grid);
    for cell in cells {
        let id = commands
            .spawn((
                Name::new("PathHighlightTile"),
                PathHighlightTile,
                Mesh2d(handles.cell_quad.clone()),
                MeshMaterial2d(handles.path_material.clone()),
                Transform::from_translation(cell_center_local(cell, &grid).extend(1.8)),
                Visibility::Visible,
            ))
            .id();
        commands.entity(map_root.0).add_child(id);
        prev.push(id);
    }
}
