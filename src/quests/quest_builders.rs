use game_types::GameBalance;

use crate::resources::{PlayerId, Stockpile};

use super::quest_types::*;

pub fn build_quest_by_id(
    id: QuestId,
    owner: PlayerId,
    stockpile: Stockpile,
    npc_count: usize,
    balance: &GameBalance,
) -> QuestEntry {
    match id {
        QuestId::BuildCampfire => build_campfire_quest(owner),
        QuestId::BuildTent => build_tent_quest(owner),
        QuestId::BuildBed => build_bed_quest(owner),
        QuestId::PetCat => pet_cat_quest(owner),
        QuestId::GatherDailyFood => gather_daily_food_quest(owner, stockpile, npc_count, balance),
        QuestId::FirstUpgrade => intro_upgrade_quest(owner),
    }
}

pub fn intro_upgrade_quest(owner: PlayerId) -> QuestEntry {
    QuestEntry {
        id: QuestId::FirstUpgrade,
        title: QuestId::FirstUpgrade.display_title().to_string(),
        description: "Улучши любое из своих зданий до 2 уровня — это первый шаг от лагеря к полноценному поселению."
            .to_string(),
        objective: QuestObjective::BuildingLevelReached {
            owner: owner.0,
            target_level: 2,
        },
        reward: QuestReward {
            stockpile: Stockpile {
                food: 0,
                wood: 60,
                stone: 40,
                gold: 12,
            },
        },
        decoration_lottie: None,
    }
}

pub fn build_campfire_quest(owner: PlayerId) -> QuestEntry {
    QuestEntry {
        id: QuestId::BuildCampfire,
        title: QuestId::BuildCampfire.display_title().to_string(),
        description:
            "Поставь костёр. Он даст тепло и свет ночью, когда у лагеря ещё нет нормального укрытия."
                .to_string(),
        objective: QuestObjective::BuildingOwned {
            owner: owner.0,
            kind: crate::buildings::BuildingKind::Campfire,
        },
        reward: QuestReward {
            stockpile: Stockpile {
                food: 10,
                wood: 12,
                stone: 0,
                gold: 0,
            },
        },
        decoration_lottie: Some("loading/loader_cat.json".to_string()),
    }
}

pub fn build_tent_quest(owner: PlayerId) -> QuestEntry {
    QuestEntry {
        id: QuestId::BuildTent,
        title: QuestId::BuildTent.display_title().to_string(),
        description:
            "Поставь палатку, чтобы не спать под открытым небом. Даже первому поселенцу нужно место для отдыха."
                .to_string(),
        objective: QuestObjective::BuildingOwned {
            owner: owner.0,
            kind: crate::buildings::BuildingKind::Tent,
        },
        reward: QuestReward {
            stockpile: Stockpile {
                food: 8,
                wood: 10,
                stone: 4,
                gold: 0,
            },
        },
        decoration_lottie: Some("loading/camp.json".to_string()),
    }
}

pub fn build_bed_quest(owner: PlayerId) -> QuestEntry {
    QuestEntry {
        id: QuestId::BuildBed,
        title: QuestId::BuildBed.display_title().to_string(),
        description:
            "Сделай кровать, чтобы поселенцы могли полноценно отдыхать. Хорошая кровать помогает восстановлению сил."
                .to_string(),
        objective: QuestObjective::BuildingOwned {
            owner: owner.0,
            kind: crate::buildings::BuildingKind::Bed,
        },
        reward: QuestReward {
            stockpile: Stockpile {
                food: 6,
                wood: 8,
                stone: 2,
                gold: 0,
            },
        },
        decoration_lottie: None,
    }
}

pub fn pet_cat_quest(owner: PlayerId) -> QuestEntry {
    QuestEntry {
        id: QuestId::PetCat,
        title: QuestId::PetCat.display_title().to_string(),
        description:
            "Иногда даже лучники и воины нуждаются в момент нежности. Погладь лагерного кота — он это заслужил!"
                .to_string(),
        objective: QuestObjective::PetCat {
            owner: owner.0,
        },
        reward: QuestReward {
            stockpile: Stockpile {
                food: 0,
                wood: 0,
                stone: 0,
                gold: 4,
            },
        },
        decoration_lottie: Some("loading/dance_cat.json".to_string()),
    }
}

pub fn gather_daily_food_quest(
    owner: PlayerId,
    stockpile: Stockpile,
    npc_count: usize,
    balance: &GameBalance,
) -> QuestEntry {
    let day_food = (npc_count.max(1) as u32) * 18;
    let reserve_food = balance.starting_resources.human.food.saturating_mul(2);
    let low_resource_bonus = [
        stockpile.wood < balance.starting_resources.human.wood,
        stockpile.stone < balance.starting_resources.human.stone,
        stockpile.gold < balance.starting_resources.human.gold.saturating_add(8),
    ]
    .into_iter()
    .filter(|is_low| *is_low)
    .count() as u32
        * 4;
    let target = day_food
        .max(reserve_food)
        .max(stockpile.food.saturating_add(16 + low_resource_bonus));

    let mut shortage_notes = Vec::new();
    if stockpile.wood < balance.starting_resources.human.wood {
        shortage_notes.push("древесины мало");
    }
    if stockpile.stone < balance.starting_resources.human.stone {
        shortage_notes.push("камня почти нет");
    }
    if stockpile.gold < balance.starting_resources.human.gold.saturating_add(8) {
        shortage_notes.push("золота впритык");
    }
    let note = if shortage_notes.is_empty() {
        "Сейчас главная проблема — держать запас еды, пока лагерь только начинает расти."
            .to_string()
    } else {
        format!(
            "По запасам видно, что {}. Поэтому сначала нужен надёжный запас еды хотя бы на день.",
            shortage_notes.join(", ")
        )
    };

    QuestEntry {
        id: QuestId::GatherDailyFood,
        title: QuestId::GatherDailyFood.display_title().to_string(),
        description: format!(
            "{}\n\nСейчас у нас {} еды. Доведи запас хотя бы до {}.",
            note, stockpile.food, target
        ),
        objective: QuestObjective::StockpileAtLeast {
            owner: owner.0,
            kind: QuestResourceKind::Food,
            target,
        },
        reward: QuestReward {
            stockpile: Stockpile {
                food: 0,
                wood: 14,
                stone: 6,
                gold: 4,
            },
        },
        decoration_lottie: Some("loading/loader_cat.json".to_string()),
    }
}

pub fn next_suggested_resource(
    stockpile: Stockpile,
    balance: &GameBalance,
) -> (QuestResourceKind, String) {
    let food_target = balance.starting_resources.human.food.saturating_mul(2);
    if stockpile.food < food_target {
        return (
            QuestResourceKind::Food,
            format!(
                "Food first: {} / {}. Without a day reserve the camp stalls immediately.",
                stockpile.food, food_target
            ),
        );
    }
    if stockpile.wood < balance.starting_resources.human.wood {
        return (
            QuestResourceKind::Wood,
            format!(
                "Wood next: {} / {}. You are short on basic construction material.",
                stockpile.wood, balance.starting_resources.human.wood
            ),
        );
    }
    if stockpile.stone < balance.starting_resources.human.stone {
        return (
            QuestResourceKind::Stone,
            format!(
                "Stone next: {} / {}. Upgrades and sturdier buildings will bottleneck soon.",
                stockpile.stone, balance.starting_resources.human.stone
            ),
        );
    }
    (
        QuestResourceKind::Gold,
        format!(
            "Gold next: {} / {}. Training and expansion will need a cash buffer.",
            stockpile.gold,
            balance.starting_resources.human.gold.saturating_add(8)
        ),
    )
}
