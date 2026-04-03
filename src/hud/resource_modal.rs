use bevy::prelude::*;
use game_types::Relations;

use super::*;
use crate::ui_assets::UiAssets;

pub fn open_resource_edit_modal(
    dev_mode: Res<DeveloperMode>,
    mouse: Res<ButtonInput<MouseButton>>,
    local: Res<LocalPlayerId>,
    stock: Query<(&PlayerId, &Stockpile)>,
    mut modal: ResMut<ResourceEditModalState>,
    q: Query<(&Interaction, &HudResourceButton), With<Button>>,
) {
    if !dev_mode.0 {
        return;
    }
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let Some((_, stockpile)) = stock.iter().find(|(id, _)| id.0 == local.0) else {
        return;
    };

    for (interaction, button) in &q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let current = match button.0 {
            HudResourceKind::Food => stockpile.food,
            HudResourceKind::Wood => stockpile.wood,
            HudResourceKind::Stone => stockpile.stone,
            HudResourceKind::Gold => stockpile.gold,
        };
        modal.open = true;
        modal.target = Some(ModalEditTarget::Resource(button.0));
        modal.draft = current.to_string();
    }
}

pub fn consume_dev_open_resource_edit(
    mut reader: MessageReader<DevOpenResourceEdit>,
    dev_mode: Res<DeveloperMode>,
    local: Res<LocalPlayerId>,
    stock: Query<(&PlayerId, &Stockpile)>,
    mut modal: ResMut<ResourceEditModalState>,
) {
    for DevOpenResourceEdit(kind) in reader.read() {
        if !dev_mode.0 {
            continue;
        }
        let Some((_, stockpile)) = stock.iter().find(|(id, _)| id.0 == local.0) else {
            continue;
        };
        let current = match kind {
            HudResourceKind::Food => stockpile.food,
            HudResourceKind::Wood => stockpile.wood,
            HudResourceKind::Stone => stockpile.stone,
            HudResourceKind::Gold => stockpile.gold,
        };
        modal.open = true;
        modal.target = Some(ModalEditTarget::Resource(kind));
        modal.draft = current.to_string();
    }
}

pub fn handle_game_speed_buttons(
    mut speed: ResMut<GameSpeedPreset>,
    q: Query<(&Interaction, &GameSpeedButton), Changed<Interaction>>,
) {
    for (interaction, button) in &q {
        if *interaction == Interaction::Pressed {
            *speed = button.0;
        }
    }
}

pub fn sync_game_speed_button_visuals(
    speed: Res<GameSpeedPreset>,
    ui: Res<UiAssets>,
    mut q: Query<(
        &GameSpeedButton,
        &Interaction,
        &mut ImageNode,
        &mut BorderColor,
    )>,
) {
    for (button, interaction, mut img, mut border) in &mut q {
        let active = button.0 == *speed;
        let hovered = matches!(*interaction, Interaction::Hovered | Interaction::Pressed);
        img.image = if active || hovered {
            ui.ui_button_blue.clone()
        } else {
            ui.ui_button_blue_pressed.clone()
        };
        *border = BorderColor::all(Color::NONE);
    }
}

pub fn edit_resource_modal_keyboard(
    dev_mode: Res<DeveloperMode>,
    keys: Res<ButtonInput<KeyCode>>,
    mut modal: ResMut<ResourceEditModalState>,
) {
    if !dev_mode.0 || !modal.open {
        return;
    }

    let digit_keys = [
        (KeyCode::Digit0, '0'),
        (KeyCode::Digit1, '1'),
        (KeyCode::Digit2, '2'),
        (KeyCode::Digit3, '3'),
        (KeyCode::Digit4, '4'),
        (KeyCode::Digit5, '5'),
        (KeyCode::Digit6, '6'),
        (KeyCode::Digit7, '7'),
        (KeyCode::Digit8, '8'),
        (KeyCode::Digit9, '9'),
        (KeyCode::Numpad0, '0'),
        (KeyCode::Numpad1, '1'),
        (KeyCode::Numpad2, '2'),
        (KeyCode::Numpad3, '3'),
        (KeyCode::Numpad4, '4'),
        (KeyCode::Numpad5, '5'),
        (KeyCode::Numpad6, '6'),
        (KeyCode::Numpad7, '7'),
        (KeyCode::Numpad8, '8'),
        (KeyCode::Numpad9, '9'),
    ];

    for (key, ch) in digit_keys {
        if keys.just_pressed(key) {
            if modal.draft == "0" {
                modal.draft.clear();
            } else if modal.draft == "-0" {
                modal.draft = "-".to_string();
            }
            modal.draft.push(ch);
        }
    }

    let allows_negative = matches!(modal.target, Some(ModalEditTarget::Relation { .. }));
    if allows_negative
        && (keys.just_pressed(KeyCode::Minus) || keys.just_pressed(KeyCode::NumpadSubtract))
    {
        if modal.draft.starts_with('-') {
            modal.draft.remove(0);
        } else {
            modal.draft.insert(0, '-');
        }
    }

    if keys.just_pressed(KeyCode::Backspace) {
        modal.draft.pop();
    }

    if modal.draft.is_empty() {
        modal.draft = "0".to_string();
    }

    if keys.just_pressed(KeyCode::Escape) {
        modal.open = false;
    }
}

pub fn sync_resource_edit_modal(
    modal: Res<ResourceEditModalState>,
    mut root_q: Query<&mut Visibility, With<ResourceEditModalRoot>>,
    mut text_q: ParamSet<(
        Query<&mut Text, With<ResourceEditModalTitle>>,
        Query<&mut Text, With<ResourceEditModalValue>>,
        Query<&mut Text, With<ResourceEditModalHelp>>,
    )>,
    names: Query<&Name>,
) {
    let Ok(mut root_vis) = root_q.single_mut() else {
        return;
    };
    *root_vis = if modal.open {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };

    if !modal.open {
        return;
    }
    if let Ok(mut title) = text_q.p0().single_mut() {
        **title = match modal.target {
            Some(ModalEditTarget::Resource(kind)) => format!("Set {}", kind.label()),
            Some(ModalEditTarget::Relation { target, .. }) => {
                let name = names
                    .get(target)
                    .map(|name| name.as_str().to_string())
                    .unwrap_or_else(|_| format!("Entity {:?}", target));
                format!("Set relation to {name}")
            }
            None => "Set Value".to_string(),
        };
    }
    if let Ok(mut value) = text_q.p1().single_mut() {
        **value = format!("Value: {}|", modal.draft);
    }
    if let Ok(mut help) = text_q.p2().single_mut() {
        **help = match modal.target {
            Some(ModalEditTarget::Relation { .. }) => {
                "Enter a value from -100 to 100. Minus toggles sign. Backspace deletes. Enter applies. Esc cancels."
                    .to_string()
            }
            _ => "Only digits 0-9. Backspace deletes. Enter applies. Esc cancels.".to_string(),
        };
    }
}

pub fn handle_resource_edit_modal_buttons(
    keys: Res<ButtonInput<KeyCode>>,
    local: Res<LocalPlayerId>,
    mut modal: ResMut<ResourceEditModalState>,
    mut stock_q: Query<(&PlayerId, &mut Stockpile)>,
    mut relations_q: Query<&mut Relations>,
    apply_q: Query<&Interaction, (Changed<Interaction>, With<ResourceEditApplyButton>)>,
    cancel_q: Query<&Interaction, (Changed<Interaction>, With<ResourceEditCancelButton>)>,
) {
    if !modal.open {
        return;
    }

    let cancel_pressed = cancel_q
        .iter()
        .any(|interaction| *interaction == Interaction::Pressed);
    if cancel_pressed {
        modal.open = false;
        return;
    }

    let apply_pressed = apply_q
        .iter()
        .any(|interaction| *interaction == Interaction::Pressed)
        || keys.just_pressed(KeyCode::Enter)
        || keys.just_pressed(KeyCode::NumpadEnter);
    if !apply_pressed {
        return;
    }

    let Some(target) = modal.target else {
        modal.open = false;
        return;
    };
    match target {
        ModalEditTarget::Resource(kind) => {
            let Ok(value) = modal.draft.parse::<u32>() else {
                return;
            };
            let Some((_, mut stockpile)) = stock_q.iter_mut().find(|(id, _)| id.0 == local.0)
            else {
                return;
            };
            match kind {
                HudResourceKind::Food => stockpile.food = value,
                HudResourceKind::Wood => stockpile.wood = value,
                HudResourceKind::Stone => stockpile.stone = value,
                HudResourceKind::Gold => stockpile.gold = value,
            }
        }
        ModalEditTarget::Relation { owner, target } => {
            let Ok(value) = modal.draft.parse::<i16>() else {
                return;
            };
            let Ok(mut relations) = relations_q.get_mut(owner) else {
                modal.open = false;
                return;
            };
            let value = value.clamp(Relations::MIN, Relations::MAX);
            if value == 0 {
                relations.remove(target);
            } else {
                relations.set(target, value);
            }
        }
    }
    modal.open = false;
}
