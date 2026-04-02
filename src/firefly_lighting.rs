use bevy::prelude::*;
use bevy_firefly::prelude::*;

use crate::{
    UpdatePhase,
    asset_loading::in_playing_state,
    buildings::{Building, BuildingFootprint, BuildingKind, CampfireLightSource},
    gatherables::WoodSource,
    map::CELL_SIZE,
    npcs::{Npc, NpcKind},
    rocks::Rock,
    time_of_day::GameClock,
    trees::Tree,
};

const DAY_AMBIENT_BRIGHTNESS: f32 = 0.60;
const NIGHT_AMBIENT_BRIGHTNESS: f32 = 0.12;
const CAMPFIRE_BASE_INTENSITY: f32 = 1.4;
const CAMPFIRE_BASE_INNER_RANGE_FACTOR: f32 = 0.32;
const CAMPFIRE_BASE_RANGE_FACTOR: f32 = 1.35;
const TORCH_LIGHT_INTENSITY: f32 = 1.05;
const TORCH_LIGHT_RANGE: f32 = CELL_SIZE.x * 2.3;
const TORCH_LIGHT_INNER_RANGE: f32 = CELL_SIZE.x * 0.6;
const TREE_OCCLUDER_WIDTH: f32 = CELL_SIZE.x * 0.95;
const TREE_OCCLUDER_HEIGHT: f32 = CELL_SIZE.y * 0.95;
const STUMP_OCCLUDER_WIDTH: f32 = CELL_SIZE.x * 0.45;
const STUMP_OCCLUDER_HEIGHT: f32 = CELL_SIZE.y * 0.32;
const ROCK_OCCLUDER_WIDTH: f32 = CELL_SIZE.x * 0.78;
const ROCK_OCCLUDER_HEIGHT: f32 = CELL_SIZE.y * 0.52;
const NPC_OCCLUDER_WIDTH: f32 = CELL_SIZE.x * 0.42;
const NPC_OCCLUDER_HEIGHT: f32 = CELL_SIZE.y * 0.72;

pub struct BreakpointLightingPlugin;

impl Plugin for BreakpointLightingPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FireflyPlugin)
            .add_systems(Update, attach_firefly_to_cameras.run_if(in_playing_state))
            .add_systems(
                Update,
                (
                    sync_firefly_camera_config,
                    sync_building_firefly_occluders,
                    sync_campfire_firefly_lights,
                    sync_tree_firefly_occluders,
                    sync_rock_firefly_occluders,
                    sync_npc_firefly_occluders,
                    sync_torch_firefly_lights,
                )
                    .in_set(UpdatePhase::Visuals)
                    .run_if(in_playing_state),
            );
    }
}

#[derive(Component)]
struct CampfireFireflyLight;

#[derive(Component)]
struct BuildingFireflyOccluder;

#[derive(Component)]
struct TreeFireflyOccluder;

#[derive(Component)]
struct RockFireflyOccluder;

#[derive(Component)]
struct NpcFireflyOccluder;

#[derive(Component)]
struct TorchFireflyLight;

fn attach_firefly_to_cameras(
    mut commands: Commands,
    cameras: Query<Entity, (With<Camera2d>, Without<FireflyConfig>)>,
) {
    for entity in &cameras {
        commands.entity(entity).insert(default_firefly_config(1.0));
    }
}

fn sync_firefly_camera_config(
    clock: Res<GameClock>,
    mut cameras: Query<&mut FireflyConfig, With<Camera2d>>,
) {
    let daylight = clock.daylight_factor().clamp(0.0, 1.0);
    for mut config in &mut cameras {
        *config = default_firefly_config(daylight);
    }
}

fn sync_campfire_firefly_lights(
    mut commands: Commands,
    clock: Res<GameClock>,
    time: Res<Time>,
    campfires: Query<(Entity, &CampfireLightSource, Option<&Children>), With<Building>>,
    firefly_lights: Query<(), With<CampfireFireflyLight>>,
    mut point_lights: Query<&mut PointLight2d>,
) {
    let darkness = (1.0 - clock.daylight_factor()).clamp(0.0, 1.0);
    for (campfire, light, children) in &campfires {
        let mut light_entity = None;
        if let Some(children) = children {
            for child in children {
                if firefly_lights.get(*child).is_ok() {
                    light_entity = Some(*child);
                    break;
                }
            }
        }

        let entity = if let Some(entity) = light_entity {
            entity
        } else {
            let entity = commands
                .spawn((
                    Name::new("CampfireFireflyLight"),
                    CampfireFireflyLight,
                    PointLight2d {
                        color: Color::srgb(1.0, 0.62, 0.22),
                        intensity: 0.0,
                        range: light.radius * CAMPFIRE_BASE_RANGE_FACTOR,
                        inner_range: light.radius * CAMPFIRE_BASE_INNER_RANGE_FACTOR,
                        cast_shadows: true,
                        ..default()
                    },
                    Transform::from_translation(Vec3::new(0.0, 0.0, 0.03)),
                ))
                .id();
            commands.entity(campfire).add_child(entity);
            entity
        };

        let Ok(mut point_light) = point_lights.get_mut(entity) else {
            continue;
        };
        let pulse = 0.90 + 0.10 * (time.elapsed_secs() * 6.5).sin().abs();
        point_light.intensity = darkness * CAMPFIRE_BASE_INTENSITY * pulse;
        point_light.range = light.radius * CAMPFIRE_BASE_RANGE_FACTOR * pulse;
        point_light.inner_range = light.radius * CAMPFIRE_BASE_INNER_RANGE_FACTOR * pulse;
        point_light.color = Color::srgb(1.0, 0.58 + pulse * 0.10, 0.22);
    }
}

fn sync_building_firefly_occluders(
    mut commands: Commands,
    buildings: Query<(Entity, &Building, &BuildingFootprint, Option<&Children>)>,
    occluders: Query<(), With<BuildingFireflyOccluder>>,
) {
    for (building_entity, building, footprint, children) in &buildings {
        if !building_kind_uses_occluder(building.kind) {
            continue;
        }

        let mut has_occluder = false;
        if let Some(children) = children {
            for child in children {
                if occluders.get(*child).is_ok() {
                    has_occluder = true;
                    break;
                }
            }
        }
        if has_occluder {
            continue;
        }

        let size = footprint.size.as_vec2() * CELL_SIZE;
        let entity = commands
            .spawn((
                Name::new("BuildingFireflyOccluder"),
                BuildingFireflyOccluder,
                Occluder2d::rectangle(size.x, size.y),
                Transform::from_translation(Vec3::new(0.0, 0.0, 0.01)),
            ))
            .id();
        commands.entity(building_entity).add_child(entity);
    }
}

fn sync_tree_firefly_occluders(
    mut commands: Commands,
    trees: Query<(Entity, &WoodSource, Option<&Children>), With<Tree>>,
    occluders: Query<(), With<TreeFireflyOccluder>>,
) {
    for (tree_entity, wood, children) in &trees {
        let mut occluder_entity = None;
        if let Some(children) = children {
            for child in children {
                if occluders.get(*child).is_ok() {
                    occluder_entity = Some(*child);
                    break;
                }
            }
        }

        let (width, height) = if wood.wood_left <= 50 {
            (STUMP_OCCLUDER_WIDTH, STUMP_OCCLUDER_HEIGHT)
        } else {
            (TREE_OCCLUDER_WIDTH, TREE_OCCLUDER_HEIGHT)
        };

        if let Some(entity) = occluder_entity {
            commands
                .entity(entity)
                .insert(Occluder2d::rectangle(width, height));
            continue;
        }

        let entity = commands
            .spawn((
                Name::new("TreeFireflyOccluder"),
                TreeFireflyOccluder,
                Occluder2d::rectangle(width, height),
                Transform::from_translation(Vec3::new(0.0, -CELL_SIZE.y * 0.08, 0.01)),
            ))
            .id();
        commands.entity(tree_entity).add_child(entity);
    }
}

fn sync_rock_firefly_occluders(
    mut commands: Commands,
    rocks: Query<(Entity, Option<&Children>), With<Rock>>,
    occluders: Query<(), With<RockFireflyOccluder>>,
) {
    for (rock_entity, children) in &rocks {
        let mut has_occluder = false;
        if let Some(children) = children {
            for child in children {
                if occluders.get(*child).is_ok() {
                    has_occluder = true;
                    break;
                }
            }
        }
        if has_occluder {
            continue;
        }

        let entity = commands
            .spawn((
                Name::new("RockFireflyOccluder"),
                RockFireflyOccluder,
                Occluder2d::round_rectangle(
                    ROCK_OCCLUDER_WIDTH,
                    ROCK_OCCLUDER_HEIGHT,
                    CELL_SIZE.x * 0.08,
                ),
                Transform::from_translation(Vec3::new(0.0, -CELL_SIZE.y * 0.02, 0.01)),
            ))
            .id();
        commands.entity(rock_entity).add_child(entity);
    }
}

fn sync_npc_firefly_occluders(
    mut commands: Commands,
    npcs: Query<(Entity, Option<&Children>), With<Npc>>,
    occluders: Query<(), With<NpcFireflyOccluder>>,
) {
    for (npc_entity, children) in &npcs {
        let mut has_occluder = false;
        if let Some(children) = children {
            for child in children {
                if occluders.get(*child).is_ok() {
                    has_occluder = true;
                    break;
                }
            }
        }
        if has_occluder {
            continue;
        }

        let entity = commands
            .spawn((
                Name::new("NpcFireflyOccluder"),
                NpcFireflyOccluder,
                Occluder2d::round_rectangle(
                    NPC_OCCLUDER_WIDTH,
                    NPC_OCCLUDER_HEIGHT,
                    CELL_SIZE.x * 0.08,
                ),
                Transform::from_translation(Vec3::new(0.0, CELL_SIZE.y * 0.06, 0.01)),
            ))
            .id();
        commands.entity(npc_entity).add_child(entity);
    }
}

fn sync_torch_firefly_lights(
    mut commands: Commands,
    clock: Res<GameClock>,
    time: Res<Time>,
    torches: Query<(Entity, &NpcKind, Option<&Children>), With<Npc>>,
    lights: Query<(), With<TorchFireflyLight>>,
    mut point_lights: Query<&mut PointLight2d>,
) {
    let darkness = (1.0 - clock.daylight_factor()).clamp(0.0, 1.0);
    for (npc_entity, kind, children) in &torches {
        if !matches!(kind, NpcKind::Torch) {
            continue;
        }

        let mut light_entity = None;
        if let Some(children) = children {
            for child in children {
                if lights.get(*child).is_ok() {
                    light_entity = Some(*child);
                    break;
                }
            }
        }

        let entity = if let Some(entity) = light_entity {
            entity
        } else {
            let entity = commands
                .spawn((
                    Name::new("TorchFireflyLight"),
                    TorchFireflyLight,
                    PointLight2d {
                        color: Color::srgb(1.0, 0.58, 0.20),
                        intensity: 0.0,
                        range: TORCH_LIGHT_RANGE,
                        inner_range: TORCH_LIGHT_INNER_RANGE,
                        cast_shadows: true,
                        ..default()
                    },
                    Transform::from_translation(Vec3::new(0.0, CELL_SIZE.y * 0.28, 0.03)),
                ))
                .id();
            commands.entity(npc_entity).add_child(entity);
            entity
        };

        let Ok(mut point_light) = point_lights.get_mut(entity) else {
            continue;
        };
        let pulse = 0.92 + 0.08 * (time.elapsed_secs() * 7.8).sin().abs();
        point_light.intensity = darkness * TORCH_LIGHT_INTENSITY * pulse;
        point_light.range = TORCH_LIGHT_RANGE * pulse;
        point_light.inner_range = TORCH_LIGHT_INNER_RANGE * pulse;
        point_light.color = Color::srgb(1.0, 0.54 + pulse * 0.12, 0.20);
    }
}

fn building_kind_uses_occluder(kind: BuildingKind) -> bool {
    !matches!(kind, BuildingKind::Campfire | BuildingKind::Garden)
}

fn default_firefly_config(daylight: f32) -> FireflyConfig {
    FireflyConfig {
        ambient_color: Color::srgb(1.0, 0.98, 0.96),
        ambient_brightness: NIGHT_AMBIENT_BRIGHTNESS
            + (DAY_AMBIENT_BRIGHTNESS - NIGHT_AMBIENT_BRIGHTNESS) * daylight,
        softness: Some(0.45),
        z_sorting: true,
        ..default()
    }
}
