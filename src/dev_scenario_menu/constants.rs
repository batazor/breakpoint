use bevy::prelude::*;

pub const PANEL: Color = Color::srgba(0.10, 0.12, 0.14, 0.94);
pub const PANEL_BORDER: Color = Color::srgb(0.78, 0.62, 0.24);
pub const TEXT_TITLE: Color = Color::srgb(0.96, 0.91, 0.77);
pub const TEXT_BODY: Color = Color::srgb(0.83, 0.78, 0.67);
pub const TEXT_MUTED: Color = Color::srgb(0.61, 0.59, 0.53);
pub const ACCENT: Color = Color::srgb(0.36, 0.74, 0.58);
pub const TOOLTIP_BG: Color = Color::srgba(0.06, 0.07, 0.09, 0.96);
/// Выше любого обычного UI (game_ui ~400, пауза 500), чтобы тултип не прятался под соседними кнопками.
pub const TOOLTIP_GLOBAL_Z_INDEX: i32 = 10_000;

pub const SECTION_VERTICAL_GAP: f32 = 14.0;
pub const DEV_SCENARIO_CAT_RIGHT_INSET: f32 = 200.0;
pub const DEV_SCENARIO_CAT_TOP_FROM_CENTER: f32 = 140.0;
