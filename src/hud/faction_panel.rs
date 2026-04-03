use bevy::{prelude::*, window::PrimaryWindow};

use super::style::{
    apply_schedule_button_style, apply_tab_button_tiny_swords, schedule_button_label,
};
use super::*;
use crate::faction_ai::{DescriptionAiRuntime, description_cache_key_for_faction};
use crate::ui_assets::UiAssets;

pub fn update_faction_title(
    local_player: Res<LocalPlayerId>,
    factions: Query<(&PlayerId, &Faction, Option<&FactionPower>), With<Player>>,
    mut q: Query<&mut Text, With<FactionTitleText>>,
) {
    let Ok(mut text) = q.single_mut() else {
        return;
    };
    let title = factions
        .iter()
        .find(|(id, _, _)| id.0 == local_player.0)
        .map(|(_, faction, power)| {
            let name = abbreviate_label(&faction.name, 18);
            format!(
                "{} [{}] | Pwr {}",
                name,
                faction.kind.label(),
                power.map(|power| power.current).unwrap_or(0)
            )
        })
        .unwrap_or_else(|| "Faction".to_string());
    **text = title;
}

pub fn update_faction_start_profile(
    local_player: Res<LocalPlayerId>,
    match_setup: Option<Res<MatchSetup>>,
    mut q: Query<&mut Text, With<FactionStartProfileText>>,
) {
    let Ok(mut text) = q.single_mut() else {
        return;
    };
    let Some(match_setup) = match_setup else {
        **text = String::new();
        return;
    };
    let Some(summary) = match_setup
        .factions
        .iter()
        .find(|summary| summary.player_id.0 == local_player.0)
    else {
        **text = String::new();
        return;
    };

    let buildings = if summary.building_summary.is_empty() {
        "no buildings".to_string()
    } else {
        summary.building_summary.join(", ")
    };
    let units = if summary.unit_summary.is_empty() {
        "no units".to_string()
    } else {
        summary.unit_summary.join(", ")
    };
    **text = format!(
        "{} [{}]  Start: {buildings}  |  Units: {units}",
        summary.faction_name,
        summary.kind.label()
    );
}

pub fn update_faction_description(
    local_player: Res<LocalPlayerId>,
    descriptions: Res<DescriptionAiRuntime>,
    mut q: Query<(&mut Text, &mut TextColor), With<FactionDescriptionText>>,
) {
    let Ok((mut text, mut color)) = q.single_mut() else {
        return;
    };
    let key = description_cache_key_for_faction(PlayerId(local_player.0));
    if let Some(cached) = descriptions.cache.get(&key) {
        if !cached.text.is_empty() {
            **text = if cached.is_partial && descriptions.in_flight.contains(&key) {
                format!("{}...", cached.text)
            } else {
                cached.text.clone()
            };
            color.0 = if cached.is_partial && descriptions.in_flight.contains(&key) {
                HUD_TEXT_PARCHMENT_MUTED
            } else {
                HUD_TEXT_PARCHMENT_BODY
            };
            return;
        }
        if let Some(err) = &cached.error {
            **text = format!("Description unavailable: {err}");
            color.0 = Color::srgb(0.72, 0.24, 0.20);
            return;
        }
    }
    if descriptions.in_flight.contains(&key) {
        **text = "Generating faction description...".to_string();
        color.0 = HUD_TEXT_PARCHMENT_MUTED;
    } else {
        **text = "Faction description will appear here.".to_string();
        color.0 = HUD_TEXT_PARCHMENT_MUTED;
    }
}

fn abbreviate_label(label: &str, max_chars: usize) -> String {
    let char_count = label.chars().count();
    if char_count <= max_chars {
        return label.to_string();
    }

    let keep = max_chars.saturating_sub(1);
    let mut shortened = String::with_capacity(max_chars);
    for ch in label.chars().take(keep) {
        shortened.push(ch);
    }
    shortened.push('…');
    shortened
}

pub fn clamp_faction_panel_to_window(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut panel_q: Query<&mut Node, With<FactionPanelRoot>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let Ok(mut node) = panel_q.single_mut() else {
        return;
    };

    let usable_width = (window.width() - FACTION_PANEL_MARGIN * 2.0).max(240.0);
    let panel_width = FACTION_PANEL_WIDTH.min(usable_width);
    let bottom_margin = FACTION_PANEL_MARGIN;
    let max_height = (window.height() - FACTION_PANEL_TOP_OFFSET - bottom_margin).max(180.0);

    node.left = Val::Px(FACTION_PANEL_MARGIN);
    node.top = Val::Px(FACTION_PANEL_TOP_OFFSET);
    node.width = Val::Px(panel_width);
    node.max_width = Val::Px(usable_width);
    node.max_height = Val::Px(max_height);
    // Фиксированная высота области панели — иначе блок растягивается по контенту и скролл не обрезает карточки.
    node.height = Val::Px(max_height);
}

pub fn handle_faction_tab_buttons(
    mut state: ResMut<FactionPanelState>,
    q: Query<(&Interaction, &FactionTabButton), Changed<Interaction>>,
) {
    for (interaction, button) in &q {
        if *interaction == Interaction::Pressed {
            state.tab = button.0;
        }
    }
}

pub fn sync_faction_tab_styles(
    state: Res<FactionPanelState>,
    ui: Res<UiAssets>,
    mut q: Query<(
        &FactionTabButton,
        &Interaction,
        &mut ImageNode,
        &mut BorderColor,
    )>,
) {
    for (button, interaction, mut img, mut border) in &mut q {
        let active = button.0 == state.tab;
        let hovered = matches!(*interaction, Interaction::Hovered | Interaction::Pressed);
        apply_tab_button_tiny_swords(active, hovered, &mut img, &mut border, &ui);
    }
}

pub fn sync_faction_panel_visibility(
    state: Res<FactionPanelState>,
    mut vis_q: ParamSet<(
        Query<(&mut Visibility, &mut Node), With<FactionConstructionRoot>>,
        Query<(&mut Visibility, &mut Node), With<FactionMembersRoot>>,
        Query<(&mut Visibility, &mut Node), With<FactionDiplomacyRoot>>,
    )>,
) {
    if !state.is_changed() {
        return;
    }
    if let Ok((mut vis, mut node)) = vis_q.p0().single_mut() {
        let active = matches!(state.tab, FactionPanelTab::Construction);
        *vis = if active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        node.display = if active { Display::Flex } else { Display::None };
    }
    if let Ok((mut vis, mut node)) = vis_q.p1().single_mut() {
        let active = matches!(state.tab, FactionPanelTab::Members);
        *vis = if active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        node.display = if active { Display::Flex } else { Display::None };
    }
    if let Ok((mut vis, mut node)) = vis_q.p2().single_mut() {
        let active = matches!(state.tab, FactionPanelTab::Diplomacy);
        *vis = if active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        node.display = if active { Display::Flex } else { Display::None };
    }
}

pub fn update_faction_diplomacy_rows(
    local_player: Res<LocalPlayerId>,
    factions: Query<(&PlayerId, &Faction), With<Player>>,
    diplomacy_q: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    power_q: Query<(&PlayerId, &FactionPower), With<Player>>,
    mut text_q: ParamSet<(
        Query<&mut Text, With<FactionDiplomacyEmptyText>>,
        Query<(&FactionDiplomacyRowText, &mut Text)>,
    )>,
) {
    let own_diplomacy = diplomacy_q
        .iter()
        .find(|(id, _)| id.0 == local_player.0)
        .map(|(_, diplomacy)| diplomacy.clone());

    let mut entries = factions
        .iter()
        .filter(|(id, _)| id.0 != local_player.0)
        .map(|(id, faction)| {
            let base_score = own_diplomacy
                .as_ref()
                .and_then(|diplomacy| diplomacy.scores.get(id).copied())
                .unwrap_or(0);
            let effective_score = effective_ai_relation_score_between(
                PlayerId(local_player.0),
                *id,
                &diplomacy_q,
                &power_q,
            );
            let status =
                effective_ai_status_between(PlayerId(local_player.0), *id, &diplomacy_q, &power_q);
            (faction.name.clone(), base_score, effective_score, status)
        })
        .collect::<Vec<_>>();
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    if let Ok(mut empty_text) = text_q.p0().single_mut() {
        **empty_text = if entries.is_empty() {
            "No other factions.".to_string()
        } else {
            format!("Known factions: {}", entries.len())
        };
    }

    for (marker, mut text) in &mut text_q.p1() {
        let Some((name, base_score, effective_score, status)) = entries.get(marker.0) else {
            **text = String::new();
            continue;
        };
        **text = format!(
            "{name}  |  base {base_score:+}  |  ai {effective_score:+}  |  {}",
            status.label()
        );
    }
}

pub fn sync_faction_diplomacy_row_visibility(
    local_player: Res<LocalPlayerId>,
    factions: Query<&PlayerId, With<Player>>,
    mut q: Query<(&FactionDiplomacyRow, &mut Visibility, &mut BorderColor)>,
) {
    let other_count = factions.iter().filter(|id| id.0 != local_player.0).count();
    for (row, mut vis, mut border) in &mut q {
        *vis = if row.0 < other_count {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        *border = BorderColor::all(Color::NONE);
    }
}

pub fn handle_faction_construction_buttons(
    mut placement: ResMut<ConstructionPlacementState>,
    mut selected_actor: ResMut<SelectedActor>,
    mut selected_building: ResMut<crate::buildings::SelectedBuilding>,
    q: Query<(&Interaction, &FactionConstructionButton), Changed<Interaction>>,
) {
    for (interaction, button) in &q {
        if *interaction == Interaction::Pressed {
            if placement.selected_kind == Some(button.0) {
                placement.selected_kind = None;
            } else {
                placement.selected_kind = Some(button.0);
                selected_actor.0 = None;
                selected_building.0 = None;
            }
        }
    }
}

pub fn sync_faction_construction_button_styles(
    placement: Res<ConstructionPlacementState>,
    mut q: Query<
        (
            &FactionConstructionButton,
            &Interaction,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        With<Button>,
    >,
) {
    for (button, interaction, mut bg, mut border) in &mut q {
        let selected = placement.selected_kind == Some(button.0);
        let hovered = matches!(*interaction, Interaction::Hovered | Interaction::Pressed);
        *bg = if selected {
            BackgroundColor(Color::srgba(0.30, 0.23, 0.08, 0.96))
        } else if hovered {
            BackgroundColor(Color::srgba(0.22, 0.16, 0.10, 0.95))
        } else {
            BackgroundColor(Color::srgba(0.16, 0.12, 0.08, 0.92))
        };
        *border = if selected {
            BorderColor::all(Color::srgb(0.42, 0.40, 0.38))
        } else {
            BorderColor::all(Color::NONE)
        };
    }
}

pub fn sync_faction_construction_button_visibility(
    local_player: Res<LocalPlayerId>,
    players: Query<(&PlayerId, &Faction), With<Player>>,
    mut q: Query<(&FactionConstructionButton, &mut Visibility), With<Button>>,
) {
    let Some((_, faction)) = players.iter().find(|(id, _)| id.0 == local_player.0) else {
        return;
    };

    for (button, mut visibility) in &mut q {
        *visibility = if crate::buildings::can_faction_building(button.0, faction.kind) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

pub fn update_faction_members_rows(
    local_player: Res<LocalPlayerId>,
    mut state: ResMut<FactionPanelState>,
    npcs: Query<(Entity, &PlayerId, &Name, &NpcRole, &Sleep), With<Npc>>,
    mut text_q: ParamSet<(
        Query<&mut Text, With<FactionMembersEmptyText>>,
        Query<(&FactionMemberRowText, &mut Text)>,
    )>,
) {
    for slot in &mut state.member_targets {
        *slot = None;
    }

    let mut entries = npcs
        .iter()
        .filter(|(_, owner, _, _, _)| owner.0 == local_player.0)
        .map(|(entity, _, name, role, sleep)| {
            (
                entity,
                name.as_str().to_string(),
                role.label().to_string(),
                sleep.rest,
                sleep.sleeping,
            )
        })
        .collect::<Vec<_>>();
    entries.sort_by(|a, b| a.1.cmp(&b.1));

    if let Ok(mut empty_text) = text_q.p0().single_mut() {
        **empty_text = if entries.is_empty() {
            "No members in faction.".to_string()
        } else {
            format!("Members: {}", entries.len())
        };
    }

    for (marker, mut text) in &mut text_q.p1() {
        let slot = marker.0;
        let Some((entity, name, role, rest, sleeping)) = entries.get(slot) else {
            **text = String::new();
            continue;
        };
        state.member_targets[slot] = Some(*entity);
        **text = format!(
            "{}  |  {}  |  Rest {:.0}  |  {}",
            name,
            role,
            rest,
            if *sleeping { "Sleeping" } else { "Awake" }
        );
    }

    if let Some(selected) = state.selected_member
        && !entries.iter().any(|(entity, ..)| *entity == selected)
    {
        state.selected_member = entries.first().map(|(entity, ..)| *entity);
    } else if state.selected_member.is_none() {
        state.selected_member = entries.first().map(|(entity, ..)| *entity);
    }
}

pub fn sync_faction_member_row_visibility(
    state: Res<FactionPanelState>,
    mut q: Query<(
        &FactionMemberRow,
        &mut Visibility,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
) {
    for (row, mut vis, mut bg, mut border) in &mut q {
        let target = state.member_targets.get(row.0).and_then(|target| *target);
        *vis = if target.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let active = target.is_some_and(|entity| Some(entity) == state.selected_member);
        *bg = if active {
            BackgroundColor(Color::srgba(0.24, 0.18, 0.08, 0.96))
        } else {
            BackgroundColor(Color::srgba(0.13, 0.11, 0.09, 0.92))
        };
        *border = if active {
            BorderColor::all(Color::srgb(0.40, 0.38, 0.36))
        } else {
            BorderColor::all(Color::NONE)
        };
    }
}

pub fn handle_faction_member_buttons(
    mut state: ResMut<FactionPanelState>,
    mut selected_actor: ResMut<SelectedActor>,
    mut selected_building: ResMut<crate::buildings::SelectedBuilding>,
    mut selected_gold_mine: ResMut<crate::gold::SelectedGoldMine>,
    q: Query<(&Interaction, &FactionMemberRow), Changed<Interaction>>,
) {
    for (interaction, row) in &q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let target = state.member_targets.get(row.0).and_then(|target| *target);
        state.selected_member = target;
        selected_actor.0 = target;
        if target.is_some() {
            selected_building.0 = None;
            selected_gold_mine.0 = None;
        }
    }
}

pub fn update_faction_schedule_title(
    state: Res<FactionPanelState>,
    names: Query<&Name>,
    mut q: Query<&mut Text, With<FactionMemberScheduleTitle>>,
) {
    let Ok(mut text) = q.single_mut() else {
        return;
    };
    **text = state
        .selected_member
        .and_then(|entity| names.get(entity).ok().map(|name| name.as_str().to_string()))
        .map(|name| format!("Schedule: {name}"))
        .unwrap_or_else(|| "Select a member to edit schedule.".to_string());
}

pub fn sync_faction_schedule_buttons(
    state: Res<FactionPanelState>,
    clock: Res<GameClock>,
    schedules: Query<&WorkSchedule, With<Npc>>,
    mut buttons: Query<(
        &FactionScheduleHourButton,
        &Children,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
    mut labels: Query<(&FactionScheduleHourLabel, &mut Text)>,
) {
    let active_schedule = state
        .selected_member
        .and_then(|entity| schedules.get(entity).ok());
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

pub fn handle_faction_schedule_buttons(
    state: Res<FactionPanelState>,
    mut schedules: Query<&mut WorkSchedule, With<Npc>>,
    q: Query<(&Interaction, &FactionScheduleHourButton), Changed<Interaction>>,
) {
    let Some(entity) = state.selected_member else {
        return;
    };
    let Ok(mut schedule) = schedules.get_mut(entity) else {
        return;
    };

    for (interaction, button) in &q {
        if *interaction == Interaction::Pressed {
            schedule.cycle_hour(button.0);
        }
    }
}
