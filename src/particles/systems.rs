//! Спавн частиц по сообщениям и апдейт за кадр.

use bevy::prelude::*;
use bevy::sprite_render::MeshMaterial2d;
use rand::Rng;

use super::components::{CampfireFireParticleRoot, CampfireParticleEmitter, Particle};
use super::material::ParticleMaterial;
use crate::buildings::{Building, CampfireLightSource, DestroyedBuilding};
use crate::map::YSort;

/// Слой чуть выше спрайта здания (`ARCHERY_BUILDING_Z`), как у прочих mesh-эффектов.
const CAMPFIRE_FIRE_BASE_Z: f32 = 1.72;

/// Запрос всплеска пыли при ударе стрелы о землю (и т.п.).
#[derive(Message, Clone, Copy, Debug)]
pub struct GroundDustBurstEvent {
    pub position: Vec3,
    /// Направление полёта снаряда (XY), чтобы разнести пыль в сторону отката.
    pub spray_direction: Vec2,
}

const DUST_BASE_Z: f32 = 1.94;

pub fn spawn_ground_dust_bursts(
    mut commands: Commands,
    mut reader: MessageReader<GroundDustBurstEvent>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ParticleMaterial>>,
) {
    let mut rng = rand::rng();
    for ev in reader.read() {
        let back = (-ev.spray_direction)
            .try_normalize()
            .unwrap_or(Vec2::Y);
        for _ in 0..12 {
            let wobble = rng.random_range(-0.85..0.85);
            let dir = back.rotate(Vec2::from_angle(wobble));
            let speed = rng.random_range(48.0..128.0);
            let vel = Vec3::new(dir.x * speed, dir.y * speed, 0.0);
            let lifetime = rng.random_range(0.2..0.4);
            let scale = rng.random_range(0.32..0.72);
            let start = Color::srgba(0.92, 0.78, 0.52, 0.92);
            let lin = start.to_linear();
            let mid = Color::LinearRgba(LinearRgba::new(
                lin.red * 0.62,
                lin.green * 0.62,
                lin.blue * 0.62,
                lin.alpha,
            ));
            let end = Color::srgba(lin.red * 0.28, lin.green * 0.28, lin.blue * 0.28, 0.0);
            let particle = Particle::new(vel, lifetime, scale, start)
                .with_angular_velocity(rng.random_range(-2.8..2.8))
                .with_acceleration(Vec3::new(0.0, -42.0, 0.0))
                .with_color_curve(mid, end)
                .with_scale_curve(scale * 0.12);
            let size = 18.0 * scale;
            let mesh = meshes.add(Mesh::from(Rectangle::from_size(Vec2::splat(size))));
            let mat = materials.add(ParticleMaterial::new(start));
            let mut pos = ev.position;
            pos.z = 0.0;
            pos.x += rng.random_range(-3.5..3.5);
            pos.y += rng.random_range(-3.5..3.5);
            commands.spawn((
                Name::new("GroundDustParticle"),
                particle,
                Mesh2d(mesh),
                MeshMaterial2d(mat),
                Transform::from_translation(pos),
                YSort {
                    base_z: DUST_BASE_Z,
                },
            ));
        }
    }
}

pub fn update_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut particles: Query<(
        Entity,
        &mut Particle,
        &mut Transform,
        &MeshMaterial2d<ParticleMaterial>,
    )>,
    mut materials: ResMut<Assets<ParticleMaterial>>,
) {
    for (entity, mut particle, mut transform, material_handle) in &mut particles {
        particle.lifetime -= time.delta_secs();
        if particle.lifetime <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }

        let acc = particle.acceleration;
        particle.velocity += acc * time.delta_secs();
        transform.translation += particle.velocity * time.delta_secs();
        transform.rotate_z(particle.angular_velocity * time.delta_secs());

        let current_color = particle.current_color();
        let current_scale = particle.current_scale();
        transform.scale = Vec3::splat(current_scale);

        if let Some(m) = materials.get_mut(&material_handle.0) {
            m.color = current_color.into();
        }
    }
}

/// Создаёт дочерний узел с эмиттером у каждого костра (свет уже есть у `CampfireLightSource`).
pub fn sync_campfire_fire_particle_roots(
    mut commands: Commands,
    campfires: Query<
        (Entity, Option<&Children>),
        (
            With<Building>,
            With<CampfireLightSource>,
            Without<DestroyedBuilding>,
        ),
    >,
    roots: Query<(), With<CampfireFireParticleRoot>>,
) {
    for (campfire, children) in &campfires {
        let mut has_root = false;
        if let Some(children) = children {
            for child in children {
                if roots.get(*child).is_ok() {
                    has_root = true;
                    break;
                }
            }
        }
        if has_root {
            continue;
        }
        let root = commands
            .spawn((
                Name::new("CampfireFireParticles"),
                CampfireFireParticleRoot,
                CampfireParticleEmitter::default(),
                // Чуть выше центра спрайта костра — языки вверх.
                Transform::from_translation(Vec3::new(0.0, 6.0, 0.03)),
            ))
            .id();
        commands.entity(campfire).add_child(root);
    }
}

/// Непрерывный спавн огненных частиц и редких искр из эмиттеров костров.
pub fn tick_campfire_particle_emitters(
    mut commands: Commands,
    time: Res<Time>,
    mut emitters: Query<
        (&mut CampfireParticleEmitter, &GlobalTransform),
        With<CampfireFireParticleRoot>,
    >,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ParticleMaterial>>,
) {
    let mut rng = rand::rng();
    for (mut emitter, gt) in &mut emitters {
        emitter.spawn_timer.tick(time.delta());
        if emitter.spawn_timer.just_finished() {
            for _ in 0..2 {
                spawn_one_campfire_fire(
                    &mut commands,
                    gt,
                    &mut rng,
                    &mut meshes,
                    &mut materials,
                );
            }
        }

        emitter.spark_timer.tick(time.delta());
        if emitter.spark_timer.just_finished() {
            spawn_one_campfire_spark(
                &mut commands,
                gt,
                &mut rng,
                &mut meshes,
                &mut materials,
            );
            emitter.spark_timer = Timer::from_seconds(
                rng.random_range(0.45..0.95),
                TimerMode::Repeating,
            );
        }
    }
}

fn spawn_one_campfire_fire(
    commands: &mut Commands,
    gt: &GlobalTransform,
    rng: &mut impl Rng,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ParticleMaterial>>,
) {
    let origin = gt.translation();
    let angle = rng.random_range(0.0..std::f32::consts::TAU);
    let r = rng.random_range(1.5..8.0);
    let offset = Vec3::new(angle.cos() * r, angle.sin() * r, 0.0);
    let mut pos = origin + offset;
    pos.z = 0.0;

    let spread = rng.random_range(-0.65..0.65);
    let up = Vec2::new(spread, 1.0).normalize_or_zero();
    let speed = rng.random_range(32.0..82.0);
    let vel = Vec3::new(up.x * speed * 0.4, up.y * speed, 0.0);

    let lifetime = rng.random_range(0.36..0.62);
    let scale = rng.random_range(0.42..0.92);
    let start = Color::srgb(2.5, 0.52, 0.1);
    let lin = start.to_linear();
    let mid = Color::LinearRgba(LinearRgba::new(
        lin.red * 0.75,
        lin.green * 0.7,
        lin.blue * 0.55,
        lin.alpha,
    ));
    let end = Color::srgba(lin.red * 0.2, lin.green * 0.08, lin.blue * 0.02, 0.0);

    let particle = Particle::new(vel, lifetime, scale, start)
        .with_angular_velocity(rng.random_range(-3.5..3.5))
        .with_acceleration(Vec3::new(0.0, 22.0, 0.0))
        .with_color_curve(mid, end)
        .with_scale_curve(scale * 0.18);

    let size = 20.0 * scale;
    let mesh = meshes.add(Mesh::from(Rectangle::from_size(Vec2::splat(size))));
    let mat = materials.add(ParticleMaterial::new(start));

    commands.spawn((
        Name::new("CampfireFireParticle"),
        particle,
        Mesh2d(mesh),
        MeshMaterial2d(mat),
        Transform::from_translation(pos),
        YSort {
            base_z: CAMPFIRE_FIRE_BASE_Z,
        },
    ));
}

fn spawn_one_campfire_spark(
    commands: &mut Commands,
    gt: &GlobalTransform,
    rng: &mut impl Rng,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ParticleMaterial>>,
) {
    let origin = gt.translation();
    let angle = rng.random_range(0.0..std::f32::consts::TAU);
    let r = rng.random_range(0.4..4.5);
    let offset = Vec3::new(angle.cos() * r, angle.sin() * r, 0.0);
    let mut pos = origin + offset;
    pos.z = 0.0;

    let spread = rng.random_range(-0.35..0.35);
    let up = Vec2::new(spread, 1.0).normalize_or_zero();
    let speed = rng.random_range(58.0..125.0);
    let vel = Vec3::new(up.x * speed * 0.35, up.y * speed, 0.0);

    let lifetime = rng.random_range(0.88..1.45);
    let scale = rng.random_range(0.16..0.34);
    // Ярче основного пламени (HDR), чуть «белее» к середине траектории.
    let start = Color::srgb(4.0, 2.1, 0.55);
    let lin = start.to_linear();
    let mid = Color::LinearRgba(LinearRgba::new(
        lin.red * 0.92,
        lin.green * 0.88,
        lin.blue * 0.42,
        lin.alpha,
    ));
    let end = Color::srgba(lin.red * 0.35, lin.green * 0.12, lin.blue * 0.02, 0.0);

    let particle = Particle::new(vel, lifetime, scale, start)
        .with_angular_velocity(rng.random_range(-1.2..1.2))
        .with_acceleration(Vec3::new(0.0, 12.0, 0.0))
        .with_color_curve(mid, end)
        .with_scale_curve(scale * 0.08);

    let size = 34.0 * scale;
    let mesh = meshes.add(Mesh::from(Rectangle::from_size(Vec2::splat(size))));
    let mat = materials.add(ParticleMaterial::new(start));

    commands.spawn((
        Name::new("CampfireSparkParticle"),
        particle,
        Mesh2d(mesh),
        MeshMaterial2d(mat),
        Transform::from_translation(pos),
        YSort {
            base_z: CAMPFIRE_FIRE_BASE_Z,
        },
    ));
}
