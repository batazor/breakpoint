use bevy::prelude::*;

use crate::asset_loading::AppState;
use crate::dev_scenario_menu::{ActiveDevScenario, DevScenarioKind};
use crate::hud::update_hud_pointer_block;

mod quest_types;
mod quest_builders;
mod quest_demo;
mod quest_helpers;
mod quest_systems;
mod quest_ui;

// Re-export public API
pub use quest_types::*;

pub struct QuestPlugin;

pub(crate) fn quests_enabled(scenario: Res<ActiveDevScenario>) -> bool {
    !matches!(
        scenario.0,
        Some(DevScenarioKind::Textures)
            | Some(DevScenarioKind::Combat)
            | Some(DevScenarioKind::Fight)
    )
}

fn auto_quest_chain_enabled(scenario: Res<ActiveDevScenario>) -> bool {
    scenario.0 != Some(DevScenarioKind::Quests)
}

impl Plugin for QuestPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<QuestJournal>()
            .init_resource::<CatPetStatus>()
            .init_resource::<quest_demo::QuestDemoDevMode>()
            .init_resource::<quest_demo::QuestDemoSelection>()
            .add_message::<QuestOfferRequested>()
            .add_systems(
                OnEnter(AppState::Playing),
                (
                    quest_ui::setup_quest_ui.run_if(quests_enabled),
                    quest_demo::setup_quest_demo_panel.run_if(quest_demo::run_if_quest_scenario),
                ),
            )
            .add_systems(
                Update,
                (
                    (
                        quest_systems::complete_active_quests,
                        quest_systems::offer_starting_quests.run_if(auto_quest_chain_enabled),
                        quest_systems::handle_quest_offer_requests,
                        quest_systems::handle_quest_action_buttons,
                        quest_ui::sync_quest_dev_complete_buttons,
                        quest_systems::update_quest_button_visuals,
                    )
                        .chain()
                        .run_if(in_state(AppState::Playing))
                        .run_if(quests_enabled),
                    (
                        quest_demo::quest_demo_cycle_selection,
                        quest_demo::quest_demo_issue_selected,
                        quest_demo::quest_demo_toggle_dev_mode,
                    )
                        .run_if(in_state(AppState::Playing))
                        .run_if(quest_demo::run_if_quest_scenario),
                ),
            )
            .add_systems(
                Update,
                quest_ui::sync_quest_hud_world_block
                    .after(quest_systems::update_quest_button_visuals)
                    .before(update_hud_pointer_block)
                    .run_if(in_state(AppState::Playing))
                    .run_if(quests_enabled),
            )
            .add_systems(
                PostUpdate,
                (
                    quest_ui::sync_quest_ui,
                    quest_ui::sync_quest_offer_progress,
                    quest_ui::sync_quest_active_rows,
                    quest_ui::sync_quest_active_rows_progress,
                    quest_ui::sync_quest_hud_ui_lottie,
                )
                    .chain()
                    .run_if(in_state(AppState::Playing))
                    .run_if(quests_enabled),
            )
            .add_systems(
                OnExit(AppState::Playing),
                (
                    quest_ui::cleanup_quest_ui,
                    quest_demo::cleanup_quest_demo_panel,
                    quest_helpers::reset_quest_journal,
                    quest_helpers::reset_cat_pet_status,
                ),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buildings::{Building, BuildingKind, BuildingLevel};
    use crate::quests::quest_builders::{
        build_campfire_quest, build_tent_quest, gather_daily_food_quest, pet_cat_quest,
    };
    use crate::quests::quest_helpers::completed_quest_stub;
    use crate::factions::Player;
    use crate::hud::LocalPlayerId;
    use crate::resources::{PlayerId, Stockpile};
    use game_types::GameBalance;

    #[test]
    fn accepting_offer_moves_quest_to_active() {
        let mut journal = QuestJournal {
            offered: Some(build_campfire_quest(PlayerId(0))),
            ..default()
        };

        quest_helpers::accept_offered_quest(&mut journal);

        assert!(journal.offered.is_none());
        assert_eq!(journal.active.len(), 1);
        assert_eq!(journal.active[0].id, QuestId::BuildCampfire);
    }

    #[test]
    fn completing_building_quest_grants_reward_once() {
        let mut app = App::new();
        app.init_resource::<QuestJournal>();
        app.init_resource::<CatPetStatus>();
        app.add_systems(Update, quest_systems::complete_active_quests);

        app.world_mut().spawn((
            Player,
            PlayerId(0),
            Stockpile {
                food: 10,
                wood: 5,
                stone: 3,
                gold: 1,
            },
        ));
        app.world_mut().spawn((
            Building {
                kind: BuildingKind::Campfire,
            },
            BuildingLevel(1),
            PlayerId(0),
        ));
        app.world_mut()
            .resource_mut::<QuestJournal>()
            .active
            .push(QuestEntry {
                id: QuestId::BuildCampfire,
                title: "Развести костёр".to_string(),
                description: "Поставь костёр.".to_string(),
                objective: QuestObjective::BuildingOwned {
                    owner: 0,
                    kind: BuildingKind::Campfire,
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
            });

        app.update();
        app.update();

        let stockpile = {
            let world = app.world_mut();
            let mut query = world.query_filtered::<&Stockpile, With<Player>>();
            *query
                .single(world)
                .expect("single player stockpile should exist")
        };
        let journal = app.world().resource::<QuestJournal>();

        assert_eq!(stockpile.wood, 65);
        assert_eq!(stockpile.stone, 43);
        assert_eq!(stockpile.gold, 13);
        assert!(journal.active.is_empty());
        assert_eq!(journal.completed.len(), 1);
    }

    #[test]
    fn offer_request_creates_offer_once() {
        let mut app = App::new();
        app.init_resource::<QuestJournal>();
        app.add_message::<QuestOfferRequested>();
        app.add_systems(Update, quest_systems::handle_quest_offer_requests);

        app.world_mut().spawn((
            Building {
                kind: BuildingKind::Castle,
            },
            BuildingLevel(1),
            PlayerId(0),
        ));

        app.world_mut().write_message(QuestOfferRequested {
            owner: PlayerId(0),
            quest_id: QuestId::FirstUpgrade,
        });
        app.update();
        app.world_mut().write_message(QuestOfferRequested {
            owner: PlayerId(0),
            quest_id: QuestId::FirstUpgrade,
        });
        app.update();

        let journal = app.world().resource::<QuestJournal>();
        assert!(journal.offered.is_some());
        assert_eq!(journal.active.len(), 0);
        assert_eq!(journal.completed.len(), 0);
    }

    #[test]
    fn starting_flow_offers_campfire_then_tent() {
        let mut app = App::new();
        app.init_resource::<QuestJournal>();
        app.init_resource::<CatPetStatus>();
        app.insert_resource(LocalPlayerId(0));
        app.insert_resource(GameBalance::default());
        app.add_systems(
            Update,
            (
                quest_systems::complete_active_quests,
                quest_systems::offer_starting_quests,
            )
                .chain(),
        );

        app.world_mut()
            .spawn((Player, PlayerId(0), Stockpile::default()));

        app.update();
        {
            let journal = app.world().resource::<QuestJournal>();
            assert_eq!(
                journal.offered.as_ref().map(|q| q.id),
                Some(QuestId::BuildCampfire)
            );
        }

        {
            let mut journal = app.world_mut().resource_mut::<QuestJournal>();
            quest_helpers::accept_offered_quest(&mut journal);
        }
        app.world_mut().spawn((
            Building {
                kind: BuildingKind::Campfire,
            },
            BuildingLevel(1),
            PlayerId(0),
        ));

        app.update();

        let journal = app.world().resource::<QuestJournal>();
        assert_eq!(
            journal.offered.as_ref().map(|q| q.id),
            Some(QuestId::BuildTent)
        );
        assert!(journal
            .completed
            .iter()
            .any(|q| q.id == QuestId::BuildCampfire));
    }

    #[test]
    fn starting_flow_then_offers_daily_food() {
        let mut app = App::new();
        app.init_resource::<QuestJournal>();
        app.init_resource::<CatPetStatus>();
        app.insert_resource(LocalPlayerId(0));
        app.insert_resource(GameBalance::default());
        app.add_systems(
            Update,
            (
                quest_systems::complete_active_quests,
                quest_systems::offer_starting_quests,
            )
                .chain(),
        );

        {
            let mut journal = app.world_mut().resource_mut::<QuestJournal>();
            journal
                .completed
                .push(completed_quest_stub(QuestId::BuildCampfire, QuestId::BuildCampfire.display_title()));
            journal
                .completed
                .push(completed_quest_stub(QuestId::BuildTent, QuestId::BuildTent.display_title()));
            journal
                .completed
                .push(completed_quest_stub(QuestId::BuildBed, QuestId::BuildBed.display_title()));
            journal
                .completed
                .push(completed_quest_stub(QuestId::PetCat, QuestId::PetCat.display_title()));
        }

        app.world_mut().spawn((
            Player,
            PlayerId(0),
            Stockpile {
                food: 18,
                wood: 4,
                stone: 2,
                gold: 0,
            },
        ));
        app.world_mut().spawn((
            Building {
                kind: BuildingKind::Campfire,
            },
            BuildingLevel(1),
            PlayerId(0),
        ));
        app.world_mut().spawn((
            Building {
                kind: BuildingKind::Tent,
            },
            BuildingLevel(1),
            PlayerId(0),
        ));
        app.world_mut().spawn((
            Building {
                kind: BuildingKind::Bed,
            },
            BuildingLevel(1),
            PlayerId(0),
        ));

        app.update();

        let journal = app.world().resource::<QuestJournal>();
        assert_eq!(
            journal.offered.as_ref().map(|q| q.id),
            Some(QuestId::GatherDailyFood)
        );
    }

    #[test]
    fn pet_cat_quest_completes_when_cat_status_set() {
        let mut app = App::new();
        app.init_resource::<QuestJournal>();
        app.init_resource::<CatPetStatus>();
        app.add_systems(Update, quest_systems::complete_active_quests);
        app.world_mut().resource_mut::<CatPetStatus>().mark_cat_interaction(0);
        app.world_mut()
            .resource_mut::<QuestJournal>()
            .active
            .push(pet_cat_quest(PlayerId(0)));
        app.update();
        let journal = app.world().resource::<QuestJournal>();
        assert!(journal.active.is_empty());
        assert!(journal.completed.iter().any(|q| q.id == QuestId::PetCat));
    }

    #[test]
    fn decline_offered_quest_records_declined() {
        let mut journal = QuestJournal {
            offered: Some(build_campfire_quest(PlayerId(0))),
            ..default()
        };
        quest_helpers::decline_offered_quest(&mut journal);
        assert!(journal.offered.is_none());
        assert_eq!(journal.declined.len(), 1);
        assert_eq!(journal.declined[0].id, QuestId::BuildCampfire);
    }

    #[test]
    fn multiple_active_quests_can_coexist() {
        let mut journal = QuestJournal::default();
        journal
            .active
            .push(build_campfire_quest(PlayerId(0)));
        journal.active.push(build_tent_quest(PlayerId(0)));
        assert_eq!(journal.active.len(), 2);
        assert!(quest_helpers::has_open_quest_slot(&journal));
    }

    #[test]
    fn starter_quests_can_define_lottie_decoration() {
        let owner = PlayerId(0);

        assert_eq!(
            build_campfire_quest(owner).decoration_lottie.as_deref(),
            Some("loading/loader_cat.json")
        );
        assert_eq!(
            build_tent_quest(owner).decoration_lottie.as_deref(),
            Some("loading/camp.json")
        );
        assert_eq!(
            gather_daily_food_quest(owner, Stockpile::default(), 1, &GameBalance::default())
                .decoration_lottie
                .as_deref(),
            Some("loading/loader_cat.json")
        );
    }
}
