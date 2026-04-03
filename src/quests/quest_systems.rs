use bevy::prelude::*;
use game_types::GameBalance;

use crate::{
    buildings::{Building, BuildingLevel},
    factions::Player,
    hud::LocalPlayerId,
    npcs::Npc,
    resources::{PlayerId, Stockpile},
};

use super::quest_types::*;
use super::quest_builders;
use super::quest_helpers;

pub fn complete_active_quests(
    mut journal: ResMut<QuestJournal>,
    buildings: Query<(&PlayerId, &Building, &BuildingLevel)>,
    mut players: ParamSet<(
        Query<(&PlayerId, &Stockpile), With<Player>>,
        Query<(&PlayerId, &mut Stockpile), With<Player>>,
    )>,
    cat_pet_status: Res<CatPetStatus>,
) {
    let mut completed_indices = Vec::new();
    for (idx, quest) in journal.active.iter().enumerate() {
        let completed = match quest.objective {
            QuestObjective::BuildingOwned { owner, kind } => {
                buildings.iter().any(|(building_owner, building, _)| {
                    building_owner.0 == owner && building.kind == kind
                })
            }
            QuestObjective::StockpileAtLeast {
                owner,
                kind,
                target,
            } => players
                .p0()
                .iter()
                .find(|(player_id, _)| player_id.0 == owner)
                .map(|(_, stockpile)| quest_helpers::stockpile_amount(*stockpile, kind) >= target)
                .unwrap_or(false),
            QuestObjective::BuildingLevelReached {
                owner,
                target_level,
            } => {
                let definition = crate::buildings::building_definition;
                buildings.iter().any(|(building_owner, building, level)| {
                    definition(building.kind).max_level >= target_level
                        && building_owner.0 == owner
                        && level.0 >= target_level
                })
            }
            QuestObjective::PetCat { owner } => cat_pet_status.has_pet_cat_for(owner),
        };
        if completed {
            if let Some((_, mut stockpile)) = players
                .p1()
                .iter_mut()
                .find(|(player_id, _)| player_id.0 == quest_helpers::objective_owner(&quest.objective))
            {
                quest_helpers::apply_quest_reward_stockpile(&mut stockpile, quest.reward);
            }
            completed_indices.push(idx);
        }
    }

    for idx in completed_indices.into_iter().rev() {
        let quest = journal.active.remove(idx);
        journal.completed.push(CompletedQuest {
            id: quest.id,
            title: quest.title,
        });
    }
}

pub fn offer_starting_quests(
    local: Res<LocalPlayerId>,
    mut journal: ResMut<QuestJournal>,
    balance: Res<GameBalance>,
    players: Query<(&PlayerId, &Stockpile), With<Player>>,
    npcs: Query<&PlayerId, With<Npc>>,
) {
    if !quest_helpers::has_open_quest_slot(&journal) {
        return;
    }

    let owner = PlayerId(local.0);

    if !journal.has_seen(QuestId::BuildCampfire) {
        journal.offered = Some(quest_builders::build_campfire_quest(owner));
        return;
    }

    if !journal.has_seen(QuestId::BuildTent) {
        journal.offered = Some(quest_builders::build_tent_quest(owner));
        return;
    }

    if !journal.has_seen(QuestId::BuildBed) {
        journal.offered = Some(quest_builders::build_bed_quest(owner));
        return;
    }

    if !journal.has_seen(QuestId::PetCat) {
        journal.offered = Some(quest_builders::pet_cat_quest(owner));
        return;
    }

    if !journal.has_seen(QuestId::GatherDailyFood) {
        let stockpile = players
            .iter()
            .find(|(player_id, _)| **player_id == owner)
            .map(|(_, stockpile)| *stockpile)
            .unwrap_or_default();
        let npc_count = npcs.iter().filter(|npc_owner| **npc_owner == owner).count();
        let quest = quest_builders::gather_daily_food_quest(owner, stockpile, npc_count, &balance);
        journal.offered = Some(quest);
    }
}

pub fn handle_quest_offer_requests(
    mut journal: ResMut<QuestJournal>,
    buildings: Query<(&PlayerId, &Building)>,
    mut offers: MessageReader<QuestOfferRequested>,
) {
    if !quest_helpers::has_open_quest_slot(&journal) {
        return;
    }

    for request in offers.read().copied() {
        if journal.has_seen(request.quest_id) {
            continue;
        }
        let has_candidate = buildings.iter().any(|(building_owner, building)| {
            *building_owner == request.owner && crate::buildings::building_definition(building.kind).max_level >= 2
        });
        if !has_candidate {
            continue;
        }
        match request.quest_id {
            QuestId::FirstUpgrade => {
                journal.offered = Some(quest_builders::intro_upgrade_quest(request.owner));
            }
            QuestId::BuildCampfire | QuestId::BuildTent | QuestId::BuildBed | QuestId::GatherDailyFood | QuestId::PetCat => {}
        }
    }
}

pub fn handle_quest_action_buttons(
    mut journal: ResMut<QuestJournal>,
    mut players: Query<(&PlayerId, &mut Stockpile), With<Player>>,
    mut buttons: Query<(&Interaction, &QuestActionButton), (With<Button>, Changed<Interaction>)>,
) {
    for (interaction, action) in &mut buttons {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match action.0 {
            QuestButtonAction::Accept => quest_helpers::accept_offered_quest(&mut journal),
            QuestButtonAction::Decline => quest_helpers::decline_offered_quest(&mut journal),
            QuestButtonAction::DevComplete(id) => {
                let Some((idx, quest)) = journal
                    .active
                    .iter()
                    .enumerate()
                    .find(|(_, q)| q.id == id)
                    .map(|(i, q)| (i, q.clone()))
                else {
                    continue;
                };
                let owner = quest_helpers::objective_owner(&quest.objective);
                if let Some((_, mut stockpile)) = players
                    .iter_mut()
                    .find(|(player_id, _)| player_id.0 == owner)
                {
                    quest_helpers::apply_quest_reward_stockpile(&mut stockpile, quest.reward);
                }
                journal.active.remove(idx);
                journal.completed.push(CompletedQuest {
                    id: quest.id,
                    title: quest.title,
                });
            }
        }
    }
}

pub fn update_quest_button_visuals(
    mut buttons: Query<
        (&Interaction, &QuestActionButton, &mut BackgroundColor),
        (With<Button>, Changed<Interaction>),
    >,
) {
    const DEV_COMPLETE_IDLE: Color = Color::srgba(0.18, 0.38, 0.22, 0.98);
    const DEV_COMPLETE_HOVER: Color = Color::srgba(0.24, 0.52, 0.30, 0.98);
    for (interaction, action, mut bg) in &mut buttons {
        bg.0 = match (action.0, *interaction) {
            (QuestButtonAction::Accept, Interaction::Hovered | Interaction::Pressed) => {
                QUEST_BUTTON_HOVER
            }
            (QuestButtonAction::Accept, Interaction::None) => QUEST_BUTTON_IDLE,
            (QuestButtonAction::Decline, Interaction::Hovered | Interaction::Pressed) => {
                QUEST_BUTTON_DECLINE_HOVER
            }
            (QuestButtonAction::Decline, Interaction::None) => QUEST_BUTTON_DECLINE_IDLE,
            (QuestButtonAction::DevComplete(_), Interaction::Hovered | Interaction::Pressed) => {
                DEV_COMPLETE_HOVER
            }
            (QuestButtonAction::DevComplete(_), Interaction::None) => DEV_COMPLETE_IDLE,
        };
    }
}
