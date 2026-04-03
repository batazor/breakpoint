use bevy::{prelude::*, time::Virtual};

use crate::hud::GamePaused;

const DEFAULT_DAY_LENGTH_SECS: f32 = 240.0;

#[derive(Resource, Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct GameClock {
    pub day: u32,
    pub time_of_day_hours: f32,
    pub day_length_secs: f32,
}

impl Default for GameClock {
    fn default() -> Self {
        Self {
            day: 1,
            time_of_day_hours: 6.0,
            day_length_secs: DEFAULT_DAY_LENGTH_SECS,
        }
    }
}

impl GameClock {
    pub fn current_hour_slot(self) -> usize {
        self.time_of_day_hours.floor().rem_euclid(24.0) as usize
    }

    pub fn format_label(self) -> String {
        let hours = self.time_of_day_hours.floor() as u32;
        let minutes = ((self.time_of_day_hours.fract() * 60.0).floor() as u32).min(59);
        format!("Day {}  {:02}:{:02}", self.day, hours, minutes)
    }

    pub fn daylight_factor(self) -> f32 {
        let hour = self.time_of_day_hours.rem_euclid(24.0);
        match hour {
            7.0..=18.0 => 1.0,
            5.0..7.0 => 0.55 + (hour - 5.0) / 2.0 * 0.45,
            18.0..20.0 => 1.0 - (hour - 18.0) / 2.0 * 0.45,
            _ => 0.55,
        }
    }

    pub fn vision_multiplier(self) -> f32 {
        0.7 + self.daylight_factor() * 0.3
    }

    pub fn work_multiplier(self) -> f32 {
        0.65 + self.daylight_factor() * 0.35
    }

    pub fn atmosphere_color(self) -> Color {
        let hour = self.time_of_day_hours.rem_euclid(24.0);
        match hour {
            7.0..=18.0 => {
                // День: белый
                Color::srgba(1.0, 1.0, 1.0, 1.0)
            }
            5.0..7.0 => {
                // Рассвет: интерполировать синий→теплый
                let t = (hour - 5.0) / 2.0;
                Color::srgba(
                    0.85 + t * 0.15,
                    0.80 + t * 0.20,
                    1.0 - t * 0.25,
                    1.0,
                )
            }
            18.0..20.0 => {
                // Закат: интерполировать белый→оранжевый
                let t = (hour - 18.0) / 2.0;
                Color::srgba(
                    1.0,
                    1.0 - t * 0.30,
                    0.5 - t * 0.10,
                    1.0,
                )
            }
            _ => {
                // Ночь: синий
                Color::srgba(0.60, 0.70, 1.0, 1.0)
            }
        }
    }
}

#[derive(
    Resource, Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub enum GameSpeedPreset {
    #[default]
    Normal,
    Fast,
    VeryFast,
}

impl GameSpeedPreset {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Normal => "1x",
            Self::Fast => "2x",
            Self::VeryFast => "4x",
        }
    }

    pub const fn multiplier(self) -> f32 {
        match self {
            Self::Normal => 1.0,
            Self::Fast => 2.0,
            Self::VeryFast => 4.0,
        }
    }
}

pub fn advance_game_clock(time: Res<Time>, paused: Res<GamePaused>, mut clock: ResMut<GameClock>) {
    if paused.0 {
        return;
    }
    clock.time_of_day_hours += time.delta_secs() * (24.0 / clock.day_length_secs.max(f32::EPSILON));
    while clock.time_of_day_hours >= 24.0 {
        clock.time_of_day_hours -= 24.0;
        clock.day = clock.day.saturating_add(1);
    }
}

pub fn apply_game_speed(
    speed: Res<GameSpeedPreset>,
    paused: Res<GamePaused>,
    mut virtual_time: ResMut<Time<Virtual>>,
) {
    if paused.0 {
        virtual_time.set_relative_speed(0.0);
    } else {
        virtual_time.set_relative_speed(speed.multiplier());
    }
}
