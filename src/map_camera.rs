//! Зум (колёсико), панорамирование мышью (средняя или правая кнопка) и клавишами WASD для ортокамеры карты.

use bevy::{
    camera::OrthographicProjection,
    camera::Projection,
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit},
    prelude::*,
    window::PrimaryWindow,
};

use crate::{
    hud::{GamePaused, HudPointerBlock},
    map::{HoveredCell, cell_center_local, map_half_extent, map_world_size},
};

/// Маркер ортокамеры, которой управляет [`map_camera_navigate`].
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
    windows: Query<&Window, With<PrimaryWindow>>,
    mut q: Query<
        (
            &mut Transform,
            &mut Projection,
            &Camera,
            &GlobalTransform,
            &mut MapNavigateCamera,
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

    let Ok((mut transform, mut projection, camera, global, mut nav)) = q.single_mut() else {
        return;
    };

    let Projection::Orthographic(ortho) = &mut *projection else {
        return;
    };

    if nav.target_scale <= 0.0 {
        nav.target_scale = ortho.scale;
    }

    const PAN_KEYS_SPEED: f32 = 520.0;
    const MIN_ZOOM: f32 = 0.05;
    const MAX_ZOOM: f32 = 8.0;
    const ZOOM_VELOCITY_LINE: f32 = 11.0;
    const ZOOM_VELOCITY_PIXEL: f32 = 0.085;
    const ZOOM_INERTIA_DAMPING: f32 = 11.5;
    const ZOOM_SMOOTHING: f32 = 14.0;
    let dt = time.delta_secs();
    let mut key_pan = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        key_pan.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) {
        key_pan.y -= 1.0;
    }
    if keys.pressed(KeyCode::KeyA) {
        key_pan.x -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) {
        key_pan.x += 1.0;
    }
    if !hud_block.0 && key_pan != Vec2::ZERO {
        let v = key_pan.normalize() * PAN_KEYS_SPEED * dt;
        transform.translation.x += v.x;
        transform.translation.y += v.y;
        nav.target_position = None;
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
        nav.zoom_anchor_world = hovered.0.map(cell_center_local).or_else(|| {
            camera
                .viewport_to_world_2d(global, nav.zoom_anchor_viewport)
                .ok()
        });
        nav.zoom_velocity += match scroll.unit {
            MouseScrollUnit::Line => scroll_y.clamp(-8.0, 8.0) * ZOOM_VELOCITY_LINE,
            MouseScrollUnit::Pixel => scroll_y.clamp(-160.0, 160.0) * ZOOM_VELOCITY_PIXEL,
        };
    }

    if nav.zoom_velocity.abs() > 0.001 {
        let target_factor = ZOOM_LINE.powf((-nav.zoom_velocity * dt).clamp(-0.65, 0.65));
        nav.target_scale = (nav.target_scale * target_factor).clamp(MIN_ZOOM, MAX_ZOOM);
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
                ortho.scale = new_scale;
                clamp_camera_to_map(&mut transform.translation, ortho);
                return;
            };
            world_before
        };

        ortho.scale = new_scale.clamp(MIN_ZOOM, MAX_ZOOM);

        let Ok(world_after) = camera.viewport_to_world_2d(global, zoom_anchor) else {
            clamp_camera_to_map(&mut transform.translation, ortho);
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

    clamp_camera_to_map(&mut transform.translation, ortho);
}

fn clamp_camera_to_map(translation: &mut Vec3, ortho: &OrthographicProjection) {
    let half_map = map_half_extent();
    let map_size = map_world_size();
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
