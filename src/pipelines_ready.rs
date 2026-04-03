//! Готовность шейдерных пайплайнов в основном мире (идея из Bevy `loading_screen`).
//!
//! Пока `PipelineCache` ждёт компиляцию WGSL, `PipelinesReady` остаётся `false`.

use bevy::prelude::*;
use bevy::render::{
    render_resource::PipelineCache,
    ExtractSchedule, MainWorld, RenderApp,
};

#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct PipelinesReady(pub bool);

pub struct PipelinesReadyPlugin;

impl Plugin for PipelinesReadyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PipelinesReady>();
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            bevy::log::warn!("PipelinesReadyPlugin: RenderApp missing; pipeline readiness not tracked");
            return;
        };
        render_app.add_systems(ExtractSchedule, sync_pipelines_ready_to_main_world);
    }
}

fn sync_pipelines_ready_to_main_world(
    mut main_world: ResMut<MainWorld>,
    pipelines: Res<PipelineCache>,
) {
    let ready = pipelines.waiting_pipelines().count() == 0;
    if let Some(mut res) = main_world.get_resource_mut::<PipelinesReady>() {
        res.0 = ready;
    }
}
