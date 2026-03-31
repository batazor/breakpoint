//! Склады игроков: четыре типа ресурсов на сущности с `Player` и стабильным `PlayerId`.

use bevy::prelude::*;
use std::collections::HashMap;

use crate::buildings::{
    Building, BuildingKind, BuildingLevel, castle_storage_capacity, highest_castle_level_for_owner,
};
use crate::npcs::{Npc, NpcRole};

/// Сколько игроков создаётся при старте сессии (заглушка до лобби/сети).
pub const INITIAL_PLAYER_COUNT: u32 = 4;

/// Стабильный числовой id игрока (не путать с `Entity`).
#[derive(Component, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PlayerId(pub u32);

/// Маркер сущности-игрока (юниты/здания без этого компонента).
#[derive(Component, Debug)]
pub struct Player;

#[derive(Component, Clone, Debug)]
pub struct Faction {
    pub name: String,
}

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct FactionPower {
    pub current: u32,
}

#[derive(Component, Clone, Debug, Default)]
pub struct FactionDiplomacy {
    pub scores: HashMap<PlayerId, i16>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactionDiplomacyStatus {
    Ally,
    Neutral,
    Enemy,
}

impl FactionDiplomacyStatus {
    pub const fn from_score(score: i16) -> Self {
        match score {
            i16::MIN..=-40 => Self::Enemy,
            40..=i16::MAX => Self::Ally,
            _ => Self::Neutral,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Ally => "Ally",
            Self::Neutral => "Neutral",
            Self::Enemy => "Enemy",
        }
    }
}

impl FactionDiplomacy {
    pub fn score_to(&self, other: PlayerId) -> i16 {
        self.scores.get(&other).copied().unwrap_or(0)
    }
}

/// Запасы: еда, древесина («дерево»), камень, золото.
#[derive(Component, Clone, Debug, Default)]
pub struct Stockpile {
    pub food: u32,
    pub wood: u32,
    pub stone: u32,
    pub gold: u32,
}

impl Stockpile {
    pub fn clamp_each_to(&mut self, cap: u32) {
        self.food = self.food.min(cap);
        self.wood = self.wood.min(cap);
        self.stone = self.stone.min(cap);
        self.gold = self.gold.min(cap);
    }
}

pub fn setup_players(mut commands: Commands) {
    for id in 0..INITIAL_PLAYER_COUNT {
        let player_id = PlayerId(id);
        commands.spawn((
            Player,
            player_id,
            Faction {
                name: generated_faction_name(id),
            },
            FactionPower::default(),
            FactionDiplomacy {
                scores: generated_faction_diplomacy(player_id),
            },
            Stockpile::default(),
        ));
    }
}

fn generated_faction_name(id: u32) -> String {
    const PREFIXES: &[&str] = &[
        "Iron", "Amber", "North", "Oak", "Silver", "Ash", "Red", "Stone",
    ];
    const SUFFIXES: &[&str] = &[
        "Keep", "Banner", "March", "Hearth", "Crown", "Vale", "Watch", "Hall",
    ];
    let prefix = PREFIXES[id as usize % PREFIXES.len()];
    let suffix = SUFFIXES[(id as usize * 3 + 1) % SUFFIXES.len()];
    format!("{prefix} {suffix}")
}

fn generated_faction_diplomacy(self_id: PlayerId) -> HashMap<PlayerId, i16> {
    let mut scores = HashMap::new();
    for other in 0..INITIAL_PLAYER_COUNT {
        let other_id = PlayerId(other);
        if other_id == self_id {
            continue;
        }
        scores.insert(
            other_id,
            generated_faction_relation_score(self_id, other_id),
        );
    }
    scores
}

fn generated_faction_relation_score(a: PlayerId, b: PlayerId) -> i16 {
    let low = a.0.min(b.0);
    let high = a.0.max(b.0);
    match ((low * 31 + high * 17) % 3) as i16 {
        0 => 55,
        1 => 0,
        _ => -60,
    }
}

fn npc_power_value(role: NpcRole) -> u32 {
    match role {
        NpcRole::Settler => 45,
        NpcRole::Archer => 68,
        NpcRole::Lancer => 74,
        NpcRole::Monk => 63,
        NpcRole::Pawn => 57,
        NpcRole::Warrior => 82,
        NpcRole::Miner => 58,
        NpcRole::Soldier => 64,
        NpcRole::Noble => 56,
        NpcRole::Builder => 55,
        NpcRole::Farmer => 48,
        NpcRole::AnimalKeeper => 50,
    }
}

fn building_power_value(kind: BuildingKind, level: u8) -> u32 {
    match kind {
        BuildingKind::House => 90,
        BuildingKind::Archery => 130 + level as u32 * 22,
        BuildingKind::Barracks => 150 + level as u32 * 26,
        BuildingKind::Castle => 240 + level as u32 * 70,
        BuildingKind::Monastery => 215,
        BuildingKind::Tower => 185 + level as u32 * 34,
    }
}

pub fn refresh_faction_power(
    npcs: Query<(&PlayerId, &NpcRole), With<Npc>>,
    buildings: Query<(&PlayerId, &Building, &BuildingLevel), With<Building>>,
    mut players: Query<(&PlayerId, &mut FactionPower), With<Player>>,
) {
    let building_snapshot = buildings
        .iter()
        .map(|(owner, building, level)| (*owner, building.kind, level.0))
        .collect::<Vec<_>>();

    for (owner, mut power) in &mut players {
        let npc_power: u32 = npcs
            .iter()
            .filter(|(npc_owner, _)| **npc_owner == *owner)
            .map(|(_, role)| npc_power_value(*role))
            .sum();
        let building_power: u32 = building_snapshot
            .iter()
            .filter(|(building_owner, _, _)| *building_owner == *owner)
            .map(|(_, kind, level)| building_power_value(*kind, *level))
            .sum();

        power.current = npc_power + building_power;
    }
}

pub fn clamp_stockpiles_to_castle_capacity(
    castles: Query<(&PlayerId, &Building, &BuildingLevel), With<Building>>,
    mut players: Query<(&PlayerId, &mut Stockpile), With<Player>>,
) {
    for (owner, mut stockpile) in &mut players {
        let castle_level = highest_castle_level_for_owner(*owner, &castles);
        if castle_level == 0 {
            continue;
        }
        stockpile.clamp_each_to(castle_storage_capacity(castle_level));
    }
}

pub fn faction_relation_score_between(
    a: PlayerId,
    b: PlayerId,
    diplomacy_q: &Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
) -> i16 {
    if a == b {
        return 100;
    }
    diplomacy_q
        .iter()
        .find(|(id, _)| **id == a)
        .map(|(_, diplomacy)| diplomacy.score_to(b))
        .unwrap_or(0)
}

pub fn faction_power_of(
    owner: PlayerId,
    power_q: &Query<(&PlayerId, &FactionPower), With<Player>>,
) -> u32 {
    power_q
        .iter()
        .find(|(id, _)| **id == owner)
        .map(|(_, power)| power.current)
        .unwrap_or(0)
}

pub fn effective_ai_relation_score_between(
    a: PlayerId,
    b: PlayerId,
    diplomacy_q: &Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    power_q: &Query<(&PlayerId, &FactionPower), With<Player>>,
) -> i16 {
    let base = faction_relation_score_between(a, b, diplomacy_q);
    if a == b {
        return base;
    }

    let self_power = faction_power_of(a, power_q) as i32;
    let other_power = faction_power_of(b, power_q) as i32;
    let power_bias = ((self_power - other_power) / 25).clamp(-30, 30) as i16;
    (base - power_bias).clamp(-100, 100)
}

pub fn effective_ai_status_between(
    a: PlayerId,
    b: PlayerId,
    diplomacy_q: &Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    power_q: &Query<(&PlayerId, &FactionPower), With<Player>>,
) -> FactionDiplomacyStatus {
    FactionDiplomacyStatus::from_score(effective_ai_relation_score_between(
        a,
        b,
        diplomacy_q,
        power_q,
    ))
}

pub fn faction_raid_aggression_between(
    a: PlayerId,
    b: PlayerId,
    diplomacy_q: &Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    power_q: &Query<(&PlayerId, &FactionPower), With<Player>>,
) -> f32 {
    let effective = effective_ai_relation_score_between(a, b, diplomacy_q, power_q) as f32;
    let self_power = faction_power_of(a, power_q) as f32;
    let other_power = faction_power_of(b, power_q) as f32;
    let power_factor = if other_power <= 1.0 {
        1.25
    } else {
        (self_power / other_power).clamp(0.45, 1.55)
    };
    (((-effective).max(0.0) / 100.0) * power_factor).clamp(0.0, 1.0)
}

pub fn trade_between_factions(
    time: Res<Time>,
    diplomacy_q: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    power_q: Query<(&PlayerId, &FactionPower), With<Player>>,
    mut players: ParamSet<(
        Query<(Entity, &PlayerId, &Stockpile), With<Player>>,
        Query<&mut Stockpile, With<Player>>,
    )>,
    mut timer: Local<Option<Timer>>,
) {
    let timer = timer.get_or_insert_with(|| Timer::from_seconds(3.5, TimerMode::Repeating));
    timer.tick(time.delta());
    if !timer.just_finished() {
        return;
    }

    let snapshot = players
        .p0()
        .iter()
        .map(|(entity, id, stockpile)| (entity, *id, stockpile.clone()))
        .collect::<Vec<_>>();

    for i in 0..snapshot.len() {
        for j in (i + 1)..snapshot.len() {
            let (entity_a, id_a, stock_a) = &snapshot[i];
            let (entity_b, id_b, stock_b) = &snapshot[j];
            let status = effective_ai_status_between(*id_a, *id_b, &diplomacy_q, &power_q);
            if matches!(status, FactionDiplomacyStatus::Enemy) {
                continue;
            }

            let trade_unit = if matches!(status, FactionDiplomacyStatus::Ally) {
                10
            } else {
                4
            };

            let mut player_stocks = players.p1();
            let Ok([mut left, mut right]) = player_stocks.get_many_mut([*entity_a, *entity_b])
            else {
                continue;
            };

            balance_resource(&mut left.food, &mut right.food, trade_unit);
            balance_resource(&mut left.wood, &mut right.wood, trade_unit);
            balance_resource(&mut left.stone, &mut right.stone, trade_unit);
            balance_resource(&mut left.gold, &mut right.gold, trade_unit / 2);

            let _ = (stock_a, stock_b);
        }
    }
}

fn balance_resource(a: &mut u32, b: &mut u32, unit: u32) {
    if *a > *b + unit * 3 {
        let transfer = ((*a - *b) / 4).min(unit).min(*a);
        *a -= transfer;
        *b += transfer;
    } else if *b > *a + unit * 3 {
        let transfer = ((*b - *a) / 4).min(unit).min(*b);
        *b -= transfer;
        *a += transfer;
    }
}
