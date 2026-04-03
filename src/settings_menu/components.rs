use bevy::prelude::*;

use super::types::VolumeKind;

#[derive(Component)]
pub(crate) struct SettingsRoot;

#[derive(Component)]
pub(crate) struct SettingsCamera;

#[derive(Component)]
pub(crate) struct SettingsCat;

#[derive(Component)]
pub(crate) struct SettingsButtonLabel;

#[derive(Component)]
pub(crate) struct SettingsVolumeValue(pub(crate) VolumeKind);

#[derive(Component)]
pub(crate) struct AiModeDisplay;

#[derive(Component)]
pub(crate) struct SettingsButton;
