//! Полный сброс мира и игрового UI при выходе из [`AppState::Playing`]
//! (например «← Сценарии» из dev-текстур / боя).

use bevy::prelude::*;

use crate::buildings::{BuildingPanelRoot, SelectedBuilding};
use crate::combat::ProjectileVelocityCache;
use crate::farming::{CropPanelRoot, SelectedCrop};
use crate::game_ui::GameTopbarRoot;
use crate::gold::{GoldMinePanelRoot, SelectedGoldMine};
use crate::grid_highlight::GridHighlightHandles;
use crate::hud::combat_dev_spawn::CombatDevSpawnRoot;
use crate::hud::{
    ActorPanelRoot, ActorPanelState, FactionPanelRoot, FactionPanelState, GamePaused,
    GameTopbarState, HudResourcesRoot, NpcContextMenuRoot, NpcContextMenuState,
    ResourceEditModalState, SelectedActor, TradeModalRoot, TradeModalState,
};
use crate::map::{
    MapDerivedData, MapRootEntity, TileMap, WorldSeedCandidates,
};
use crate::map_camera::MapNavigateCamera;
use crate::match_setup::MatchSetup;
use crate::navigation::MainNavigationGrid;
use crate::resources::Player;
use crate::sheep_bridge::SheepTerrainRuntime;
use crate::trees::{TreeAssets, TreeCells};
use sheep::{
    MoverOccupancy, SheepMapParent, SheepSpawnPending, SheepTerrainRes, SheepTreeCanopyCells,
};

/// Удаляет карту, камеру, сетку навигации, корни HUD и игроков; сбрасывает ресурсы сессии.
pub fn cleanup_playing_session(
    mut commands: Commands,
    map_root: Option<Res<MapRootEntity>>,
    nav_q: Query<Entity, With<MainNavigationGrid>>,
    cameras: Query<Entity, With<MapNavigateCamera>>,
    ui_roots: Query<
        Entity,
        Or<(
            With<GameTopbarRoot>,
            With<HudResourcesRoot>,
            With<ActorPanelRoot>,
            With<NpcContextMenuRoot>,
            With<TradeModalRoot>,
            With<FactionPanelRoot>,
            With<CropPanelRoot>,
            With<GoldMinePanelRoot>,
            With<BuildingPanelRoot>,
            With<CombatDevSpawnRoot>,
        )>,
    >,
    players: Query<Entity, With<Player>>,
) {
    if let Some(root) = map_root.as_ref() {
        commands.entity(root.0).despawn();
    }
    commands.remove_resource::<MapRootEntity>();

    for e in &nav_q {
        commands.entity(e).despawn();
    }
    for e in &cameras {
        commands.entity(e).despawn();
    }
    for e in &ui_roots {
        commands.entity(e).despawn();
    }
    for e in &players {
        commands.entity(e).despawn();
    }

    commands.remove_resource::<TileMap>();
    commands.remove_resource::<MapDerivedData>();
    commands.remove_resource::<WorldSeedCandidates>();
    commands.remove_resource::<GridHighlightHandles>();
    commands.remove_resource::<MatchSetup>();
    commands.remove_resource::<TreeAssets>();
    commands.remove_resource::<TreeCells>();
    commands.remove_resource::<SheepTerrainRuntime>();
    commands.remove_resource::<SheepTerrainRes>();
    commands.remove_resource::<SheepMapParent>();
    commands.insert_resource(SheepSpawnPending::default());
    commands.insert_resource(MoverOccupancy::default());
    commands.insert_resource(SheepTreeCanopyCells::default());
    commands.insert_resource(ProjectileVelocityCache::default());

    commands.insert_resource(GamePaused(false));
    commands.insert_resource(GameTopbarState::default());
    commands.insert_resource(SelectedActor(None));
    commands.insert_resource(SelectedBuilding(None));
    commands.insert_resource(SelectedCrop(None));
    commands.insert_resource(SelectedGoldMine(None));
    commands.insert_resource(ResourceEditModalState::default());
    commands.insert_resource(TradeModalState::default());
    commands.insert_resource(NpcContextMenuState::default());
    commands.insert_resource(ActorPanelState::default());
    commands.insert_resource(FactionPanelState::default());
}
