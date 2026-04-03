//! Данные одной mesh-частицы (физика + кривые цвета/масштаба по прогрессу жизни).

use bevy::prelude::*;

/// Одна частица: движение, угасание, визуальные кривые.
#[derive(Component)]
pub struct Particle {
    pub velocity: Vec3,
    pub lifetime: f32,
    pub max_lifetime: f32,
    pub angular_velocity: f32,
    pub acceleration: Vec3,
    pub start_color: Color,
    pub mid_color: Color,
    pub end_color: Color,
    pub start_scale: f32,
    pub end_scale: f32,
}

impl Particle {
    pub fn new(velocity: Vec3, lifetime: f32, scale: f32, start_color: Color) -> Self {
        Self {
            velocity,
            lifetime,
            max_lifetime: lifetime,
            angular_velocity: 0.0,
            acceleration: Vec3::ZERO,
            start_color,
            mid_color: start_color,
            end_color: start_color,
            start_scale: scale,
            end_scale: scale * 0.5,
        }
    }

    pub fn with_angular_velocity(mut self, w: f32) -> Self {
        self.angular_velocity = w;
        self
    }

    pub fn with_acceleration(mut self, a: Vec3) -> Self {
        self.acceleration = a;
        self
    }

    pub fn with_color_curve(mut self, mid: Color, end: Color) -> Self {
        self.mid_color = mid;
        self.end_color = end;
        self
    }

    pub fn with_scale_curve(mut self, end_scale: f32) -> Self {
        self.end_scale = end_scale;
        self
    }

    pub fn progress(&self) -> f32 {
        1.0 - (self.lifetime / self.max_lifetime)
    }

    pub fn current_color(&self) -> Color {
        use bevy::color::Mix;
        let p = self.progress();
        if p < 0.5 {
            let t = p * 2.0;
            self.start_color.mix(&self.mid_color, t)
        } else {
            let t = (p - 0.5) * 2.0;
            self.mid_color.mix(&self.end_color, t)
        }
    }

    pub fn current_scale(&self) -> f32 {
        let p = self.progress();
        self.start_scale + (self.end_scale - self.start_scale) * p
    }
}

/// Дочерний узел костра: точка эмиссии огня (мировой `GlobalTransform` считается от здания).
#[derive(Component)]
pub struct CampfireFireParticleRoot;

/// Периодический спавн частиц огня + редкие яркие искры (второй таймер).
#[derive(Component)]
pub struct CampfireParticleEmitter {
    /// Основное пламя: часто, много мелких частиц.
    pub spawn_timer: Timer,
    /// Искры: редко, одна за тик, ярче и дольше.
    pub spark_timer: Timer,
}

impl Default for CampfireParticleEmitter {
    fn default() -> Self {
        Self {
            spawn_timer: Timer::from_seconds(0.055, TimerMode::Repeating),
            spark_timer: Timer::from_seconds(0.62, TimerMode::Repeating),
        }
    }
}
