//! Внутренние маркеры ECS.

use bevy::prelude::*;

use crate::factions::PlayerId;

#[derive(Component)]
pub(crate) struct StartMenuRoot;

#[derive(Component)]
pub(crate) struct StartMenuCamera;

#[derive(Component)]
pub(crate) struct StartMenuCat;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StartMenuAction {
    NewGame,
    Continue,
    Settings,
    DevMode,
    Exit,
}

#[derive(Component)]
pub(crate) struct StartMenuButton {
    pub action: StartMenuAction,
}

#[derive(Component)]
pub(crate) struct StartMenuButtonLabel;

#[derive(Component)]
pub(crate) struct StartMenuContinueHint;

#[derive(Event, Clone, Copy)]
pub(crate) struct StartMenuClick(pub StartMenuAction);

#[derive(Resource)]
pub struct StartMenuState {
    pub continue_available: bool,
    pub(crate) hint: &'static str,
    pub continue_loading: bool,
    pub selected_player: PlayerId,
    pub open_diplomacy_on_start: bool,
    pub faction_name_overrides: [String; 3],
}

impl Default for StartMenuState {
    fn default() -> Self {
        Self {
            continue_available: false,
            hint: "Нет сохранения — в игре F5, затем Continue.",
            continue_loading: false,
            selected_player: PlayerId(0),
            open_diplomacy_on_start: false,
            faction_name_overrides: std::array::from_fn(|_| String::new()),
        }
    }
}
