use bevy::prelude::*;
use sheep::Sheep;

use crate::ducks::Duck;

#[derive(Component, Clone, Copy, Debug)]
pub struct Animal;

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AnimalKind {
    Duck,
    Sheep,
}

impl AnimalKind {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Duck => "Duck",
            Self::Sheep => "Sheep",
        }
    }
}

pub fn sync_animal_components(
    mut commands: Commands,
    ducks: Query<Entity, (Added<Duck>, Without<Animal>)>,
    sheep: Query<Entity, (Added<Sheep>, Without<Animal>)>,
) {
    for entity in &ducks {
        commands.entity(entity).insert((Animal, AnimalKind::Duck));
    }
    for entity in &sheep {
        commands.entity(entity).insert((Animal, AnimalKind::Sheep));
    }
}
