//! Декоративные облака поверх карты.

use bevy::prelude::*;
use rand::{Rng, SeedableRng, rngs::StdRng, seq::SliceRandom};

use crate::{
    map::{CELL_SIZE, MapGridDimensions, MapRootEntity, map_half_extent},
    map_procgen::MapGenConfig,
    time_of_day::GameClock,
};

const CLOUD_FRAME_WIDTH: f32 = 576.0;
const CLOUD_FRAME_HEIGHT: f32 = 256.0;
const CLOUD_COUNT: usize = 16;
const CLOUD_MIN_WIDTH: f32 = CELL_SIZE.x * 4.5;
const CLOUD_MAX_WIDTH: f32 = CELL_SIZE.x * 8.5;
const CLOUD_SPAWN_MARGIN_X: f32 = CELL_SIZE.x * 6.0;
const CLOUD_SPAWN_MARGIN_Y: f32 = CELL_SIZE.y * 5.0;
const CLOUD_VERTICAL_BIAS: f32 = CELL_SIZE.y * 6.0;
const CLOUD_SHADOW_LAYER_Z: f32 = 1.38;
const CLOUD_SHADOW_PULSE_SPEED_MIN: f32 = 0.25;
const CLOUD_SHADOW_PULSE_SPEED_MAX: f32 = 0.48;
const CLOUD_SHADOW_PULSE_STRENGTH_MIN: f32 = 0.012;
const CLOUD_SHADOW_PULSE_STRENGTH_MAX: f32 = 0.026;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CloudVariant {
    Cloud01,
    Cloud02,
    Cloud03,
    Cloud04,
    Cloud05,
    Cloud06,
    Cloud07,
    Cloud08,
}

impl CloudVariant {
    fn path(self) -> &'static str {
        match self {
            CloudVariant::Cloud01 => "clouds/Clouds_01.png",
            CloudVariant::Cloud02 => "clouds/Clouds_02.png",
            CloudVariant::Cloud03 => "clouds/Clouds_03.png",
            CloudVariant::Cloud04 => "clouds/Clouds_04.png",
            CloudVariant::Cloud05 => "clouds/Clouds_05.png",
            CloudVariant::Cloud06 => "clouds/Clouds_06.png",
            CloudVariant::Cloud07 => "clouds/Clouds_07.png",
            CloudVariant::Cloud08 => "clouds/Clouds_08.png",
        }
    }

    fn all() -> [CloudVariant; 8] {
        [
            CloudVariant::Cloud01,
            CloudVariant::Cloud02,
            CloudVariant::Cloud03,
            CloudVariant::Cloud04,
            CloudVariant::Cloud05,
            CloudVariant::Cloud06,
            CloudVariant::Cloud07,
            CloudVariant::Cloud08,
        ]
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct Cloud {
    speed: f32,
    layer: CloudLayer,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct CloudShadow {
    base_alpha: f32,
    pulse_speed: f32,
    pulse_strength: f32,
    pulse_phase: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CloudLayer {
    Low,
    Mid,
    High,
}

impl CloudLayer {
    fn random(rng: &mut StdRng) -> Self {
        match rng.random_range(0..3) {
            0 => Self::Low,
            1 => Self::Mid,
            _ => Self::High,
        }
    }

    fn cloud_z(self) -> f32 {
        match self {
            Self::Low => 18.0,
            Self::Mid => 20.0,
            Self::High => 22.0,
        }
    }

    fn speed_range(self) -> std::ops::RangeInclusive<f32> {
        match self {
            Self::Low => 14.0..=24.0,
            Self::Mid => 8.0..=15.0,
            Self::High => 3.0..=7.0,
        }
    }

    fn width_scale(self) -> f32 {
        match self {
            Self::Low => 0.92,
            Self::Mid => 1.0,
            Self::High => 1.12,
        }
    }

    fn y_range(self, half: Vec2) -> (f32, f32) {
        match self {
            Self::Low => (
                -half.y + CLOUD_VERTICAL_BIAS * 0.10,
                half.y + CLOUD_SPAWN_MARGIN_Y * 0.55 + CLOUD_VERTICAL_BIAS * 0.45,
            ),
            Self::Mid => (
                -half.y + CLOUD_VERTICAL_BIAS * 0.35,
                half.y + CLOUD_SPAWN_MARGIN_Y * 0.85 + CLOUD_VERTICAL_BIAS * 0.80,
            ),
            Self::High => (
                -half.y + CLOUD_VERTICAL_BIAS * 0.75,
                half.y + CLOUD_SPAWN_MARGIN_Y * 1.10 + CLOUD_VERTICAL_BIAS * 1.25,
            ),
        }
    }

    fn shadow_offset(self) -> Vec2 {
        match self {
            Self::Low => Vec2::new(CELL_SIZE.x * 0.45, -CELL_SIZE.y * 0.45),
            Self::Mid => Vec2::new(CELL_SIZE.x * 0.80, -CELL_SIZE.y * 0.95),
            Self::High => Vec2::new(CELL_SIZE.x * 1.20, -CELL_SIZE.y * 1.55),
        }
    }

    fn shadow_scale(self) -> Vec2 {
        match self {
            Self::Low => Vec2::new(0.90, 0.76),
            Self::Mid => Vec2::new(0.88, 0.70),
            Self::High => Vec2::new(0.84, 0.62),
        }
    }

    fn shadow_alpha_range(self) -> std::ops::RangeInclusive<f32> {
        match self {
            Self::Low => 0.11..=0.16,
            Self::Mid => 0.08..=0.13,
            Self::High => 0.05..=0.09,
        }
    }
}

#[derive(Resource, Clone)]
struct CloudAssets {
    images: [Handle<Image>; 8],
}

impl CloudAssets {
    fn image(&self, variant: CloudVariant) -> Handle<Image> {
        match variant {
            CloudVariant::Cloud01 => self.images[0].clone(),
            CloudVariant::Cloud02 => self.images[1].clone(),
            CloudVariant::Cloud03 => self.images[2].clone(),
            CloudVariant::Cloud04 => self.images[3].clone(),
            CloudVariant::Cloud05 => self.images[4].clone(),
            CloudVariant::Cloud06 => self.images[5].clone(),
            CloudVariant::Cloud07 => self.images[6].clone(),
            CloudVariant::Cloud08 => self.images[7].clone(),
        }
    }
}

pub fn setup_clouds(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    map_root: Res<MapRootEntity>,
    map_gen: Res<MapGenConfig>,
    grid: Res<MapGridDimensions>,
) {
    let assets = CloudAssets {
        images: [
            asset_server.load(CloudVariant::Cloud01.path()),
            asset_server.load(CloudVariant::Cloud02.path()),
            asset_server.load(CloudVariant::Cloud03.path()),
            asset_server.load(CloudVariant::Cloud04.path()),
            asset_server.load(CloudVariant::Cloud05.path()),
            asset_server.load(CloudVariant::Cloud06.path()),
            asset_server.load(CloudVariant::Cloud07.path()),
            asset_server.load(CloudVariant::Cloud08.path()),
        ],
    };
    let seed = map_gen.seed.unwrap_or(0xD3ADB33Fu64) ^ 0xC10u64;
    let mut rng = StdRng::seed_from_u64(seed);
    let mut variants = Vec::with_capacity(CLOUD_COUNT);
    while variants.len() < CLOUD_COUNT {
        variants.extend_from_slice(&CloudVariant::all());
    }
    variants.truncate(CLOUD_COUNT);
    variants.shuffle(&mut rng);

    let half = map_half_extent(&grid);
    let min_x = -half.x - CLOUD_SPAWN_MARGIN_X;
    let max_x = half.x + CLOUD_SPAWN_MARGIN_X;

    for variant in variants {
        let layer = CloudLayer::random(&mut rng);
        let width = rng.random_range(CLOUD_MIN_WIDTH..=CLOUD_MAX_WIDTH) * layer.width_scale();
        let height = width * (CLOUD_FRAME_HEIGHT / CLOUD_FRAME_WIDTH);
        let speed = rng.random_range(layer.speed_range());
        let x = rng.random_range(min_x..=max_x);
        let (min_y, max_y) = layer.y_range(half);
        let y = rng.random_range(min_y..=max_y);
        let alpha = rng.random_range(0.78..=0.94);
        let shadow_alpha = rng.random_range(layer.shadow_alpha_range());
        let pulse_speed =
            rng.random_range(CLOUD_SHADOW_PULSE_SPEED_MIN..=CLOUD_SHADOW_PULSE_SPEED_MAX);
        let pulse_strength =
            rng.random_range(CLOUD_SHADOW_PULSE_STRENGTH_MIN..=CLOUD_SHADOW_PULSE_STRENGTH_MAX);
        let pulse_phase = rng.random_range(0.0..=std::f32::consts::TAU);
        let shadow_offset = layer.shadow_offset();
        let shadow_scale = layer.shadow_scale();

        let cloud = commands
            .spawn((
                Name::new(format!("Cloud {variant:?}")),
                Cloud { speed, layer },
                Sprite {
                    image: assets.image(variant),
                    color: Color::srgba(1.0, 1.0, 1.0, alpha),
                    custom_size: Some(Vec2::new(width, height)),
                    ..default()
                },
                Transform::from_translation(Vec3::new(x, y, layer.cloud_z())),
            ))
            .id();
        let shadow = commands
            .spawn((
                Name::new(format!("CloudShadow {variant:?}")),
                CloudShadow {
                    base_alpha: shadow_alpha,
                    pulse_speed,
                    pulse_strength,
                    pulse_phase,
                },
                Sprite {
                    image: assets.image(variant),
                    color: Color::srgba(0.07, 0.10, 0.14, shadow_alpha),
                    custom_size: Some(Vec2::new(width * shadow_scale.x, height * shadow_scale.y)),
                    ..default()
                },
                Transform::from_translation(Vec3::new(
                    shadow_offset.x,
                    shadow_offset.y,
                    CLOUD_SHADOW_LAYER_Z - layer.cloud_z(),
                )),
            ))
            .id();
        commands.entity(map_root.0).add_child(cloud);
        commands.entity(cloud).add_child(shadow);
    }

    commands.insert_resource(assets);
}

pub fn sync_cloud_colors(clock: Res<GameClock>, mut q: Query<&mut Sprite, With<Cloud>>) {
    let color = clock.atmosphere_color();
    for mut sprite in &mut q {
        sprite.color = color;
    }
}

pub fn animate_clouds(
    time: Res<Time>,
    grid: Res<MapGridDimensions>,
    mut q: Query<(&Cloud, &mut Transform, &Sprite)>,
) {
    let half = map_half_extent(&grid);
    let wrap_left = -half.x - CLOUD_SPAWN_MARGIN_X * 1.4;
    let wrap_right = half.x + CLOUD_SPAWN_MARGIN_X * 1.4;

    for (cloud, mut tf, sprite) in &mut q {
        tf.translation.x += cloud.speed * time.delta_secs();
        if tf.translation.x > wrap_right {
            let (min_y, max_y) = cloud.layer.y_range(half);
            let width = sprite
                .custom_size
                .map(|size| size.x)
                .unwrap_or(CLOUD_MIN_WIDTH);
            tf.translation.x = wrap_left - width * 0.5;
            tf.translation.y =
                ((tf.translation.y + CELL_SIZE.y * 2.1) - min_y).rem_euclid(max_y - min_y) + min_y;
        }
    }
}

pub fn animate_cloud_shadows(
    time: Res<Time>,
    clock: Res<GameClock>,
    mut q: Query<(&CloudShadow, &mut Sprite)>,
) {
    let t = time.elapsed_secs();
    let daylight = clock.daylight_factor();
    let intensity = 1.0 - daylight;

    for (shadow, mut sprite) in &mut q {
        let pulse = (t * shadow.pulse_speed + shadow.pulse_phase).sin();
        let alpha = shadow.base_alpha + pulse * shadow.pulse_strength * intensity;
        sprite.color = Color::srgba(0.07, 0.10, 0.14, alpha.max(0.02));
    }
}
