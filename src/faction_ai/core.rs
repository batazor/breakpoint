use std::collections::HashSet;

use bevy::prelude::*;

use crate::{
    buildings::{BuildingFootprint, BuildingKind, building_definition},
    map::{CELL_SIZE, MapGridDimensions, TileKind, TileMap},
    resources::Stockpile,
};

use super::{FactionAiBuildPlan, FactionAiDirective};

const AI_EMERGENCY_RESERVE_FOOD: u32 = 24;
const AI_EMERGENCY_RESERVE_WOOD: u32 = 36;
const AI_EMERGENCY_RESERVE_STONE: u32 = 20;
const AI_EMERGENCY_RESERVE_GOLD: u32 = 6;
const AI_CONSTRUCTION_BUDGET_RATIO: f32 = 0.72;
const AI_MILITARY_BUDGET_RATIO: f32 = 0.64;
const AI_MILITARY_BUDGET_RATIO_THREATENED: f32 = 0.86;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FactionAiReserve {
    pub food: u32,
    pub wood: u32,
    pub stone: u32,
    pub gold: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactionBuildZone {
    Housing,
    Military,
    Economic,
    Defensive,
    SafeCore,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FactionBudgetBucket {
    Construction,
    Military,
}

#[derive(Clone, Copy, Debug)]
pub struct OwnedStructure {
    pub kind: BuildingKind,
    pub footprint: BuildingFootprint,
}

#[derive(Clone, Debug)]
pub struct OwnerBuildContext {
    pub core_center: Vec2,
    pub base_radius: f32,
    pub perimeter_radius: f32,
    pub safe_radius: f32,
    pub housing_cluster: Vec<Vec2>,
    pub military_cluster: Vec<Vec2>,
    pub economic_cluster: Vec<Vec2>,
    pub defensive_cluster: Vec<Vec2>,
    pub all_buildings: Vec<OwnedStructure>,
    pub all_sites: Vec<BuildingFootprint>,
}

pub fn planner_building_footprint(kind: BuildingKind) -> UVec2 {
    match kind {
        BuildingKind::Campfire => UVec2::ONE,
        BuildingKind::Bed => UVec2::ONE,
        BuildingKind::Tent => UVec2::ONE,
        BuildingKind::Garden => UVec2::new(4, 4),
        BuildingKind::House | BuildingKind::OrcHouse => UVec2::new(2, 2),
        BuildingKind::OrcTower | BuildingKind::Tower => UVec2::new(2, 2),
        BuildingKind::Archery | BuildingKind::Barracks | BuildingKind::Monastery => {
            UVec2::new(3, 3)
        }
        BuildingKind::Castle => UVec2::new(4, 4),
    }
}

pub fn faction_ai_emergency_reserve(
    stockpile: &Stockpile,
    directive: Option<FactionAiDirective>,
) -> FactionAiReserve {
    let threatened = matches!(
        directive,
        Some(
            FactionAiDirective::Defend | FactionAiDirective::Recover | FactionAiDirective::Regroup
        )
    );
    let food = if threatened {
        AI_EMERGENCY_RESERVE_FOOD + 8
    } else {
        AI_EMERGENCY_RESERVE_FOOD
    };
    let wood = if threatened {
        AI_EMERGENCY_RESERVE_WOOD + 10
    } else {
        AI_EMERGENCY_RESERVE_WOOD
    };
    let stone = if threatened {
        AI_EMERGENCY_RESERVE_STONE + 12
    } else {
        AI_EMERGENCY_RESERVE_STONE
    };
    let gold = if threatened {
        AI_EMERGENCY_RESERVE_GOLD + 4
    } else {
        AI_EMERGENCY_RESERVE_GOLD
    };
    FactionAiReserve {
        food: food.min(stockpile.food),
        wood: wood.min(stockpile.wood),
        stone: stone.min(stockpile.stone),
        gold: gold.min(stockpile.gold),
    }
}

fn budget_bucket_for_building(kind: BuildingKind) -> FactionBudgetBucket {
    match kind {
        BuildingKind::Archery
        | BuildingKind::Barracks
        | BuildingKind::Tower
        | BuildingKind::OrcTower => FactionBudgetBucket::Military,
        BuildingKind::Campfire
        | BuildingKind::Bed
        | BuildingKind::Castle
        | BuildingKind::Garden
        | BuildingKind::House
        | BuildingKind::OrcHouse
        | BuildingKind::Monastery
        | BuildingKind::Tent => FactionBudgetBucket::Construction,
    }
}

fn build_budget_ratio(bucket: FactionBudgetBucket, directive: Option<FactionAiDirective>) -> f32 {
    match bucket {
        FactionBudgetBucket::Construction => match directive {
            Some(FactionAiDirective::Defend | FactionAiDirective::Recover) => 0.55,
            _ => AI_CONSTRUCTION_BUDGET_RATIO,
        },
        FactionBudgetBucket::Military => match directive {
            Some(
                FactionAiDirective::Defend
                | FactionAiDirective::Recover
                | FactionAiDirective::Regroup,
            ) => AI_MILITARY_BUDGET_RATIO_THREATENED,
            Some(FactionAiDirective::Raid | FactionAiDirective::GarrisonTowers) => 0.78,
            _ => AI_MILITARY_BUDGET_RATIO,
        },
    }
}

pub fn build_action_within_budget(
    kind: BuildingKind,
    stockpile: &Stockpile,
    reserve: FactionAiReserve,
    directive: Option<FactionAiDirective>,
) -> bool {
    let cost = building_definition(kind).build_cost;
    let spendable = Stockpile {
        food: stockpile.food.saturating_sub(reserve.food),
        wood: stockpile.wood.saturating_sub(reserve.wood),
        stone: stockpile.stone.saturating_sub(reserve.stone),
        gold: stockpile.gold.saturating_sub(reserve.gold),
    };
    let ratio = build_budget_ratio(budget_bucket_for_building(kind), directive);
    let budgeted = Stockpile {
        food: ((spendable.food as f32) * ratio).floor() as u32,
        wood: ((spendable.wood as f32) * ratio).floor() as u32,
        stone: ((spendable.stone as f32) * ratio).floor() as u32,
        gold: ((spendable.gold as f32) * ratio).floor() as u32,
    };

    cost.can_afford(&spendable) && cost.can_afford(&budgeted)
}

pub fn select_build_action_index(
    actions: &[FactionAiBuildPlan],
    stockpile: &Stockpile,
    directive: Option<FactionAiDirective>,
) -> Option<usize> {
    let reserve = faction_ai_emergency_reserve(stockpile, directive);
    actions.iter().position(|action| {
        build_action_within_budget(action.building_kind, stockpile, reserve, directive)
    })
}

pub fn build_zone_for_kind(kind: BuildingKind) -> FactionBuildZone {
    match kind {
        BuildingKind::Bed | BuildingKind::House | BuildingKind::Tent | BuildingKind::OrcHouse => {
            FactionBuildZone::Housing
        }
        BuildingKind::Archery | BuildingKind::Barracks => FactionBuildZone::Military,
        BuildingKind::Garden | BuildingKind::Campfire => FactionBuildZone::Economic,
        BuildingKind::Tower | BuildingKind::OrcTower => FactionBuildZone::Defensive,
        BuildingKind::Monastery | BuildingKind::Castle => FactionBuildZone::SafeCore,
    }
}

pub fn build_owner_build_context(
    owner_buildings: Vec<OwnedStructure>,
    all_buildings: Vec<OwnedStructure>,
    all_sites: Vec<BuildingFootprint>,
    grid: &MapGridDimensions,
) -> OwnerBuildContext {
    let owner_centers = owner_buildings
        .iter()
        .map(|structure| structure.footprint.center_world(grid))
        .collect::<Vec<_>>();
    let core_center = if owner_centers.is_empty() {
        crate::map::cell_center_local(
            IVec2::new(
                (grid.width as i32 / 2).max(0),
                (grid.height as i32 / 2).max(0),
            ),
            grid,
        )
    } else {
        owner_centers
            .iter()
            .copied()
            .reduce(|acc, center| acc + center)
            .map(|sum| sum / owner_centers.len() as f32)
            .unwrap_or(Vec2::ZERO)
    };
    let base_radius = owner_centers
        .iter()
        .map(|center| center.distance(core_center))
        .fold(CELL_SIZE.x * 2.0, f32::max)
        .max(CELL_SIZE.x * 2.0);

    let mut housing_cluster = Vec::new();
    let mut military_cluster = Vec::new();
    let mut economic_cluster = Vec::new();
    let mut defensive_cluster = Vec::new();
    for structure in &owner_buildings {
        let center = structure.footprint.center_world(grid);
        match build_zone_for_kind(structure.kind) {
            FactionBuildZone::Housing => housing_cluster.push(center),
            FactionBuildZone::Military => military_cluster.push(center),
            FactionBuildZone::Economic => economic_cluster.push(center),
            FactionBuildZone::Defensive => defensive_cluster.push(center),
            FactionBuildZone::SafeCore => {}
        }
    }

    OwnerBuildContext {
        core_center,
        base_radius,
        perimeter_radius: base_radius + CELL_SIZE.x * 1.35,
        safe_radius: (base_radius * 0.55).max(CELL_SIZE.x * 1.5),
        housing_cluster,
        military_cluster,
        economic_cluster,
        defensive_cluster,
        all_buildings,
        all_sites,
    }
}

pub fn score_build_site_candidate(
    kind: BuildingKind,
    footprint: BuildingFootprint,
    ctx: &OwnerBuildContext,
    grid: &MapGridDimensions,
) -> f32 {
    let center = footprint.center_world(grid);
    let radius = center.distance(ctx.core_center);
    let zone = build_zone_for_kind(kind);
    let nearest_cluster_dist = |cluster: &[Vec2]| -> Option<f32> {
        cluster
            .iter()
            .map(|candidate| candidate.distance(center))
            .min_by(|a, b| a.total_cmp(b))
    };
    let nearest_building_dist = ctx
        .all_buildings
        .iter()
        .map(|existing| existing.footprint.center_world(grid).distance(center))
        .min_by(|a, b| a.total_cmp(b))
        .unwrap_or(ctx.base_radius);
    let nearest_tower_dist = ctx
        .all_buildings
        .iter()
        .filter(|existing| matches!(existing.kind, BuildingKind::Tower | BuildingKind::OrcTower))
        .map(|existing| existing.footprint.center_world(grid).distance(center))
        .min_by(|a, b| a.total_cmp(b));

    let mut score = (CELL_SIZE.x * 0.8 - nearest_building_dist).max(0.0) * 12.0;

    match zone {
        FactionBuildZone::Housing => {
            let desired_radius = (ctx.safe_radius * 0.9).max(CELL_SIZE.x * 1.25);
            score += (radius - desired_radius).abs() * 2.4;
            if radius > ctx.perimeter_radius * 0.82 {
                score += 180.0;
            }
            if let Some(cluster_dist) = nearest_cluster_dist(&ctx.housing_cluster) {
                score += cluster_dist * 0.45;
            }
            if let Some(tower_dist) = nearest_tower_dist {
                score += (CELL_SIZE.x * 3.0 - tower_dist).max(0.0) * 6.0;
            }
        }
        FactionBuildZone::Military => {
            let desired_radius = ctx.perimeter_radius * 0.82;
            score += (radius - desired_radius).abs() * 2.2;
            if let Some(cluster_dist) = nearest_cluster_dist(&ctx.military_cluster) {
                score += cluster_dist * 0.35;
            }
            if radius < ctx.safe_radius * 0.75 {
                score += 90.0;
            }
        }
        FactionBuildZone::Economic => {
            let desired_radius = (ctx.base_radius * 0.72).max(CELL_SIZE.x * 1.5);
            score += (radius - desired_radius).abs() * 1.8;
            if let Some(cluster_dist) = nearest_cluster_dist(&ctx.economic_cluster) {
                score += cluster_dist * 0.3;
            }
            if radius > ctx.perimeter_radius * 0.9 {
                score += 70.0;
            }
        }
        FactionBuildZone::Defensive => {
            score += (radius - ctx.perimeter_radius).abs() * 3.4;
            if let Some(cluster_dist) = nearest_cluster_dist(&ctx.defensive_cluster) {
                score += (CELL_SIZE.x * 4.5 - cluster_dist).max(0.0) * 4.5;
            }
            if radius < ctx.safe_radius {
                score += (ctx.safe_radius - radius) * 6.0 + 180.0;
            }
            if radius < ctx.base_radius * 0.8 {
                score += 140.0;
            }
        }
        FactionBuildZone::SafeCore => {
            score += radius * 2.7;
            if radius > ctx.safe_radius {
                score += 120.0;
            }
        }
    }

    score
}

pub fn choose_build_site_origin(
    kind: BuildingKind,
    tilemap: &TileMap,
    blocked_cells: &HashSet<IVec2>,
    ctx: &OwnerBuildContext,
    grid: &MapGridDimensions,
) -> Option<IVec2> {
    let size = planner_building_footprint(kind);
    let existing_buildings = ctx
        .all_buildings
        .iter()
        .map(|structure| structure.footprint)
        .collect::<Vec<_>>();

    let mut candidates = Vec::new();
    for y in 0..=(tilemap.height as i32 - size.y as i32) {
        for x in 0..=(tilemap.width as i32 - size.x as i32) {
            let origin = IVec2::new(x, y);
            if !can_place_ai_building_at(
                tilemap,
                blocked_cells,
                origin,
                size,
                &existing_buildings,
                &ctx.all_sites,
            ) {
                continue;
            }
            let footprint = BuildingFootprint { origin, size };
            let score = score_build_site_candidate(kind, footprint, ctx, grid);
            candidates.push((score, origin));
        }
    }

    candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
    candidates.first().map(|(_, origin)| *origin)
}

fn can_place_ai_building_at(
    tilemap: &TileMap,
    blocked_cells: &HashSet<IVec2>,
    origin: IVec2,
    size: UVec2,
    existing_buildings: &[BuildingFootprint],
    existing_sites: &[BuildingFootprint],
) -> bool {
    if origin.x < 0
        || origin.y < 0
        || origin.x + size.x as i32 > tilemap.width as i32
        || origin.y + size.y as i32 > tilemap.height as i32
    {
        return false;
    }

    for dy in 0..size.y as i32 {
        for dx in 0..size.x as i32 {
            let cell = origin + IVec2::new(dx, dy);
            if tilemap.get(cell) != Some(TileKind::Grass) || blocked_cells.contains(&cell) {
                return false;
            }
        }
    }

    for footprint in existing_buildings.iter().chain(existing_sites.iter()) {
        if footprint.cells().any(|occupied| {
            occupied.x >= origin.x
                && occupied.y >= origin.y
                && occupied.x < origin.x + size.x as i32
                && occupied.y < origin.y + size.y as i32
        }) {
            return false;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_grass_tilemap(width: u32, height: u32) -> TileMap {
        TileMap {
            width,
            height,
            tiles: vec![TileKind::Grass; (width * height) as usize],
        }
    }

    fn castle(origin: IVec2) -> OwnedStructure {
        OwnedStructure {
            kind: BuildingKind::Castle,
            footprint: BuildingFootprint {
                origin,
                size: UVec2::new(4, 4),
            },
        }
    }

    fn test_grid_24() -> MapGridDimensions {
        MapGridDimensions {
            width: 24,
            height: 24,
        }
    }

    #[test]
    fn build_action_selection_respects_emergency_reserve() {
        let actions = vec![FactionAiBuildPlan {
            building_kind: BuildingKind::House,
            priority: 100,
            rationale: "house".to_string(),
        }];
        let stockpile = Stockpile {
            food: 20,
            wood: 108,
            stone: 32,
            gold: 0,
        };
        assert_eq!(select_build_action_index(&actions, &stockpile, None), None);
    }

    #[test]
    fn tower_sites_score_farther_out_than_inner_tower_sites() {
        let tilemap = all_grass_tilemap(24, 24);
        let grid = test_grid_24();
        let owner_buildings = vec![castle(IVec2::new(10, 10))];
        let ctx = build_owner_build_context(owner_buildings.clone(), owner_buildings, Vec::new(), &grid);
        let blocked = HashSet::new();

        let inner_tower_footprint = BuildingFootprint {
            origin: IVec2::new(10, 13),
            size: planner_building_footprint(BuildingKind::Tower),
        };
        let chosen_tower_origin =
            choose_build_site_origin(BuildingKind::Tower, &tilemap, &blocked, &ctx, &grid)
                .expect("tower origin");
        let chosen_tower_footprint = BuildingFootprint {
            origin: chosen_tower_origin,
            size: planner_building_footprint(BuildingKind::Tower),
        };

        let inner_score =
            score_build_site_candidate(BuildingKind::Tower, inner_tower_footprint, &ctx, &grid);
        let chosen_score =
            score_build_site_candidate(BuildingKind::Tower, chosen_tower_footprint, &ctx, &grid);

        assert!(
            chosen_score < inner_score,
            "chosen tower placement should outrank an inner defensive placement"
        );
    }

    #[test]
    fn choose_build_site_origin_pushes_towers_farther_out_than_houses() {
        let tilemap = all_grass_tilemap(24, 24);
        let grid = test_grid_24();
        let owner_buildings = vec![castle(IVec2::new(10, 10))];
        let ctx = build_owner_build_context(owner_buildings.clone(), owner_buildings, Vec::new(), &grid);
        let blocked = HashSet::new();

        let house_origin =
            choose_build_site_origin(BuildingKind::House, &tilemap, &blocked, &ctx, &grid)
                .expect("house origin");
        let tower_origin =
            choose_build_site_origin(BuildingKind::Tower, &tilemap, &blocked, &ctx, &grid)
                .expect("tower origin");

        let core = ctx.core_center;
        let house_radius = BuildingFootprint {
            origin: house_origin,
            size: planner_building_footprint(BuildingKind::House),
        }
        .center_world(&grid)
        .distance(core);
        let tower_radius = BuildingFootprint {
            origin: tower_origin,
            size: planner_building_footprint(BuildingKind::Tower),
        }
        .center_world(&grid)
        .distance(core);

        assert!(tower_radius > house_radius);
    }
}
