use bevy::prelude::*;

/// Активный dev-сценарий после старта матча (`None` — обычная игра).
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ActiveDevScenario(pub Option<DevScenarioKind>);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DevScenarioKind {
    Textures,
    Combat,
    Fight,
    Quests,
    Build,
}

impl DevScenarioKind {
    pub fn label(self) -> &'static str {
        match self {
            DevScenarioKind::Textures => "Textures",
            DevScenarioKind::Combat => "Combat / physics",
            DevScenarioKind::Fight => "Fight (FFA)",
            DevScenarioKind::Quests => "Quests (demo)",
            DevScenarioKind::Build => "Build (rich start)",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            DevScenarioKind::Textures => {
                "Арена 20×20 (трава) для тайлмапа и текстур; без стартовых NPC и без других фракций."
            }
            DevScenarioKind::Combat => {
                "20×20 grass arena, no quests; spawn panel (bottom-left) to add units for combat tests."
            }
            DevScenarioKind::Fight => {
                "20×20 arena: all three factions spawn with starting units; diplomacy is everyone vs everyone. Combat spawn panel."
            }
            DevScenarioKind::Quests => {
                "Компактная арена: только квесты. Панель справа — выбор и выдача квеста, переключатель дев-режима."
            }
            DevScenarioKind::Build => "High stockpiles for the local player to place buildings.",
        }
    }
}
