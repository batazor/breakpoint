use std::collections::HashSet;

use bevy::prelude::*;
use serde::{Deserialize, Deserializer, Serialize};

use crate::buildings::BuildingKind;
use crate::resources::Stockpile;

// --- Constants ---

pub const QUEST_PANEL_BG: Color = Color::srgba(0.16, 0.13, 0.09, 0.96);
pub const QUEST_PANEL_BORDER: Color = Color::srgb(0.68, 0.54, 0.32);
pub const QUEST_BUTTON_IDLE: Color = Color::srgba(0.42, 0.32, 0.16, 0.98);
pub const QUEST_BUTTON_HOVER: Color = Color::srgba(0.58, 0.44, 0.22, 0.98);
pub const QUEST_BUTTON_DECLINE_IDLE: Color = Color::srgba(0.28, 0.24, 0.20, 0.98);
pub const QUEST_BUTTON_DECLINE_HOVER: Color = Color::srgba(0.38, 0.32, 0.28, 0.98);
pub const QUEST_PROGRESS_BAR_BG: Color = Color::srgba(0.12, 0.11, 0.09, 0.95);
pub const QUEST_PROGRESS_BAR_FILL_DEFAULT: Color = Color::srgba(0.42, 0.62, 0.38, 0.98);

// --- Enums ---

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestId {
    BuildCampfire,
    BuildTent,
    BuildBed,
    PetCat,
    GatherDailyFood,
    FirstUpgrade,
}

impl QuestId {
    pub fn display_title(self) -> &'static str {
        match self {
            QuestId::BuildCampfire => "Развести костёр",
            QuestId::BuildTent => "Собрать палатку",
            QuestId::BuildBed => "Сделать кровать",
            QuestId::PetCat => "Погладить кота",
            QuestId::GatherDailyFood => "Собрать еду на день",
            QuestId::FirstUpgrade => "Первое улучшение",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestResourceKind {
    Food,
    Wood,
    Stone,
    Gold,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum QuestObjective {
    BuildingOwned {
        owner: u32,
        kind: BuildingKind,
    },
    StockpileAtLeast {
        owner: u32,
        kind: QuestResourceKind,
        target: u32,
    },
    BuildingLevelReached {
        owner: u32,
        target_level: u8,
    },
    PetCat {
        owner: u32,
    },
}

// --- Structs ---

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct QuestReward {
    pub stockpile: Stockpile,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct QuestEntry {
    pub id: QuestId,
    pub title: String,
    pub description: String,
    pub objective: QuestObjective,
    pub reward: QuestReward,
    #[serde(default)]
    pub decoration_lottie: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CompletedQuest {
    pub id: QuestId,
    pub title: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DeclinedQuest {
    pub id: QuestId,
    pub title: String,
}

fn deserialize_declined_compat<'de, D>(deserializer: D) -> Result<Vec<DeclinedQuest>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum DeclinedRow {
        Legacy(QuestId),
        Full(DeclinedQuest),
    }
    let raw = Vec::<DeclinedRow>::deserialize(deserializer)?;
    Ok(raw
        .into_iter()
        .map(|row| match row {
            DeclinedRow::Legacy(id) => DeclinedQuest {
                id,
                title: id.display_title().to_string(),
            },
            DeclinedRow::Full(d) => d,
        })
        .collect())
}

// --- Resources ---

#[derive(Resource, Clone, Debug, Default, Serialize, Deserialize)]
pub struct QuestJournal {
    pub offered: Option<QuestEntry>,
    pub active: Vec<QuestEntry>,
    pub completed: Vec<CompletedQuest>,
    #[serde(default, deserialize_with = "deserialize_declined_compat")]
    pub declined: Vec<DeclinedQuest>,
}

#[derive(Resource, Clone, Debug, Serialize, Deserialize)]
pub struct CatPetStatus {
    #[serde(default)]
    pub satisfied_owners: HashSet<u32>,
}

impl Default for CatPetStatus {
    fn default() -> Self {
        Self {
            satisfied_owners: HashSet::new(),
        }
    }
}

impl CatPetStatus {
    pub fn mark_cat_interaction(&mut self, owner_player_id: u32) {
        self.satisfied_owners.insert(owner_player_id);
    }

    pub fn has_pet_cat_for(&self, owner_player_id: u32) -> bool {
        self.satisfied_owners.contains(&owner_player_id)
    }
}

impl QuestJournal {
    pub fn has_seen(&self, id: QuestId) -> bool {
        self.offered.as_ref().is_some_and(|quest| quest.id == id)
            || self.active.iter().any(|quest| quest.id == id)
            || self.completed.iter().any(|quest| quest.id == id)
            || self.declined.iter().any(|quest| quest.id == id)
    }
}

// --- Components ---

#[derive(Component)]
pub struct QuestHudRoot;

/// Блок предложения квеста (принять / отказаться) — скрывается после выбора.
#[derive(Component)]
pub struct QuestOfferPanel;

/// Прокручиваемый список статусов квестов.
#[derive(Component)]
pub struct QuestJournalListText;

/// Строка с кнопкой dev «выполнить» для активного квеста.
#[derive(Component)]
pub struct QuestDevButtonRow;

#[derive(Component)]
pub struct QuestPanelTitle;

#[derive(Component)]
pub struct QuestPanelBody;

#[derive(Component)]
pub struct QuestActionRow;

#[derive(Component)]
pub struct QuestSuggestionText;

/// Кнопки в блоке предложения (принять / отказаться / скрытый dev).
#[derive(Component)]
pub struct QuestOfferActionButton;

#[derive(Component)]
pub struct QuestActionButton(pub QuestButtonAction);

/// Слот Lottie в панели квестов (виден, когда у текущего фокусного квеста задан `decoration_lottie`).
#[derive(Component)]
pub struct QuestHudLottieSlot;

#[derive(Component)]
pub struct QuestHudUiLottie;

// --- Messages ---

#[derive(Message, Clone, Copy, Debug)]
pub struct QuestOfferRequested {
    pub owner: crate::resources::PlayerId,
    pub quest_id: QuestId,
}

// --- Internal ---

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestButtonAction {
    Accept,
    Decline,
    /// Дев-режим в сценарии Quests: завершить активный квест с наградой.
    DevComplete(QuestId),
}

/// Корень строк прогресса по активным квестам (динамические дочерние узлы).
#[derive(Component)]
pub struct QuestActiveRowsRoot;

#[derive(Component)]
pub struct QuestOfferProgressBlock;

#[derive(Component)]
pub struct QuestOfferProgressLine;

#[derive(Component)]
pub struct QuestOfferProgressBarFill;

#[derive(Component)]
pub struct QuestActivePanel;

/// Корневая нода карточки активного квеста (дочерний узел `QuestActiveRowsRoot`).
#[derive(Component)]
pub struct QuestActiveRowRoot;

#[derive(Component, Clone, Copy)]
pub struct QuestActiveProgressText(pub QuestId);

#[derive(Component, Clone, Copy)]
pub struct QuestActiveProgressFillTag(pub QuestId);
