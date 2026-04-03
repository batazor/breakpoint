//! Маркеры ECS, события и ресурсы игрового UI.

use bevy::prelude::*;

#[derive(Event, Default, Clone, Copy)]
pub struct RequestSaveGame;

#[derive(Resource, Default)]
pub struct SaveGameInProgress(pub bool);

#[derive(Component)]
pub struct GameTopbarRoot;

#[derive(Component)]
pub(crate) struct TopbarTimeText;

#[derive(Component)]
pub(crate) struct TopbarPauseButton;

#[derive(Component)]
pub(crate) struct TopbarFoodValue;

#[derive(Component)]
pub(crate) struct TopbarWoodValue;

#[derive(Component)]
pub(crate) struct TopbarStoneValue;

#[derive(Component)]
pub(crate) struct TopbarGoldValue;

#[derive(Component)]
pub(crate) struct SettingsPanel;

#[derive(Component)]
pub(crate) struct TopbarSaveGameButton;

#[derive(Component)]
pub(crate) struct TopbarDevScenarioExitButton;

#[derive(Component)]
pub(crate) struct PauseOverlayRoot;

#[derive(Component)]
pub(crate) struct TopbarResourceFlash {
    pub remaining: f32,
    pub base: Color,
}

#[derive(Default)]
pub(crate) struct TopbarResourcePrev {
    pub ready: bool,
    pub food: u32,
    pub wood: u32,
    pub stone: u32,
    pub gold: u32,
}
