use bevy::prelude::*;
use bevy::ui::InteractionDisabled;
use bevy::window::PrimaryWindow;

use crate::hud::{FactionPanelState, FactionPanelTab, LocalPlayerId};
use crate::ui_assets::UiAssets;

use super::components::{
    StartMenuAction, StartMenuButton, StartMenuButtonLabel, StartMenuCat, StartMenuContinueHint,
    StartMenuState,
};
use super::constants::{
    MENU_TEXT_DISABLED, START_MENU_CAT_RIGHT_INSET, START_MENU_CAT_VERTICAL_OFFSET,
};

pub(crate) fn sync_start_menu_cat_layout(
    window: Query<&Window, With<PrimaryWindow>>,
    mut cat: Query<&mut Transform, With<StartMenuCat>>,
) {
    let Ok(window) = window.single() else {
        return;
    };
    let half_w = window.width() * 0.5;
    let x = half_w - START_MENU_CAT_RIGHT_INSET;
    let y = START_MENU_CAT_VERTICAL_OFFSET;
    for mut tf in &mut cat {
        tf.translation.x = x;
        tf.translation.y = y;
        tf.translation.z = 10.0;
    }
}

pub(crate) fn sync_start_menu_buttons(
    ui: Res<UiAssets>,
    menu: Res<StartMenuState>,
    mut commands: Commands,
    mut buttons: Query<
        (
            Entity,
            &StartMenuButton,
            &Interaction,
            &mut ImageNode,
            &Children,
        ),
        With<StartMenuButton>,
    >,
    mut labels: Query<(&mut Text, &mut TextColor), With<StartMenuButtonLabel>>,
) {
    let bright = ui.ui_button_blue.clone();
    let idle = ui.ui_button_blue_pressed.clone();

    for (entity, button, interaction, mut img, children) in &mut buttons {
        let disabled = button.action == StartMenuAction::Continue
            && (!menu.continue_available || menu.continue_loading);
        if disabled {
            commands.entity(entity).insert(InteractionDisabled);
        } else {
            commands.entity(entity).remove::<InteractionDisabled>();
        }

        img.image = if disabled {
            idle.clone()
        } else if matches!(
            *interaction,
            Interaction::Hovered | Interaction::Pressed
        ) {
            bright.clone()
        } else {
            idle.clone()
        };

        for child in children.iter() {
            if let Ok((mut text, mut color)) = labels.get_mut(child) {
                if disabled {
                    if **text != "Continue Locked" {
                        **text = "Continue Locked".to_string();
                    }
                    color.0 = MENU_TEXT_DISABLED;
                } else {
                    let label = match button.action {
                        StartMenuAction::NewGame => "New Game",
                        StartMenuAction::Continue => "Continue",
                        StartMenuAction::Settings => "Settings",
                        StartMenuAction::DevMode => "Dev mode",
                        StartMenuAction::Exit => "Exit",
                    };
                    if **text != label {
                        **text = label.to_string();
                    }
                    let c = if matches!(
                        *interaction,
                        Interaction::Hovered | Interaction::Pressed
                    ) {
                        Color::srgb(0.99, 0.95, 0.86)
                    } else {
                        Color::srgb(0.95, 0.92, 0.84)
                    };
                    if color.0 != c {
                        color.0 = c;
                    }
                }
            }
        }
    }
}

pub(crate) fn sync_continue_hint(
    menu: Res<StartMenuState>,
    mut hint_q: Query<(&mut Text, &mut Visibility), With<StartMenuContinueHint>>,
) {
    if !menu.is_changed() {
        return;
    }

    for (mut text, mut visibility) in &mut hint_q {
        **text = menu.hint.to_string();
        *visibility = if !menu.continue_available {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

pub fn apply_start_menu_game_context(
    menu: Res<StartMenuState>,
    mut local_player: ResMut<LocalPlayerId>,
    mut faction_panel: ResMut<FactionPanelState>,
) {
    local_player.0 = menu.selected_player.0;
    if menu.open_diplomacy_on_start {
        faction_panel.tab = FactionPanelTab::Diplomacy;
        faction_panel.selected_member = None;
    } else {
        faction_panel.tab = FactionPanelTab::Construction;
    }
}
