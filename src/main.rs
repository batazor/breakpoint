//! Минимальный Bevy 2D: типы тайлов, сетка и hover-подсветка.

mod animals;
mod balance;
mod buildings;
mod bushes;
mod clouds;
mod combat;
mod ducks;
mod gatherables;
mod gold;
mod hud;
mod inventory;
mod map;
mod map_camera;
mod map_procgen;
mod navigation;
mod npcs;
mod resources;
mod rocks;
mod sheep_bridge;
mod time_of_day;
mod trees;
mod ui_assets;
mod vision;
mod water_rocks;

use balance::load_game_balance;
use animals::sync_animal_components;
use bevy::{
    camera::{OrthographicProjection, ScalingMode},
    prelude::*,
};
use bevy_northstar::prelude::*;
use buildings::{
    RequestConstructionSite, advance_building_fires, advance_building_upgrades, advance_construction_sites,
    assign_archers_to_archery_ranges, assign_barracks_units, assign_npc_towers,
    cancel_construction_placement,
    cleanup_completed_building_upgrades, clear_invalid_selected_building,
    handle_building_upgrade_button,
    handle_request_construction_sites, place_construction_site_on_click,
    restore_idle_building_visuals, select_building_on_click, setup_building_assets,
    setup_building_hud, setup_construction_placement_ghost, setup_demo_building_sites,
    sync_building_level_hp, sync_building_visuals, sync_construction_placement_ghost,
    sync_tower_watch_bonus, train_npcs_at_archery_ranges, train_npcs_at_barracks,
    update_building_panel, update_building_upgrade_button_status, update_building_upgrade_visuals,
    update_construction_placement_preview,
};

use bushes::{animate_bushes, setup_bushes, sync_bush_visuals};
use clouds::{animate_cloud_shadows, animate_clouds, setup_clouds};
use combat::{
    DamageEvent, animate_arrow_projectiles, animate_damage_flash, animate_grounded_arrows,
    animate_impact_fx, apply_damage, despawn_dead, ducks_peck_npcs, npc_ranged_attack_targets,
    npcs_attack_animals, setup_combat_assets, sheep_ram_npcs, update_projectile_velocity_cache,
    ProjectileVelocityCache,
};
use ducks::{animate_ducks, float_ducks, setup_ducks, sync_duck_visuals};
use gold::{animate_gold, setup_gold, sync_gold_visuals};
use hud::{
    ActorPanelState, DeveloperMode, FactionPanelState, HudPointerBlock, LocalPlayerId,
    ResourceEditModalState, SelectedActor, animate_hud_gold_icon, clamp_actor_panel_tab,
    clear_invalid_selected_actor, edit_resource_modal_keyboard, handle_actor_panel_tab_buttons,
    handle_actor_schedule_buttons, handle_dev_mode_toggle, handle_faction_construction_buttons,
    handle_faction_member_buttons,
    handle_faction_schedule_buttons as handle_faction_schedule_buttons_panel,
    handle_faction_tab_buttons, handle_game_speed_buttons, handle_resource_edit_modal_buttons,
    open_relation_edit_modal, open_resource_edit_modal, scroll_hud_panels, select_actor_on_click,
    setup_hud, sync_actor_panel_body_visibility, sync_actor_panel_tab_styles,
    sync_actor_relation_row_visibility, sync_actor_schedule_buttons,
    sync_faction_construction_button_styles, sync_faction_diplomacy_row_visibility,
    sync_faction_member_row_visibility, sync_faction_panel_visibility,
    sync_faction_schedule_buttons, sync_faction_tab_styles, sync_game_speed_buttons,
    sync_resource_edit_modal, update_actor_panel_preview, update_actor_panel_root,
    update_actor_panel_texts,
    update_actor_relations_text, update_dev_mode_label, update_faction_diplomacy_rows,
    update_faction_members_rows, update_faction_schedule_title, update_faction_title,
    update_game_time_text, update_hud_hover, update_hud_resources,
};
use inventory::{
    despawn_empty_world_items, npc_pickup_world_items, setup_world_item_assets,
    sync_equipped_tools_with_inventory, sync_world_item_names, sync_world_item_visuals,
    transfer_npc_inventory_to_stockpiles,
};
use map::{
    map_camera_view, setup_tile_map, sync_day_night_overlay, sync_hover_highlight, sync_y_sort,
    update_hovered_cell,
};
use map_camera::{MapNavigateCamera, map_camera_navigate};
use map_procgen::MapGenConfig;
use navigation::{
    advance_npc_motion, apply_npc_next_pos, rebuild_navigation_grid, request_npc_paths,
    setup_navigation_grid, sync_archer_tactical_navigation_targets,
    sync_lancer_tactical_navigation_targets, sync_npc_navigation_agents,
    sync_npc_raid_navigation_targets, sync_npc_sleep_navigation_targets,
    sync_sheep_navigation_agents,
};
use npcs::{NpcAnimationPlugin, NpcBehaviorPlugin, NpcSupportPlugin, setup_npc_assets, setup_npcs};
use resources::{
    clamp_stockpiles_to_castle_capacity, refresh_faction_power, setup_players,
    trade_between_factions,
};
use rocks::{setup_rocks, sync_rock_visuals};
use sheep::SheepPlugin;
use sheep_bridge::setup_sheep_world;
use time_of_day::{GameClock, GameSpeedPreset, advance_game_clock, apply_game_speed};
use trees::{animate_trees, setup_trees, sync_tree_visuals};
use ui_assets::setup_ui_assets;
use vision::{
    HoveredActor, clear_invalid_hovered_actor, draw_hovered_actor_vision, update_hovered_actor,
};
use water_rocks::{animate_water_rocks, setup_water_rocks, sync_water_rock_visuals};

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum UpdatePhase {
    Animate,
    Build,
    Combat,
    Loot,
    Visuals,
    Ui,
}

fn main() -> AppExit {
    let game_balance = load_game_balance();

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.04, 0.05, 0.07)))
        .insert_resource(game_balance)
        .insert_resource(MapGenConfig::default())
        .init_resource::<LocalPlayerId>()
        .init_resource::<DeveloperMode>()
        .init_resource::<GameClock>()
        .init_resource::<GameSpeedPreset>()
        .init_resource::<ResourceEditModalState>()
        .init_resource::<SelectedActor>()
        .init_resource::<HoveredActor>()
        .init_resource::<ActorPanelState>()
        .init_resource::<FactionPanelState>()
        .init_resource::<HudPointerBlock>()
        .init_resource::<ProjectileVelocityCache>()
        .add_plugins(DefaultPlugins)
        .add_plugins(NorthstarPlugin::<CardinalNeighborhood>::default())
        .add_plugins(SheepPlugin)
        .add_plugins((NpcAnimationPlugin, NpcBehaviorPlugin, NpcSupportPlugin))
        .add_message::<DamageEvent>()
        .add_message::<RequestConstructionSite>()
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
        .add_systems(Startup, (setup_players, setup_tile_map, setup_camera))
        .add_systems(Startup, setup_ui_assets.after(setup_camera))
        .add_systems(Startup, setup_building_assets.after(setup_camera))
        .add_systems(Startup, setup_combat_assets.after(setup_camera))
        .add_systems(Startup, setup_npc_assets.after(setup_camera))
        .add_systems(Startup, setup_navigation_grid.after(map::setup_tile_map))
        .add_systems(
            Startup,
            setup_construction_placement_ghost.after(setup_building_assets),
        )
        .add_systems(Startup, setup_world_item_assets.after(setup_camera))
        .add_systems(
            Startup,
            setup_hud.after(setup_players).after(setup_ui_assets),
        )
        .add_systems(
            Startup,
            setup_building_hud.after(setup_hud).after(setup_ui_assets),
        )
        .add_systems(
            Startup,
            setup_npcs.after(map::setup_tile_map).after(setup_npc_assets),
        )
        .add_systems(Startup, setup_rocks.after(map::setup_tile_map))
        .add_systems(Startup, setup_gold.after(map::setup_tile_map))
        .add_systems(Startup, setup_water_rocks.after(map::setup_tile_map))
        .add_systems(Startup, setup_ducks.after(map::setup_tile_map))
        .add_systems(Startup, setup_trees.after(npcs::setup_npcs))
        .add_systems(Startup, setup_bushes.after(trees::setup_trees))
        .add_systems(Startup, setup_clouds.after(map::setup_tile_map))
        .add_systems(Startup, setup_sheep_world.after(trees::setup_trees))
        .add_systems(
            Startup,
            setup_demo_building_sites
                .after(setup_sheep_world)
                .after(setup_building_assets),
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
                animate_trees,
                animate_bushes,
                animate_arrow_projectiles,
                animate_grounded_arrows,
                animate_impact_fx,
                animate_hud_gold_icon,
                advance_game_clock,
                apply_game_speed,
            )
                .in_set(UpdatePhase::Animate),
        )
        .add_systems(
            Update,
            (
                assign_archers_to_archery_ranges,
                assign_barracks_units,
                assign_npc_towers,
                sync_animal_components,
                sync_npc_navigation_agents,
                sync_sheep_navigation_agents,
                sync_equipped_tools_with_inventory,
                sync_tower_watch_bonus,
                update_projectile_velocity_cache,
            )
                .chain()
                .in_set(UpdatePhase::Build),
        )
        .add_systems(
            Update,
            (
                rebuild_navigation_grid,
                sync_npc_sleep_navigation_targets,
                sync_npc_raid_navigation_targets,
                sync_archer_tactical_navigation_targets,
                sync_lancer_tactical_navigation_targets,
                request_npc_paths,
                advance_npc_motion,
                apply_npc_next_pos,
                cancel_construction_placement,
            )
                .chain()
                .in_set(UpdatePhase::Build),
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
                clamp_stockpiles_to_castle_capacity,
                train_npcs_at_archery_ranges,
                train_npcs_at_barracks,
                advance_building_fires,
            )
                .chain()
                .in_set(UpdatePhase::Build),
        )
        .add_systems(
            Update,
            (
                ducks_peck_npcs,
                sheep_ram_npcs,
                npcs_attack_animals,
                npc_ranged_attack_targets,
                apply_damage,
                animate_damage_flash,
                despawn_dead,
            )
                .chain()
                .in_set(UpdatePhase::Combat),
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
                .in_set(UpdatePhase::Loot),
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
                sync_building_visuals,
                sync_y_sort,
                sync_day_night_overlay,
                update_hovered_cell,
                update_construction_placement_preview,
                place_construction_site_on_click,
                update_hovered_actor,
                clear_invalid_selected_actor,
                clear_invalid_selected_building,
                clear_invalid_hovered_actor,
                select_actor_on_click,
                select_building_on_click,
                sync_hover_highlight,
                draw_hovered_actor_vision,
            )
                .chain()
                .in_set(UpdatePhase::Visuals),
        )
        .add_systems(
            Update,
            sync_construction_placement_ghost.in_set(UpdatePhase::Visuals),
        )
        .add_systems(
            Update,
            (
                update_hud_hover,
                scroll_hud_panels,
                handle_dev_mode_toggle,
                handle_game_speed_buttons,
                update_dev_mode_label,
                update_game_time_text,
                sync_game_speed_buttons,
                open_resource_edit_modal,
                open_relation_edit_modal,
                edit_resource_modal_keyboard,
                sync_resource_edit_modal,
                handle_resource_edit_modal_buttons,
            )
                .in_set(UpdatePhase::Ui),
        )
        .add_systems(
            Update,
            (
                update_faction_title,
                handle_faction_tab_buttons,
                sync_faction_tab_styles,
                sync_faction_panel_visibility,
                handle_faction_construction_buttons,
                sync_faction_construction_button_styles,
                update_faction_members_rows,
                sync_faction_member_row_visibility,
                handle_faction_member_buttons,
                update_faction_schedule_title,
                sync_faction_schedule_buttons,
                handle_faction_schedule_buttons_panel,
                update_faction_diplomacy_rows,
                sync_faction_diplomacy_row_visibility,
            )
                .in_set(UpdatePhase::Ui),
        )
        .add_systems(Update, update_hud_resources.in_set(UpdatePhase::Ui))
        .add_systems(
            Update,
            handle_actor_panel_tab_buttons.in_set(UpdatePhase::Ui),
        )
        .add_systems(
            Update,
            handle_actor_schedule_buttons.in_set(UpdatePhase::Ui),
        )
        .add_systems(Update, clamp_actor_panel_tab.in_set(UpdatePhase::Ui))
        .add_systems(Update, sync_actor_panel_tab_styles.in_set(UpdatePhase::Ui))
        .add_systems(Update, sync_actor_schedule_buttons.in_set(UpdatePhase::Ui))
        .add_systems(Update, update_actor_panel_root.in_set(UpdatePhase::Ui))
        .add_systems(Update, update_actor_panel_preview.in_set(UpdatePhase::Ui))
        .add_systems(Update, update_actor_panel_texts.in_set(UpdatePhase::Ui))
        .add_systems(
            Update,
            sync_actor_panel_body_visibility.in_set(UpdatePhase::Ui),
        )
        .add_systems(Update, update_actor_relations_text.in_set(UpdatePhase::Ui))
        .add_systems(
            Update,
            sync_actor_relation_row_visibility.in_set(UpdatePhase::Ui),
        )
        .add_systems(Update, update_building_panel.in_set(UpdatePhase::Ui))
        .add_systems(
            Update,
            update_building_upgrade_button_status.in_set(UpdatePhase::Ui),
        )
        .add_systems(
            Update,
            handle_building_upgrade_button.in_set(UpdatePhase::Ui),
        )
        .run()
}

fn setup_camera(mut commands: Commands) {
    let (center, size) = map_camera_view();
    commands.spawn((
        Camera2d,
        MapNavigateCamera {
            target_scale: 1.0,
            zoom_velocity: 0.0,
            zoom_anchor_viewport: size * 0.5,
            zoom_anchor_world: Some(center),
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
