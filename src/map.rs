//! Клеточная карта: типы местности, тайлы. Вид камеры — строго сверху (как RimWorld).

use bevy::{
    asset::RenderAssetUsages,
    log::warn,
    mesh::{Mesh, PrimitiveTopology},
    prelude::*,
    window::PrimaryWindow,
};

use crate::buildings::ConstructionPlacementPreview;
use crate::hud::HudPointerBlock;
use crate::map_procgen::{MapGenConfig, generate_tiles_fallback, generate_tiles_procgen};
use crate::time_of_day::GameClock;

/// Размер сетки в ячейках (ширина × высота).
pub const GRID_CELLS: UVec2 = UVec2::new(100, 100);
/// Размер ячейки в мировых единицах (квадраты, оси совпадают с экраном).
pub const CELL_SIZE: Vec2 = Vec2::splat(32.0);

/// Вид клетки карты.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TileKind {
    Grass,
    Water,
    Mountains,
    Sand,
    Shore,
}

impl TileKind {
    fn color(self) -> Color {
        match self {
            TileKind::Grass => Color::srgb(0.32, 0.58, 0.32),
            TileKind::Water => Color::srgb(0.22, 0.42, 0.68),
            TileKind::Mountains => Color::srgb(0.40, 0.36, 0.34),
            TileKind::Sand => Color::srgb(0.78, 0.72, 0.52),
            TileKind::Shore => Color::srgb(0.48, 0.62, 0.48),
        }
    }
}

#[derive(Resource, Clone)]
pub struct TileMap {
    pub width: u32,
    pub height: u32,
    pub tiles: Vec<TileKind>,
}

impl TileMap {
    fn idx(&self, x: i32, y: i32) -> Option<usize> {
        if x >= 0 && y >= 0 && (x as u32) < self.width && (y as u32) < self.height {
            Some((y as u32 * self.width + x as u32) as usize)
        } else {
            None
        }
    }

    pub fn get(&self, cell: IVec2) -> Option<TileKind> {
        self.idx(cell.x, cell.y).map(|i| self.tiles[i])
    }
}

/// Все клетки с травой (обход слева направо, сверху вниз).
pub fn grass_cells(tilemap: &TileMap) -> Vec<IVec2> {
    let mut cells = Vec::new();
    for y in 0..tilemap.height as i32 {
        for x in 0..tilemap.width as i32 {
            let cell = IVec2::new(x, y);
            if tilemap.get(cell) == Some(TileKind::Grass) {
                cells.push(cell);
            }
        }
    }
    cells
}

pub fn all_tiles_within_are(
    tilemap: &TileMap,
    center: IVec2,
    radius: i32,
    predicate: impl Fn(TileKind) -> bool,
) -> bool {
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            let cell = center + IVec2::new(dx, dy);
            let Some(kind) = tilemap.get(cell) else {
                return false;
            };
            if !predicate(kind) {
                return false;
            }
        }
    }
    true
}

/// Половина ширины/высоты карты в мировых единицах.
pub fn map_half_extent() -> Vec2 {
    map_world_size() * 0.5
}

/// Размер карты в мире (ширина × высота).
pub fn map_world_size() -> Vec2 {
    GRID_CELLS.as_vec2() * CELL_SIZE
}

/// Центр клетки в локальных координатах корня карты; начало координат — центр поля.
pub fn cell_center_local(cell: IVec2) -> Vec2 {
    let half = map_half_extent();
    -half + (cell.as_vec2() + Vec2::splat(0.5)) * CELL_SIZE
}

/// Ровно ортографический корень: без наклона и неравномерного масштаба (RimWorld-стиль).
pub fn map_root_transform() -> Transform {
    Transform::default()
}

/// Центр камеры и размер видимой области (вся карта, ось вдоль экрана).
pub fn map_camera_view() -> (Vec2, Vec2) {
    (Vec2::ZERO, map_world_size())
}

fn local_pos_to_cell(local: Vec2) -> Option<IVec2> {
    let half = map_half_extent();
    let rel = local + half;
    let ix = (rel.x / CELL_SIZE.x).floor() as i32;
    let iy = (rel.y / CELL_SIZE.y).floor() as i32;
    if ix >= 0 && iy >= 0 && (ix as u32) < GRID_CELLS.x && (iy as u32) < GRID_CELLS.y {
        Some(IVec2::new(ix, iy))
    } else {
        None
    }
}

/// Мир → клетка (корень карты с identity у начала координат, дети в локали).
pub fn world_pos_to_cell(world: Vec2) -> Option<IVec2> {
    local_pos_to_cell(world)
}

fn generate_tiles(config: &MapGenConfig) -> Vec<TileKind> {
    if let Ok(tiles) = generate_tiles_procgen(GRID_CELLS, config) {
        return tiles;
    }

    warn!("ghx_proc_gen failed, falling back to procedural biome field");
    generate_tiles_fallback(GRID_CELLS, config)
}

#[derive(Component)]
pub struct MapRoot;

#[derive(Resource)]
pub struct MapRootEntity(pub Entity);

#[derive(Component)]
pub struct TileSprite;

#[derive(Component)]
pub struct HoverHighlight;

#[derive(Component, Clone, Copy, Debug)]
pub struct YSort {
    pub base_z: f32,
}

const Y_SORT_SCALE: f32 = 0.0001;

/// Линии сетки как `Mesh2d` — тот же мир и родитель, что у тайлов.
#[derive(Component)]
pub struct GridOverlay;

#[derive(Component)]
pub struct DayNightOverlay;

#[derive(Resource, Default)]
pub struct HoveredCell(pub Option<IVec2>);

/// Линии по границам клеток (в локали `MapRoot`, z = 0; слой задаётся Transform сущности).
fn build_grid_line_mesh(cells: UVec2, cell_size: Vec2) -> Mesh {
    let half = cells.as_vec2() * cell_size * 0.5;
    let mut positions: Vec<Vec3> =
        Vec::with_capacity(2 * ((cells.x as usize + 1) + (cells.y as usize + 1)));

    for ix in 0..=cells.x {
        let x = -half.x + ix as f32 * cell_size.x;
        positions.push(Vec3::new(x, -half.y, 0.0));
        positions.push(Vec3::new(x, half.y, 0.0));
    }
    for iy in 0..=cells.y {
        let y = -half.y + iy as f32 * cell_size.y;
        positions.push(Vec3::new(-half.x, y, 0.0));
        positions.push(Vec3::new(half.x, y, 0.0));
    }

    let mut mesh = Mesh::new(PrimitiveTopology::LineList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh
}

pub fn setup_tile_map(
    mut commands: Commands,
    map_gen: Res<MapGenConfig>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.insert_resource(HoveredCell::default());

    let root = commands
        .spawn((
            Name::new("MapRoot"),
            MapRoot,
            YSort { base_z: 0.0 },
            Visibility::Visible,
            map_root_transform(),
        ))
        .id();

    commands.insert_resource(MapRootEntity(root));

    let tiles = generate_tiles(&map_gen);
    let w = GRID_CELLS.x as i32;
    let h = GRID_CELLS.y as i32;

    for y in 0..h {
        for x in 0..w {
            let kind = tiles[(y * w + x) as usize];
            let cell = IVec2::new(x, y);
            let tile = commands
                .spawn((
                    Name::new(format!("Tile {cell:?}")),
                    Sprite {
                        color: kind.color(),
                        custom_size: Some(CELL_SIZE),
                        ..default()
                    },
                    Transform::from_translation(cell_center_local(cell).extend(0.0)),
                    TileSprite,
                ))
                .id();
            commands.entity(root).add_child(tile);
        }
    }

    let grid_mesh = build_grid_line_mesh(GRID_CELLS, CELL_SIZE);
    let grid = commands
        .spawn((
            Name::new("GridOverlay"),
            GridOverlay,
            Mesh2d(meshes.add(grid_mesh)),
            MeshMaterial2d(materials.add(ColorMaterial::from_color(Color::srgba(
                0.72, 0.72, 0.76, 0.42,
            )))),
            Transform::from_translation(Vec3::new(0.0, 0.0, 1.0)),
        ))
        .id();
    commands.entity(root).add_child(grid);

    let hover = commands
        .spawn((
            Name::new("HoverHighlight"),
            Sprite {
                color: Color::srgba(1.0, 0.95, 0.6, 0.35),
                custom_size: Some(CELL_SIZE * 1.06),
                ..default()
            },
            Transform::from_translation(Vec3::new(0.0, 0.0, 2.0)),
            Visibility::Hidden,
            HoverHighlight,
        ))
        .id();
    commands.entity(root).add_child(hover);

    let day_night = commands
        .spawn((
            Name::new("DayNightOverlay"),
            Sprite {
                color: Color::srgba(0.05, 0.09, 0.18, 0.0),
                custom_size: Some(map_world_size()),
                ..default()
            },
            Transform::from_translation(Vec3::new(0.0, 0.0, 40.0)),
            DayNightOverlay,
        ))
        .id();
    commands.entity(root).add_child(day_night);

    commands.insert_resource(TileMap {
        width: GRID_CELLS.x,
        height: GRID_CELLS.y,
        tiles,
    });
}

pub fn update_hovered_cell(
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_q: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    hud_block: Res<HudPointerBlock>,
    mut hovered: ResMut<HoveredCell>,
) {
    if hud_block.0 {
        hovered.0 = None;
        return;
    }

    let Ok(window) = windows.single() else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        hovered.0 = None;
        return;
    };
    let Ok((camera, cam_tf)) = camera_q.single() else {
        return;
    };
    let Ok(world) = camera.viewport_to_world_2d(cam_tf, cursor) else {
        hovered.0 = None;
        return;
    };
    hovered.0 = world_pos_to_cell(world);
}

pub fn sync_hover_highlight(
    time: Res<Time>,
    hovered: Res<HoveredCell>,
    placement_preview: Option<Res<ConstructionPlacementPreview>>,
    tilemap: Res<TileMap>,
    mut q: Query<(&mut Transform, &mut Sprite, &mut Visibility), With<HoverHighlight>>,
) {
    let Ok((mut tf, mut sprite, mut vis)) = q.single_mut() else {
        return;
    };

    if let Some(cell) = hovered.0 {
        let _ = tilemap.get(cell);
        let pulse = (time.elapsed_secs() * 5.0).sin() * 0.5 + 0.5;
        let alpha = 0.28 + pulse * 0.22;
        if let Some(preview) = placement_preview.as_ref().filter(|preview| preview.active) {
            let footprint_size = preview.footprint.as_vec2() * CELL_SIZE;
            let min = cell_center_local(cell) - CELL_SIZE * 0.5;
            let center = min + footprint_size * 0.5;
            tf.translation = center.extend(2.0);
            sprite.custom_size = Some(footprint_size * 1.04);
            sprite.color = if preview.valid {
                Color::srgba(0.24, 0.92, 0.38, alpha + 0.08)
            } else {
                Color::srgba(0.92, 0.20, 0.22, alpha + 0.08)
            };
        } else {
            tf.translation = cell_center_local(cell).extend(2.0);
            sprite.custom_size = Some(CELL_SIZE * 1.06);
            sprite.color = Color::srgba(1.0, 0.92, 0.45, alpha);
        }
        *vis = Visibility::Visible;
    } else {
        *vis = Visibility::Hidden;
    }
}

pub fn sync_y_sort(mut q: Query<(&YSort, &mut Transform)>) {
    for (sort, mut tf) in &mut q {
        tf.translation.z = sort.base_z - tf.translation.y * Y_SORT_SCALE;
    }
}

pub fn sync_day_night_overlay(
    clock: Res<GameClock>,
    mut q: Query<&mut Sprite, With<DayNightOverlay>>,
) {
    let Ok(mut sprite) = q.single_mut() else {
        return;
    };
    let darkness = 1.0 - clock.daylight_factor();
    sprite.color = Color::srgba(0.05, 0.09, 0.18, darkness * 0.55);
}
