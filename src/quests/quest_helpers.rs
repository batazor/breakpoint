use bevy::prelude::*;
use game_types::GameBalance;

use crate::{
    buildings::{Building, BuildingLevel},
    factions::Player,
    resources::{PlayerId, Stockpile},
};

use super::quest_types::*;
use super::quest_builders;

pub fn has_open_quest_slot(journal: &QuestJournal) -> bool {
    journal.offered.is_none()
}

/// Текст журнала: активные ○, отклонённые ✗, выполненные ✓.
pub fn format_quest_journal_list(journal: &QuestJournal) -> String {
    let mut s = String::new();
    if !journal.active.is_empty() {
        s.push_str("Активные\n");
        for q in &journal.active {
            s.push_str(&format!("○ {}\n", q.title));
        }
        s.push('\n');
    }
    if !journal.declined.is_empty() {
        s.push_str("Отклонённые\n");
        for d in &journal.declined {
            s.push_str(&format!("✗ {}\n", d.title));
        }
        s.push('\n');
    }
    if !journal.completed.is_empty() {
        s.push_str("Выполненные\n");
        for q in &journal.completed {
            s.push_str(&format!("✓ {}\n", q.title));
        }
    }
    if s.is_empty() {
        "Пока нет записей в журнале.".to_string()
    } else {
        s.trim_end().to_string()
    }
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
    if !journal.declined.iter().any(|d| d.id == quest.id) {
        journal.declined.push(DeclinedQuest {
            id: quest.id,
            title: quest.title.clone(),
        });
    }
}

#[cfg(test)]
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

pub fn apply_quest_reward_stockpile(stockpile: &mut Stockpile, reward: QuestReward) {
    stockpile.food = stockpile.food.saturating_add(reward.stockpile.food);
    stockpile.wood = stockpile.wood.saturating_add(reward.stockpile.wood);
    stockpile.stone = stockpile.stone.saturating_add(reward.stockpile.stone);
    stockpile.gold = stockpile.gold.saturating_add(reward.stockpile.gold);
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

pub fn reset_quest_journal(mut journal: ResMut<QuestJournal>) {
    *journal = QuestJournal::default();
}

pub fn reset_cat_pet_status(mut cat: ResMut<CatPetStatus>) {
    *cat = CatPetStatus::default();
}

/// Доля заполнения [0,1], подпись и цвет полосы для UI.
pub struct QuestProgressView {
    pub ratio: f32,
    pub line_ru: String,
    pub bar_color: Color,
}

pub fn quest_progress_for_entry(
    quest: &QuestEntry,
    buildings: &Query<(&PlayerId, &Building, &BuildingLevel)>,
    players: &Query<(&PlayerId, &Stockpile), With<Player>>,
    cat: &CatPetStatus,
) -> QuestProgressView {
    match quest.objective {
        QuestObjective::BuildingOwned { owner, kind } => {
            let done = buildings.iter().any(|(o, b, _)| o.0 == owner && b.kind == kind);
            let current = if done { 1 } else { 0 };
            QuestProgressView {
                ratio: if done { 1.0 } else { 0.0 },
                line_ru: format!("Прогресс: {} / 1 здание", current),
                bar_color: super::quest_types::QUEST_PROGRESS_BAR_FILL_DEFAULT,
            }
        }
        QuestObjective::StockpileAtLeast {
            owner,
            kind,
            target,
        } => {
            let amount = players
                .iter()
                .find(|(id, _)| id.0 == owner)
                .map(|(_, s)| stockpile_amount(*s, kind))
                .unwrap_or(0);
            let capped = amount.min(target);
            let ratio = if target > 0 {
                (capped as f32 / target as f32).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let label = resource_kind_label(kind);
            let bar_color = match kind {
                QuestResourceKind::Food => Color::srgba(0.55, 0.72, 0.38, 0.98),
                QuestResourceKind::Wood => Color::srgba(0.62, 0.48, 0.28, 0.98),
                QuestResourceKind::Stone => Color::srgba(0.55, 0.58, 0.62, 0.98),
                QuestResourceKind::Gold => Color::srgba(0.78, 0.65, 0.28, 0.98),
            };
            QuestProgressView {
                ratio,
                line_ru: format!("Прогресс: {} / {} {}", amount, target, label),
                bar_color,
            }
        }
        QuestObjective::BuildingLevelReached {
            owner,
            target_level,
        } => {
            let mut max_level = 0u8;
            for (o, _, lvl) in buildings.iter() {
                if o.0 == owner {
                    max_level = max_level.max(lvl.0);
                }
            }
            let shown = max_level.min(target_level);
            let ratio = if target_level > 0 {
                (shown as f32 / target_level as f32).clamp(0.0, 1.0)
            } else {
                1.0
            };
            QuestProgressView {
                ratio,
                line_ru: format!(
                    "Прогресс: уровень зданий {} / {}",
                    max_level, target_level
                ),
                bar_color: Color::srgba(0.42, 0.55, 0.78, 0.98),
            }
        }
        QuestObjective::PetCat { owner } => {
            let done = cat.has_pet_cat_for(owner);
            let current = if done { 1 } else { 0 };
            QuestProgressView {
                ratio: if done { 1.0 } else { 0.0 },
                line_ru: format!(
                    "Прогресс: {} / 1 (погладить или покормить кота)",
                    current
                ),
                bar_color: Color::srgba(0.72, 0.52, 0.78, 0.98),
            }
        }
    }
}
