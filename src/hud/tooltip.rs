//! Встроенный простой тултип на основе Bevy UI.

use bevy::prelude::*;

/// Маркер компонента для тултипа. Добавьте текст в Value.
#[derive(Component, Clone, Debug)]
pub struct Tooltip {
    pub text: String,
}

impl Tooltip {
    /// Создать тултип с текстом, появляющимся под курсором при hover
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
        }
    }
}

/// Система для отображения/скрытия тултипов при hover
pub fn show_hide_tooltips(
    mut commands: Commands,
    interaction_q: Query<(Entity, &Interaction, &Tooltip), Changed<Interaction>>,
    mut visibility_q: Query<&mut Visibility, With<TooltipDisplay>>,
) {
    for (entity, interaction, tooltip_component) in interaction_q.iter() {
        match interaction {
            Interaction::Hovered => {
                // Найти или создать тултип для этого элемента
                if let Some(mut entity_mut) = commands.get_entity(entity) {
                    entity_mut.insert(TooltipActive);
                }
            }
            _ => {
                if let Some(mut entity_mut) = commands.get_entity(entity) {
                    entity_mut.remove::<TooltipActive>();
                }
            }
        }
    }
}

/// Маркер активного тултипа
#[derive(Component)]
pub struct TooltipActive;

/// Маркер визуального элемента тултипа
#[derive(Component)]
pub struct TooltipDisplay;
