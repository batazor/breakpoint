//! Камера карты: зум (колёсико с инерцией), панорама (средняя/правая кнопка), WASD.
//!
//! Параметры клавиш и лимиты зума — компонент [`PanCamera`] (форк Bevy `pan_camera`).

mod pan_camera;

pub use pan_camera::PanCamera;

use bevy::{
    camera::OrthographicProjection,
    camera::Projection,
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit},
    prelude::*,
    window::PrimaryWindow,
};

use crate::{
    hud::{GamePaused, HudPointerBlock},
    map::{HoveredCell, MapGridDimensions, cell_center_local, map_half_extent, map_world_size},
};

/// Состояние ортокамеры: сглаживание зума, фокус на точке, якоря для zoom-to-cursor.
#[derive(Component, Debug)]
pub struct MapNavigateCamera {
    pub target_scale: f32,
    pub target_position: Option<Vec2>,
    pub zoom_velocity: f32,
    pub zoom_anchor_viewport: Vec2,
    pub zoom_anchor_world: Option<Vec2>,
}

/// Колёсико: зум; средняя или правая кнопка + перетаскивание: панорама; WASD — сдвиг вида.
pub fn map_camera_navigate(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    scroll: Res<AccumulatedMouseScroll>,
    paused: Res<GamePaused>,
    hud_block: Res<HudPointerBlock>,
    motion: Res<AccumulatedMouseMotion>,
    hovered: Res<HoveredCell>,
    grid: Res<MapGridDimensions>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut q: Query<
        (
            &mut Transform,
            &mut Projection,
            &Camera,
            &GlobalTransform,
            &mut MapNavigateCamera,
            &mut PanCamera,
        ),
        With<MapNavigateCamera>,
    >,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    if paused.0 {
        return;
    }
    let cursor = window.cursor_position();

    let Ok((mut transform, mut projection, camera, global, mut nav, mut pan)) = q.single_mut()
    else {
        return;
    };

    if !pan.enabled {
        return;
    }

    let Projection::Orthographic(ortho) = &mut *projection else {
        return;
    };

    if nav.target_scale <= 0.0 {
        nav.target_scale = ortho.scale;
    }
    pan.zoom_factor = ortho.scale;

    const ZOOM_VELOCITY_LINE: f32 = 11.0;
    const ZOOM_VELOCITY_PIXEL: f32 = 0.085;
    const ZOOM_INERTIA_DAMPING: f32 = 11.5;
    const ZOOM_SMOOTHING: f32 = 14.0;
    let dt = time.delta_secs();
    let min_z = pan.min_zoom;
    let max_z = pan.max_zoom;

    // --- WASD (как в Bevy PanCamera: по направлению камеры, для 2D без rotation = оси мира)
    let mut movement = Vec2::ZERO;
    if let Some(key) = pan.key_left {
        if keys.pressed(key) {
            movement.x -= 1.0;
        }
    }
    if let Some(key) = pan.key_right {
        if keys.pressed(key) {
            movement.x += 1.0;
        }
    }
    if let Some(key) = pan.key_down {
        if keys.pressed(key) {
            movement.y -= 1.0;
        }
    }
    if let Some(key) = pan.key_up {
        if keys.pressed(key) {
            movement.y += 1.0;
        }
    }
    if !hud_block.0 && movement != Vec2::ZERO {
        let right = transform.right();
        let up = transform.up();
        let delta =
            (right * movement.x + up * movement.y).normalize() * pan.pan_speed * dt;
        transform.translation.x += delta.x;
        transform.translation.y += delta.y;
        nav.target_position = None;
    }

    // --- Поворот (опционально; для RTS по умолчанию ключи отключены в setup_camera)
    if let Some(key) = pan.key_rotate_ccw {
        if keys.pressed(key) {
            transform.rotate_z(pan.rotation_speed * dt);
        }
    }
    if let Some(key) = pan.key_rotate_cw {
        if keys.pressed(key) {
            transform.rotate_z(-pan.rotation_speed * dt);
        }
    }

    // --- Зум с клавиш +/- (масштаб через инерцию, как колесо)
    if !hud_block.0 {
        let key_boost = (pan.zoom_speed / 0.1).max(0.01) * 180.0 * dt;
        if let Some(key) = pan.key_zoom_in {
            if keys.pressed(key) {
                nav.zoom_velocity += key_boost;
            }
        }
        if let Some(key) = pan.key_zoom_out {
            if keys.pressed(key) {
                nav.zoom_velocity -= key_boost;
            }
        }
    }

    const ZOOM_LINE: f32 = 1.12;

    let pan_active =
        mouse_buttons.pressed(MouseButton::Middle) || mouse_buttons.pressed(MouseButton::Right);

    if !hud_block.0 && pan_active && motion.delta != Vec2::ZERO {
        nav.target_position = None;
        if let Some(cursor) = cursor {
            if let (Ok(w0), Ok(w1)) = (
                camera.viewport_to_world_2d(global, cursor),
                camera.viewport_to_world_2d(global, cursor + motion.delta),
            ) {
                let delta = w1 - w0;
                transform.translation.x -= delta.x;
                transform.translation.y -= delta.y;
            }
        }
    }

    let scroll_y = scroll.delta.y;
    if !hud_block.0 && scroll_y.abs() >= f32::EPSILON {
        nav.zoom_anchor_viewport =
            cursor.unwrap_or_else(|| Vec2::new(window.width() * 0.5, window.height() * 0.5));
        nav.zoom_anchor_world = hovered
            .0
            .map(|c| cell_center_local(c, &grid))
            .or_else(|| {
                camera
                    .viewport_to_world_2d(global, nav.zoom_anchor_viewport)
                    .ok()
            });
        let scroll_gain = (pan.zoom_speed / 0.1).max(0.01);
        nav.zoom_velocity += match scroll.unit {
            MouseScrollUnit::Line => scroll_y.clamp(-8.0, 8.0) * ZOOM_VELOCITY_LINE * scroll_gain,
            MouseScrollUnit::Pixel => {
                scroll_y.clamp(-160.0, 160.0) * ZOOM_VELOCITY_PIXEL * scroll_gain
            }
        };
    }

    if nav.zoom_velocity.abs() > 0.001 {
        let target_factor = ZOOM_LINE.powf((-nav.zoom_velocity * dt).clamp(-0.65, 0.65));
        nav.target_scale = (nav.target_scale * target_factor).clamp(min_z, max_z);
        nav.zoom_velocity *= (-ZOOM_INERTIA_DAMPING * dt).exp();
    } else {
        nav.zoom_velocity = 0.0;
    }

    let smooth_t = 1.0 - (-ZOOM_SMOOTHING * dt).exp();
    let new_scale = ortho.scale + (nav.target_scale - ortho.scale) * smooth_t;

    if (new_scale - ortho.scale).abs() >= 0.0001 {
        let zoom_anchor = nav.zoom_anchor_viewport;
        let world_before = if let Some(anchor) = nav.zoom_anchor_world {
            anchor
        } else {
            let Ok(world_before) = camera.viewport_to_world_2d(global, zoom_anchor) else {
                ortho.scale = new_scale.clamp(min_z, max_z);
                pan.zoom_factor = ortho.scale;
                clamp_camera_to_map(&mut transform.translation, ortho, &grid);
                return;
            };
            world_before
        };

        ortho.scale = new_scale.clamp(min_z, max_z);
        pan.zoom_factor = ortho.scale;

        let Ok(world_after) = camera.viewport_to_world_2d(global, zoom_anchor) else {
            clamp_camera_to_map(&mut transform.translation, ortho, &grid);
            return;
        };

        let shift = world_before - world_after;
        transform.translation.x += shift.x;
        transform.translation.y += shift.y;
    }

    if let Some(target_position) = nav.target_position {
        let focus_t = 1.0 - (-10.0 * dt).exp();
        transform.translation.x += (target_position.x - transform.translation.x) * focus_t;
        transform.translation.y += (target_position.y - transform.translation.y) * focus_t;
    }

    clamp_camera_to_map(&mut transform.translation, ortho, &grid);
}

fn clamp_camera_to_map(
    translation: &mut Vec3,
    ortho: &OrthographicProjection,
    grid: &MapGridDimensions,
) {
    let half_map = map_half_extent(grid);
    let map_size = map_world_size(grid);
    let vw = map_size.x * ortho.scale;
    let vh = map_size.y * ortho.scale;
    let hw = vw * 0.5;
    let hh = vh * 0.5;

    let (min_x, max_x) = if hw <= half_map.x {
        (-half_map.x + hw, half_map.x - hw)
    } else {
        (0.0, 0.0)
    };
    let (min_y, max_y) = if hh <= half_map.y {
        (-half_map.y + hh, half_map.y - hh)
    } else {
        (0.0, 0.0)
    };

    translation.x = translation.x.clamp(min_x, max_x);
    translation.y = translation.y.clamp(min_y, max_y);
}
