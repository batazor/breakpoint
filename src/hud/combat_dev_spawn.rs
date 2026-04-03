//! Панель спавна юнитов в dev-сценарии Combat.

use bevy::{
    input::mouse::MouseButton,
    prelude::*,
    ui::FocusPolicy,
};

use crate::dev_scenario_menu::{ActiveDevScenario, DevScenarioKind};
use game_types::GameBalance;
use crate::hud::{GamePaused, HudPointerBlock, LocalPlayerId};
use crate::map::{MapGridDimensions, MapRootEntity, TileKind, TileMap};
use crate::match_setup::nearest_free_unit_cell;
use crate::npcs::{NpcAssets, NpcKind, spawn_npc};
use crate::resources::PlayerId;
use sheep::MoverOccupancy;
use strum::IntoEnumIterator;

#[derive(Component)]
pub struct CombatDevSpawnRoot;

#[derive(Component)]
pub struct CombatSpawnNpcButton(pub NpcKind);

#[derive(Resource, Default)]
pub struct CombatDevSpawnNextIndex(pub usize);

fn combat_label(kind: NpcKind) -> &'static str {
    match kind {
        NpcKind::Settler => "Settler",
        NpcKind::Archer => "Archer",
        NpcKind::Lancer => "Lancer",
        NpcKind::Monk => "Monk",
        NpcKind::Goblin => "Goblin",
        NpcKind::Warrior => "Warrior",
        NpcKind::Barrel => "Barrel",
        NpcKind::Tnt => "TNT",
        NpcKind::Torch => "Torch",
    }
}

pub fn setup_combat_dev_spawn_ui(
    mut commands: Commands,
    assets: Res<crate::ui_assets::UiAssets>,
) {
    commands.insert_resource(CombatDevSpawnNextIndex::default());
    commands
        .spawn((
            Name::new("CombatDevSpawn"),
            CombatDevSpawnRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(12.0),
                bottom: Val::Px(12.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                padding: UiRect::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.07, 0.09, 0.88)),
            BorderColor::all(Color::NONE),
        ))
        .with_children(|col| {
            col.spawn((
                Text::new("Combat spawn"),
                TextFont {
                    font: assets.font.clone(),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgb(0.92, 0.88, 0.78)),
            ));
            for kind in NpcKind::iter() {
                col.spawn((
                    CombatSpawnNpcButton(kind),
                    Button,
                    Interaction::default(),
                    FocusPolicy::Pass,
                    Node {
                        min_width: Val::Px(120.0),
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.14, 0.16, 0.2, 0.95)),
                    BorderColor::all(Color::NONE),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new(combat_label(kind)),
                        TextFont {
                            font: assets.font.clone(),
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.9, 0.86, 0.8)),
                    ));
                });
            }
        });
}

pub fn cleanup_combat_dev_spawn_ui(mut commands: Commands, q: Query<Entity, With<CombatDevSpawnRoot>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}

pub fn run_if_dev_combat(scenario: Res<ActiveDevScenario>) -> bool {
    matches!(
        scenario.0,
        Some(DevScenarioKind::Combat) | Some(DevScenarioKind::Fight)
    )
}

pub fn combat_dev_spawn_on_click(
    mouse: Res<ButtonInput<MouseButton>>,
    hud_block: Res<HudPointerBlock>,
    paused: Res<GamePaused>,
    scenario: Res<ActiveDevScenario>,
    local: Res<LocalPlayerId>,
    balance: Res<GameBalance>,
    npc_assets: Res<NpcAssets>,
    map_root: Res<MapRootEntity>,
    tilemap: Res<TileMap>,
    grid: Res<MapGridDimensions>,
    mut occupancy: ResMut<MoverOccupancy>,
    mut next_index: ResMut<CombatDevSpawnNextIndex>,
    mut commands: Commands,
    q: Query<(&Interaction, &CombatSpawnNpcButton), With<Button>>,
) {
    if !matches!(
        scenario.0,
        Some(DevScenarioKind::Combat) | Some(DevScenarioKind::Fight)
    ) || paused.0
        || hud_block.0
    {
        return;
    }
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let owner = PlayerId(local.0);
    let anchor = IVec2::new(4, 4);
    let blocked = std::collections::HashSet::new();

    for (interaction, btn) in &q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let Some(cell) = nearest_free_unit_cell(anchor, &tilemap, &mut occupancy, &blocked) else {
            continue;
        };
        if tilemap.get(cell) != Some(TileKind::Grass) {
            continue;
        }
        let idx = next_index.0;
        next_index.0 = next_index.0.saturating_add(1);
        let _ = spawn_npc(
            &mut commands,
            map_root.0,
            &balance,
            &npc_assets,
            btn.0,
            cell,
            idx,
            owner,
            &grid,
        );
    }
}
