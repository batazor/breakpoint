//! Панель демо-сценария «только квесты»: выбор квеста, выдача, переключатель дев-режима.

use bevy::prelude::*;
use bevy::ui::FocusPolicy;
use game_types::GameBalance;

use crate::dev_scenario_menu::{ActiveDevScenario, DevScenarioKind};
use crate::factions::Player;
use crate::hud::{GamePaused, HudPointerBlock};
use crate::hud::LocalPlayerId;
use crate::npcs::Npc;
use crate::resources::{PlayerId, Stockpile};
use crate::ui_assets::UiAssets;

use super::quest_builders;
use super::quest_helpers;
use super::quest_types::{QuestId, QuestJournal};

/// Корень панели (очистка при выходе из Playing).
#[derive(Component)]
pub struct QuestDemoPanelRoot;

#[derive(Component)]
pub(super) struct QuestDemoPrevButton;

#[derive(Component)]
pub(super) struct QuestDemoNextButton;

#[derive(Component)]
pub(super) struct QuestDemoIssueButton;

#[derive(Component)]
pub(super) struct QuestDemoDevToggleButton;

#[derive(Component)]
pub(super) struct QuestDemoSelectionLabel;

#[derive(Resource, Clone, Copy, Default)]
pub struct QuestDemoDevMode(pub bool);

#[derive(Resource, Clone, Copy)]
pub struct QuestDemoSelection(pub usize);

impl Default for QuestDemoSelection {
    fn default() -> Self {
        Self(0)
    }
}

pub const QUEST_DEMO_IDS: &[QuestId] = &[
    QuestId::BuildCampfire,
    QuestId::BuildTent,
    QuestId::BuildBed,
    QuestId::PetCat,
    QuestId::GatherDailyFood,
    QuestId::FirstUpgrade,
];

fn quest_demo_label(id: QuestId) -> &'static str {
    match id {
        QuestId::BuildCampfire => "Костёр",
        QuestId::BuildTent => "Палатка",
        QuestId::BuildBed => "Кровать",
        QuestId::PetCat => "Погладить кота",
        QuestId::GatherDailyFood => "Еда на день",
        QuestId::FirstUpgrade => "Первое улучшение",
    }
}

pub(super) fn run_if_quest_scenario(scenario: Res<ActiveDevScenario>) -> bool {
    scenario.0 == Some(DevScenarioKind::Quests)
}

pub(super) fn setup_quest_demo_panel(mut commands: Commands, ui: Res<UiAssets>) {
    commands.insert_resource(QuestDemoDevMode::default());
    commands.insert_resource(QuestDemoSelection::default());

    let start_id = QUEST_DEMO_IDS[0];
    commands
        .spawn((
            Name::new("QuestDemoPanel"),
            QuestDemoPanelRoot,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(12.0),
                bottom: Val::Px(12.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                padding: UiRect::all(Val::Px(12.0)),
                min_width: Val::Px(240.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.07, 0.09, 0.92)),
            BorderColor::all(Color::srgb(0.5, 0.42, 0.28)),
        ))
        .with_children(|col| {
            col.spawn((
                Text::new("Квесты (демо)"),
                TextFont {
                    font: ui.font_display.clone(),
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.9, 0.8)),
            ));
            col.spawn((
                Text::new("Выбор квеста (◀ ▶), затем «Выдать»."),
                TextFont {
                    font: ui.font.clone(),
                    font_size: 13.0,
                    ..default()
                },
                TextColor(Color::srgba(0.75, 0.72, 0.65, 1.0)),
            ));
            col.spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(6.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
            ))
            .with_children(|row| {
                row.spawn((
                    QuestDemoPrevButton,
                    Button,
                    Interaction::default(),
                    FocusPolicy::Pass,
                    Node {
                        min_width: Val::Px(40.0),
                        min_height: Val::Px(36.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.14, 0.16, 0.2, 0.95)),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("◀"),
                        TextFont {
                            font: ui.font.clone(),
                            font_size: 16.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.9, 0.86, 0.8)),
                    ));
                });
                row.spawn((
                    QuestDemoSelectionLabel,
                    Text::new(quest_demo_label(start_id)),
                    TextFont {
                        font: ui.font.clone(),
                        font_size: 15.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.92, 0.88, 0.78)),
                    Node {
                        flex_grow: 1.0,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        min_height: Val::Px(36.0),
                        ..default()
                    },
                ));
                row.spawn((
                    QuestDemoNextButton,
                    Button,
                    Interaction::default(),
                    FocusPolicy::Pass,
                    Node {
                        min_width: Val::Px(40.0),
                        min_height: Val::Px(36.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.14, 0.16, 0.2, 0.95)),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("▶"),
                        TextFont {
                            font: ui.font.clone(),
                            font_size: 16.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.9, 0.86, 0.8)),
                    ));
                });
            });
            col.spawn((
                QuestDemoIssueButton,
                Button,
                Interaction::default(),
                FocusPolicy::Pass,
                Node {
                    width: Val::Percent(100.0),
                    min_height: Val::Px(40.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.32, 0.26, 0.14, 0.98)),
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("Выдать квест"),
                    TextFont {
                        font: ui.font_display.clone(),
                        font_size: 16.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.98, 0.95, 0.88)),
                ));
            });
            col.spawn((
                QuestDemoDevToggleButton,
                Button,
                Interaction::default(),
                FocusPolicy::Pass,
                Node {
                    width: Val::Percent(100.0),
                    min_height: Val::Px(38.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.14, 0.18, 0.22, 0.95)),
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("Дев-режим: выкл"),
                    TextFont {
                        font: ui.font.clone(),
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.85, 0.82, 0.76)),
                ));
            });
        });
}

pub(super) fn cleanup_quest_demo_panel(mut commands: Commands, q: Query<Entity, With<QuestDemoPanelRoot>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}

fn selected_quest_id(sel: &QuestDemoSelection) -> QuestId {
    let i = sel.0 % QUEST_DEMO_IDS.len();
    QUEST_DEMO_IDS[i]
}

pub(super) fn quest_demo_cycle_selection(
    paused: Res<GamePaused>,
    hud_block: Res<HudPointerBlock>,
    mut selection: ResMut<QuestDemoSelection>,
    mut label_q: Query<&mut Text, With<QuestDemoSelectionLabel>>,
    prev_q: Query<&Interaction, (With<QuestDemoPrevButton>, Changed<Interaction>)>,
    next_q: Query<&Interaction, (With<QuestDemoNextButton>, Changed<Interaction>)>,
) {
    if paused.0 || hud_block.0 {
        return;
    }
    let prev_pressed = prev_q.iter().any(|i| *i == Interaction::Pressed);
    let next_pressed = next_q.iter().any(|i| *i == Interaction::Pressed);
    if !prev_pressed && !next_pressed {
        return;
    }
    if prev_pressed {
        selection.0 = selection
            .0
            .checked_sub(1)
            .unwrap_or(QUEST_DEMO_IDS.len() - 1);
    } else {
        selection.0 = (selection.0 + 1) % QUEST_DEMO_IDS.len();
    }
    if let Ok(mut t) = label_q.single_mut() {
        *t = Text::new(quest_demo_label(selected_quest_id(&selection)));
    }
}

pub(super) fn quest_demo_toggle_dev_mode(
    paused: Res<GamePaused>,
    hud_block: Res<HudPointerBlock>,
    mut dev: ResMut<QuestDemoDevMode>,
    mut text_q: Query<&mut Text, Without<Button>>,
    btn_q: Query<
        (&Interaction, &Children),
        (With<QuestDemoDevToggleButton>, Changed<Interaction>),
    >,
) {
    if paused.0 || hud_block.0 {
        return;
    }
    for (interaction, children) in &btn_q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        dev.0 = !dev.0;
        let label = if dev.0 {
            "Дев-режим: вкл"
        } else {
            "Дев-режим: выкл"
        };
        for child in children.iter() {
            if let Ok(mut text) = text_q.get_mut(child) {
                *text = Text::new(label);
                break;
            }
        }
    }
}

pub(super) fn quest_demo_issue_selected(
    paused: Res<GamePaused>,
    hud_block: Res<HudPointerBlock>,
    mut journal: ResMut<QuestJournal>,
    selection: Res<QuestDemoSelection>,
    local: Res<LocalPlayerId>,
    balance: Res<GameBalance>,
    players: Query<(&PlayerId, &Stockpile), With<Player>>,
    npcs: Query<&PlayerId, With<Npc>>,
    btn_q: Query<&Interaction, (With<QuestDemoIssueButton>, Changed<Interaction>)>,
) {
    if paused.0 || hud_block.0 {
        return;
    }
    let Ok(interaction) = btn_q.single() else {
        return;
    };
    if *interaction != Interaction::Pressed {
        return;
    }
    if !quest_helpers::has_open_quest_slot(&journal) {
        return;
    }
    let owner = PlayerId(local.0);
    let stockpile = players
        .iter()
        .find(|(id, _)| **id == owner)
        .map(|(_, s)| *s)
        .unwrap_or_default();
    let npc_count = npcs.iter().filter(|o| **o == owner).count();
    let id = selected_quest_id(&selection);
    journal.offered = Some(quest_builders::build_quest_by_id(
        id,
        owner,
        stockpile,
        npc_count,
        &balance,
    ));
}
