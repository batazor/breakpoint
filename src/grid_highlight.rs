//! Подсветка клеток: hover, валидная/невалидная постройка, путь юнита — один WGSL-шейдер, режимы по uniform.
//! Исходник WESL: `src/wesl/package/main.wesl` (см. [WESL Rust](https://wesl-lang.dev/docs/Getting-Started-Rust)).

use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin, MeshMaterial2d};
use bevy::shader::ShaderRef;

use crate::buildings::ConstructionPlacementPreview;
use crate::map::{
    CELL_SIZE, HoverHighlight, HoveredCell, MapGridDimensions, cell_center_local,
};

/// Режим подсветки (uniform `mode`).
pub const MODE_HOVER: u32 = 0;
pub const MODE_VALID: u32 = 1;
pub const MODE_INVALID: u32 = 2;
pub const MODE_PATH: u32 = 3;

#[derive(Clone, Copy, Debug, ShaderType)]
pub struct GridHighlightUniform {
    pub mode: u32,
    pub time: f32,
    pub _pad: Vec2,
    pub color_hover: Vec4,
    pub color_valid: Vec4,
    pub color_invalid: Vec4,
    pub color_path: Vec4,
}

impl Default for GridHighlightUniform {
    fn default() -> Self {
        Self {
            mode: MODE_HOVER,
            time: 0.0,
            _pad: Vec2::ZERO,
            color_hover: Vec4::new(1.0, 0.95, 0.6, 0.45),
            color_valid: Vec4::new(0.24, 0.92, 0.38, 0.55),
            color_invalid: Vec4::new(0.92, 0.20, 0.22, 0.55),
            color_path: Vec4::new(0.25, 0.82, 0.95, 0.45),
        }
    }
}

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub struct GridHighlightMaterial {
    #[uniform(0)]
    pub settings: GridHighlightUniform,
}

impl Material2d for GridHighlightMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/grid_highlight.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

pub struct GridHighlightPlugin;

impl Plugin for GridHighlightPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<GridHighlightMaterial>::default());
    }
}

#[derive(Resource, Clone)]
pub struct GridHighlightHandles {
    pub hover_material: Handle<GridHighlightMaterial>,
    pub path_material: Handle<GridHighlightMaterial>,
    pub cell_quad: Handle<Mesh>,
}

pub fn sync_grid_highlight_time(
    time: Res<Time>,
    handles: Option<Res<GridHighlightHandles>>,
    mut materials: ResMut<Assets<GridHighlightMaterial>>,
) {
    let Some(handles) = handles else {
        return;
    };
    let t = time.elapsed_secs();
    if let Some(m) = materials.get_mut(&handles.hover_material) {
        m.settings.time = t;
    }
    if let Some(m) = materials.get_mut(&handles.path_material) {
        m.settings.time = t;
    }
}

pub fn sync_hover_highlight(
    hovered: Res<HoveredCell>,
    placement_preview: Option<Res<ConstructionPlacementPreview>>,
    grid: Res<MapGridDimensions>,
    mut materials: ResMut<Assets<GridHighlightMaterial>>,
    mut q: Query<
        (
            &mut Transform,
            &mut Visibility,
            &MeshMaterial2d<GridHighlightMaterial>,
        ),
        With<HoverHighlight>,
    >,
) {
    let preview_changed = placement_preview
        .as_ref()
        .is_some_and(|preview| preview.is_changed());
    if !hovered.is_changed() && !preview_changed && !grid.is_changed() {
        return;
    }

    let Ok((mut tf, mut vis, mat_h)) = q.single_mut() else {
        return;
    };
    let Some(mat) = materials.get_mut(&mat_h.0) else {
        return;
    };

    if let Some(cell) = hovered.0 {
        if let Some(preview) = placement_preview.as_ref().filter(|p| p.active) {
            let footprint_size = preview.footprint.as_vec2() * CELL_SIZE;
            let min = cell_center_local(cell, &grid) - CELL_SIZE * 0.5;
            let center = min + footprint_size * 0.5;
            tf.translation = center.extend(2.0);
            tf.scale = Vec3::new(
                footprint_size.x / CELL_SIZE.x * 1.04,
                footprint_size.y / CELL_SIZE.y * 1.04,
                1.0,
            );
            mat.settings.mode = if preview.valid {
                MODE_VALID
            } else {
                MODE_INVALID
            };
        } else {
            tf.translation = cell_center_local(cell, &grid).extend(2.0);
            tf.scale = Vec3::new(1.06, 1.06, 1.0);
            mat.settings.mode = MODE_HOVER;
        }
        *vis = Visibility::Visible;
    } else {
        *vis = Visibility::Hidden;
    }
}
