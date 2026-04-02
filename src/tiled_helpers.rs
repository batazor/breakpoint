use bevy::prelude::*;
use bevy_ecs_tiled::prelude::*;

pub struct BreakpointTiledPlugin;

impl Plugin for BreakpointTiledPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(TiledPlugin::default());
    }
}
