use bevy::prelude::*;
use bevy::text::LineHeight;
use bevy::ui::Overflow;
use bevy_vello::prelude::{UiVelloLottie, VelloLottie};
use game_types::GameBalance;

use crate::{
    buildings::{Building, BuildingLevel},
    dev_scenario_menu::{ActiveDevScenario, DevScenarioKind},
    factions::Player,
    hud::QuestHudBlocksWorld,
    resources::{PlayerId, Stockpile},
    ui_assets::UiAssets,
};

use super::quest_demo::QuestDemoDevMode;
use super::quest_helpers;
use super::quest_types::*;

pub fn setup_quest_ui(mut commands: Commands, ui: Res<UiAssets>, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            Name::new("QuestHudRoot"),
            QuestHudRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(84.0),
                left: Val::Px(14.0),
                width: Val::Px(420.0),
                min_height: Val::Px(200.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(12.0),
                padding: UiRect::all(Val::Px(18.0)),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(QUEST_PANEL_BG),
            BorderColor::all(QUEST_PANEL_BORDER),
            Visibility::Inherited,
            ZIndex(30),
        ))
        .with_children(|root| {
            root.spawn((
                Name::new("QuestJournalHeader"),
                Text::new("Квесты"),
                TextFont {
                    font: ui.font_display.clone(),
                    font_size: 26.0,
                    ..default()
                },
                TextColor(Color::srgb(0.96, 0.91, 0.77)),
            ));
            root.spawn((
                QuestHudLottieSlot,
                Name::new("QuestHudLottie"),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(128.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    margin: UiRect::bottom(Val::Px(4.0)),
                    ..default()
                },
                Visibility::Hidden,
            ))
            .with_children(|slot| {
                slot.spawn((
                    QuestHudUiLottie,
                    Node {
                        width: Val::Px(220.0),
                        height: Val::Px(120.0),
                        ..default()
                    },
                    UiVelloLottie(asset_server.load("loading/loader_cat.json")),
                ));
            });
            root.spawn((
                Name::new("QuestJournalScroll"),
                Node {
                    width: Val::Percent(100.0),
                    max_height: Val::Px(220.0),
                    padding: UiRect::all(Val::Px(10.0)),
                    overflow: Overflow::scroll_y(),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.08, 0.07, 0.05, 0.55)),
                BorderColor::all(Color::srgba(0.5, 0.42, 0.28, 0.45)),
            ))
            .with_children(|scroll| {
                scroll.spawn((
                    QuestJournalListText,
                    Text::new(""),
                    TextFont {
                        font: ui.font.clone(),
                        font_size: 16.0,
                        ..default()
                    },
                    LineHeight::Px(22.0),
                    TextColor(Color::srgb(0.88, 0.85, 0.78)),
                ));
            });
            root.spawn((
                QuestActivePanel,
                Name::new("QuestActivePanel"),
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    ..default()
                },
                Visibility::Hidden,
            ))
            .with_children(|active| {
                active.spawn((
                    Text::new("Активные квесты"),
                    TextFont {
                        font: ui.font_display.clone(),
                        font_size: 18.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.92, 0.87, 0.72)),
                ));
                active.spawn((
                    QuestActiveRowsRoot,
                    Name::new("QuestActiveRows"),
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        ..default()
                    },
                ));
            });
            root.spawn((
                QuestOfferPanel,
                Name::new("QuestOfferPanel"),
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(10.0),
                    ..default()
                },
                Visibility::Hidden,
            ))
            .with_children(|offer| {
                offer.spawn((
                    QuestPanelTitle,
                    Text::new(""),
                    TextFont {
                        font: ui.font_display.clone(),
                        font_size: 28.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.96, 0.91, 0.77)),
                ));
                offer.spawn((
                    QuestPanelBody,
                    Text::new(""),
                    TextFont {
                        font: ui.font.clone(),
                        font_size: 18.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.85, 0.82, 0.74)),
                ));
                offer
                    .spawn((
                        QuestOfferProgressBlock,
                        Name::new("QuestOfferProgressBlock"),
                        Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(6.0),
                            ..default()
                        },
                        Visibility::Hidden,
                    ))
                    .with_children(|pb| {
                        pb.spawn((
                            QuestOfferProgressLine,
                            Text::new(""),
                            TextFont {
                                font: ui.font.clone(),
                                font_size: 15.0,
                                ..default()
                            },
                            TextColor(Color::srgb(0.78, 0.88, 0.72)),
                        ));
                        pb.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(12.0),
                                padding: UiRect::all(Val::Px(1.0)),
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(QUEST_PROGRESS_BAR_BG),
                            BorderColor::all(Color::srgba(0.35, 0.32, 0.26, 0.6)),
                        ))
                        .with_children(|track| {
                            track.spawn((
                                QuestOfferProgressBarFill,
                                Node {
                                    width: Val::Percent(0.0),
                                    height: Val::Percent(100.0),
                                    ..default()
                                },
                                BackgroundColor(QUEST_PROGRESS_BAR_FILL_DEFAULT),
                            ));
                        });
                    });
                offer.spawn((
                    QuestSuggestionText,
                    Text::new(""),
                    TextFont {
                        font: ui.font.clone(),
                        font_size: 15.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.85, 0.80, 0.68)),
                ));
                offer
                    .spawn((
                        QuestActionRow,
                        Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(10.0),
                            ..default()
                        },
                    ))
                    .with_children(|row| {
                        spawn_offer_action_button(
                            row,
                            &ui,
                            "Принять",
                            QuestButtonAction::Accept,
                            QUEST_BUTTON_IDLE,
                        );
                        spawn_offer_action_button(
                            row,
                            &ui,
                            "Отказаться",
                            QuestButtonAction::Decline,
                            QUEST_BUTTON_DECLINE_IDLE,
                        );
                    });
            });
            root.spawn((
                QuestDevButtonRow,
                Name::new("QuestDevButtonRow"),
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    ..default()
                },
                Visibility::Hidden,
            ));
        });
}

fn spawn_offer_action_button(
    parent: &mut ChildSpawnerCommands<'_>,
    ui: &UiAssets,
    label: &'static str,
    action: QuestButtonAction,
    color: Color,
) {
    parent
        .spawn((
            Name::new(format!("QuestOfferButton{label}")),
            Button,
            QuestActionButton(action),
            QuestOfferActionButton,
            Node {
                flex_grow: 1.0,
                min_height: Val::Px(50.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(16.0), Val::Px(12.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(color),
            BorderColor::all(Color::srgba(0.90, 0.82, 0.65, 0.50)),
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(label),
                TextFont {
                    font: ui.font_display.clone(),
                    font_size: 20.0,
                    ..default()
                },
                TextColor(Color::srgb(0.98, 0.95, 0.88)),
            ));
        });
}

fn spawn_action_button(
    parent: &mut ChildSpawnerCommands<'_>,
    ui: &UiAssets,
    label: impl Into<String>,
    action: QuestButtonAction,
    color: Color,
) {
    let label = label.into();
    let name_tag = label.clone();
    parent
        .spawn((
            Name::new(format!("QuestButton{name_tag}")),
            Button,
            QuestActionButton(action),
            Node {
                flex_grow: 1.0,
                min_height: Val::Px(50.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(16.0), Val::Px(12.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(color),
            BorderColor::all(Color::srgba(0.90, 0.82, 0.65, 0.50)),
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(label),
                TextFont {
                    font: ui.font_display.clone(),
                    font_size: 20.0,
                    ..default()
                },
                TextColor(Color::srgb(0.98, 0.95, 0.88)),
            ));
        });
}

/// Lottie в самой панели квестов (`UiVelloLottie`), а не на камере карты — иначе UI перекрывает анимацию.
pub fn sync_quest_hud_ui_lottie(
    journal: Res<QuestJournal>,
    asset_server: Res<AssetServer>,
    mut host: Query<&mut Visibility, With<QuestHudLottieSlot>>,
    mut lottie: Query<&mut UiVelloLottie, With<QuestHudUiLottie>>,
) {
    let desired_path = journal
        .offered
        .as_ref()
        .or_else(|| journal.active.first())
        .and_then(|quest| quest.decoration_lottie.as_deref());

    let Ok(mut host_vis) = host.single_mut() else {
        return;
    };
    let Ok(mut ui_lottie) = lottie.single_mut() else {
        return;
    };

    match desired_path {
        Some(path) => {
            *host_vis = Visibility::Inherited;
            let handle: Handle<VelloLottie> = asset_server.load(path.to_string());
            if ui_lottie.0.id() != handle.id() {
                ui_lottie.0 = handle;
            }
        }
        None => {
            *host_vis = Visibility::Hidden;
        }
    }
}

#[derive(Clone, Copy)]
enum QuestOfferButtonsVis {
    Offered,
    AllHidden,
}

fn apply_quest_offer_button_visibility(
    buttons: QuestOfferButtonsVis,
    offer_buttons: &mut Query<
        (&QuestActionButton, &mut Visibility),
        (With<Button>, With<QuestOfferActionButton>),
    >,
) {
    match buttons {
        QuestOfferButtonsVis::Offered => {
            for (_, mut vis) in offer_buttons.iter_mut() {
                *vis = Visibility::Inherited;
            }
        }
        QuestOfferButtonsVis::AllHidden => {
            for (_, mut vis) in offer_buttons.iter_mut() {
                *vis = Visibility::Hidden;
            }
        }
    }
}

/// Блокируем клики по миру только пока открыто окно предложения квеста.
pub fn sync_quest_hud_world_block(
    journal: Res<QuestJournal>,
    mut block: ResMut<QuestHudBlocksWorld>,
) {
    block.0 = journal.offered.is_some();
}

pub fn sync_quest_ui(
    journal: Res<QuestJournal>,
    balance: Res<GameBalance>,
    scenario: Res<ActiveDevScenario>,
    quest_dev: Res<QuestDemoDevMode>,
    players: Query<(&PlayerId, &Stockpile), With<Player>>,
    mut text_ps: ParamSet<(
        Query<&mut Text, With<QuestJournalListText>>,
        Query<
            &mut Text,
            (
                With<QuestPanelTitle>,
                Without<QuestPanelBody>,
                Without<QuestSuggestionText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<QuestPanelBody>,
                Without<QuestPanelTitle>,
                Without<QuestSuggestionText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<QuestSuggestionText>,
                Without<QuestPanelTitle>,
                Without<QuestPanelBody>,
            ),
        >,
    )>,
    mut vis_ps: ParamSet<(
        Query<&mut Visibility, With<QuestOfferPanel>>,
        Query<&mut Visibility, With<QuestDevButtonRow>>,
        Query<
            (&QuestActionButton, &mut Visibility),
            (With<Button>, With<QuestOfferActionButton>),
        >,
    )>,
) {
    let quests_demo = scenario.0 == Some(DevScenarioKind::Quests);
    let dev_complete_on = quests_demo && quest_dev.0;

    {
        let mut q = text_ps.p0();
        if let Ok(mut list) = q.single_mut() {
            *list = Text::new(quest_helpers::format_quest_journal_list(&journal));
        }
    }

    if text_ps.p1().single_mut().is_err()
        || text_ps.p2().single_mut().is_err()
        || text_ps.p3().single_mut().is_err()
    {
        return;
    }

    if let Some(quest) = journal.offered.as_ref() {
        {
            let mut q = vis_ps.p0();
            let Ok(mut offer_vis) = q.single_mut() else {
                return;
            };
            *offer_vis = Visibility::Inherited;
        }
        {
            let mut q = vis_ps.p1();
            let Ok(mut dev_row_vis) = q.single_mut() else {
                return;
            };
            *dev_row_vis = Visibility::Hidden;
        }
        {
            let mut q = vis_ps.p2();
            apply_quest_offer_button_visibility(QuestOfferButtonsVis::Offered, &mut q);
        }
        {
            let mut q = text_ps.p1();
            let Ok(mut title) = q.single_mut() else {
                return;
            };
            *title = Text::new(format!("Предложение: {}", quest.title));
        }
        {
            let mut q = text_ps.p2();
            let Ok(mut body) = q.single_mut() else {
                return;
            };
            *body = Text::new(format!(
                "{}\n\nНаграда: {}",
                quest.description,
                quest_helpers::reward_summary(quest.reward)
            ));
        }
        {
            let mut q = text_ps.p3();
            let Ok(mut suggestion) = q.single_mut() else {
                return;
            };
            *suggestion = Text::new(quest_helpers::quest_suggestion_text(quest, &players, &balance));
        }
        return;
    }

    {
        let mut q = vis_ps.p0();
        let Ok(mut offer_vis) = q.single_mut() else {
            return;
        };
        *offer_vis = Visibility::Hidden;
    }
    {
        let mut q = vis_ps.p2();
        apply_quest_offer_button_visibility(QuestOfferButtonsVis::AllHidden, &mut q);
    }
    {
        let mut q = text_ps.p1();
        if let Ok(mut title) = q.single_mut() {
            *title = Text::new("");
        }
    }
    {
        let mut q = text_ps.p2();
        if let Ok(mut body) = q.single_mut() {
            *body = Text::new("");
        }
    }
    {
        let mut q = text_ps.p3();
        if let Ok(mut suggestion) = q.single_mut() {
            *suggestion = Text::new("");
        }
    }

    if !journal.active.is_empty() {
        let mut q = vis_ps.p1();
        let Ok(mut dev_row_vis) = q.single_mut() else {
            return;
        };
        *dev_row_vis = if dev_complete_on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        return;
    }

    {
        let mut q = vis_ps.p1();
        if let Ok(mut dev_row_vis) = q.single_mut() {
            *dev_row_vis = Visibility::Hidden;
        }
    }
}

pub fn sync_quest_offer_progress(
    journal: Res<QuestJournal>,
    buildings: Query<(&PlayerId, &Building, &BuildingLevel)>,
    players: Query<(&PlayerId, &Stockpile), With<Player>>,
    cat: Res<CatPetStatus>,
    mut block_vis: Query<&mut Visibility, With<QuestOfferProgressBlock>>,
    mut line: Query<&mut Text, With<QuestOfferProgressLine>>,
    mut fill: Query<(&mut Node, &mut BackgroundColor), With<QuestOfferProgressBarFill>>,
) {
    let Ok(mut block_vis) = block_vis.single_mut() else {
        return;
    };
    let Ok(mut line) = line.single_mut() else {
        return;
    };
    let Ok((mut fill_node, mut fill_bg)) = fill.single_mut() else {
        return;
    };

    let Some(quest) = journal.offered.as_ref() else {
        *block_vis = Visibility::Hidden;
        return;
    };

    let pv = quest_helpers::quest_progress_for_entry(quest, &buildings, &players, &cat);
    *block_vis = Visibility::Inherited;
    *line = Text::new(pv.line_ru);
    fill_node.width = Val::Percent((pv.ratio * 100.0).clamp(0.0, 100.0));
    fill_bg.0 = pv.bar_color;
}

pub fn sync_quest_active_rows(
    mut commands: Commands,
    journal: Res<QuestJournal>,
    ui: Res<UiAssets>,
    mut panel_vis: Query<&mut Visibility, With<QuestActivePanel>>,
    rows_root: Query<(Entity, Option<&Children>), With<QuestActiveRowsRoot>>,
    mut last_ids: Local<Vec<QuestId>>,
) {
    let Ok(mut panel_vis) = panel_vis.single_mut() else {
        return;
    };
    let Ok((root_entity, children)) = rows_root.single() else {
        return;
    };

    *panel_vis = if journal.active.is_empty() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };

    let ids: Vec<QuestId> = journal.active.iter().map(|q| q.id).collect();
    if ids == *last_ids {
        return;
    }
    *last_ids = ids.clone();

    if let Some(ch) = children {
        for c in ch.iter() {
            commands.entity(c).despawn();
        }
    }

    for quest in journal.active.iter() {
        let qid = quest.id;
        let title = quest.title.clone();
        let font_d = ui.font_display.clone();
        let font = ui.font.clone();
        commands.entity(root_entity).with_children(|parent| {
            parent
                .spawn((
                    QuestActiveRowRoot,
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        padding: UiRect::all(Val::Px(8.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.1, 0.09, 0.07, 0.75)),
                    BorderColor::all(Color::srgba(0.45, 0.38, 0.24, 0.55)),
                ))
                .with_children(|row| {
                    row.spawn((
                        Text::new(title),
                        TextFont {
                            font: font_d,
                            font_size: 17.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.94, 0.9, 0.8)),
                    ));
                    row.spawn((
                        QuestActiveProgressText(qid),
                        Text::new(""),
                        TextFont {
                            font: font.clone(),
                            font_size: 14.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.78, 0.88, 0.72)),
                    ));
                    row.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(10.0),
                            padding: UiRect::all(Val::Px(1.0)),
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(QUEST_PROGRESS_BAR_BG),
                    ))
                    .with_children(|track| {
                        track.spawn((
                            QuestActiveProgressFillTag(qid),
                            Node {
                                width: Val::Percent(0.0),
                                height: Val::Percent(100.0),
                                ..default()
                            },
                            BackgroundColor(QUEST_PROGRESS_BAR_FILL_DEFAULT),
                        ));
                    });
                });
        });
    }
}

pub fn sync_quest_active_rows_progress(
    journal: Res<QuestJournal>,
    buildings: Query<(&PlayerId, &Building, &BuildingLevel)>,
    players: Query<(&PlayerId, &Stockpile), With<Player>>,
    cat: Res<CatPetStatus>,
    mut prog_text: Query<(&QuestActiveProgressText, &mut Text)>,
    mut prog_fill: Query<(&QuestActiveProgressFillTag, &mut Node, &mut BackgroundColor)>,
) {
    for (tag, mut text) in &mut prog_text {
        let qid = tag.0;
        let Some(quest) = journal.active.iter().find(|q| q.id == qid) else {
            continue;
        };
        let pv = quest_helpers::quest_progress_for_entry(quest, &buildings, &players, &cat);
        *text = Text::new(pv.line_ru);
    }
    for (tag, mut node, mut bg) in &mut prog_fill {
        let qid = tag.0;
        let Some(quest) = journal.active.iter().find(|q| q.id == qid) else {
            continue;
        };
        let pv = quest_helpers::quest_progress_for_entry(quest, &buildings, &players, &cat);
        node.width = Val::Percent((pv.ratio * 100.0).clamp(0.0, 100.0));
        bg.0 = pv.bar_color;
    }
}

pub fn sync_quest_dev_complete_buttons(
    mut commands: Commands,
    journal: Res<QuestJournal>,
    scenario: Res<ActiveDevScenario>,
    quest_dev: Res<QuestDemoDevMode>,
    ui: Res<UiAssets>,
    row_q: Query<(Entity, Option<&Children>), With<QuestDevButtonRow>>,
    mut last_ids: Local<Vec<QuestId>>,
) {
    let quests_demo = scenario.0 == Some(DevScenarioKind::Quests);
    let show = quests_demo && quest_dev.0 && !journal.active.is_empty();
    let Ok((row_entity, children)) = row_q.single() else {
        return;
    };

    let ids: Vec<QuestId> = journal.active.iter().map(|q| q.id).collect();

    if !show {
        if let Some(ch) = children {
            for c in ch.iter() {
                commands.entity(c).despawn();
            }
        }
        last_ids.clear();
        return;
    }

    if ids == *last_ids {
        return;
    }
    *last_ids = ids.clone();

    if let Some(ch) = children {
        for c in ch.iter() {
            commands.entity(c).despawn();
        }
    }

    for quest in journal.active.iter() {
        let id = quest.id;
        let title = quest.title.clone();
        commands.entity(row_entity).with_children(|parent| {
            spawn_action_button(
                parent,
                &ui,
                format!("✓ {title}"),
                QuestButtonAction::DevComplete(id),
                Color::srgba(0.18, 0.38, 0.22, 0.98),
            );
        });
    }
}

pub fn cleanup_quest_ui(
    mut commands: Commands,
    mut quest_world_block: ResMut<QuestHudBlocksWorld>,
    q: Query<Entity, With<QuestHudRoot>>,
) {
    quest_world_block.0 = false;
    for entity in &q {
        commands.entity(entity).despawn();
    }
}

