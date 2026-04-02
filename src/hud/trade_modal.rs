use bevy::{prelude::*, window::PrimaryWindow};
use game_types::Relations;

use super::*;
use crate::{
    economy::{
        ActiveMarketConditions, MerchantTradeSpread, stack_player_purchase_total,
        stack_player_sale_total,
    },
    inventory::{Inventory, ItemStack},
    npcs::{MapCell, Npc},
    ui_assets::UiAssets,
};

const TRADE_OFFER_SLOTS: usize = 8;

struct TradeTerms {
    delta: i32,
    allowed: bool,
    relation_bonus: i16,
}

pub fn open_trade_modal_on_actor_click(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    hud_block: Res<HudPointerBlock>,
    placement: Res<ConstructionPlacementState>,
    hovered: Res<crate::map::HoveredCell>,
    selected_actor: Res<SelectedActor>,
    mut modal: ResMut<TradeModalState>,
    npcs: Query<(Entity, &MapCell, &PlayerId, &Inventory), With<Npc>>,
) {
    if !mouse_buttons.just_pressed(MouseButton::Left)
        || hud_block.0
        || placement.selected_kind.is_some()
        || modal.open
    {
        return;
    }

    let Some(left_actor) = selected_actor.0 else {
        return;
    };
    let Some(cell) = hovered.0 else {
        return;
    };

    let Some((right_actor, _, right_owner, right_inventory)) = npcs
        .iter()
        .find(|(entity, npc_cell, _, _)| *entity != left_actor && npc_cell.0 == cell)
    else {
        return;
    };
    let Ok((_, _, left_owner, left_inventory)) = npcs.get(left_actor) else {
        return;
    };

    let same_faction = *left_owner == *right_owner;
    *modal = TradeModalState {
        open: true,
        left_actor: Some(left_actor),
        right_actor: Some(right_actor),
        mode: if same_faction {
            TradeMode::Exchange
        } else {
            TradeMode::Trade
        },
        left_inventory_slots: inventory_to_slots(left_inventory),
        right_inventory_slots: inventory_to_slots(right_inventory),
        left_offer_slots: vec![None; TRADE_OFFER_SLOTS],
        right_offer_slots: vec![None; TRADE_OFFER_SLOTS],
        left_max_slots: left_inventory.max_slots,
        right_max_slots: right_inventory.max_slots,
        left_max_stack: left_inventory.max_stack,
        right_max_stack: right_inventory.max_stack,
        dragged: None,
        status_message: String::new(),
    };
}

pub fn sync_trade_modal(
    modal: Res<TradeModalState>,
    spread: Res<MerchantTradeSpread>,
    market: Res<ActiveMarketConditions>,
    names: Query<&Name>,
    mut root_q: Query<&mut Visibility, (With<TradeModalRoot>, Without<TradeDragPreview>)>,
    mut title_q: Query<
        &mut Text,
        (
            With<TradeModalTitle>,
            Without<TradeModalStatus>,
            Without<TradeSlotText>,
            Without<TradeDragPreviewText>,
        ),
    >,
    mut status_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<TradeModalStatus>,
            Without<TradeModalTitle>,
            Without<TradeSlotText>,
            Without<TradeDragPreviewText>,
        ),
    >,
    mut slot_q: Query<(
        &TradeSlotButton,
        &Interaction,
        &mut BackgroundColor,
        &Children,
    )>,
    mut slot_text_q: Query<
        &mut Text,
        (
            With<TradeSlotText>,
            Without<TradeModalTitle>,
            Without<TradeModalStatus>,
            Without<TradeDragPreviewText>,
        ),
    >,
    mut drag_preview_q: Query<
        (&mut Visibility, &Children),
        (With<TradeDragPreview>, Without<TradeModalRoot>),
    >,
    mut drag_preview_text_q: Query<
        &mut Text,
        (
            With<TradeDragPreviewText>,
            Without<TradeModalTitle>,
            Without<TradeModalStatus>,
            Without<TradeSlotText>,
        ),
    >,
) {
    let Ok(mut root_visibility) = root_q.single_mut() else {
        return;
    };
    *root_visibility = if modal.open {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };

    if !modal.open {
        return;
    }

    if let Ok(mut title) = title_q.single_mut() {
        let left = modal
            .left_actor
            .and_then(|entity| names.get(entity).ok())
            .map(|name| name.as_str().to_string())
            .unwrap_or_else(|| "NPC".to_string());
        let right = modal
            .right_actor
            .and_then(|entity| names.get(entity).ok())
            .map(|name| name.as_str().to_string())
            .unwrap_or_else(|| "NPC".to_string());
        **title = match modal.mode {
            TradeMode::Exchange => format!("Exchange: {left} <-> {right}"),
            TradeMode::Trade => format!("Trade: {left} <-> {right}"),
        };
    }

    let terms = evaluate_trade_terms(&modal);

    if let Ok((mut status, mut status_color)) = status_q.single_mut() {
        let left_value = slots_trade_value(&modal.left_offer_slots);
        let right_value = slots_trade_value(&modal.right_offer_slots);
        let left_buy = slots_purchase_total(&modal.left_offer_slots, &spread, &market);
        let right_buy = slots_purchase_total(&modal.right_offer_slots, &spread, &market);
        let left_sell = slots_sale_total(&modal.left_offer_slots, &spread, &market);
        let right_sell = slots_sale_total(&modal.right_offer_slots, &spread, &market);
        let shocks = if market.events.is_empty() {
            String::new()
        } else {
            format!(
                "Market shocks: {}\n",
                market
                    .events
                    .iter()
                    .map(|e| e.label)
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        let balance_text = match modal.mode {
            TradeMode::Exchange => format!(
                "{}Free exchange within one faction.",
                shocks
            ),
            TradeMode::Trade if terms.delta > 0 => format!(
                "{shocks}Deal balance: {:+} base  |  left {} vs right {}  |  merchant: buy {:.1}/{:.1}  sell {:.1}/{:.1}  |  relation +{}",
                terms.delta,
                left_value,
                right_value,
                left_buy,
                right_buy,
                left_sell,
                right_sell,
                terms.relation_bonus
            ),
            TradeMode::Trade => format!(
                "{shocks}Deal balance: {:+} base  |  left {} vs right {}  |  merchant buy {:.1}/{:.1}  sell {:.1}/{:.1}",
                terms.delta,
                left_value,
                right_value,
                left_buy,
                right_buy,
                left_sell,
                right_sell
            ),
        };
        status_color.0 = if !terms.allowed {
            Color::srgb(0.78, 0.23, 0.18)
        } else if terms.relation_bonus > 0 {
            Color::srgb(0.19, 0.52, 0.28)
        } else {
            HUD_TEXT_PARCHMENT_BODY
        };
        **status = if modal.status_message.is_empty() {
            balance_text
        } else {
            format!("{balance_text}\n{}", modal.status_message)
        };
    }

    for (button, interaction, mut background, children) in &mut slot_q {
        let stack = slot_stack(&modal, *button);
        let filled = stack.is_some();
        let hovered = matches!(*interaction, Interaction::Hovered | Interaction::Pressed);
        let dragging_source = modal.dragged.is_some_and(|dragged| {
            dragged.side == button.side
                && dragged.area == button.area
                && dragged.index == button.index
        });

        *background = if dragging_source {
            BackgroundColor(Color::srgba(0.44, 0.33, 0.10, 0.95))
        } else if hovered && filled {
            BackgroundColor(Color::srgba(0.27, 0.21, 0.11, 0.95))
        } else if filled {
            BackgroundColor(Color::srgba(0.17, 0.14, 0.10, 0.94))
        } else {
            BackgroundColor(Color::srgba(0.11, 0.10, 0.09, 0.92))
        };

        let label = stack
            .map(|stack| {
                format!(
                    "{}\nx{}  |  v{}  buy {:.1}  sell {:.1}",
                    stack.kind.label(),
                    stack.amount,
                    stack.trade_value(),
                    stack_player_purchase_total(stack, &spread, &market),
                    stack_player_sale_total(stack, &spread, &market)
                )
            })
            .unwrap_or_else(|| "Empty".to_string());
        for child in children.iter() {
            if let Ok(mut text) = slot_text_q.get_mut(child) {
                **text = label.clone();
            }
        }
    }

    if let Ok((mut preview_visibility, children)) = drag_preview_q.single_mut() {
        *preview_visibility = if modal.dragged.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if let Some(dragged) = modal.dragged {
            let label = format!(
                "{} x{}  |  v{}  buy {:.1}  sell {:.1}",
                dragged.stack.kind.label(),
                dragged.stack.amount,
                dragged.stack.trade_value(),
                stack_player_purchase_total(dragged.stack, &spread, &market),
                stack_player_sale_total(dragged.stack, &spread, &market)
            );
            for child in children.iter() {
                if let Ok(mut text) = drag_preview_text_q.get_mut(child) {
                    **text = label.clone();
                }
            }
        }
    }
}

pub fn sync_trade_modal_controls(
    modal: Res<TradeModalState>,
    ui: Res<UiAssets>,
    mut confirm_q: Query<
        (&Interaction, &mut ImageNode, &Children),
        (With<TradeConfirmButton>, With<Button>),
    >,
    mut confirm_text_q: Query<(&mut Text, &mut TextColor), With<TradeConfirmButtonText>>,
) {
    if !modal.open {
        return;
    }

    let terms = evaluate_trade_terms(&modal);
    let disabled = modal.dragged.is_some() || !terms.allowed;

    for (interaction, mut image, children) in &mut confirm_q {
        image.image = if disabled {
            ui.ui_button_blue_pressed.clone()
        } else if matches!(*interaction, Interaction::Hovered | Interaction::Pressed) {
            ui.ui_button_blue.clone()
        } else {
            ui.ui_button_blue_pressed.clone()
        };
        for child in children.iter() {
            if let Ok((mut text, mut color)) = confirm_text_q.get_mut(child) {
                **text = if disabled {
                    "Confirm Blocked".to_string()
                } else {
                    "Confirm".to_string()
                };
                color.0 = if disabled {
                    Color::srgb(0.63, 0.42, 0.38)
                } else {
                    HUD_TEXT_STONE_BUTTON
                };
            }
        }
    }
}

pub fn begin_trade_drag(
    mut modal_state: ResMut<TradeModalState>,
    buttons: Query<(&Interaction, &TradeSlotButton), (With<Button>, Changed<Interaction>)>,
) {
    if !modal_state.open || modal_state.dragged.is_some() {
        return;
    }

    for (interaction, button) in &buttons {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let Some(stack) = take_slot_stack(&mut modal_state, *button) else {
            continue;
        };
        modal_state.dragged = Some(TradeDraggedStack {
            side: button.side,
            area: button.area,
            index: button.index,
            stack,
        });
        modal_state.status_message.clear();
        break;
    }
}

pub fn release_trade_drag(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut modal: ResMut<TradeModalState>,
    buttons: Query<(&Interaction, &TradeSlotButton), With<Button>>,
) {
    if !modal.open || !mouse_buttons.just_released(MouseButton::Left) {
        return;
    }
    let Some(dragged) = modal.dragged.take() else {
        return;
    };

    let target = buttons
        .iter()
        .find(|(interaction, _)| {
            matches!(**interaction, Interaction::Hovered | Interaction::Pressed)
        })
        .map(|(_, button)| *button);

    if let Some(target) = target {
        place_or_swap_stack(&mut modal, target, dragged);
    } else {
        restore_dragged_stack(&mut modal, dragged);
    }
}

pub fn sync_trade_drag_preview_position(
    modal: Res<TradeModalState>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut preview_q: Query<&mut Node, With<TradeDragPreview>>,
) {
    if !modal.open || modal.dragged.is_none() {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    let Ok(mut node) = preview_q.single_mut() else {
        return;
    };
    node.left = Val::Px(cursor.x + 12.0);
    node.top = Val::Px(cursor.y + 12.0);
}

pub fn handle_trade_modal_buttons(
    mut modal: ResMut<TradeModalState>,
    mut inventories: Query<&mut Inventory, With<Npc>>,
    mut relations_q: Query<&mut Relations, With<Npc>>,
    confirm_q: Query<&Interaction, (Changed<Interaction>, With<TradeConfirmButton>)>,
    cancel_q: Query<&Interaction, (Changed<Interaction>, With<TradeCancelButton>)>,
) {
    if !modal.open {
        return;
    }

    if cancel_q
        .iter()
        .any(|interaction| *interaction == Interaction::Pressed)
    {
        *modal = TradeModalState::default();
        return;
    }

    if !confirm_q
        .iter()
        .any(|interaction| *interaction == Interaction::Pressed)
    {
        return;
    }

    if modal.dragged.is_some() {
        modal.status_message = "Drop the dragged stack before confirming.".to_string();
        return;
    }

    let terms = evaluate_trade_terms(&modal);
    if !terms.allowed {
        modal.status_message = if terms.delta < 0 {
            format!(
                "Deal is too favorable for us: {:+}. Add more value on our side.",
                terms.delta
            )
        } else {
            "Trade cannot be confirmed yet.".to_string()
        };
        return;
    }

    let (Some(left_actor), Some(right_actor)) = (modal.left_actor, modal.right_actor) else {
        *modal = TradeModalState::default();
        return;
    };
    let mut left_final = Inventory {
        stacks: collect_slots(&modal.left_inventory_slots),
        max_slots: modal.left_max_slots,
        max_stack: modal.left_max_stack,
    };
    let mut right_final = Inventory {
        stacks: collect_slots(&modal.right_inventory_slots),
        max_slots: modal.right_max_slots,
        max_stack: modal.right_max_stack,
    };

    if !move_offer_into_inventory(&mut left_final, &modal.right_offer_slots) {
        modal.status_message = "Left inventory has no room for incoming items.".to_string();
        return;
    }
    if !move_offer_into_inventory(&mut right_final, &modal.left_offer_slots) {
        modal.status_message = "Right inventory has no room for incoming items.".to_string();
        return;
    }

    if let Ok([mut left_live, mut right_live]) = inventories.get_many_mut([left_actor, right_actor])
    {
        *left_live = left_final;
        *right_live = right_final;
        if terms.relation_bonus > 0 {
            if let Ok([mut left_rel, mut right_rel]) =
                relations_q.get_many_mut([left_actor, right_actor])
            {
                let next_left = left_rel.add_score_to_entity(
                    right_actor,
                    terms.relation_bonus,
                    game_types::RelationClass::Npc,
                );
                let _next_right = right_rel.add_score_to_entity(
                    left_actor,
                    terms.relation_bonus,
                    game_types::RelationClass::Npc,
                );
                let _ = next_left;
            }
        }
        *modal = TradeModalState::default();
    } else {
        modal.status_message = "Could not finalize the exchange.".to_string();
    }
}

fn inventory_to_slots(inventory: &Inventory) -> Vec<Option<ItemStack>> {
    let mut slots = vec![None; inventory.max_slots];
    for (index, stack) in inventory
        .stacks
        .iter()
        .copied()
        .enumerate()
        .take(inventory.max_slots)
    {
        slots[index] = Some(stack);
    }
    slots
}

fn collect_slots(slots: &[Option<ItemStack>]) -> Vec<ItemStack> {
    slots.iter().flatten().copied().collect()
}

fn slots_trade_value(slots: &[Option<ItemStack>]) -> i32 {
    slots
        .iter()
        .flatten()
        .map(|stack| stack.trade_value())
        .sum()
}

fn slots_purchase_total(
    slots: &[Option<ItemStack>],
    spread: &MerchantTradeSpread,
    market: &ActiveMarketConditions,
) -> f32 {
    slots
        .iter()
        .flatten()
        .map(|stack| stack_player_purchase_total(*stack, spread, market))
        .sum()
}

fn slots_sale_total(
    slots: &[Option<ItemStack>],
    spread: &MerchantTradeSpread,
    market: &ActiveMarketConditions,
) -> f32 {
    slots
        .iter()
        .flatten()
        .map(|stack| stack_player_sale_total(*stack, spread, market))
        .sum()
}

fn slot_stack(modal: &TradeModalState, button: TradeSlotButton) -> Option<ItemStack> {
    slot_vec(modal, button.side, button.area)
        .and_then(|slots| slots.get(button.index))
        .copied()
        .flatten()
}

fn take_slot_stack(modal: &mut TradeModalState, button: TradeSlotButton) -> Option<ItemStack> {
    slot_vec_mut(modal, button.side, button.area)
        .and_then(|slots| slots.get_mut(button.index))
        .and_then(Option::take)
}

fn restore_dragged_stack(modal: &mut TradeModalState, dragged: TradeDraggedStack) {
    if let Some(slot) = slot_vec_mut(modal, dragged.side, dragged.area)
        .and_then(|slots| slots.get_mut(dragged.index))
    {
        *slot = Some(dragged.stack);
    }
}

fn place_or_swap_stack(
    modal: &mut TradeModalState,
    target: TradeSlotButton,
    dragged: TradeDraggedStack,
) {
    let Some(target_slot) =
        slot_vec_mut(modal, target.side, target.area).and_then(|slots| slots.get_mut(target.index))
    else {
        restore_dragged_stack(modal, dragged);
        return;
    };

    let displaced = target_slot.replace(dragged.stack);
    if let Some(displaced) = displaced {
        if let Some(origin_slot) = slot_vec_mut(modal, dragged.side, dragged.area)
            .and_then(|slots| slots.get_mut(dragged.index))
        {
            *origin_slot = Some(displaced);
        }
    }
}

fn move_offer_into_inventory(inventory: &mut Inventory, offer_slots: &[Option<ItemStack>]) -> bool {
    for stack in offer_slots.iter().flatten().copied() {
        let leftover = inventory.add_item(stack.kind, stack.amount);
        if leftover != 0 {
            return false;
        }
    }
    true
}

fn slot_vec(
    modal: &TradeModalState,
    side: TradePartySide,
    area: TradeSlotArea,
) -> Option<&Vec<Option<ItemStack>>> {
    match (side, area) {
        (TradePartySide::Left, TradeSlotArea::Inventory) => Some(&modal.left_inventory_slots),
        (TradePartySide::Left, TradeSlotArea::Offer) => Some(&modal.left_offer_slots),
        (TradePartySide::Right, TradeSlotArea::Inventory) => Some(&modal.right_inventory_slots),
        (TradePartySide::Right, TradeSlotArea::Offer) => Some(&modal.right_offer_slots),
    }
}

fn slot_vec_mut(
    modal: &mut TradeModalState,
    side: TradePartySide,
    area: TradeSlotArea,
) -> Option<&mut Vec<Option<ItemStack>>> {
    match (side, area) {
        (TradePartySide::Left, TradeSlotArea::Inventory) => Some(&mut modal.left_inventory_slots),
        (TradePartySide::Left, TradeSlotArea::Offer) => Some(&mut modal.left_offer_slots),
        (TradePartySide::Right, TradeSlotArea::Inventory) => Some(&mut modal.right_inventory_slots),
        (TradePartySide::Right, TradeSlotArea::Offer) => Some(&mut modal.right_offer_slots),
    }
}

fn evaluate_trade_terms(modal: &TradeModalState) -> TradeTerms {
    let delta =
        slots_trade_value(&modal.left_offer_slots) - slots_trade_value(&modal.right_offer_slots);
    match modal.mode {
        TradeMode::Exchange => TradeTerms {
            delta,
            allowed: true,
            relation_bonus: 0,
        },
        TradeMode::Trade if delta < 0 => TradeTerms {
            delta,
            allowed: false,
            relation_bonus: 0,
        },
        TradeMode::Trade => {
            let relation_bonus = if delta > 0 {
                ((delta / 4).clamp(1, 20)) as i16
            } else {
                0
            };
            TradeTerms {
                delta,
                allowed: true,
                relation_bonus,
            }
        }
    }
}
