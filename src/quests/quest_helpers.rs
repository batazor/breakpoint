use bevy::prelude::*;
use game_types::GameBalance;

use crate::{
    buildings::{Building, BuildingKind, building_definition},
    factions::Player,
    resources::{PlayerId, Stockpile},
};

use super::quest_types::*;
use super::quest_builders;

pub fn has_open_quest_slot(journal: &QuestJournal) -> bool {
    journal.offered.is_none() && journal.active.is_empty()
}

pub fn player_has_building(
    buildings: &Query<(&PlayerId, &Building)>,
    owner: PlayerId,
    kind: BuildingKind,
) -> bool {
    buildings
        .iter()
        .any(|(building_owner, building)| *building_owner == owner && building.kind == kind)
}

pub fn accept_offered_quest(journal: &mut QuestJournal) {
    let Some(quest) = journal.offered.take() else {
        return;
    };
    if journal.active.iter().any(|active| active.id == quest.id)
        || journal.completed.iter().any(|done| done.id == quest.id)
    {
        return;
    }
    journal.active.push(quest);
}

pub fn decline_offered_quest(journal: &mut QuestJournal) {
    let Some(quest) = journal.offered.take() else {
        return;
    };
    if !journal.declined.contains(&quest.id) {
        journal.declined.push(quest.id);
    }
}

pub fn completed_quest_stub(id: QuestId, title: &str) -> CompletedQuest {
    CompletedQuest {
        id,
        title: title.to_string(),
    }
}

pub fn objective_owner(objective: &QuestObjective) -> u32 {
    match *objective {
        QuestObjective::BuildingOwned { owner, .. } => owner,
        QuestObjective::StockpileAtLeast { owner, .. } => owner,
        QuestObjective::BuildingLevelReached { owner, .. } => owner,
        QuestObjective::PetCat { owner } => owner,
    }
}

pub fn stockpile_amount(stockpile: Stockpile, kind: QuestResourceKind) -> u32 {
    match kind {
        QuestResourceKind::Food => stockpile.food,
        QuestResourceKind::Wood => stockpile.wood,
        QuestResourceKind::Stone => stockpile.stone,
        QuestResourceKind::Gold => stockpile.gold,
    }
}

pub fn resource_kind_label(kind: QuestResourceKind) -> &'static str {
    match kind {
        QuestResourceKind::Food => "еды",
        QuestResourceKind::Wood => "древесины",
        QuestResourceKind::Stone => "камня",
        QuestResourceKind::Gold => "золота",
    }
}

pub fn reward_summary(reward: QuestReward) -> String {
    let mut parts = Vec::new();
    if reward.stockpile.food > 0 {
        parts.push(format!("+{} food", reward.stockpile.food));
    }
    if reward.stockpile.wood > 0 {
        parts.push(format!("+{} wood", reward.stockpile.wood));
    }
    if reward.stockpile.stone > 0 {
        parts.push(format!("+{} stone", reward.stockpile.stone));
    }
    if reward.stockpile.gold > 0 {
        parts.push(format!("+{} gold", reward.stockpile.gold));
    }
    if parts.is_empty() {
        "no direct resource reward".to_string()
    } else {
        parts.join(", ")
    }
}

pub fn quest_suggestion_text(
    quest: &QuestEntry,
    players: &Query<(&PlayerId, &Stockpile), With<Player>>,
    balance: &GameBalance,
) -> String {
    match quest.objective {
        QuestObjective::StockpileAtLeast { owner, .. } => players
            .iter()
            .find(|(player_id, _)| player_id.0 == owner)
            .map(|(_, stockpile)| {
                let (kind, reason) = quest_builders::next_suggested_resource(*stockpile, balance);
                format!(
                    "Next Suggested Resource: {}. {}",
                    resource_kind_label(kind),
                    reason
                )
            })
            .unwrap_or_default(),
        _ => String::new(),
    }
}

pub fn active_quest_text(
    quest: &QuestEntry,
    buildings: &Query<(&PlayerId, &Building, &crate::buildings::BuildingLevel)>,
    players: &Query<(&PlayerId, &Stockpile), With<Player>>,
) -> String {
    match quest.objective {
        QuestObjective::BuildingOwned { owner, kind } => {
            let built = buildings.iter().any(|(building_owner, building, _)| {
                building_owner.0 == owner && building.kind == kind
            });
            format!(
                "{}\n\nProgress: {}.",
                quest.description,
                if built {
                    "готово".to_string()
                } else {
                    format!("нужно построить {}", kind.label())
                }
            )
        }
        QuestObjective::StockpileAtLeast {
            owner,
            kind,
            target,
        } => {
            let current = players
                .iter()
                .find(|(player_id, _)| player_id.0 == owner)
                .map(|(_, stockpile)| stockpile_amount(*stockpile, kind))
                .unwrap_or(0);
            format!(
                "{}\n\nProgress: {} / {} {}.",
                quest.description,
                current,
                target,
                resource_kind_label(kind),
            )
        }
        QuestObjective::BuildingLevelReached {
            owner,
            target_level,
        } => {
            let current_best = buildings
                .iter()
                .filter(|(building_owner, building, _)| {
                    building_owner.0 == owner
                        && building_definition(building.kind).max_level >= target_level
                })
                .map(|(_, _, level)| level.0)
                .max()
                .unwrap_or(0);
            format!(
                "{}\n\nProgress: best eligible building level is {}/{}.",
                quest.description,
                current_best.min(target_level),
                target_level
            )
        }
        QuestObjective::PetCat { .. } => {
            format!("{}\n\nClick on the cat to pet it!", quest.description)
        }
    }
}

pub fn reset_quest_journal(mut journal: ResMut<QuestJournal>) {
    *journal = QuestJournal::default();
}
