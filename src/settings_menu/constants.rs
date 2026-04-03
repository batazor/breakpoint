use bevy::prelude::*;

pub const PANEL: Color = Color::srgba(0.10, 0.12, 0.14, 0.94);
pub const PANEL_BORDER: Color = Color::srgb(0.78, 0.62, 0.24);
pub const ROW_BG: Color = Color::srgba(0.20, 0.22, 0.24, 0.55);
pub const TEXT_TITLE: Color = Color::srgb(0.96, 0.91, 0.77);
pub const TEXT_BODY: Color = Color::srgb(0.83, 0.78, 0.67);
pub const TEXT_MUTED: Color = Color::srgb(0.61, 0.59, 0.53);
pub const ACCENT: Color = Color::srgb(0.87, 0.70, 0.32);

pub const VOL_DB_MIN: f32 = -48.0;
pub const VOL_DB_MAX: f32 = 0.0;
pub const VOL_STEP_DB: f32 = 2.0;
