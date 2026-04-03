use bevy::prelude::*;
use game_types::GameBalance;
use std::collections::HashMap;
use strum::EnumMessage;
use strum_macros::EnumMessage;

use crate::{
    buildings::{Building, BuildingKind, BuildingLevel},
    npcs::{Npc, NpcRole},
};

#[derive(
    Component, Clone, Copy, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize,
)]
pub struct PlayerId(pub u32);

#[derive(Component, Debug)]
pub struct Player;

#[derive(Component, Clone, Debug)]
pub struct Faction {
    pub name: String,
    pub kind: FactionKind,
}

#[derive(
    Component, Clone, Copy, Debug, PartialEq, Eq, EnumMessage, serde::Serialize, serde::Deserialize,
)]
pub enum FactionKind {
    #[strum(message = "Human")]
    Human,
    #[strum(message = "Orc")]
    Orc,
}

impl FactionKind {
    pub fn label(self) -> &'static str {
        self.get_message()
            .expect("FactionKind message must be defined")
    }
}

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct FactionPower {
    pub current: u32,
}

#[derive(Component, Clone, Debug, Default)]
pub struct FactionDiplomacy {
    pub scores: HashMap<PlayerId, i16>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, EnumMessage)]
pub enum FactionDiplomacyStatus {
    #[strum(message = "Ally")]
    Ally,
    #[strum(message = "Neutral")]
    Neutral,
    #[strum(message = "Enemy")]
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

    pub fn label(self) -> &'static str {
        self.get_message()
            .expect("FactionDiplomacyStatus message must be defined")
    }
}

impl FactionDiplomacy {
    pub fn score_to(&self, other: PlayerId) -> i16 {
        self.scores.get(&other).copied().unwrap_or(0)
    }
}

pub(crate) const INITIAL_PLAYER_COUNT: u32 = 3;

pub(crate) fn generated_faction_diplomacy(
    self_id: PlayerId,
    balance: &GameBalance,
) -> HashMap<PlayerId, i16> {
    let mut scores = HashMap::new();
    for other in 0..INITIAL_PLAYER_COUNT {
        let other_id = PlayerId(other);
        if other_id == self_id {
            continue;
        }
        scores.insert(
            other_id,
            generated_faction_relation_score(self_id, other_id, balance),
        );
    }
    scores
}

pub fn generated_faction_relation_score(a: PlayerId, b: PlayerId, balance: &GameBalance) -> i16 {
    let kind_for = |id: PlayerId| match id.0 {
        2 => FactionKind::Orc,
        _ => FactionKind::Human,
    };
    let kind_a = kind_for(a);
    let kind_b = kind_for(b);
    match (kind_a, kind_b) {
        (FactionKind::Human, FactionKind::Human) => balance.faction_diplomacy.human_human,
        (FactionKind::Orc, FactionKind::Orc) => balance.faction_diplomacy.orc_orc,
        _ => balance.faction_diplomacy.human_orc,
    }
}

fn npc_power_value(role: NpcRole) -> u32 {
    match role {
        NpcRole::Settler => 57,
        NpcRole::Archer => 68,
        NpcRole::Lancer => 74,
        NpcRole::Monk => 63,
        NpcRole::Pawn => 57,
        NpcRole::Goblin => 60,
        NpcRole::Warrior => 82,
        NpcRole::Barrel => 71,
        NpcRole::Tnt => 76,
        NpcRole::Torch => 73,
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
        BuildingKind::OrcHouse => 96,
        BuildingKind::OrcTower => 178,
        BuildingKind::Archery => 130 + level as u32 * 22,
        BuildingKind::Barracks => 150 + level as u32 * 26,
        BuildingKind::Bed => 30,
        BuildingKind::Campfire => 24,
        BuildingKind::Castle => 240 + level as u32 * 70,
        BuildingKind::Garden => 44,
        BuildingKind::Monastery => 215,
        BuildingKind::Tower => 185 + level as u32 * 34,
        BuildingKind::Tent => 40,
    }
}

pub fn refresh_faction_power(
    npcs: Query<(&PlayerId, &NpcRole), With<Npc>>,
    buildings: Query<(&PlayerId, &Building, &BuildingLevel, &game_types::Hp), With<Building>>,
    mut players: Query<(&PlayerId, &mut FactionPower), With<Player>>,
) {
    let building_snapshot = buildings
        .iter()
        .filter(|(_, _, _, hp)| hp.current > 0)
        .map(|(owner, building, level, _)| (*owner, building.kind, level.0))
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
