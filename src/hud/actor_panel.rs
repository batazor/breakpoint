use bevy::{camera::Projection, prelude::*, window::PrimaryWindow};
use bevy_northstar::prelude::{NextPos, Pathfind};
use game_types::{Hp, RelationClass, RelationTier, Relations, TamedBy};
use sheep::MoverOccupancy;

use super::style::{
    apply_schedule_button_style, apply_tab_button_tiny_swords, schedule_button_label,
};
use super::*;
use crate::faction_ai::{DescriptionAiRuntime, description_cache_key_for_actor};
use crate::farming::{CROP_MAX_STAGE, CropPlot, NpcFarmingTask, NpcFarmingTaskKind};
use crate::inventory::WorldItemAssets;
use crate::map::{HoveredCell, MapGridDimensions, TileMap, cell_center_local};
use crate::map_camera::MapNavigateCamera;
use crate::navigation::{
    ManualMoveOrder, NpcNavTarget, NpcWaypointPath, can_npc_move_to_cell,
};
use crate::npcs::{
    CanSwim, MapCell, Npc, NpcAssets, NpcMotionGoal, NpcWorldItemDrop, NpcWorldItemDropPhase,
    NPC_WORLD_DROP_THROW_SECS,
};
use crate::resources::PlayerId;
use crate::npc_ai::{NpcIntentHistory, NpcUtilityIntent, NpcUtilityIntentKind};
use crate::npc_balance::HUNGER_STARVING_THRESHOLD;
use crate::ui_assets::UiAssets;

#[derive(Resource, Default, Clone)]
pub struct ActorInventoryDragState {
    pub dragged: Option<ActorDraggedStack>,
}

#[derive(Clone, Copy, Debug)]
pub struct ActorDraggedStack {
    pub origin_index: usize,
    pub stack: crate::inventory::ItemStack,
}

fn start_npc_drop_on_map(
    commands: &mut Commands,
    actor: Entity,
    stack: crate::inventory::ItemStack,
    drop_cell: IVec2,
    npc_cell: IVec2,
    grid: &MapGridDimensions,
) {
    let drop_pos = cell_center_local(drop_cell, grid);
    if drop_cell == npc_cell {
        commands.entity(actor).insert(NpcWorldItemDrop {
            stack,
            drop_cell,
            drop_position: drop_pos,
            phase: NpcWorldItemDropPhase::Throwing,
            throw_timer: Some(Timer::from_seconds(
                NPC_WORLD_DROP_THROW_SECS,
                TimerMode::Once,
            )),
        });
    } else {
        commands.entity(actor).insert((
            NpcWorldItemDrop {
                stack,
                drop_cell,
                drop_position: drop_pos,
                phase: NpcWorldItemDropPhase::Walking,
                throw_timer: None,
            },
            ManualMoveOrder,
            NpcNavTarget {
                position: drop_pos,
                goal: NpcMotionGoal::ManualOrder,
            },
        ));
        commands
            .entity(actor)
            .remove::<NpcWaypointPath>()
            .remove::<crate::navigation::NpcNavPathPolicy>()
            .remove::<Pathfind>()
            .remove::<NextPos>();
    }
}

fn npc_can_start_campfire(kind: crate::npcs::NpcKind) -> bool {
    matches!(kind, crate::npcs::NpcKind::Settler)
        || kind.faction_kind() == crate::resources::FactionKind::Orc
}

pub fn clear_invalid_selected_actor(
    mut selected: ResMut<SelectedActor>,
    npcs: Query<(), With<Npc>>,
    animals: Query<(), With<Animal>>,
) {
    if let Some(entity) = selected.0 {
        if npcs.get(entity).is_err() && animals.get(entity).is_err() {
            selected.0 = None;
        }
    }
}

pub fn select_actor_on_click(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    hud_block: Res<HudPointerBlock>,
    trade_modal: Res<TradeModalState>,
    hovered: Res<crate::map::HoveredCell>,
    dev_mode: Res<DeveloperMode>,
    placement: Res<ConstructionPlacementState>,
    context_menu: Res<NpcContextMenuState>,
    mut selected_actor: ResMut<SelectedActor>,
    mut selected_building: ResMut<crate::buildings::SelectedBuilding>,
    mut selected_gold_mine: ResMut<SelectedGoldMine>,
    grid: Res<MapGridDimensions>,
    ui_blockers: Query<&Interaction, With<UiPointerBlocker>>,
    npcs: Query<(Entity, &crate::npcs::MapCell), With<Npc>>,
    animals: Query<(Entity, &Transform), (With<Animal>, Without<Npc>)>,
    crops: Query<&CropPlot>,
) {
    let ui_blocks_click = ui_blockers
        .iter()
        .any(|interaction| matches!(*interaction, Interaction::Hovered | Interaction::Pressed));

    if !mouse_buttons.just_pressed(MouseButton::Left)
        || hud_block.0
        || trade_modal.open
        || ui_blocks_click
        || placement.selected_kind.is_some()
        || context_menu.open
    {
        return;
    }

    let Some(cell) = hovered.0 else {
        selected_actor.0 = None;
        return;
    };

    let hovered_world = crate::map::cell_center_local(cell, &grid);
    let crop_hit = crops.iter().any(|crop| crop.cell == cell);
    if crop_hit {
        return;
    }
    let npc_hit = npcs
        .iter()
        .find(|(_, npc_cell)| npc_cell.0 == cell)
        .map(|(entity, _)| entity);
    let animal_hit = animals
        .iter()
        .filter(|(_, tf)| {
            crate::map::world_pos_to_cell(tf.translation.truncate(), &grid) == Some(cell)
        })
        .min_by(|(_, a), (_, b)| {
            hovered_world
                .distance_squared(a.translation.truncate())
                .total_cmp(&hovered_world.distance_squared(b.translation.truncate()))
        })
        .map(|(entity, _)| entity);

    let hit = npc_hit.or_else(|| if dev_mode.0 { animal_hit } else { None });

    selected_actor.0 = hit;
    if hit.is_some() {
        selected_building.0 = None;
        selected_gold_mine.0 = None;
    }
}

pub fn open_npc_context_menu_on_empty_cell_click(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    hud_block: Res<HudPointerBlock>,
    placement: Res<ConstructionPlacementState>,
    hovered: Res<crate::map::HoveredCell>,
    local_player: Res<LocalPlayerId>,
    dev_mode: Res<DeveloperMode>,
    windows: Query<&Window, With<PrimaryWindow>>,
    tilemap: Res<crate::map::TileMap>,
    occupancy: Res<sheep::MoverOccupancy>,
    existing_buildings: Query<&crate::buildings::BuildingFootprint, With<Building>>,
    existing_sites: Query<
        &crate::buildings::BuildingFootprint,
        With<crate::buildings::ConstructionSite>,
    >,
    selected_actor: Res<SelectedActor>,
    mut context_menu: ResMut<NpcContextMenuState>,
    npc_q: Query<(&PlayerId, &crate::npcs::NpcKind, &crate::npcs::MapCell), With<Npc>>,
    crop_q: Query<&CropPlot>,
) {
    if !mouse_buttons.just_pressed(MouseButton::Left)
        || hud_block.0
        || placement.selected_kind.is_some()
    {
        return;
    }

    let Some(actor) = selected_actor.0 else {
        return;
    };
    let Ok((owner, kind, map_cell)) = npc_q.get(actor) else {
        return;
    };
    if !npc_can_start_campfire(*kind) {
        return;
    }
    if owner.0 != local_player.0 && !dev_mode.0 {
        return;
    }

    let Some(target_cell) = hovered.0 else {
        return;
    };
    if crop_q.iter().any(|crop| crop.cell == target_cell) {
        return;
    }
    if target_cell == map_cell.0 {
        return;
    }
    if !crate::buildings::can_place_building_at(
        &tilemap,
        &occupancy,
        target_cell,
        UVec2::ONE,
        &existing_buildings,
        &existing_sites,
    ) {
        return;
    }

    let Ok(window) = windows.single() else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        return;
    };

    context_menu.open = true;
    context_menu.actor = Some(actor);
    context_menu.owner = Some(*owner);
    context_menu.cell = Some(target_cell);
    context_menu.crop = None;
    context_menu.screen_pos = cursor;
}

pub fn open_npc_context_menu_on_crop_click(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    hud_block: Res<HudPointerBlock>,
    placement: Res<ConstructionPlacementState>,
    hovered: Res<crate::map::HoveredCell>,
    local_player: Res<LocalPlayerId>,
    dev_mode: Res<DeveloperMode>,
    windows: Query<&Window, With<PrimaryWindow>>,
    selected_actor: Res<SelectedActor>,
    mut context_menu: ResMut<NpcContextMenuState>,
    npc_q: Query<(&PlayerId, &crate::npcs::NpcKind), With<Npc>>,
    crop_q: Query<(Entity, &CropPlot)>,
) {
    if !mouse_buttons.just_pressed(MouseButton::Left)
        || hud_block.0
        || placement.selected_kind.is_some()
    {
        return;
    }

    let Some(actor) = selected_actor.0 else {
        return;
    };
    let Ok((owner, kind)) = npc_q.get(actor) else {
        return;
    };
    if !matches!(
        kind,
        crate::npcs::NpcKind::Settler | crate::npcs::NpcKind::Goblin
    ) {
        return;
    }
    if owner.0 != local_player.0 && !dev_mode.0 {
        return;
    }

    let Some(target_cell) = hovered.0 else {
        return;
    };
    let Some((crop_entity, crop)) = crop_q
        .iter()
        .find(|(_, crop)| crop.cell == target_cell && crop.stage >= CROP_MAX_STAGE)
    else {
        return;
    };
    if crop.owner.is_some_and(|crop_owner| crop_owner != *owner) {
        return;
    }

    let Ok(window) = windows.single() else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        return;
    };

    context_menu.open = true;
    context_menu.actor = Some(actor);
    context_menu.owner = Some(*owner);
    context_menu.cell = Some(target_cell);
    context_menu.crop = Some(crop_entity);
    context_menu.screen_pos = cursor;
}

pub fn dismiss_npc_context_menu_on_world_click(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut context_menu: ResMut<NpcContextMenuState>,
) {
    if !context_menu.open {
        return;
    }
    // MenuPopup handles auto-close on outside click, but we still need to reset the state
    // when user clicks elsewhere on the world or presses right-click
    if mouse_buttons.just_pressed(MouseButton::Right)
        || mouse_buttons.just_pressed(MouseButton::Left)
    {
        *context_menu = NpcContextMenuState::default();
    }
}

pub fn sync_npc_context_menu(
    selected_actor: Res<SelectedActor>,
    context_menu: Res<NpcContextMenuState>,
    mut visibility_q: ParamSet<(
        Query<&mut Visibility, With<NpcContextMenuRoot>>,
        Query<&mut Visibility, With<NpcContextMenuCampfireButton>>,
        Query<
            &mut Visibility,
            (
                With<NpcContextMenuHarvestButton>,
                Without<NpcContextMenuCampfireButton>,
            ),
        >,
    )>,
    mut title_q: Query<&mut Text, With<NpcContextMenuTitle>>,
    names: Query<&Name>,
    crops: Query<&CropPlot>,
) {
    let mut root = visibility_q.p0();
    let Ok(mut visibility) = root.single_mut() else {
        return;
    };
    let valid_actor = context_menu
        .actor
        .zip(selected_actor.0)
        .is_some_and(|(menu_actor, selected)| menu_actor == selected);
    if !context_menu.open || context_menu.cell.is_none() || !valid_actor {
        *visibility = Visibility::Hidden;
        return;
    }

    *visibility = Visibility::Inherited;

    if let Ok(mut title) = title_q.single_mut() {
        let actor_name = context_menu
            .actor
            .and_then(|entity| names.get(entity).ok())
            .map(|name| name.as_str())
            .unwrap_or("NPC");
        **title = if let Some(crop_entity) = context_menu.crop {
            let crop_label = crops
                .get(crop_entity)
                .map(|crop| crop.crop.label())
                .unwrap_or("Crop");
            format!("{actor_name} -> {crop_label}")
        } else {
            let cell = context_menu.cell.unwrap_or_default();
            format!("{actor_name} -> {}, {}", cell.x, cell.y)
        };
    }
    if let Ok(mut campfire_visibility) = visibility_q.p1().single_mut() {
        *campfire_visibility = if context_menu.crop.is_none() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut harvest_visibility) = visibility_q.p2().single_mut() {
        *harvest_visibility = if context_menu.crop.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

pub fn handle_npc_context_menu_buttons(
    mut context_menu: ResMut<NpcContextMenuState>,
    mut requests: MessageWriter<crate::buildings::RequestConstructionSite>,
    time: Res<Time>,
    mut commands: Commands,
    campfire_q: Query<&Interaction, (With<NpcContextMenuCampfireButton>, Changed<Interaction>)>,
    harvest_q: Query<&Interaction, (With<NpcContextMenuHarvestButton>, Changed<Interaction>)>,
    crops: Query<&CropPlot>,
    npcs: Query<&crate::npcs::NpcKind, With<Npc>>,
) {
    if !context_menu.open {
        return;
    }
    for interaction in &campfire_q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let (Some(owner), Some(cell)) = (context_menu.owner, context_menu.cell) else {
            continue;
        };
        requests.write(crate::buildings::RequestConstructionSite {
            owner,
            kind: crate::buildings::BuildingKind::Campfire,
            origin: cell,
        });
        *context_menu = NpcContextMenuState::default();
    }
    for interaction in &harvest_q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let (Some(actor), Some(crop_entity)) = (context_menu.actor, context_menu.crop) else {
            continue;
        };
        let Ok(kind) = npcs.get(actor) else {
            continue;
        };
        let Ok(crop) = crops.get(crop_entity) else {
            continue;
        };
        if crop.stage < CROP_MAX_STAGE {
            continue;
        }
        let intent_kind = match kind {
            crate::npcs::NpcKind::Settler => NpcUtilityIntentKind::Farm,
            crate::npcs::NpcKind::Goblin => NpcUtilityIntentKind::WorkEconomy,
            _ => continue,
        };
        let now_secs = time.elapsed_secs_f64();
        commands.entity(actor).insert((
            NpcFarmingTask {
                kind: NpcFarmingTaskKind::Harvest,
                target_cell: crop.cell,
                crop: Some(crop.crop),
                garden: crop.planted_in_garden,
            },
            NpcUtilityIntent { kind: intent_kind },
            NpcIntentHistory {
                last_kind: intent_kind,
                last_changed_at: now_secs,
            },
        ));
        *context_menu = NpcContextMenuState::default();
    }
}

pub fn handle_actor_panel_tab_buttons(
    mut state: ResMut<ActorPanelState>,
    q: Query<(&Interaction, &ActorPanelTabButton), Changed<Interaction>>,
) {
    for (interaction, button) in &q {
        if *interaction == Interaction::Pressed {
            state.tab = button.0;
        }
    }
}

fn selected_actor_kind(
    selected: Option<Entity>,
    npc_q: &Query<(), With<Npc>>,
    animal_q: &Query<(), With<Animal>>,
) -> Option<(Entity, bool, bool)> {
    let entity = selected?;
    let is_npc = npc_q.get(entity).is_ok();
    let is_animal = animal_q.get(entity).is_ok();
    (is_npc || is_animal).then_some((entity, is_npc, is_animal))
}

pub fn update_actor_panel_root(
    selected: Res<SelectedActor>,
    npc_q: Query<(), With<Npc>>,
    animal_q: Query<(), With<Animal>>,
    mut root_q: Query<(&mut Visibility, &mut Node), With<ActorPanelRoot>>,
) {
    if !selected.is_changed() {
        return;
    }
    let Ok((mut root_vis, mut root_node)) = root_q.single_mut() else {
        return;
    };
    let visible = selected_actor_kind(selected.0, &npc_q, &animal_q).is_some();
    root_node.display = if visible {
        Display::Flex
    } else {
        Display::None
    };
    *root_vis = if visible {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
}

pub fn clamp_actor_panel_tab(
    selected: Res<SelectedActor>,
    npc_q: Query<(), With<Npc>>,
    animal_q: Query<(), With<Animal>>,
    mut state: ResMut<ActorPanelState>,
) {
    let Some((_, is_npc, _)) = selected_actor_kind(selected.0, &npc_q, &animal_q) else {
        return;
    };
    if !is_npc && matches!(state.tab, ActorPanelTab::Inventory) {
        state.tab = ActorPanelTab::Relations;
    }
    if !is_npc && matches!(state.tab, ActorPanelTab::Schedule) {
        state.tab = ActorPanelTab::Relations;
    }
}

pub fn update_actor_panel_texts(
    selected: Res<SelectedActor>,
    dev_mode: Res<DeveloperMode>,
    descriptions: Res<DescriptionAiRuntime>,
    names: Query<&Name, Changed<Name>>,
    hp_q: Query<&Hp, Changed<Hp>>,
    tamed_by_q: Query<&TamedBy>,
    mut npc_detail_q: ParamSet<(
        Query<&crate::npcs::Hunger, (With<Npc>, Changed<crate::npcs::Hunger>)>,
        Query<&crate::npcs::NpcMood, (With<Npc>, Changed<crate::npcs::NpcMood>)>,
        Query<&crate::npcs::NpcMemoryLog, (With<Npc>, Changed<crate::npcs::NpcMemoryLog>)>,
        Query<&NpcUtilityIntent, (With<Npc>, Changed<NpcUtilityIntent>)>,
        Query<&Sleep, (With<Npc>, Changed<Sleep>)>,
    )>,
    resident_q: Query<&ResidentOf, With<Npc>>,
    houses_q: Query<&HouseResidence, With<Building>>,
    stationed_q: Query<&StationedAt, With<Npc>>,
    towers_q: Query<&TowerWatchpost, With<Building>>,
    npc_q: Query<(&NpcRole, &NpcSkills, &NpcAge, &NpcGender), With<Npc>>,
    inventory_q: Query<(&Inventory, Option<&EquippedTool>), (With<Npc>, Changed<Inventory>)>,
    animal_q: Query<&AnimalKind, With<Animal>>,
    mut text_q: ParamSet<(
        Query<&mut Text, With<ActorPanelTitle>>,
        Query<&mut Text, With<ActorPanelBody>>,
        Query<&mut Text, With<ActorInventoryText>>,
    )>,
) {
    if !selected.is_changed() && !dev_mode.is_changed() {
        return;
    }
    let Some(entity) = selected.0 else {
        return;
    };
    let is_npc = npc_q.get(entity).is_ok();
    let animal_kind = animal_q.get(entity).ok().copied();
    if !is_npc && animal_kind.is_none() {
        return;
    }

    let name = names
        .get(entity)
        .map(|name| name.as_str().to_string())
        .unwrap_or_else(|_| "Actor".to_string());
    let hp = hp_q.get(entity).copied().unwrap_or(Hp::new(0, 0));

    if let Ok(mut title) = text_q.p0().single_mut() {
        **title = name;
    }

    if let Ok(mut body) = text_q.p1().single_mut() {
        let description_prefix = if is_npc {
            let key = description_cache_key_for_actor(entity);
            if let Some(cached) = descriptions.cache.get(&key) {
                if cached.text.is_empty() {
                    if descriptions.in_flight.contains(&key) {
                        "Generating description...\n\n".to_string()
                    } else {
                        String::new()
                    }
                } else if cached.is_partial && descriptions.in_flight.contains(&key) {
                    format!("{}...\n\n", cached.text)
                } else {
                    format!("{}\n\n", cached.text)
                }
            } else if descriptions.in_flight.contains(&key) {
                "Generating description...\n\n".to_string()
            } else {
                String::new()
            }
        } else {
            String::new()
        };
        **body = if let Ok((role, skills, age, gender)) = npc_q.get(entity) {
            let hunger_line = npc_detail_q
                .p0()
                .get(entity)
                .map(|hunger| {
                    let state = if hunger.food <= HUNGER_STARVING_THRESHOLD {
                        "Starving"
                    } else if hunger.food <= 40.0 {
                        "Hungry"
                    } else {
                        "Fed"
                    };
                    format!("Hunger: {:.0}/100 ({})", hunger.food, state)
                })
                .unwrap_or_else(|_| "Hunger: n/a".to_string());
            let sleep_line = npc_detail_q
                .p4()
                .get(entity)
                .map(|sleep| {
                    format!(
                        "Sleep: {:.0}/100 ({})",
                        sleep.rest,
                        if sleep.sleeping { "Sleeping" } else { "Awake" }
                    )
                })
                .unwrap_or_else(|_| "Sleep: n/a".to_string());
            let home_line = resident_q
                .get(entity)
                .ok()
                .and_then(|resident| {
                    houses_q
                        .get(resident.0)
                        .ok()
                        .map(|house| format!("Home: assigned house ({})", house.capacity))
                })
                .unwrap_or_else(|| "Home: independent".to_string());
            let tower_line = stationed_q
                .get(entity)
                .ok()
                .and_then(|stationed| {
                    towers_q
                        .get(stationed.0)
                        .ok()
                        .map(|tower| format!("Tower: assigned watchpost ({})", tower.capacity))
                })
                .unwrap_or_else(|| "Tower: none".to_string());
            let mood_line = npc_detail_q
                .p1()
                .get(entity)
                .map(|mood| format!("Mood: {:+.0} (target {:+.0})", mood.current, mood.target))
                .unwrap_or_else(|_| "Mood: n/a".to_string());
            let dev_intent_line = if dev_mode.0 {
                npc_detail_q
                    .p3()
                    .get(entity)
                    .map(|intent| format!("Intent: {:?}", intent.kind))
                    .unwrap_or_else(|_| "Intent: n/a".to_string())
            } else {
                String::new()
            };
            let memory_lines = npc_detail_q
                .p2()
                .get(entity)
                .map(|log| {
                    let mut memories: Vec<_> = log
                        .entries
                        .iter()
                        .filter(|entry| entry.is_active())
                        .collect();
                    memories.sort_by(|left, right| {
                        right
                            .mood_effect()
                            .abs()
                            .total_cmp(&left.mood_effect().abs())
                    });
                    if memories.is_empty() {
                        "Memories: none".to_string()
                    } else {
                        let lines = memories
                            .into_iter()
                            .take(3)
                            .map(|entry| {
                                format!("{} ({:+.1})", entry.kind.label(), entry.mood_effect())
                            })
                            .collect::<Vec<_>>()
                            .join("\n");
                        format!("Memories\n{lines}")
                    }
                })
                .unwrap_or_else(|_| "Memories: n/a".to_string());
            let overview_lines = if dev_mode.0 {
                format!(
                    "{hunger_line}\n{sleep_line}\n{mood_line}\n{dev_intent_line}\n{home_line}\n{tower_line}"
                )
            } else {
                format!("{hunger_line}\n{sleep_line}\n{mood_line}\n{home_line}\n{tower_line}")
            };
            format!(
                "{}Role: {}\nGender: {}\nAge: {}\nHealth: {}/{}\n{}\n\n{}\n\n{}\n\nSkills\nMelee: {}\n{}\n\nSocial: {}\n{}\n\nIntellect: {}\n{}\n\nShooting: {}\n{}\n\nConstruction: {}\n{}\n\nMining: {}\n{}",
                description_prefix,
                role.label(),
                match gender {
                    NpcGender::Female => "Female",
                    NpcGender::Male => "Male",
                },
                age.0,
                hp.current,
                hp.max,
                overview_lines,
                memory_lines,
                role.short_description(),
                skills.melee,
                NpcSkills::MELEE_DESCRIPTION,
                skills.social,
                NpcSkills::SOCIAL_DESCRIPTION,
                skills.intellect,
                NpcSkills::INTELLECT_DESCRIPTION,
                skills.shooting,
                NpcSkills::SHOOTING_DESCRIPTION,
                skills.construction,
                NpcSkills::CONSTRUCTION_DESCRIPTION,
                skills.mining,
                NpcSkills::MINING_DESCRIPTION,
            )
        } else {
            let species = animal_kind.map(AnimalKind::label).unwrap_or("Animal");
            let owner = tamed_by_q
                .get(entity)
                .ok()
                .and_then(|tamed| {
                    names
                        .get(tamed.0)
                        .ok()
                        .map(|name| name.as_str().to_string())
                })
                .unwrap_or_else(|| "None".to_string());
            format!(
                "Type: {species}\nHealth: {}/{}\nTamed by: {}",
                hp.current, hp.max, owner
            )
        };
    }

    if let Ok(mut inventory_text) = text_q.p2().single_mut() {
        **inventory_text = if let Ok((inventory, equipped)) = inventory_q.get(entity) {
            let equipped_label = equipped.map(|tool| tool.kind.label()).unwrap_or("None");
            format!(
                "Equipped: {equipped_label}   Slots: {}/{}",
                inventory.stacks.len(),
                inventory.max_slots
            )
        } else if is_npc {
            "Inventory is empty.".to_string()
        } else {
            "This actor has no inventory.".to_string()
        };
    }
}

pub fn update_actor_inventory_slots(
    selected: Res<SelectedActor>,
    inventory_q: Query<&Inventory, With<Npc>>,
    drag: Res<ActorInventoryDragState>,
    item_assets: Res<WorldItemAssets>,
    mut params: ParamSet<(
        Query<
            (
                &ActorInventorySlot,
                &Interaction,
                &mut Visibility,
                &mut BackgroundColor,
                &Children,
            ),
            Without<ActorInventorySlotIcon>,
        >,
        Query<
            (&ActorInventorySlotIcon, &mut ImageNode, &mut Visibility),
            Without<ActorInventorySlot>,
        >,
    )>,
    mut slot_text_q: Query<(&ActorInventorySlotText, &mut Text)>,
    text_markers: Query<&ActorInventorySlotText>,
    icon_markers: Query<&ActorInventorySlotIcon>,
) {
    let inventory = selected.0.and_then(|entity| inventory_q.get(entity).ok());

    let mut text_changes: Vec<(Entity, String)> = Vec::new();
    let mut icon_changes: Vec<(Entity, Option<crate::inventory::ItemStack>)> = Vec::new();

    for (slot, interaction, mut visibility, mut background, children) in params.p0().iter_mut() {
        let Some(inventory) = inventory else {
            *visibility = Visibility::Hidden;
            continue;
        };
        if slot.0 >= inventory.max_slots {
            *visibility = Visibility::Hidden;
            continue;
        }
        *visibility = Visibility::Inherited;

        let stack = inventory.stacks.get(slot.0).copied();
        let filled = stack.is_some();
        let hovered = matches!(*interaction, Interaction::Hovered | Interaction::Pressed);
        let dragging_source = drag
            .dragged
            .is_some_and(|dragged| dragged.origin_index == slot.0);

        *background = if dragging_source {
            BackgroundColor(Color::srgba(0.44, 0.33, 0.10, 0.95))
        } else if hovered && filled {
            BackgroundColor(Color::srgba(0.27, 0.21, 0.11, 0.95))
        } else if filled {
            BackgroundColor(Color::srgba(0.17, 0.14, 0.10, 0.94))
        } else {
            BackgroundColor(Color::srgba(0.13, 0.11, 0.09, 0.94))
        };

        for child in children.iter() {
            if let Ok(tm) = text_markers.get(child) {
                if tm.0 == slot.0 {
                    let label = stack
                        .map(|stack| format!("{}\nx{}", stack.kind.label(), stack.amount))
                        .unwrap_or_else(|| "Empty".to_string());
                    text_changes.push((child, label));
                }
            }
            if let Ok(im) = icon_markers.get(child) {
                if im.0 == slot.0 {
                    icon_changes.push((child, stack));
                }
            }
        }
    }

    for (entity, stack) in icon_changes {
        if let Ok((_, mut image, mut icon_vis)) = params.p1().get_mut(entity) {
            if let Some(stack) = stack {
                *image = item_kind_to_image_node(stack.kind, &item_assets);
                *icon_vis = Visibility::Inherited;
            } else {
                *icon_vis = Visibility::Hidden;
            }
        }
    }

    for (entity, label) in text_changes {
        if let Ok((_, mut text)) = slot_text_q.get_mut(entity) {
            **text = label;
        }
    }
}

fn item_kind_to_image_node(
    kind: crate::inventory::ItemKind,
    assets: &WorldItemAssets,
) -> ImageNode {
    match kind {
        crate::inventory::ItemKind::Food
        | crate::inventory::ItemKind::CarrotSapling
        | crate::inventory::ItemKind::EggplantSapling
        | crate::inventory::ItemKind::PumpkinSapling
        | crate::inventory::ItemKind::TomatoSapling
        | crate::inventory::ItemKind::PepperSapling
        | crate::inventory::ItemKind::CabbageSapling
        | crate::inventory::ItemKind::LettuceSapling => ImageNode::new(assets.food.clone()),
        crate::inventory::ItemKind::Wood => ImageNode::new(assets.wood.clone()),
        crate::inventory::ItemKind::Stone => ImageNode::new(assets.stone.clone()),
        crate::inventory::ItemKind::Gold => ImageNode::new(assets.gold.clone()),
        crate::inventory::ItemKind::Skull => ImageNode::new(assets.skull.clone()),
        crate::inventory::ItemKind::Arrow => ImageNode::new(assets.arrow.clone()),
        crate::inventory::ItemKind::Dynamite => ImageNode::from_atlas_image(
            assets.dynamite.clone(),
            TextureAtlas {
                layout: assets.dynamite_layout.clone(),
                index: 0,
            },
        ),
        crate::inventory::ItemKind::Hammer => ImageNode::new(assets.hammer.clone()),
        crate::inventory::ItemKind::Axe => ImageNode::new(assets.axe.clone()),
        crate::inventory::ItemKind::Sword => ImageNode::new(assets.sword.clone()),
        crate::inventory::ItemKind::Pickaxe => ImageNode::new(assets.pickaxe.clone()),
    }
}

/// Аватар для превью панели персонажа (HUD и UI-kit).
/// Для орков — первый кадр спрайтшита из [`NpcAssets`], для людей — готовые PNG в `ui/avatars/`.
pub fn actor_preview_image_for_npc_kind(
    ui_assets: &UiAssets,
    npc_assets: &NpcAssets,
    kind: crate::npcs::NpcKind,
) -> ImageNode {
    use crate::npcs::NpcKind;
    match kind {
        NpcKind::Archer => ImageNode::new(ui_assets.actor_avatar_archer.clone()),
        NpcKind::Lancer => ImageNode::new(ui_assets.actor_avatar_lancer.clone()),
        NpcKind::Monk => ImageNode::new(ui_assets.actor_avatar_monk.clone()),
        NpcKind::Settler => ImageNode::new(ui_assets.actor_avatar_pawn.clone()),
        NpcKind::Warrior => ImageNode::new(ui_assets.actor_avatar_warrior.clone()),
        NpcKind::Goblin => ImageNode::from_atlas_image(
            npc_assets.goblin.idle_image.clone(),
            TextureAtlas {
                layout: npc_assets.goblin.idle_layout.clone(),
                index: 0,
            },
        ),
        NpcKind::Barrel => ImageNode::from_atlas_image(
            npc_assets.barrel.image.clone(),
            TextureAtlas {
                layout: npc_assets.barrel.layout.clone(),
                index: 0,
            },
        ),
        NpcKind::Tnt => ImageNode::from_atlas_image(
            npc_assets.tnt.idle_image.clone(),
            TextureAtlas {
                layout: npc_assets.tnt.idle_layout.clone(),
                index: 0,
            },
        ),
        NpcKind::Torch => ImageNode::from_atlas_image(
            npc_assets.torch.idle_image.clone(),
            TextureAtlas {
                layout: npc_assets.torch.idle_layout.clone(),
                index: 0,
            },
        ),
    }
}

pub fn update_actor_panel_preview(
    selected: Res<SelectedActor>,
    ui_assets: Res<UiAssets>,
    npc_assets: Res<NpcAssets>,
    npc_kinds: Query<&crate::npcs::NpcKind, With<Npc>>,
    sprites: Query<&Sprite>,
    mut preview_q: Query<
        (&mut ImageNode, &mut Visibility),
        (With<ActorPreviewImage>, Without<UiKitTestOwned>),
    >,
) {
    let Ok((mut image_node, mut visibility)) = preview_q.single_mut() else {
        return;
    };

    let preview_image = selected.0.and_then(|entity| {
        if let Ok(kind) = npc_kinds.get(entity) {
            Some(actor_preview_image_for_npc_kind(
                &ui_assets,
                &npc_assets,
                *kind,
            ))
        } else {
            let sprite = sprites.get(entity).ok()?;
            if sprite.image == Handle::default() {
                None
            } else if let Some(atlas) = &sprite.texture_atlas {
                Some(ImageNode::from_atlas_image(
                    sprite.image.clone(),
                    TextureAtlas {
                        layout: atlas.layout.clone(),
                        index: atlas.index,
                    },
                ))
            } else {
                Some(ImageNode::new(sprite.image.clone()))
            }
        }
    });

    if let Some(preview_image) = preview_image {
        *image_node = preview_image;
        *visibility = Visibility::Inherited;
    } else {
        *visibility = Visibility::Hidden;
    }
}

pub fn begin_actor_inventory_drag(
    selected: Res<SelectedActor>,
    mut drag: ResMut<ActorInventoryDragState>,
    mut inventories: Query<&mut Inventory, With<Npc>>,
    pending_drop: Query<&NpcWorldItemDrop, With<Npc>>,
    buttons: Query<(&Interaction, &ActorInventorySlotButton), (With<Button>, Changed<Interaction>)>,
) {
    if drag.dragged.is_some() {
        return;
    }
    let Some(actor) = selected.0 else {
        return;
    };
    if pending_drop.get(actor).is_ok() {
        return;
    }
    let Ok(mut inventory) = inventories.get_mut(actor) else {
        return;
    };

    for (interaction, button) in &buttons {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let index = button.0;
        if index >= inventory.stacks.len() {
            continue;
        }
        let stack = inventory.stacks.remove(index);
        drag.dragged = Some(ActorDraggedStack {
            origin_index: index,
            stack,
        });
        break;
    }
}

pub fn release_actor_inventory_drag(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    selected: Res<SelectedActor>,
    mut drag: ResMut<ActorInventoryDragState>,
    mut npc_q: ParamSet<(
        Query<&mut Inventory, With<Npc>>,
        Query<(Entity, &PlayerId, &MapCell, Option<&CanSwim>), With<Npc>>,
    )>,
    mut commands: Commands,
    trade_modal: Res<TradeModalState>,
    placement: Res<ConstructionPlacementState>,
    context_menu: Res<NpcContextMenuState>,
    hovered: Res<HoveredCell>,
    dev_mode: Res<DeveloperMode>,
    local_player: Res<LocalPlayerId>,
    tilemap: Res<TileMap>,
    grid: Res<MapGridDimensions>,
    occupancy: Res<MoverOccupancy>,
    ui_blockers: Query<&Interaction, With<UiPointerBlocker>>,
    buttons: Query<(&Interaction, &ActorInventorySlotButton), With<Button>>,
) {
    if !mouse_buttons.just_released(MouseButton::Left) {
        return;
    }
    let Some(dragged) = drag.dragged.take() else {
        return;
    };
    let Some(actor) = selected.0 else {
        drag.dragged = Some(dragged);
        return;
    };
    let drop_ctx = npc_q.p1().get(actor).ok().map(|(_e, owner, map_cell, can_swim)| {
        (owner.0, map_cell.0, can_swim.is_some())
    });
    let mut inventories = npc_q.p0();
    let Ok(mut inventory) = inventories.get_mut(actor) else {
        drag.dragged = Some(dragged);
        return;
    };

    let target_slot = buttons
        .iter()
        .find(|(interaction, _)| {
            matches!(**interaction, Interaction::Hovered | Interaction::Pressed)
        })
        .map(|(_, button)| button.0);

    if let Some(target_index) = target_slot {
        let target_index = target_index.min(inventory.max_slots.saturating_sub(1));
        let insert_index = target_index.min(inventory.stacks.len());
        inventory.stacks.insert(insert_index, dragged.stack);
        return;
    }

    let ui_blocks = ui_blockers
        .iter()
        .any(|i| matches!(*i, Interaction::Hovered | Interaction::Pressed));

    if !ui_blocks
        && !trade_modal.open
        && placement.selected_kind.is_none()
        && !context_menu.open
        && let Some(drop_cell) = hovered.0
        && let Some((owner_id, npc_cell, can_swim)) = drop_ctx
        && (owner_id == local_player.0 || dev_mode.0)
        && can_npc_move_to_cell(&tilemap, &occupancy, drop_cell, can_swim)
    {
        start_npc_drop_on_map(
            &mut commands,
            actor,
            dragged.stack,
            drop_cell,
            npc_cell,
            &grid,
        );
        return;
    }

    let insert_index = dragged.origin_index.min(inventory.stacks.len());
    inventory.stacks.insert(insert_index, dragged.stack);
}

pub fn sync_actor_inventory_drag_preview_position(
    drag: Res<ActorInventoryDragState>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut preview_q: Query<(&mut Node, &mut Visibility, &Children), With<ActorInventoryDragPreview>>,
    item_assets: Res<WorldItemAssets>,
    mut icon_q: Query<&mut ImageNode, With<ActorInventoryDragPreviewIcon>>,
    mut text_q: Query<&mut Text, With<ActorInventoryDragPreviewText>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let Ok((mut node, mut visibility, children)) = preview_q.single_mut() else {
        return;
    };

    let Some(dragged) = drag.dragged else {
        *visibility = Visibility::Hidden;
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        *visibility = Visibility::Hidden;
        return;
    };

    node.left = Val::Px(cursor.x + 12.0);
    node.top = Val::Px(cursor.y + 12.0);
    *visibility = Visibility::Inherited;

    for child in children.iter() {
        if let Ok(mut icon) = icon_q.get_mut(child) {
            *icon = item_kind_to_image_node(dragged.stack.kind, &item_assets);
        }
        if let Ok(mut text) = text_q.get_mut(child) {
            **text = format!("{} x{}", dragged.stack.kind.label(), dragged.stack.amount);
        }
    }
}

pub fn sync_actor_dialogue_button_visibility(
    selected: Res<SelectedActor>,
    npc_q: Query<(), With<Npc>>,
    mut q: Query<&mut Visibility, With<ActorDialogueButton>>,
) {
    let Ok(mut visibility) = q.single_mut() else {
        return;
    };
    *visibility = if selected.0.is_some_and(|entity| npc_q.get(entity).is_ok()) {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
}

pub fn sync_actor_focus_camera_button_visibility(
    selected: Res<SelectedActor>,
    npc_q: Query<(), With<Npc>>,
    mut q: Query<&mut Visibility, With<ActorFocusCameraButton>>,
) {
    let Ok(mut visibility) = q.single_mut() else {
        return;
    };
    *visibility = if selected.0.is_some_and(|entity| npc_q.get(entity).is_ok()) {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
}

pub fn handle_actor_focus_camera_button(
    selected: Res<SelectedActor>,
    windows: Query<&Window, With<PrimaryWindow>>,
    actor_transforms: Query<&Transform, Without<MapNavigateCamera>>,
    mut cameras: Query<
        (&mut Transform, &mut Projection, &mut MapNavigateCamera),
        With<MapNavigateCamera>,
    >,
    q: Query<&Interaction, (With<ActorFocusCameraButton>, Changed<Interaction>)>,
) {
    if !q
        .iter()
        .any(|interaction| *interaction == Interaction::Pressed)
    {
        return;
    }

    let Some(actor) = selected.0 else {
        return;
    };
    let Ok(actor_transform) = actor_transforms.get(actor) else {
        return;
    };
    let Ok(window) = windows.single() else {
        return;
    };
    let Ok((mut camera_transform, mut projection, mut nav)) = cameras.single_mut() else {
        return;
    };
    let Projection::Orthographic(ortho) = &mut *projection else {
        return;
    };

    let focus_position = actor_transform.translation.truncate();
    let focus_zoom = nav.target_scale.min(0.45);

    nav.target_position = Some(focus_position);
    nav.target_scale = focus_zoom;
    nav.zoom_velocity = 0.0;
    nav.zoom_anchor_viewport = Vec2::new(window.width() * 0.5, window.height() * 0.5);
    nav.zoom_anchor_world = Some(focus_position);

    if ortho.scale <= focus_zoom + 0.02 {
        camera_transform.translation.x = focus_position.x;
        camera_transform.translation.y = focus_position.y;
    }
}

pub fn sync_actor_panel_body_visibility(
    state: Res<ActorPanelState>,
    mut vis_q: ParamSet<(
        Query<(&mut Visibility, &mut Node), With<ActorOverviewRoot>>,
        Query<(&mut Visibility, &mut Node), With<ActorInventoryRoot>>,
        Query<(&mut Visibility, &mut Node), With<ActorRelationsRoot>>,
        Query<(&mut Visibility, &mut Node), With<ActorScheduleRoot>>,
    )>,
) {
    if let Ok((mut overview_vis, mut node)) = vis_q.p0().single_mut() {
        let active = matches!(state.tab, ActorPanelTab::Overview);
        *overview_vis = if active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        node.display = if active {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok((mut inventory_vis, mut node)) = vis_q.p1().single_mut() {
        let active = matches!(state.tab, ActorPanelTab::Inventory);
        *inventory_vis = if active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        node.display = if active {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok((mut relations_vis, mut node)) = vis_q.p2().single_mut() {
        let active = matches!(state.tab, ActorPanelTab::Relations);
        *relations_vis = if active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        node.display = if active {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok((mut schedule_vis, mut node)) = vis_q.p3().single_mut() {
        let active = matches!(state.tab, ActorPanelTab::Schedule);
        *schedule_vis = if active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        node.display = if active {
            Display::Flex
        } else {
            Display::None
        };
    }
}

pub fn update_actor_relations_text(
    selected: Res<SelectedActor>,
    mut state: ResMut<ActorPanelState>,
    dev_mode: Res<DeveloperMode>,
    names: Query<&Name>,
    relations_q: Query<&Relations>,
    owners_q: Query<(Entity, &PlayerId), With<Npc>>,
    class_q: Query<&RelationClass>,
    npc_q: Query<(), With<Npc>>,
    animal_q: Query<(), With<Animal>>,
    mut text_q: ParamSet<(
        Query<&mut Text, With<ActorRelationEmptyText>>,
        Query<(&ActorRelationRowText, &mut Text)>,
    )>,
) {
    let Some((entity, _, _)) = selected_actor_kind(selected.0, &npc_q, &animal_q) else {
        return;
    };

    for slot in &mut state.relation_targets {
        *slot = None;
    }

    let mut entries: Vec<(Entity, i16, RelationTier, String)> = Vec::new();
    if let Ok(relations) = relations_q.get(entity) {
        for (&target, &score) in &relations.explicit {
            if score == 0 {
                continue;
            }
            let target_class = class_q.get(target).copied().unwrap_or(RelationClass::Npc);
            let tier = RelationTier::from_score(relations.resolved_score(target, target_class));
            let target_name = names
                .get(target)
                .map(|name| name.as_str().to_string())
                .unwrap_or_else(|_| format!("Entity {:?}", target));
            entries.push((target, score, tier, target_name));
        }

        if let Ok((_, owner)) = owners_q.get(entity) {
            for (target, target_owner) in &owners_q {
                if target == entity || *target_owner != *owner {
                    continue;
                }
                if relations.score_to_entity(target).is_some() {
                    continue;
                }
                let tier = RelationTier::from_score(relations.npc_default);
                let target_name = names
                    .get(target)
                    .map(|name| name.as_str().to_string())
                    .unwrap_or_else(|_| format!("Entity {:?}", target));
                entries.push((target, relations.npc_default, tier, target_name));
            }
        }
    }
    entries.sort_by(|a, b| {
        b.1.abs()
            .cmp(&a.1.abs())
            .then_with(|| a.3.cmp(&b.3))
            .then_with(|| a.0.index().cmp(&b.0.index()))
    });
    entries.dedup_by(|a, b| a.0 == b.0);

    if let Ok(mut empty_text) = text_q.p0().single_mut() {
        **empty_text = if entries.is_empty() {
            if dev_mode.0 {
                "No non-zero relations yet.".to_string()
            } else {
                "No visible relations yet.".to_string()
            }
        } else {
            format!(
                "{} relation{}{}",
                entries.len(),
                if entries.len() == 1 { "" } else { "s" },
                if dev_mode.0 {
                    "  Click a row to edit."
                } else {
                    ""
                }
            )
        };
    }

    for (marker, mut text) in &mut text_q.p1() {
        let slot = marker.0;
        let Some((target, score, tier, target_name)) = entries.get(slot) else {
            **text = String::new();
            continue;
        };
        state.relation_targets[slot] = Some(*target);
        **text = format!(
            "{}: {} ({}){}",
            target_name,
            score,
            tier.label(),
            if dev_mode.0 { "  [edit]" } else { "" }
        );
    }
}

pub fn sync_actor_panel_tab_styles(
    state: Res<ActorPanelState>,
    ui: Res<UiAssets>,
    mut tab_button_q: Query<(
        &ActorPanelTabButton,
        &Interaction,
        &mut ImageNode,
        &mut BorderColor,
    ), Changed<Interaction>>,
) {
    if !state.is_changed() && tab_button_q.is_empty() {
        return;
    }
    for (button, interaction, mut img, mut border) in &mut tab_button_q {
        let active = button.0 == state.tab;
        let hovered = matches!(*interaction, Interaction::Hovered | Interaction::Pressed);
        apply_tab_button_tiny_swords(active, hovered, &mut img, &mut border, &ui);
    }
}

pub fn sync_actor_schedule_buttons(
    selected: Res<SelectedActor>,
    clock: Res<GameClock>,
    schedules: Query<&WorkSchedule, (With<Npc>, Changed<WorkSchedule>)>,
    npc_schedules: Query<&WorkSchedule, With<Npc>>,
    mut buttons: Query<(
        &ActorScheduleHourButton,
        &Children,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
    mut labels: Query<(&ActorScheduleHourLabel, &mut Text)>,
) {
    if !selected.is_changed() && !clock.is_changed() && schedules.is_empty() {
        return;
    }
    let active_schedule = selected.0.and_then(|entity| npc_schedules.get(entity).ok());
    let current_hour = clock.current_hour_slot();

    for (button, children, mut bg, mut border) in &mut buttons {
        let activity = active_schedule
            .map(|schedule| schedule.activity_at(button.0))
            .unwrap_or(ScheduleActivity::Work);
        apply_schedule_button_style(activity, button.0 == current_hour, &mut bg, &mut border);

        for child in children.iter() {
            if let Ok((label, mut text)) = labels.get_mut(child)
                && label.0 == button.0
            {
                **text = schedule_button_label(button.0, activity, button.0 == current_hour);
            }
        }
    }
}

pub fn handle_actor_schedule_buttons(
    selected: Res<SelectedActor>,
    mut schedules: Query<&mut WorkSchedule, With<Npc>>,
    q: Query<(&Interaction, &ActorScheduleHourButton), Changed<Interaction>>,
) {
    let Some(entity) = selected.0 else {
        return;
    };
    let Ok(mut schedule) = schedules.get_mut(entity) else {
        return;
    };

    for (interaction, button) in &q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        schedule.cycle_hour(button.0);
    }
}

pub fn sync_actor_relation_row_visibility(
    state: Res<ActorPanelState>,
    mut row_q: Query<(&ActorRelationRow, &mut Visibility)>,
) {
    for (row, mut vis) in &mut row_q {
        *vis = if state
            .relation_targets
            .get(row.0)
            .and_then(|target| *target)
            .is_some()
        {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

pub fn open_relation_edit_modal(
    dev_mode: Res<DeveloperMode>,
    selected: Res<SelectedActor>,
    state: Res<ActorPanelState>,
    relations_q: Query<&Relations>,
    mut modal: ResMut<ResourceEditModalState>,
    q: Query<(&Interaction, &ActorRelationRow), Changed<Interaction>>,
) {
    if !dev_mode.0 {
        return;
    }
    let Some(owner) = selected.0 else {
        return;
    };
    let Ok(relations) = relations_q.get(owner) else {
        return;
    };

    for (interaction, row) in &q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let Some(Some(target)) = state.relation_targets.get(row.0) else {
            continue;
        };
        let current = relations.score_to_entity(*target).unwrap_or(0);
        modal.open = true;
        modal.target = Some(ModalEditTarget::Relation {
            owner,
            target: *target,
        });
        modal.draft = current.to_string();
    }
}

/// Демо-инвентарь на экране UI-kit (вкладка Inventory), без сущности NPC.
pub fn sync_ui_kit_demo_inventory_slots(
    state: Res<ActorPanelState>,
    item_assets: Res<WorldItemAssets>,
    mut text_queries: ParamSet<(
        Query<(&ActorInventorySlotText, &mut Text)>,
        Query<&mut Text, With<ActorInventoryText>>,
    )>,
    mut icons: Query<(&ActorInventorySlotIcon, &mut ImageNode, &mut Visibility)>,
) {
    if state.tab != ActorPanelTab::Inventory {
        return;
    }
    if let Ok(mut header) = text_queries.p1().single_mut() {
        **header = "Equipped: Sword (demo)   Slots: 2/12".to_string();
    }
    use crate::inventory::{ItemKind, ItemStack};
    const SLOT_COUNT: usize = 12;
    let demos: [(usize, ItemStack); 2] = [
        (0, ItemStack::new(ItemKind::Sword, 1)),
        (1, ItemStack::new(ItemKind::Food, 12)),
    ];
    for slot_idx in 0..SLOT_COUNT {
        let stack = demos.iter().find(|(i, _)| *i == slot_idx).map(|(_, s)| *s);
        for (m, mut t) in text_queries.p0().iter_mut() {
            if m.0 != slot_idx {
                continue;
            }
            **t = stack
                .map(|s| format!("{}\nx{}", s.kind.label(), s.amount))
                .unwrap_or_else(|| "Empty".to_string());
        }
        for (m, mut img, mut vis) in &mut icons {
            if m.0 != slot_idx {
                continue;
            }
            if let Some(s) = stack {
                *img = item_kind_to_image_node(s.kind, &item_assets);
                *vis = Visibility::Inherited;
            } else {
                *vis = Visibility::Hidden;
            }
        }
    }
}
