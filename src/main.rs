//! Минимальный Bevy 2D: типы тайлов, сетка и hover-подсветка.

mod ai;
mod ai_decision_log;
mod animals;
mod asset_loading;
mod pipelines_ready;
mod balance;
mod birds;
mod buildings;
mod bushes;
mod cats;
mod cleanup_playing;
mod clouds;
mod combat;
mod dev_scenario_menu;
mod ui_kit_test;
mod ui_kit_card_pick;
mod cursor_theme;
mod dialogue;
mod ducks;
mod economy;
mod faction_ai;
mod factions;
mod farming;
mod firefly_lighting;
mod fx;
mod game_audio;
mod gatherables;
mod gold;
mod grid_highlight;
mod hud;
mod inventory;
mod map;
mod map_camera;
mod map_procgen;
mod map_tilemap_render;
mod match_setup;
mod mice;
mod navigation;
mod new_game_setup;
mod npc_ai;
mod npc_balance;
mod npc_emotes;
mod npc_health_bar;
mod npcs;
mod path_highlight;
mod particles;
mod physics;
mod profiling_hint;
mod quests;
mod rats;
mod resources;
mod rocks;
mod save_game;
mod settings_menu;
mod sheep_bridge;
mod start_menu;
mod tiled_helpers;
mod time_of_day;
mod trees;
mod ui_assets;
mod ui_audio;
mod ui_directional_navigation;
mod vision;
mod water_rocks;
mod worldgen_loading;

use ai_decision_log::{AiDecisionLog, AiDecisionLogConfig};
use animals::sync_animal_components;
use asset_loading::{
    AppState, AssetLoadingPlugin, in_playing_or_ui_kit_test, in_playing_state,
};
use balance::load_game_balance;
use bevy::{
    camera::{OrthographicProjection, ScalingMode},
    dev_tools::fps_overlay::FpsOverlayPlugin,
    input_focus::{
        directional_navigation::DirectionalNavigationPlugin,
        InputDispatchPlugin,
    },
    prelude::*,
    remote::{RemotePlugin, http::RemoteHttpPlugin},
};
use bevy_firefly::prelude::FireflyConfig;
use bevy_kira_audio::prelude::AudioPlugin;
use bevy_northstar::prelude::*;
use bevy_vello::VelloPlugin;
use bevy_vello::prelude::VelloView;
use big_brain::prelude::BigBrainPlugin;
use buildings::{
    RequestConstructionSite, advance_building_fires, advance_building_upgrades,
    advance_construction_sites, animate_campfires, animate_orc_towers,
    assign_archers_to_archery_ranges, assign_barracks_units, assign_npc_towers,
    cancel_construction_placement, cleanup_completed_building_upgrades,
    clear_invalid_selected_building, handle_building_upgrade_button,
    handle_request_construction_sites, place_construction_site_on_click,
    restore_idle_building_visuals, select_building_on_click, setup_building_hud,
    setup_construction_placement_ghost, setup_world_ruins, sync_building_level_hp,
    sync_building_visuals, sync_campfire_light_sources, sync_construction_placement_ghost,
    sync_tower_watch_bonus, train_npcs_at_archery_ranges, train_npcs_at_barracks,
    update_building_panel, update_building_upgrade_button_status, update_building_upgrade_visuals,
    update_construction_placement_preview,
};
use quests::QuestPlugin;

use birds::BirdPlugin;
use bushes::{animate_bushes, setup_bushes, sync_bush_visuals};
use cats::CatPlugin;
use clouds::{animate_cloud_shadows, animate_clouds, setup_clouds, sync_cloud_colors};
use avian2d::prelude::*;
use combat::{
    DamageEvent, ProjectileVelocityCache, animate_arrow_projectiles, apply_damage, despawn_dead,
    ducks_peck_npcs, npc_ranged_attack_targets, npcs_attack_animals, projectile_collision_outcomes,
    release_pending_tnt_throws, sheep_ram_npcs, update_projectile_velocity_cache,
};
use physics::{attach_combat_hitboxes, sync_building_block_colliders, COMBAT_GRAVITY};
use cursor_theme::CursorThemePlugin;
use dev_scenario_menu::{
    ActiveDevScenario, DevScenarioMenuPlugin, apply_dev_scenario_start_bonuses,
    apply_dev_scenario_tilemap_override,
};
use ui_kit_test::UiKitTestPlugin;
use dialogue::BreakpointDialoguePlugin;
use ducks::{animate_ducks, float_ducks, setup_ducks, sync_duck_visuals};
use economy::EconomyPlugin;
use faction_ai::{
    DescriptionAiRuntime, FactionAiConfig, FactionAiRuntime, apply_faction_ai_build_actions,
    apply_faction_ai_schedules, apply_faction_ai_training_orders, collect_description_ai_responses,
    collect_faction_ai_responses, dispatch_faction_ai_requests, request_local_faction_description,
    request_selected_actor_description, verify_faction_ai_service_available,
};
use farming::{
    SelectedCrop, advance_crop_growth, assign_npc_farming_tasks, clear_invalid_selected_crop,
    despawn_crops_inside_new_construction, dig_up_wild_crops, goblin_fish_from_shore,
    harvest_mature_crops, plant_saplings_in_gardens, select_crop_on_click, setup_crop_hud,
    setup_wild_crops, sprout_wild_crops_over_time, sync_crop_visuals, update_crop_panel,
    water_garden_crops,
};
use firefly_lighting::BreakpointLightingPlugin;
use fx::{animate_sprite_flash, animate_sprite_fx};
use game_audio::GameAudioPlugin;
use grid_highlight::{sync_grid_highlight_time, sync_hover_highlight, GridHighlightPlugin};
use particles::ParticlesPlugin;
use gold::{
    SelectedGoldMine, animate_gold, clear_invalid_selected_gold_mine, restore_gold_mines,
    select_gold_mine_on_click, setup_gold, setup_gold_hud, sync_gold_visuals,
    update_gold_mine_panel,
};
use hud::actor_panel::{
    ActorInventoryDragState, begin_actor_inventory_drag, clamp_actor_panel_tab,
    clear_invalid_selected_actor, dismiss_npc_context_menu_on_world_click,
    handle_actor_focus_camera_button, handle_actor_panel_tab_buttons,
    handle_actor_schedule_buttons, handle_npc_context_menu_buttons,
    open_npc_context_menu_on_crop_click, open_npc_context_menu_on_empty_cell_click,
    open_relation_edit_modal, release_actor_inventory_drag, select_actor_on_click,
    sync_actor_dialogue_button_visibility, sync_actor_focus_camera_button_visibility,
    sync_actor_inventory_drag_preview_position, sync_actor_panel_body_visibility,
    sync_actor_panel_tab_styles, sync_actor_relation_row_visibility, sync_actor_schedule_buttons,
    sync_npc_context_menu, update_actor_inventory_slots, update_actor_panel_preview,
    update_actor_panel_root, update_actor_panel_texts, update_actor_relations_text,
};
use hud::faction_panel::{
    clamp_faction_panel_to_window, handle_faction_construction_buttons,
    handle_faction_member_buttons,
    handle_faction_schedule_buttons as handle_faction_schedule_buttons_panel,
    handle_faction_tab_buttons, sync_faction_construction_button_styles,
    sync_faction_construction_button_visibility, sync_faction_diplomacy_row_visibility,
    sync_faction_member_row_visibility, sync_faction_panel_visibility,
    sync_faction_schedule_buttons, sync_faction_tab_styles, update_faction_description,
    update_faction_diplomacy_rows, update_faction_members_rows, update_faction_schedule_title,
    update_faction_start_profile, update_faction_title,
};
use hud::resource_modal::{
    edit_resource_modal_keyboard, handle_game_speed_buttons, handle_resource_edit_modal_buttons,
    open_resource_edit_modal, sync_game_speed_button_visuals, sync_resource_edit_modal,
};
use hud::trade_modal::{
    begin_trade_drag, handle_trade_modal_buttons, open_trade_modal_on_actor_click,
    release_trade_drag, sync_trade_drag_preview_position, sync_trade_modal,
    sync_trade_modal_controls,
};
use hud::{
    ActorPanelState, DeveloperMode, FactionPanelState, GamePaused,
    GameTopbarState, HudPointerBlock, LocalPlayerId, NpcContextMenuState, ResourceEditModalState,
    SelectedActor,
    TradeModalState, animate_hud_gold_icon, close_world_hud_on_escape, handle_dev_mode_toggle,
    scroll_hud_panels, setup_hud, update_dev_mode_label, update_game_time_text,
    update_hud_pointer_block, update_hud_resources, update_tiny_swords_blue_buttons,
};
use hud::combat_dev_spawn::{
    cleanup_combat_dev_spawn_ui, combat_dev_spawn_on_click, run_if_dev_combat,
    setup_combat_dev_spawn_ui,
};
use inventory::{
    despawn_empty_world_items, npc_pickup_world_items, sync_equipped_tools_with_inventory,
    sync_world_item_names, sync_world_item_visuals, transfer_npc_inventory_to_stockpiles,
};
use map::{
    CELL_SIZE, GRID_CELLS, MapGridDimensions, PendingTilemapOverride, map_camera_view, setup_tile_map,
    sync_day_night_overlay, sync_y_sort, update_hovered_cell,
};
use path_highlight::sync_unit_path_highlights;
use map_camera::{MapNavigateCamera, PanCamera, map_camera_navigate};
use map_procgen::MapGenConfig;
use map_tilemap_render::{animate_shore_foam, apply_terrain_texture_filter};
use mice::MousePlugin;
use navigation::{
    advance_npc_motion, advance_npc_world_item_drop, clear_completed_manual_move_orders,
    collect_npc_waypoint_paths,
    follow_npc_waypoint_paths, issue_manual_move_order, move_swimming_npcs_directly_to_nav_target,
    rebuild_navigation_grid, request_npc_paths, setup_manual_move_order_marker,
    setup_navigation_grid, sync_archer_tactical_navigation_targets,
    sync_lancer_tactical_navigation_targets, sync_manual_move_order_marker,
    sync_npc_farming_navigation_targets, sync_npc_food_navigation_targets,
    sync_npc_free_time_navigation_targets, sync_npc_construction_navigation_targets,
    sync_npc_navigation_agents,
    sync_npc_raid_navigation_targets, sync_npc_sleep_navigation_targets,
    sync_sheep_navigation_agents,
};
use new_game_setup::NewGameSetupPlugin;
use npc_ai::NpcAiPlugin;
use npc_emotes::{setup_npc_emote_assets, spawn_npc_emote_bubbles, sync_npc_emote_bubbles};
use npc_health_bar::NpcHealthBarPlugin;
use npcs::{
    NpcAnimationPlugin, NpcBehaviorPlugin, NpcMemoryEvent, NpcSupportPlugin, setup_npc_assets,
};
use rats::RatPlugin;
use resources::{
    clamp_stockpiles_to_castle_capacity, drift_relationships_toward_baselines,
    refresh_faction_power, setup_faction_starts, setup_players, trade_between_factions,
};
use rocks::{setup_rocks, sync_rock_visuals};
use save_game::{
    PendingSavePayload, PlayingFromSave, apply_pending_save_globals, apply_pending_save_players,
    restore_saved_world_finalize_phase, restore_saved_world_populate_phase,
    run_if_loading_from_save, run_if_not_loading_from_save, save_game_hotkey,
    spawn_world_from_save, sync_tilemap_override_from_pending_payload,
};
use settings_menu::SettingsMenuPlugin;
use sheep::{SheepBeforeGlobalYSort, SheepGridLayout, SheepPlugin, sheep_canopy_occlusion_visuals};
use sheep_bridge::{setup_sheep_world, sync_sheep_terrain_bridge};
use start_menu::{StartMenuPlugin, apply_start_menu_game_context};
use tiled_helpers::BreakpointTiledPlugin;
use time_of_day::{GameClock, GameSpeedPreset, advance_game_clock, apply_game_speed};
use trees::{animate_trees, setup_trees, sync_tree_visuals};
use ui_audio::UiAudioPlugin;
use ui_directional_navigation::{auto_navigation_config, ui_auto_directional_navigate};
use vision::{
    HoveredActor, clear_invalid_hovered_actor, draw_hovered_actor_vision, update_hovered_actor,
};
use water_rocks::{animate_water_rocks, setup_water_rocks, sync_water_rock_visuals};
use worldgen_loading::WorldgenLoadingPlugin;

mod game_ui;
use game_ui::{
    SaveGameInProgress, animate_topbar_resource_flash, detect_topbar_resource_swings,
    setup_game_ui, sync_dev_scenario_exit_button_visibility, sync_pause_overlay_visibility,
    sync_save_button_busy, sync_toolbar_button_sprites, sync_topbar_texts, sync_topbar_toggles,
};

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum UpdatePhase {
    Animate,
    Build,
    Combat,
    Loot,
    Visuals,
    Ui,
}

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DeferredStartupPhase {
    ShowLoadingScreen,
    PopulateWorld,
    FinalizeWorld,
    Done,
}

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DeferredStartup {
    phase: DeferredStartupPhase,
}

fn deferred_populate_world_phase(startup: Option<Res<DeferredStartup>>) -> bool {
    matches!(
        startup.as_deref(),
        Some(DeferredStartup {
            phase: DeferredStartupPhase::PopulateWorld,
        })
    )
}

fn deferred_finalize_world_phase(startup: Option<Res<DeferredStartup>>) -> bool {
    matches!(
        startup.as_deref(),
        Some(DeferredStartup {
            phase: DeferredStartupPhase::FinalizeWorld,
        })
    )
}

fn begin_deferred_startup(mut commands: Commands, from_save: Res<PlayingFromSave>) {
    commands.insert_resource(DeferredStartup {
        phase: DeferredStartupPhase::ShowLoadingScreen,
    });
    let _ = from_save;
}

fn arm_deferred_world_generation(mut startup: ResMut<DeferredStartup>) {
    if startup.phase == DeferredStartupPhase::ShowLoadingScreen {
        startup.phase = DeferredStartupPhase::PopulateWorld;
    }
}

fn advance_to_finalize_world_phase(mut startup: ResMut<DeferredStartup>) {
    startup.phase = DeferredStartupPhase::FinalizeWorld;
}

fn finish_deferred_startup(mut startup: ResMut<DeferredStartup>, mut commands: Commands) {
    startup.phase = DeferredStartupPhase::Done;
    commands.insert_resource(PlayingFromSave(false));
}

fn reset_save_session_resources(mut commands: Commands) {
    commands.insert_resource(PendingSavePayload(None));
    commands.insert_resource(PlayingFromSave(false));
    commands.insert_resource(PendingTilemapOverride::default());
    commands.insert_resource(ActiveDevScenario(None));
    commands.insert_resource(MapGridDimensions::default());
}

fn main() -> AppExit {
    profiling_hint::print_startup();

    let game_balance = load_game_balance();
    let faction_ai_config = FactionAiConfig::default();

    if let Err(err) = verify_faction_ai_service_available(&faction_ai_config) {
        eprintln!(
            "Faction AI planner service is required at {} but is not available: {}",
            faction_ai_config.service_url, err
        );
        return AppExit::error();
    }

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.04, 0.05, 0.07)))
        .insert_resource(game_balance)
        .insert_resource(MapGenConfig::default())
        .insert_resource(faction_ai_config)
        .init_resource::<LocalPlayerId>()
        .init_resource::<DeveloperMode>()
        .init_resource::<GameClock>()
        .init_resource::<GameSpeedPreset>()
        .init_resource::<ResourceEditModalState>()
        .init_resource::<TradeModalState>()
        .init_resource::<NpcContextMenuState>()
        .init_resource::<SelectedActor>()
        .init_resource::<HoveredActor>()
        .init_resource::<MapGridDimensions>()
        .init_resource::<ActorPanelState>()
        .init_resource::<ActorInventoryDragState>()
        .init_resource::<FactionPanelState>()
        .init_resource::<HudPointerBlock>()
        .init_resource::<hud::QuestHudBlocksWorld>()
        .init_resource::<PendingSavePayload>()
        .init_resource::<PlayingFromSave>()
        .init_resource::<PendingTilemapOverride>()
        .init_resource::<ActiveDevScenario>()
        .init_resource::<GameTopbarState>()
        .init_resource::<GamePaused>()
        .init_resource::<SaveGameInProgress>()
        .init_resource::<ProjectileVelocityCache>()
        .init_resource::<SelectedGoldMine>()
        .init_resource::<SelectedCrop>()
        .init_resource::<map::HoveredCell>()
        .insert_resource(SheepGridLayout {
            grid_cells: GRID_CELLS,
            cell_size: CELL_SIZE,
        })
        .init_resource::<FactionAiRuntime>()
        .init_resource::<DescriptionAiRuntime>()
        .insert_resource(AiDecisionLogConfig::default())
        .init_resource::<AiDecisionLog>()
        .add_plugins(DefaultPlugins)
        .add_plugins((GridHighlightPlugin, ParticlesPlugin))
        .add_plugins(FpsOverlayPlugin::default())
        .add_plugins((
            InputDispatchPlugin,
            DirectionalNavigationPlugin,
        ))
        .insert_resource(auto_navigation_config())
        .add_plugins((bevy_ui_widgets::ButtonPlugin, bevy_ui_widgets::CheckboxPlugin))
        .add_plugins(EconomyPlugin)
        .add_plugins(PhysicsPlugins::default().with_length_unit(CELL_SIZE.x))
        .insert_resource(Gravity(COMBAT_GRAVITY))
        .add_plugins(bevy_mod_debugdump::CommandLineArgs)
        // Bevy Remote Protocol: POST JSON-RPC на http://127.0.0.1:15702/ (см. bevy::remote::http::DEFAULT_*)
        .add_plugins(RemotePlugin::default())
        .add_plugins(RemoteHttpPlugin::default())
        .add_plugins(VelloPlugin::default())
        .add_plugins(AudioPlugin)
        .add_plugins(AssetLoadingPlugin)
        .add_plugins(StartMenuPlugin)
        .add_plugins(SettingsMenuPlugin)
        .add_plugins(DevScenarioMenuPlugin)
        .add_plugins(UiKitTestPlugin)
        .add_plugins(NewGameSetupPlugin)
        .add_plugins(WorldgenLoadingPlugin)
        .add_plugins(CursorThemePlugin)
        .add_plugins(BirdPlugin)
        .add_plugins(CatPlugin)
        .add_plugins(RatPlugin)
        .add_plugins(MousePlugin)
        .add_plugins(BreakpointLightingPlugin)
        .add_plugins(BreakpointTiledPlugin)
        .add_plugins(BreakpointDialoguePlugin)
        .add_plugins(QuestPlugin)
        .add_plugins(GameAudioPlugin)
        .add_plugins(UiAudioPlugin)
        .add_plugins(BigBrainPlugin::new(PreUpdate))
        .add_plugins(NorthstarPlugin::<CardinalNeighborhood>::default())
        .add_plugins(SheepPlugin)
        .add_plugins(NpcAiPlugin)
        .add_plugins((
            NpcAnimationPlugin,
            NpcBehaviorPlugin,
            NpcSupportPlugin,
            NpcHealthBarPlugin,
        ))
        .add_message::<DamageEvent>()
        .add_message::<NpcMemoryEvent>()
        .add_message::<RequestConstructionSite>()
        .add_observer(hud::resource_modal::observe_dev_open_resource_edit)
        .add_observer(game_ui::observe_request_save_game)
        .configure_sets(
            Update,
            (
                UpdatePhase::Animate,
                UpdatePhase::Build,
                UpdatePhase::Combat,
                UpdatePhase::Loot,
                UpdatePhase::Visuals,
                UpdatePhase::Ui,
            )
                .chain(),
        )
        .add_systems(
            Update,
            update_hud_pointer_block
                .before(UpdatePhase::Animate)
                .run_if(in_playing_state),
        )
        .add_systems(
            PreUpdate,
            (
                ui_auto_directional_navigate.run_if(in_playing_state),
                apply_terrain_texture_filter.run_if(in_playing_state),
            ),
        )
        .add_systems(
            OnEnter(AppState::Playing),
            (
                setup_players,
                apply_pending_save_globals.after(setup_players),
                apply_pending_save_players.after(apply_pending_save_globals),
                apply_dev_scenario_start_bonuses.after(apply_pending_save_players),
                apply_dev_scenario_tilemap_override.after(apply_dev_scenario_start_bonuses),
                sync_tilemap_override_from_pending_payload
                    .after(apply_dev_scenario_tilemap_override),
                setup_tile_map.after(sync_tilemap_override_from_pending_payload),
                setup_camera.after(setup_tile_map),
                setup_npc_assets.after(setup_camera),
                setup_npc_emote_assets.after(setup_npc_assets),
            ),
        )
        .add_systems(
            OnEnter(AppState::Playing),
            (
                setup_navigation_grid.after(setup_npc_emote_assets),
                setup_manual_move_order_marker.after(setup_navigation_grid),
                setup_construction_placement_ghost.after(setup_navigation_grid),
                setup_hud.after(setup_construction_placement_ghost),
                setup_game_ui.after(setup_camera),
                setup_crop_hud.after(setup_hud),
                setup_gold_hud.after(setup_crop_hud),
                setup_building_hud.after(setup_gold_hud),
                setup_combat_dev_spawn_ui
                    .after(setup_building_hud)
                    .run_if(run_if_dev_combat),
                (
                    setup_faction_starts.run_if(run_if_not_loading_from_save),
                    spawn_world_from_save.run_if(run_if_loading_from_save),
                    begin_deferred_startup,
                )
                    .chain()
                    .after(setup_building_hud),
                apply_start_menu_game_context.after(begin_deferred_startup),
            ),
        )
        .add_systems(
            OnExit(AppState::Playing),
            (
                cleanup_playing::cleanup_playing_session,
                reset_save_session_resources,
                cleanup_combat_dev_spawn_ui,
            )
                .chain(),
        )
        .add_systems(
            PostUpdate,
            arm_deferred_world_generation
                .run_if(in_playing_state)
                .run_if(|startup: Option<Res<DeferredStartup>>| {
                    matches!(
                        startup.as_deref(),
                        Some(DeferredStartup {
                            phase: DeferredStartupPhase::ShowLoadingScreen,
                        })
                    )
                }),
        )
        .add_systems(Update, save_game_hotkey.run_if(in_playing_state))
        .add_systems(
            PreUpdate,
            sync_sheep_terrain_bridge.run_if(in_playing_state),
        )
        .add_systems(
            Update,
            (
                setup_rocks,
                setup_gold,
                setup_water_rocks,
                setup_ducks,
                setup_trees,
                setup_bushes,
                advance_to_finalize_world_phase,
            )
                .chain()
                .run_if(in_playing_state)
                .run_if(run_if_not_loading_from_save)
                .run_if(deferred_populate_world_phase),
        )
        .add_systems(
            Update,
            (
                setup_rocks,
                setup_gold,
                setup_water_rocks,
                setup_ducks,
                setup_trees,
                setup_bushes,
                restore_saved_world_populate_phase,
                advance_to_finalize_world_phase,
            )
                .chain()
                .run_if(in_playing_state)
                .run_if(run_if_loading_from_save)
                .run_if(deferred_populate_world_phase),
        )
        .add_systems(
            Update,
            (
                setup_wild_crops,
                setup_clouds,
                setup_sheep_world,
                setup_world_ruins,
                finish_deferred_startup,
            )
                .chain()
                .run_if(in_playing_state)
                .run_if(run_if_not_loading_from_save)
                .run_if(deferred_finalize_world_phase),
        )
        .add_systems(
            Update,
            (
                setup_wild_crops,
                setup_clouds,
                setup_sheep_world,
                setup_world_ruins,
                restore_saved_world_finalize_phase,
                finish_deferred_startup,
            )
                .chain()
                .run_if(in_playing_state)
                .run_if(run_if_loading_from_save)
                .run_if(deferred_finalize_world_phase),
        )
        .add_systems(
            Update,
            (
                map_camera_navigate,
                animate_clouds,
                animate_cloud_shadows,
                animate_ducks,
                float_ducks,
                animate_gold,
                animate_water_rocks,
                animate_shore_foam,
                animate_trees,
                animate_bushes,
                animate_arrow_projectiles,
                animate_sprite_flash,
                animate_sprite_fx,
                animate_campfires,
                animate_orc_towers,
                sync_campfire_light_sources,
                sync_npc_emote_bubbles,
                animate_hud_gold_icon,
                advance_game_clock,
                apply_game_speed,
            )
                .in_set(UpdatePhase::Animate)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            sync_cloud_colors
                .in_set(UpdatePhase::Visuals)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            (
                dispatch_faction_ai_requests,
                collect_faction_ai_responses,
                request_local_faction_description,
                request_selected_actor_description,
                collect_description_ai_responses,
                apply_faction_ai_build_actions,
                apply_faction_ai_schedules,
                apply_faction_ai_training_orders,
                assign_archers_to_archery_ranges,
                assign_barracks_units,
                assign_npc_towers,
                sync_animal_components,
                sync_npc_navigation_agents,
                sync_sheep_navigation_agents,
                sync_equipped_tools_with_inventory,
                sync_tower_watch_bonus,
                update_projectile_velocity_cache,
                attach_combat_hitboxes,
                spawn_npc_emote_bubbles,
            )
                .chain()
                .in_set(UpdatePhase::Build)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            rebuild_navigation_grid
                .before(clear_completed_manual_move_orders)
                .in_set(UpdatePhase::Build)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            (
                clear_completed_manual_move_orders,
                advance_npc_world_item_drop,
                sync_npc_sleep_navigation_targets,
                sync_npc_food_navigation_targets,
                sync_npc_free_time_navigation_targets,
                assign_npc_farming_tasks,
                sync_npc_farming_navigation_targets,
                sync_npc_construction_navigation_targets,
            )
                .chain()
                .in_set(UpdatePhase::Build)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            (
                sync_npc_raid_navigation_targets,
                sync_archer_tactical_navigation_targets,
                sync_lancer_tactical_navigation_targets,
                move_swimming_npcs_directly_to_nav_target,
                request_npc_paths,
                advance_npc_motion,
                follow_npc_waypoint_paths,
                cancel_construction_placement,
            )
                .chain()
                .after(sync_npc_farming_navigation_targets)
                .in_set(UpdatePhase::Build)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            collect_npc_waypoint_paths
                .after(PathingSet)
                .before(follow_npc_waypoint_paths)
                .in_set(UpdatePhase::Build)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            (
                advance_construction_sites,
                advance_building_upgrades,
                sync_building_level_hp,
                handle_request_construction_sites,
                cleanup_completed_building_upgrades,
                update_building_upgrade_visuals,
                restore_idle_building_visuals,
                refresh_faction_power,
                drift_relationships_toward_baselines,
                clamp_stockpiles_to_castle_capacity,
            )
                .chain()
                .in_set(UpdatePhase::Build)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            (
                train_npcs_at_archery_ranges,
                train_npcs_at_barracks,
                advance_building_fires,
                restore_gold_mines,
                advance_crop_growth,
                harvest_mature_crops,
                dig_up_wild_crops,
                plant_saplings_in_gardens,
                sprout_wild_crops_over_time,
                despawn_crops_inside_new_construction,
            )
                .chain()
                .after(clamp_stockpiles_to_castle_capacity)
                .in_set(UpdatePhase::Build)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            (water_garden_crops, goblin_fish_from_shore)
                .chain()
                .in_set(UpdatePhase::Build)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            (
                ducks_peck_npcs,
                sheep_ram_npcs,
                npcs_attack_animals,
                release_pending_tnt_throws,
                npc_ranged_attack_targets,
                apply_damage,
                despawn_dead,
            )
                .chain()
                .in_set(UpdatePhase::Combat)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            (
                npc_pickup_world_items,
                transfer_npc_inventory_to_stockpiles,
                trade_between_factions,
                sync_world_item_names,
                sync_world_item_visuals,
                despawn_empty_world_items,
            )
                .chain()
                .in_set(UpdatePhase::Loot)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            (
                sync_duck_visuals,
                sync_gold_visuals,
                sync_rock_visuals,
                sync_water_rock_visuals,
                sync_tree_visuals,
                sync_bush_visuals,
                sync_crop_visuals,
                sync_building_visuals,
                sync_building_block_colliders,
            )
                .chain()
                .in_set(UpdatePhase::Visuals)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            sync_y_sort
                .after(SheepBeforeGlobalYSort)
                .after(sync_building_visuals)
                .before(sheep_canopy_occlusion_visuals)
                .in_set(UpdatePhase::Visuals)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            (
                sync_day_night_overlay
                    .after(sync_y_sort),
                sync_grid_highlight_time,
                update_hovered_cell,
                update_construction_placement_preview,
                place_construction_site_on_click,
                update_hovered_actor,
                sync_manual_move_order_marker,
                sync_hover_highlight,
                sync_unit_path_highlights,
                draw_hovered_actor_vision,
            )
                .chain()
                .in_set(UpdatePhase::Visuals)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            (
                (
                    close_world_hud_on_escape,
                    clear_invalid_selected_actor,
                    clear_invalid_selected_crop,
                    clear_invalid_selected_gold_mine,
                    clear_invalid_selected_building,
                    clear_invalid_hovered_actor,
                    dismiss_npc_context_menu_on_world_click,
                    issue_manual_move_order,
                )
                    .chain(),
                (
                    open_npc_context_menu_on_crop_click,
                    open_npc_context_menu_on_empty_cell_click,
                    open_trade_modal_on_actor_click,
                    select_crop_on_click,
                    select_gold_mine_on_click,
                    select_actor_on_click,
                    select_building_on_click,
                )
                    .chain(),
            )
                .chain()
                .in_set(UpdatePhase::Visuals)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            sync_construction_placement_ghost
                .in_set(UpdatePhase::Visuals)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            (
                handle_dev_mode_toggle,
                update_dev_mode_label,
            )
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_or_ui_kit_test),
        )
        .add_systems(
            Update,
            (
                update_tiny_swords_blue_buttons,
                scroll_hud_panels,
            )
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_or_ui_kit_test),
        )
        .add_systems(
            Update,
            (
                clamp_faction_panel_to_window,
                handle_game_speed_buttons,
                update_game_time_text,
                sync_game_speed_button_visuals,
                open_resource_edit_modal,
                open_relation_edit_modal,
                edit_resource_modal_keyboard,
                sync_resource_edit_modal,
                handle_resource_edit_modal_buttons,
                sync_trade_modal,
                sync_trade_modal_controls,
                begin_trade_drag,
                release_trade_drag,
                sync_trade_drag_preview_position,
                handle_trade_modal_buttons,
            )
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            combat_dev_spawn_on_click
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state)
                .run_if(run_if_dev_combat),
        )
        .add_systems(
            Update,
            (
                sync_topbar_texts,
                detect_topbar_resource_swings,
                animate_topbar_resource_flash,
                sync_topbar_toggles,
                sync_dev_scenario_exit_button_visibility,
                sync_toolbar_button_sprites,
                sync_save_button_busy,
                sync_pause_overlay_visibility,
            )
                .chain()
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            (
                update_faction_title,
                update_faction_start_profile,
                update_faction_description,
                handle_faction_tab_buttons,
                sync_faction_tab_styles,
                sync_faction_panel_visibility,
                handle_faction_construction_buttons,
                sync_faction_construction_button_styles,
                sync_faction_construction_button_visibility,
                update_faction_members_rows,
                sync_faction_member_row_visibility,
                handle_faction_member_buttons,
                update_faction_schedule_title,
                sync_faction_schedule_buttons,
                handle_faction_schedule_buttons_panel,
                update_faction_diplomacy_rows,
                sync_faction_diplomacy_row_visibility,
            )
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            update_hud_resources
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            handle_actor_panel_tab_buttons
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            handle_actor_schedule_buttons
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            clamp_actor_panel_tab
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            sync_actor_panel_tab_styles
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            sync_actor_schedule_buttons
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            update_actor_panel_root
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            update_actor_panel_preview
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            update_actor_panel_texts
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            update_actor_inventory_slots
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            begin_actor_inventory_drag
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            release_actor_inventory_drag
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            sync_actor_inventory_drag_preview_position
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            sync_actor_dialogue_button_visibility
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            sync_actor_focus_camera_button_visibility
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            sync_npc_context_menu
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            sync_actor_panel_body_visibility
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            update_actor_relations_text
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            sync_actor_relation_row_visibility
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            handle_npc_context_menu_buttons
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            handle_actor_focus_camera_button
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            update_building_panel
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            update_crop_panel
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            update_gold_mine_panel
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            update_building_upgrade_button_status
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            handle_building_upgrade_button
                .in_set(UpdatePhase::Ui)
                .run_if(in_playing_state),
        )
        .add_systems(
            PostUpdate,
            (
                projectile_collision_outcomes,
                particles::spawn_ground_dust_bursts,
                particles::update_particles,
            )
                .chain()
                .run_if(in_playing_state),
        )
        .run()
}

fn setup_camera(mut commands: Commands, grid: Res<MapGridDimensions>) {
    let (center, size) = map_camera_view(&grid);
    commands.spawn((
        Camera2d,
        VelloView,
        FireflyConfig::default(),
        MapNavigateCamera {
            target_scale: 1.0,
            target_position: None,
            zoom_velocity: 0.0,
            zoom_anchor_viewport: size * 0.5,
            zoom_anchor_world: Some(center),
        },
        PanCamera {
            min_zoom: 0.05,
            max_zoom: 8.0,
            pan_speed: 520.0,
            zoom_speed: 0.1,
            key_rotate_ccw: None,
            key_rotate_cw: None,
            ..Default::default()
        },
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed {
                width: size.x,
                height: size.y,
            },
            ..OrthographicProjection::default_2d()
        }),
        Transform::from_translation(center.extend(0.0)),
    ));
}
