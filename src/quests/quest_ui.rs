use bevy::prelude::*;
use bevy_vello::prelude::VelloLottie2d;
use game_types::GameBalance;

use crate::{
    buildings::{Building, BuildingLevel},
    factions::Player,
    resources::{PlayerId, Stockpile},
    ui_assets::UiAssets,
};

use super::quest_types::*;
use super::quest_helpers;

pub fn setup_quest_ui(mut commands: Commands, ui: Res<UiAssets>) {
    commands
        .spawn((
            Name::new("QuestHudRoot"),
            QuestHudRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(84.0),
                left: Val::Px(14.0),
                width: Val::Px(420.0),
                min_height: Val::Px(160.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(12.0),
                padding: UiRect::all(Val::Px(18.0)),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(QUEST_PANEL_BG),
            BorderColor::all(QUEST_PANEL_BORDER),
            Visibility::Hidden,
            ZIndex(30),
        ))
        .with_children(|parent| {
            parent.spawn((
                QuestPanelTitle,
                Text::new("Quest"),
                TextFont {
                    font: ui.font_display.clone(),
                    font_size: 32.0,
                    ..default()
                },
                TextColor(Color::srgb(0.96, 0.91, 0.77)),
            ));
            parent.spawn((
                QuestPanelBody,
                Text::new(""),
                TextFont {
                    font: ui.font.clone(),
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::srgb(0.85, 0.82, 0.74)),
            ));
            parent.spawn((
                QuestSuggestionText,
                Text::new(""),
                TextFont {
                    font: ui.font.clone(),
                    font_size: 15.0,
                    ..default()
                },
                TextColor(Color::srgb(0.85, 0.80, 0.68)),
            ));
            parent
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
                    spawn_action_button(
                        row,
                        &ui,
                        "Accept",
                        QuestButtonAction::Accept,
                        QUEST_BUTTON_IDLE,
                    );
                    spawn_action_button(
                        row,
                        &ui,
                        "Decline",
                        QuestButtonAction::Decline,
                        QUEST_BUTTON_DECLINE_IDLE,
                    );
                });
        });
}

fn spawn_action_button(
    parent: &mut ChildSpawnerCommands<'_>,
    ui: &UiAssets,
    label: &'static str,
    action: QuestButtonAction,
    color: Color,
) {
    parent
        .spawn((
            Name::new(format!("QuestButton{label}")),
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

pub fn sync_quest_decoration(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    journal: Res<QuestJournal>,
    camera_q: Query<Entity, (With<Camera2d>, With<crate::map_camera::MapNavigateCamera>)>,
    decoration_q: Query<(Entity, &ChildOf, &QuestDecorationPath), With<QuestDecoration>>,
) {
    let Ok(camera) = camera_q.single() else {
        return;
    };

    let desired_path = journal
        .offered
        .as_ref()
        .or_else(|| journal.active.first())
        .and_then(|quest| quest.decoration_lottie.as_deref());

    let existing = decoration_q
        .iter()
        .find(|(_, parent, _)| parent.parent() == camera);

    match (desired_path, existing) {
        (Some(path), Some((_, _, current_path))) if current_path.0 == path => {}
        (Some(path), Some((entity, _, _))) => {
            commands.entity(entity).despawn();
            spawn_quest_decoration(&mut commands, &asset_server, camera, path);
        }
        (Some(path), None) => {
            spawn_quest_decoration(&mut commands, &asset_server, camera, path);
        }
        (None, Some((entity, _, _))) => {
            commands.entity(entity).despawn();
        }
        (None, None) => {}
    }
}

fn spawn_quest_decoration(
    commands: &mut Commands,
    asset_server: &AssetServer,
    camera: Entity,
    path: &str,
) {
    commands.entity(camera).with_children(|parent| {
        parent.spawn((
            Name::new("QuestDecoration"),
            QuestDecoration,
            QuestDecorationPath(path.to_string()),
            VelloLottie2d(asset_server.load(path.to_string())),
            Transform::from_translation(QUEST_DECORATION_TRANSLATION)
                .with_scale(Vec3::splat(QUEST_DECORATION_DEFAULT_SCALE)),
        ));
    });
}

pub fn sync_quest_ui(
    journal: Res<QuestJournal>,
    balance: Res<GameBalance>,
    buildings: Query<(&PlayerId, &Building, &BuildingLevel)>,
    players: Query<(&PlayerId, &Stockpile), With<Player>>,
    mut root_q: Query<&mut Visibility, (With<QuestHudRoot>, Without<QuestActionRow>)>,
    mut title_q: Query<
        &mut Text,
        (
            With<QuestPanelTitle>,
            Without<QuestPanelBody>,
            Without<QuestSuggestionText>,
        ),
    >,
    mut body_q: Query<
        &mut Text,
        (
            With<QuestPanelBody>,
            Without<QuestPanelTitle>,
            Without<QuestSuggestionText>,
        ),
    >,
    mut suggestion_q: Query<
        &mut Text,
        (
            With<QuestSuggestionText>,
            Without<QuestPanelTitle>,
            Without<QuestPanelBody>,
        ),
    >,
    mut action_row_q: Query<&mut Visibility, (With<QuestActionRow>, Without<QuestHudRoot>)>,
) {
    let Ok(mut root_vis) = root_q.single_mut() else {
        return;
    };
    let Ok(mut title) = title_q.single_mut() else {
        return;
    };
    let Ok(mut body) = body_q.single_mut() else {
        return;
    };
    let Ok(mut suggestion) = suggestion_q.single_mut() else {
        return;
    };
    let Ok(mut action_row_vis) = action_row_q.single_mut() else {
        return;
    };

    if let Some(quest) = journal.offered.as_ref() {
        *root_vis = Visibility::Inherited;
        *action_row_vis = Visibility::Inherited;
        *title = Text::new(format!("Quest Offer: {}", quest.title));
        *body = Text::new(format!(
            "{}\n\nReward: {}",
            quest.description,
            quest_helpers::reward_summary(quest.reward)
        ));
        *suggestion = Text::new(quest_helpers::quest_suggestion_text(quest, &players, &balance));
        return;
    }

    if let Some(quest) = journal.active.first() {
        *root_vis = Visibility::Inherited;
        *action_row_vis = Visibility::Hidden;
        *title = Text::new(format!("Active Quest: {}", quest.title));
        *body = Text::new(quest_helpers::active_quest_text(quest, &buildings, &players));
        *suggestion = Text::new(quest_helpers::quest_suggestion_text(quest, &players, &balance));
        return;
    }

    if let Some(quest) = journal.completed.last() {
        *root_vis = Visibility::Inherited;
        *action_row_vis = Visibility::Hidden;
        *title = Text::new(format!("Quest Complete: {}", quest.title));
        *body = Text::new("Reward delivered to your stockpile.");
        *suggestion = Text::new("");
        return;
    }

    *root_vis = Visibility::Hidden;
    *action_row_vis = Visibility::Hidden;
    *title = Text::new("Quest");
    *body = Text::new("");
    *suggestion = Text::new("");
}

pub fn cleanup_quest_ui(mut commands: Commands, q: Query<Entity, With<QuestHudRoot>>) {
    for entity in &q {
        commands.entity(entity).despawn();
    }
}

pub fn cleanup_quest_decoration(mut commands: Commands, q: Query<Entity, With<QuestDecoration>>) {
    for entity in &q {
        commands.entity(entity).despawn();
    }
}
