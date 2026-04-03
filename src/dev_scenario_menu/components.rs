use bevy::prelude::*;

#[derive(Event, Clone, Copy)]
pub(crate) struct DevScenarioMenuClick(pub DevScenarioMenuAction);

#[derive(Clone, Copy)]
pub(crate) enum DevScenarioMenuAction {
    Back,
    Pick(super::types::DevScenarioKind),
    UiKit,
}

#[derive(Component)]
pub(crate) struct DevScenarioMenuRoot;

#[derive(Component)]
pub(crate) struct DevScenarioMenuCamera;

#[derive(Component)]
pub(crate) struct DevScenarioMenuCat;

#[derive(Component)]
pub(crate) struct DevScenarioTooltipHost;

#[derive(Component)]
pub(crate) struct DevScenarioTooltipPanel;
