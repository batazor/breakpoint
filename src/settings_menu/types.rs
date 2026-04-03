use bevy::prelude::*;

#[derive(Message, Clone, Copy)]
pub struct SettingsMenuClick(pub(crate) SettingsUiAction);

#[derive(Clone, Copy)]
pub(crate) enum SettingsUiAction {
    Back,
    Nudge { kind: VolumeKind, delta_db: f32 },
    ToggleAiDescriptionMode,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum VolumeKind {
    MenuMusic,
    GameplayMusic,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AiDescriptionMode {
    Programmatic,
    Llm,
}

impl Default for AiDescriptionMode {
    fn default() -> Self {
        Self::Programmatic
    }
}

#[derive(Resource, Clone, Copy)]
pub struct AiSettings {
    pub description_mode: AiDescriptionMode,
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            description_mode: AiDescriptionMode::Programmatic,
        }
    }
}
