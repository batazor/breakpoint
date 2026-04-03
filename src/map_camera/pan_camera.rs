// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) Cart and contributors to Bevy (https://github.com/bevyengine/bevy).
//
// Copied from `bevy_camera_controller` v0.18.1 (`pan_camera` feature):
// https://github.com/bevyengine/bevy/blob/v0.18.1/crates/bevy_camera_controller/src/pan_camera.rs
//
// The stock `run_pancamera_controller` is not used here: this project drives
// [`crate::map_camera::map_camera_navigate`] with orthographic scale, map bounds,
// scroll inertia, etc. This module only provides the configuration [`PanCamera`]
// component and defaults.

//! Параметры камеры в стиле Bevy [`PanCamera`](https://docs.rs/bevy/0.18.0/bevy/camera_controller/pan_camera/struct.PanCamera.html).
//! Логика обновления — в [`super::map_camera_navigate`].

use bevy::prelude::*;
use core::{f32::consts::PI, fmt};

/// Настройки клавиш и скоростей (аналог Bevy `PanCamera`).
///
/// В оригинале зум задаётся через `Transform::scale`. Здесь масштаб задаётся
/// ортографической проекцией; поле [`PanCamera::zoom_factor`] синхронизируется
/// с `OrthographicProjection::scale` в [`super::map_camera_navigate`] для отладки и `Display`.
#[derive(Component)]
pub struct PanCamera {
    /// Включает обработку ввода.
    pub enabled: bool,
    /// Текущий масштаб (дублирует ортографический `scale`, обновляется системой).
    pub zoom_factor: f32,
    pub min_zoom: f32,
    pub max_zoom: f32,
    /// Чувствительность зума с клавиш +/- и влияние на инерцию колеса (см. `map_camera_navigate`).
    pub zoom_speed: f32,
    pub key_zoom_in: Option<KeyCode>,
    pub key_zoom_out: Option<KeyCode>,
    pub pan_speed: f32,
    pub key_up: Option<KeyCode>,
    pub key_down: Option<KeyCode>,
    pub key_left: Option<KeyCode>,
    pub key_right: Option<KeyCode>,
    pub rotation_speed: f32,
    pub key_rotate_ccw: Option<KeyCode>,
    pub key_rotate_cw: Option<KeyCode>,
}

impl Default for PanCamera {
    fn default() -> Self {
        Self {
            enabled: true,
            zoom_factor: 1.0,
            min_zoom: 0.1,
            max_zoom: 5.0,
            zoom_speed: 0.1,
            key_zoom_in: Some(KeyCode::Equal),
            key_zoom_out: Some(KeyCode::Minus),
            pan_speed: 500.0,
            key_up: Some(KeyCode::KeyW),
            key_down: Some(KeyCode::KeyS),
            key_left: Some(KeyCode::KeyA),
            key_right: Some(KeyCode::KeyD),
            rotation_speed: PI,
            key_rotate_ccw: Some(KeyCode::KeyQ),
            key_rotate_cw: Some(KeyCode::KeyE),
        }
    }
}

impl PanCamera {
    fn key_to_string(key: &Option<KeyCode>) -> String {
        key.map_or("None".to_string(), |k| format!("{k:?}"))
    }
}

impl fmt::Display for PanCamera {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "
PanCamera (fork) controls:
  Move Up / Down    - {} / {}
  Move Left / Right - {} / {}
  Rotate CCW / CW   - {} / {}
  Zoom              - Mouse Scroll + {} / {}
",
            Self::key_to_string(&self.key_up),
            Self::key_to_string(&self.key_down),
            Self::key_to_string(&self.key_left),
            Self::key_to_string(&self.key_right),
            Self::key_to_string(&self.key_rotate_ccw),
            Self::key_to_string(&self.key_rotate_cw),
            Self::key_to_string(&self.key_zoom_in),
            Self::key_to_string(&self.key_zoom_out),
        )
    }
}
