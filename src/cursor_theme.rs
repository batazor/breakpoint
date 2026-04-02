use bevy::{
    asset::LoadState,
    prelude::*,
    window::{CursorIcon, CustomCursor, CustomCursorImage, PrimaryWindow},
};
use sheep::MoverOccupancy;

use crate::{
    hud::{DeveloperMode, LocalPlayerId, SelectedActor},
    map::{HoveredCell, TileMap},
    navigation::can_npc_move_to_cell,
    npcs::{CanSwim, MapCell, Npc},
    resources::PlayerId,
};

#[derive(Resource, Clone)]
struct CursorTheme {
    default: (Handle<Image>, (u16, u16)),
    hover: (Handle<Image>, (u16, u16)),
    pressed: (Handle<Image>, (u16, u16)),
    move_order: (Handle<Image>, (u16, u16)),
}

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ActiveCursorState {
    #[default]
    Default,
    Hover,
    Pressed,
    MoveOrder,
}

pub struct CursorThemePlugin;

impl Plugin for CursorThemePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ActiveCursorState>()
            .add_systems(Startup, setup_cursor_theme)
            .add_systems(Update, sync_cursor_theme);
    }
}

fn setup_cursor_theme(mut commands: Commands, asset_server: Res<AssetServer>) {
    let theme = CursorTheme {
        default: (
            asset_server.load("cursors/kenney/pointer_a.png"),
            (10, 8),
        ),
        hover: (
            asset_server.load("cursors/kenney/hand_point.png"),
            (6, 4),
        ),
        pressed: (
            asset_server.load("cursors/kenney/hand_closed.png"),
            (8, 6),
        ),
        move_order: (
            asset_server.load("cursors/kenney/boot.png"),
            (12, 24),
        ),
    };

    commands.insert_resource(theme);
}

fn sync_cursor_theme(
    mut commands: Commands,
    window: Single<Entity, With<PrimaryWindow>>,
    theme: Res<CursorTheme>,
    asset_server: Res<AssetServer>,
    mut active_state: ResMut<ActiveCursorState>,
    button_q: Query<&Interaction, With<Button>>,
    hovered: Res<HoveredCell>,
    selected_actor: Res<SelectedActor>,
    local_player: Res<LocalPlayerId>,
    dev_mode: Res<DeveloperMode>,
    tilemap: Option<Res<TileMap>>,
    occupancy: Option<Res<MoverOccupancy>>,
    npcs: Query<(&PlayerId, &MapCell, Option<&CanSwim>), With<Npc>>,
) {
    let next_state = if button_q
        .iter()
        .any(|interaction| *interaction == Interaction::Pressed)
    {
        ActiveCursorState::Pressed
    } else if button_q
        .iter()
        .any(|interaction| *interaction == Interaction::Hovered)
    {
        ActiveCursorState::Hover
    } else if can_show_move_order_cursor(
        hovered.as_ref(),
        selected_actor.as_ref(),
        local_player.as_ref(),
        dev_mode.as_ref(),
        tilemap.as_deref(),
        occupancy.as_deref(),
        &npcs,
    ) {
        ActiveCursorState::MoveOrder
    } else {
        ActiveCursorState::Default
    };

    *active_state = next_state;
    let cursor = cursor_icon_for_state(&theme, &asset_server, next_state);
    commands.entity(*window).insert(cursor);
}

/// Пока PNG не загружен, не ставим CustomCursor — иначе bevy_winit пишет WARN каждый кадр.
fn cursor_icon_for_state(
    theme: &CursorTheme,
    asset_server: &AssetServer,
    state: ActiveCursorState,
) -> CursorIcon {
    let (handle, hotspot) = match state {
        ActiveCursorState::Default => &theme.default,
        ActiveCursorState::Hover => &theme.hover,
        ActiveCursorState::Pressed => &theme.pressed,
        ActiveCursorState::MoveOrder => &theme.move_order,
    };
    if matches!(
        asset_server.get_load_state(handle.id()),
        Some(LoadState::Loaded)
    ) {
        custom_cursor(handle.clone(), *hotspot)
    } else {
        CursorIcon::default()
    }
}

fn can_show_move_order_cursor(
    hovered: &HoveredCell,
    selected_actor: &SelectedActor,
    local_player: &LocalPlayerId,
    dev_mode: &DeveloperMode,
    tilemap: Option<&TileMap>,
    occupancy: Option<&MoverOccupancy>,
    npcs: &Query<(&PlayerId, &MapCell, Option<&CanSwim>), With<Npc>>,
) -> bool {
    let (Some(tilemap), Some(occupancy), Some(actor), Some(target_cell)) =
        (tilemap, occupancy, selected_actor.0, hovered.0)
    else {
        return false;
    };
    let Ok((owner, map_cell, can_swim)) = npcs.get(actor) else {
        return false;
    };
    if owner.0 != local_player.0 && !dev_mode.0 {
        return false;
    }
    if target_cell == map_cell.0 {
        return false;
    }
    can_npc_move_to_cell(tilemap, occupancy, target_cell, can_swim.is_some())
}

fn custom_cursor(handle: Handle<Image>, hotspot: (u16, u16)) -> CursorIcon {
    CursorIcon::Custom(CustomCursor::Image(CustomCursorImage {
        handle,
        texture_atlas: None,
        flip_x: false,
        flip_y: false,
        rect: None,
        hotspot,
    }))
}
