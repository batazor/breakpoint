use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::buildings::BuildingKind;
use crate::resources::Stockpile;

// --- Constants ---

pub const QUEST_PANEL_BG: Color = Color::srgba(0.16, 0.13, 0.09, 0.96);
pub const QUEST_PANEL_BORDER: Color = Color::srgb(0.68, 0.54, 0.32);
pub const QUEST_BUTTON_IDLE: Color = Color::srgba(0.42, 0.32, 0.16, 0.98);
pub const QUEST_BUTTON_HOVER: Color = Color::srgba(0.58, 0.44, 0.22, 0.98);
pub const QUEST_BUTTON_DECLINE_IDLE: Color = Color::srgba(0.28, 0.24, 0.20, 0.98);
pub const QUEST_BUTTON_DECLINE_HOVER: Color = Color::srgba(0.38, 0.32, 0.28, 0.98);
pub const QUEST_DECORATION_DEFAULT_SCALE: f32 = 0.72;
pub const QUEST_DECORATION_TRANSLATION: Vec3 = Vec3::new(-270.0, 110.0, 25.0);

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

// --- Resources ---

#[derive(Resource, Clone, Debug, Default, Serialize, Deserialize)]
pub struct QuestJournal {
    pub offered: Option<QuestEntry>,
    pub active: Vec<QuestEntry>,
    pub completed: Vec<CompletedQuest>,
    pub declined: Vec<QuestId>,
}

#[derive(Resource, Clone, Debug, Default)]
pub struct CatPetStatus {
    pub petted: bool,
}

impl QuestJournal {
    pub fn has_seen(&self, id: QuestId) -> bool {
        self.offered.as_ref().is_some_and(|quest| quest.id == id)
            || self.active.iter().any(|quest| quest.id == id)
            || self.completed.iter().any(|quest| quest.id == id)
            || self.declined.contains(&id)
    }
}

// --- Components ---

#[derive(Component)]
pub struct QuestHudRoot;

#[derive(Component)]
pub struct QuestPanelTitle;

#[derive(Component)]
pub struct QuestPanelBody;

#[derive(Component)]
pub struct QuestActionRow;

#[derive(Component)]
pub struct QuestSuggestionText;

#[derive(Component)]
pub struct QuestActionButton(pub QuestButtonAction);

#[derive(Component)]
pub struct QuestDecoration;

#[derive(Component, Clone, PartialEq, Eq)]
pub struct QuestDecorationPath(pub String);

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
}
