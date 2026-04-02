//! Мост карты игры и крейта `sheep`: террейн, родитель в иерархии, спавн.

use bevy::prelude::*;
use rand::{SeedableRng, rngs::StdRng, seq::SliceRandom};
use std::sync::{Arc, RwLock};

use sheep::{
    INITIAL_SHEEP, MoverOccupancy, SheepMapParent, SheepSpawnPending, SheepTerrain, SheepTerrainRes,
};

use crate::map::{MapRootEntity, TileKind, TileMap, WorldSeedCandidates};
use crate::map_procgen::MapGenConfig;
use crate::trees::TreeCells;

#[derive(Resource, Clone)]
pub struct SheepTerrainRuntime(pub Arc<RwLock<TileMap>>);

struct TileMapTerrainRuntime(Arc<RwLock<TileMap>>);

impl SheepTerrain for TileMapTerrainRuntime {
    fn is_grass(&self, cell: IVec2) -> bool {
        self.0.read().ok().and_then(|map| map.get(cell)) == Some(TileKind::Grass)
    }

    fn try_random_grass_neighbor(&self, from: IVec2) -> Option<IVec2> {
        let mut dirs = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y];
        dirs.shuffle(&mut rand::rng());
        for d in dirs {
            let next = from + d;
            if self.is_grass(next) {
                return Some(next);
            }
        }
        None
    }
}

pub fn setup_sheep_world(
    mut commands: Commands,
    tilemap: Res<TileMap>,
    world_seed_candidates: Res<WorldSeedCandidates>,
    map_root: Res<MapRootEntity>,
    occupancy: Res<MoverOccupancy>,
    map_gen: Res<MapGenConfig>,
    tree_cells: Option<Res<TreeCells>>,
) {
    let runtime = SheepTerrainRuntime(Arc::new(RwLock::new(tilemap.clone())));
    commands.insert_resource(runtime.clone());
    commands.insert_resource(SheepTerrainRes(Box::new(TileMapTerrainRuntime(
        runtime.0.clone(),
    ))));
    commands.insert_resource(SheepMapParent(map_root.0));

    let tree_cells = tree_cells
        .as_ref()
        .map(|cells| cells.0.as_slice())
        .unwrap_or(&[]);
    let candidates: Vec<IVec2> = world_seed_candidates
        .sheep_cells
        .iter()
        .copied()
        .filter(|cell| occupancy.is_free(*cell) && !tree_cells.contains(cell))
        .collect();

    let seed = map_gen.seed.unwrap_or(0xD3ADB33Fu64) ^ 0x5EEFu64;
    let mut rng = StdRng::seed_from_u64(seed);
    let cells = pick_flock_cells(candidates, INITIAL_SHEEP, &mut rng);

    if !cells.is_empty() {
        commands.insert_resource(SheepSpawnPending(cells));
    }
}

pub fn sync_sheep_terrain_bridge(tilemap: Res<TileMap>, runtime: Option<Res<SheepTerrainRuntime>>) {
    if !tilemap.is_changed() {
        return;
    }
    let Some(runtime) = runtime else {
        return;
    };
    if let Ok(mut map) = runtime.0.write() {
        *map = tilemap.clone();
    }
}

fn pick_flock_cells(mut candidates: Vec<IVec2>, count: usize, rng: &mut StdRng) -> Vec<IVec2> {
    if candidates.is_empty() || count == 0 {
        return Vec::new();
    }

    candidates.shuffle(rng);
    let flock_count = count.clamp(2, 3).min(candidates.len());
    let mut anchors = Vec::with_capacity(flock_count);
    anchors.push(candidates[0]);

    while anchors.len() < flock_count {
        let mut best_cell = None;
        let mut best_score = i32::MIN;
        for &candidate in &candidates {
            if anchors.contains(&candidate) {
                continue;
            }
            let min_dist_sq = anchors
                .iter()
                .map(|anchor| anchor.distance_squared(candidate))
                .min()
                .unwrap_or_default();
            if min_dist_sq > best_score {
                best_score = min_dist_sq;
                best_cell = Some(candidate);
            }
        }
        let Some(best_cell) = best_cell else {
            break;
        };
        anchors.push(best_cell);
    }

    let mut scored: Vec<(i32, i32, IVec2)> = candidates
        .into_iter()
        .map(|cell| {
            let (anchor_index, dist_sq) = anchors
                .iter()
                .enumerate()
                .map(|(i, anchor)| (i as i32, anchor.distance_squared(cell)))
                .min_by_key(|(_, dist)| *dist)
                .unwrap_or((0, 0));
            let noise = (cell.x * 31 + cell.y * 17) & 7;
            (anchor_index, dist_sq + noise, cell)
        })
        .collect();

    scored.sort_unstable_by_key(|(anchor_index, dist_sq, _)| (*anchor_index, *dist_sq));

    let mut selected = Vec::with_capacity(count.min(scored.len()));
    for (_, _, cell) in scored {
        if selected.len() >= count {
            break;
        }
        if selected.contains(&cell) {
            continue;
        }
        selected.push(cell);
    }

    selected
}
