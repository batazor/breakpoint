use bevy::prelude::*;
use game_types::{GameBalance, Vision};

use crate::{
    map::MapGridDimensions,
    npcs::{MapCell, Npc, NpcKind, NpcSkills},
    resources::PlayerId,
};

use super::constants::{ARCHERY_MIN_SHOOTING_CAP, BARRACKS_MIN_MELEE_CAP, TOWER_VISION_MULTIPLIER};
use super::types::{
    ArcheryRangeTraining, AssignedArcheryRange, AssignedBarracks, BarracksTraining, Building,
    BuildingFootprint, BuildingLevel, BuildingUpgrade, StationedAt, TowerWatchpost,
};

pub fn assign_npc_towers(
    towers: Query<(Entity, &PlayerId, &TowerWatchpost), (With<Building>, Without<BuildingUpgrade>)>,
    npcs: Query<(Entity, &PlayerId, &NpcKind, Option<&StationedAt>), With<Npc>>,
    mut commands: Commands,
) {
    let mut tower_slots: std::collections::HashMap<Entity, (PlayerId, usize, usize)> = towers
        .iter()
        .map(|(entity, owner, tower)| (entity, (*owner, tower.capacity as usize, 0)))
        .collect();

    let mut npc_entries = npcs.iter().collect::<Vec<_>>();
    npc_entries.sort_by_key(|(_, _, kind, _)| !matches!(kind, NpcKind::Archer));

    let mut desired_assignments = Vec::new();
    for (npc_entity, owner, _, stationed_at) in npc_entries {
        let assigned = stationed_at.and_then(|stationed| {
            let (tower_owner, capacity, used) = tower_slots.get_mut(&stationed.0)?;
            if *tower_owner != *owner || *used >= *capacity {
                return None;
            }
            *used += 1;
            Some(stationed.0)
        });
        desired_assignments.push((npc_entity, *owner, assigned));
    }

    for (_, owner, assigned) in &mut desired_assignments {
        if assigned.is_some() {
            continue;
        }
        if let Some((&tower_entity, (_, _, used))) = tower_slots
            .iter_mut()
            .find(|(_, (tower_owner, capacity, used))| *tower_owner == *owner && *used < *capacity)
        {
            *used += 1;
            *assigned = Some(tower_entity);
        }
    }

    for (npc_entity, _, assigned) in desired_assignments {
        if let Some(tower_entity) = assigned {
            commands
                .entity(npc_entity)
                .insert(StationedAt(tower_entity));
        } else {
            commands.entity(npc_entity).remove::<StationedAt>();
        }
    }
}

fn military_training_capacity(level: u8) -> usize {
    usize::from(level.max(1).saturating_add(1) / 2)
}

pub fn assign_archers_to_archery_ranges(
    grid: Res<MapGridDimensions>,
    archery_q: Query<
        (Entity, &PlayerId, &BuildingFootprint, &BuildingLevel),
        (
            With<Building>,
            With<ArcheryRangeTraining>,
            Without<BuildingUpgrade>,
        ),
    >,
    archers: Query<
        (
            Entity,
            &PlayerId,
            &NpcKind,
            &MapCell,
            Option<&AssignedArcheryRange>,
        ),
        With<Npc>,
    >,
    mut commands: Commands,
) {
    let mut slots = archery_q
        .iter()
        .map(|(entity, owner, footprint, level)| {
            (
                entity,
                *owner,
                footprint.center_world(&grid),
                military_training_capacity(level.0),
            )
        })
        .collect::<Vec<_>>();

    for (npc_entity, owner, kind, npc_cell, assigned) in &archers {
        if !matches!(kind, NpcKind::Archer) {
            continue;
        }

        let from = crate::map::cell_center_local(npc_cell.0, &grid);
        let best = slots
            .iter_mut()
            .filter(|(_, building_owner, _, remaining)| *building_owner == *owner && *remaining > 0)
            .min_by_key(|(_, _, target, _)| {
                ((target.x - from.x).abs() + (target.y - from.y).abs()) as i32
            })
            .map(|(entity, _, _, remaining)| {
                *remaining -= 1;
                *entity
            });

        match (assigned.map(|building| building.0), best) {
            (Some(current), Some(next)) if current == next => {}
            (_, Some(next)) => {
                commands
                    .entity(npc_entity)
                    .insert(AssignedArcheryRange(next));
            }
            (Some(_), None) => {
                commands.entity(npc_entity).remove::<AssignedArcheryRange>();
            }
            (None, None) => {}
        }
    }
}

pub fn assign_barracks_units(
    grid: Res<MapGridDimensions>,
    barracks_q: Query<
        (Entity, &PlayerId, &BuildingFootprint, &BuildingLevel),
        (
            With<Building>,
            With<BarracksTraining>,
            Without<BuildingUpgrade>,
        ),
    >,
    units: Query<
        (
            Entity,
            &PlayerId,
            &NpcKind,
            &MapCell,
            Option<&AssignedBarracks>,
        ),
        With<Npc>,
    >,
    mut commands: Commands,
) {
    let mut slots = barracks_q
        .iter()
        .map(|(entity, owner, footprint, level)| {
            (
                entity,
                *owner,
                footprint.center_world(&grid),
                military_training_capacity(level.0),
            )
        })
        .collect::<Vec<_>>();

    for (npc_entity, owner, kind, npc_cell, assigned) in &units {
        if !matches!(kind, NpcKind::Lancer | NpcKind::Warrior) {
            continue;
        }

        let from = crate::map::cell_center_local(npc_cell.0, &grid);
        let best = slots
            .iter_mut()
            .filter(|(_, barracks_owner, _, remaining)| *barracks_owner == *owner && *remaining > 0)
            .min_by_key(|(_, _, target, _)| {
                ((target.x - from.x).abs() + (target.y - from.y).abs()) as i32
            })
            .map(|(entity, _, _, remaining)| {
                *remaining -= 1;
                *entity
            });

        match (assigned.map(|b| b.0), best) {
            (Some(current), Some(next)) if current == next => {}
            (_, Some(next)) => {
                commands.entity(npc_entity).insert(AssignedBarracks(next));
            }
            (Some(_), None) => {
                commands.entity(npc_entity).remove::<AssignedBarracks>();
            }
            (None, None) => {}
        }
    }
}

pub fn sync_tower_watch_bonus(
    balance: Res<GameBalance>,
    towers: Query<
        (),
        (
            With<Building>,
            With<TowerWatchpost>,
            Without<BuildingUpgrade>,
        ),
    >,
    mut npcs: Query<(&mut Vision, Option<&StationedAt>), With<Npc>>,
) {
    for (mut vision, stationed_at) in &mut npcs {
        let stationed = stationed_at.is_some_and(|stationed| towers.get(stationed.0).is_ok());
        vision.radius = if stationed {
            balance.settler.vision_radius * TOWER_VISION_MULTIPLIER
        } else {
            balance.settler.vision_radius
        };
        vision.fov_deg = balance.settler.vision_fov_deg;
    }
}

pub fn train_npcs_at_archery_ranges(
    time: Res<Time>,
    ranges: Query<
        (Entity, &PlayerId, &BuildingLevel),
        (With<ArcheryRangeTraining>, Without<BuildingUpgrade>),
    >,
    mut npcs: Query<
        (
            &PlayerId,
            &NpcKind,
            Option<&AssignedArcheryRange>,
            &mut NpcSkills,
        ),
        With<Npc>,
    >,
    mut accum: Local<f32>,
) {
    *accum += time.delta_secs();
    if *accum < 1.0 {
        return;
    }
    *accum = 0.0;

    for (range_entity, owner, level) in &ranges {
        let level = level.0.clamp(0, 10);
        if level == 0 {
            continue;
        }
        let training_speed: f32 = 0.4 + level as f32 * 0.18;
        let training_cap = (ARCHERY_MIN_SHOOTING_CAP + level).min(10);
        let guaranteed_gain = training_speed.floor() as u8;
        let fractional = training_speed.fract();

        for (npc_owner, kind, assigned_range, mut skills) in &mut npcs {
            if *npc_owner != *owner
                || !matches!(kind, NpcKind::Archer)
                || assigned_range.is_none_or(|assigned| assigned.0 != range_entity)
                || skills.shooting >= training_cap
            {
                continue;
            }

            let mut gain = guaranteed_gain;
            if fractional > 0.0 {
                gain = gain.saturating_add(1);
            }
            skills.shooting = skills
                .shooting
                .saturating_add(gain)
                .min(training_cap)
                .min(10);
        }
    }
}

pub fn train_npcs_at_barracks(
    time: Res<Time>,
    barracks_q: Query<
        (Entity, &PlayerId, &BuildingLevel),
        (With<BarracksTraining>, Without<BuildingUpgrade>),
    >,
    mut npcs: Query<
        (
            &PlayerId,
            &NpcKind,
            Option<&AssignedBarracks>,
            &mut NpcSkills,
        ),
        With<Npc>,
    >,
    mut accum: Local<f32>,
) {
    *accum += time.delta_secs();
    if *accum < 1.0 {
        return;
    }
    *accum = 0.0;

    for (barracks_entity, owner, level) in &barracks_q {
        let level = level.0.clamp(0, 10);
        if level == 0 {
            continue;
        }
        let training_speed: f32 = 0.35 + level as f32 * 0.16;
        let training_cap = (BARRACKS_MIN_MELEE_CAP + level).min(10);
        let guaranteed_gain = training_speed.floor() as u8;
        let fractional = training_speed.fract();

        for (npc_owner, kind, assigned_barracks, mut skills) in &mut npcs {
            if *npc_owner != *owner
                || !matches!(kind, NpcKind::Lancer | NpcKind::Warrior)
                || assigned_barracks.is_none_or(|assigned| assigned.0 != barracks_entity)
                || skills.melee >= training_cap
            {
                continue;
            }

            let mut gain = guaranteed_gain;
            if fractional > 0.0 {
                gain = gain.saturating_add(1);
            }
            skills.melee = skills.melee.saturating_add(gain).min(training_cap).min(10);
        }
    }
}
