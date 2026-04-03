use bevy::prelude::*;

use super::components::{StartMenuCamera, StartMenuCat, StartMenuRoot};

pub(crate) fn cleanup_start_menu(
    mut commands: Commands,
    roots: Query<Entity, With<StartMenuRoot>>,
    cameras: Query<Entity, With<StartMenuCamera>>,
    cats: Query<Entity, With<StartMenuCat>>,
) {
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    for entity in &cameras {
        commands.entity(entity).despawn();
    }
    for entity in &cats {
        commands.entity(entity).despawn();
    }
}
