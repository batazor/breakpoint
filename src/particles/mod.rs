//! Mesh-частицы с additive WGSL (пыль при ударе стрелы о землю, огонь костра и др.).

mod components;
mod material;
mod systems;

use bevy::prelude::*;
use bevy::sprite_render::Material2dPlugin;

use crate::asset_loading::in_playing_state;

pub use material::ParticleMaterial;
pub use systems::{
    GroundDustBurstEvent, spawn_ground_dust_bursts, sync_campfire_fire_particle_roots,
    tick_campfire_particle_emitters, update_particles,
};

pub struct ParticlesPlugin;

impl Plugin for ParticlesPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<GroundDustBurstEvent>()
            .add_plugins(Material2dPlugin::<ParticleMaterial>::default())
            .add_systems(
                Update,
                (
                    sync_campfire_fire_particle_roots,
                    tick_campfire_particle_emitters,
                )
                    .chain()
                    .run_if(in_playing_state),
            );
    }
}
