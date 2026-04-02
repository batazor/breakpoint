use bevy::prelude::*;
use sheep::Sheep;
use strum::EnumMessage;
use strum_macros::EnumMessage;

use crate::ducks::Duck;

#[derive(Component, Clone, Copy, Debug)]
pub struct Animal;

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, EnumMessage)]
pub enum AnimalKind {
    #[strum(message = "Duck")]
    Duck,
    #[strum(message = "Sheep")]
    Sheep,
    #[strum(message = "Cat")]
    Cat,
    #[strum(message = "Rat")]
    Rat,
    #[strum(message = "Mouse")]
    Mouse,
    #[strum(message = "Bird")]
    Bird,
}

impl AnimalKind {
    pub fn label(self) -> &'static str {
        self.get_message()
            .expect("AnimalKind message must be defined")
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
