use bevy::prelude::*;
use bevy_vello::prelude::VelloLottie2d;
use game_types::GameBalance;
use serde::{Deserialize, Serialize};

use crate::{
    asset_loading::AppState,
    buildings::{building_definition, Building, BuildingKind, BuildingLevel},
    factions::Player,
    hud::{LocalPlayerId, HUD_TEXT_PARCHMENT_BODY, HUD_TEXT_PARCHMENT_TITLE},
    npcs::Npc,
    resources::{PlayerId, Stockpile},
    ui_assets::UiAssets,
};

const QUEST_PANEL_BG: Color = Color::srgba(0.11, 0.09, 0.07, 0.94);
const QUEST_PANEL_BORDER: Color = Color::srgb(0.56, 0.44, 0.24);
const QUEST_BUTTON_IDLE: Color = Color::srgba(0.31, 0.22, 0.10, 0.98);
const QUEST_BUTTON_HOVER: Color = Color::srgba(0.44, 0.31, 0.14, 0.98);
const QUEST_BUTTON_DECLINE_IDLE: Color = Color::srgba(0.18, 0.16, 0.15, 0.98);
const QUEST_BUTTON_DECLINE_HOVER: Color = Color::srgba(0.26, 0.22, 0.20, 0.98);
const QUEST_DECORATION_DEFAULT_SCALE: f32 = 0.72;
const QUEST_DECORATION_TRANSLATION: Vec3 = Vec3::new(-270.0, 110.0, 25.0);

pub struct QuestPlugin;

impl Plugin for QuestPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<QuestJournal>()
            .add_message::<QuestOfferRequested>()
            .add_systems(OnEnter(AppState::Playing), setup_quest_ui)
            .add_systems(
                Update,
                (
                    complete_active_quests,
                    offer_starting_quests,
                    handle_quest_offer_requests,
                    handle_quest_action_buttons,
                    update_quest_button_visuals,
                )
                    .chain()
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(
                PostUpdate,
                (sync_quest_ui, sync_quest_decoration).run_if(in_state(AppState::Playing)),
            )
            .add_systems(
                OnExit(AppState::Playing),
                (
                    cleanup_quest_ui,
                    cleanup_quest_decoration,
                    reset_quest_journal,
                ),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestId {
    BuildCampfire,
    BuildTent,
    GatherDailyFood,
    FirstUpgrade,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestResourceKind {
    Food,
    Wood,
    Stone,
    Gold,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum QuestObjective {
    BuildingOwned {
        owner: u32,
        kind: BuildingKind,
    },
    StockpileAtLeast {
        owner: u32,
        kind: QuestResourceKind,
        target: u32,
    },
    BuildingLevelReached {
        owner: u32,
        target_level: u8,
    },
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct QuestReward {
    pub stockpile: Stockpile,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct QuestEntry {
    pub id: QuestId,
    pub title: String,
    pub description: String,
    pub objective: QuestObjective,
    pub reward: QuestReward,
    #[serde(default)]
    pub decoration_lottie: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CompletedQuest {
    pub id: QuestId,
    pub title: String,
}

#[derive(Resource, Clone, Debug, Default, Serialize, Deserialize)]
pub struct QuestJournal {
    pub offered: Option<QuestEntry>,
    pub active: Vec<QuestEntry>,
    pub completed: Vec<CompletedQuest>,
    pub declined: Vec<QuestId>,
}

impl QuestJournal {
    fn has_seen(&self, id: QuestId) -> bool {
        self.offered.as_ref().is_some_and(|quest| quest.id == id)
            || self.active.iter().any(|quest| quest.id == id)
            || self.completed.iter().any(|quest| quest.id == id)
            || self.declined.contains(&id)
    }
}

#[derive(Component)]
struct QuestHudRoot;

#[derive(Component)]
struct QuestPanelTitle;

#[derive(Component)]
struct QuestPanelBody;

#[derive(Component)]
struct QuestActionRow;

#[derive(Component)]
struct QuestSuggestionText;

#[derive(Component)]
struct QuestActionButton(QuestButtonAction);

#[derive(Component)]
struct QuestDecoration;

#[derive(Component, Clone, PartialEq, Eq)]
struct QuestDecorationPath(String);

#[derive(Message, Clone, Copy, Debug)]
pub struct QuestOfferRequested {
    pub owner: PlayerId,
    pub quest_id: QuestId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum QuestButtonAction {
    Accept,
    Decline,
}

fn intro_upgrade_quest(owner: PlayerId) -> QuestEntry {
    QuestEntry {
        id: QuestId::FirstUpgrade,
        title: "Raise The First Stronghold".to_string(),
        description: "Upgrade any of your buildings to level 2. This locks in the first step from a camp into a real settlement.".to_string(),
        objective: QuestObjective::BuildingLevelReached {
            owner: owner.0,
            target_level: 2,
        },
        reward: QuestReward {
            stockpile: Stockpile {
                food: 0,
                wood: 60,
                stone: 40,
                gold: 12,
            },
        },
        decoration_lottie: None,
    }
}

fn build_campfire_quest(owner: PlayerId) -> QuestEntry {
    QuestEntry {
        id: QuestId::BuildCampfire,
        title: "Развести костёр".to_string(),
        description:
            "Поставь костёр. Он даст тепло и свет ночью, когда у лагеря ещё нет нормального укрытия."
                .to_string(),
        objective: QuestObjective::BuildingOwned {
            owner: owner.0,
            kind: BuildingKind::Campfire,
        },
        reward: QuestReward {
            stockpile: Stockpile {
                food: 10,
                wood: 12,
                stone: 0,
                gold: 0,
            },
        },
        decoration_lottie: Some("loading/loader_cat.json".to_string()),
    }
}

fn build_tent_quest(owner: PlayerId) -> QuestEntry {
    QuestEntry {
        id: QuestId::BuildTent,
        title: "Собрать палатку".to_string(),
        description:
            "Поставь палатку, чтобы не спать под открытым небом. Даже первому поселенцу нужно место для отдыха."
                .to_string(),
        objective: QuestObjective::BuildingOwned {
            owner: owner.0,
            kind: BuildingKind::Tent,
        },
        reward: QuestReward {
            stockpile: Stockpile {
                food: 8,
                wood: 10,
                stone: 4,
                gold: 0,
            },
        },
        decoration_lottie: Some("loading/loader_cat.json".to_string()),
    }
}

fn gather_daily_food_quest(
    owner: PlayerId,
    stockpile: Stockpile,
    npc_count: usize,
    balance: &GameBalance,
) -> QuestEntry {
    let day_food = (npc_count.max(1) as u32) * 18;
    let reserve_food = balance.starting_resources.human.food.saturating_mul(2);
    let low_resource_bonus = [
        stockpile.wood < balance.starting_resources.human.wood,
        stockpile.stone < balance.starting_resources.human.stone,
        stockpile.gold < balance.starting_resources.human.gold.saturating_add(8),
    ]
    .into_iter()
    .filter(|is_low| *is_low)
    .count() as u32
        * 4;
    let target = day_food
        .max(reserve_food)
        .max(stockpile.food.saturating_add(16 + low_resource_bonus));

    let mut shortage_notes = Vec::new();
    if stockpile.wood < balance.starting_resources.human.wood {
        shortage_notes.push("древесины мало");
    }
    if stockpile.stone < balance.starting_resources.human.stone {
        shortage_notes.push("камня почти нет");
    }
    if stockpile.gold < balance.starting_resources.human.gold.saturating_add(8) {
        shortage_notes.push("золота впритык");
    }
    let note = if shortage_notes.is_empty() {
        "Сейчас главная проблема — держать запас еды, пока лагерь только начинает расти."
            .to_string()
    } else {
        format!(
            "По запасам видно, что {}. Поэтому сначала нужен надёжный запас еды хотя бы на день.",
            shortage_notes.join(", ")
        )
    };

    QuestEntry {
        id: QuestId::GatherDailyFood,
        title: "Собрать еду на день".to_string(),
        description: format!(
            "{}\n\nСейчас у нас {} еды. Доведи запас хотя бы до {}.",
            note, stockpile.food, target
        ),
        objective: QuestObjective::StockpileAtLeast {
            owner: owner.0,
            kind: QuestResourceKind::Food,
            target,
        },
        reward: QuestReward {
            stockpile: Stockpile {
                food: 0,
                wood: 14,
                stone: 6,
                gold: 4,
            },
        },
        decoration_lottie: Some("loading/loader_cat.json".to_string()),
    }
}

fn next_suggested_resource(
    stockpile: Stockpile,
    balance: &GameBalance,
) -> (QuestResourceKind, String) {
    let food_target = balance.starting_resources.human.food.saturating_mul(2);
    if stockpile.food < food_target {
        return (
            QuestResourceKind::Food,
            format!(
                "Food first: {} / {}. Without a day reserve the camp stalls immediately.",
                stockpile.food, food_target
            ),
        );
    }
    if stockpile.wood < balance.starting_resources.human.wood {
        return (
            QuestResourceKind::Wood,
            format!(
                "Wood next: {} / {}. You are short on basic construction material.",
                stockpile.wood, balance.starting_resources.human.wood
            ),
        );
    }
    if stockpile.stone < balance.starting_resources.human.stone {
        return (
            QuestResourceKind::Stone,
            format!(
                "Stone next: {} / {}. Upgrades and sturdier buildings will bottleneck soon.",
                stockpile.stone, balance.starting_resources.human.stone
            ),
        );
    }
    (
        QuestResourceKind::Gold,
        format!(
            "Gold next: {} / {}. Training and expansion will need a cash buffer.",
            stockpile.gold,
            balance.starting_resources.human.gold.saturating_add(8)
        ),
    )
}

fn completed_quest_stub(id: QuestId, title: &str) -> CompletedQuest {
    CompletedQuest {
        id,
        title: title.to_string(),
    }
}

fn has_open_quest_slot(journal: &QuestJournal) -> bool {
    journal.offered.is_none() && journal.active.is_empty()
}

fn player_has_building(
    buildings: &Query<(&PlayerId, &Building)>,
    owner: PlayerId,
    kind: BuildingKind,
) -> bool {
    buildings
        .iter()
        .any(|(building_owner, building)| *building_owner == owner && building.kind == kind)
}

fn accept_offered_quest(journal: &mut QuestJournal) {
    let Some(quest) = journal.offered.take() else {
        return;
    };
    if journal.active.iter().any(|active| active.id == quest.id)
        || journal.completed.iter().any(|done| done.id == quest.id)
    {
        return;
    }
    journal.active.push(quest);
}

fn decline_offered_quest(journal: &mut QuestJournal) {
    let Some(quest) = journal.offered.take() else {
        return;
    };
    if !journal.declined.contains(&quest.id) {
        journal.declined.push(quest.id);
    }
}

fn offer_starting_quests(
    local: Res<LocalPlayerId>,
    mut journal: ResMut<QuestJournal>,
    balance: Res<GameBalance>,
    buildings: Query<(&PlayerId, &Building)>,
    players: Query<(&PlayerId, &Stockpile), With<Player>>,
    npcs: Query<&PlayerId, With<Npc>>,
) {
    if !has_open_quest_slot(&journal) {
        return;
    }

    let owner = PlayerId(local.0);

    if !journal.has_seen(QuestId::BuildCampfire) {
        if player_has_building(&buildings, owner, BuildingKind::Campfire) {
            journal.completed.push(completed_quest_stub(
                QuestId::BuildCampfire,
                "Развести костёр",
            ));
        } else {
            journal.offered = Some(build_campfire_quest(owner));
            return;
        }
    }

    if !journal.has_seen(QuestId::BuildTent) {
        if player_has_building(&buildings, owner, BuildingKind::Tent) {
            journal
                .completed
                .push(completed_quest_stub(QuestId::BuildTent, "Собрать палатку"));
        } else {
            journal.offered = Some(build_tent_quest(owner));
            return;
        }
    }

    if !journal.has_seen(QuestId::GatherDailyFood) {
        let stockpile = players
            .iter()
            .find(|(player_id, _)| **player_id == owner)
            .map(|(_, stockpile)| *stockpile)
            .unwrap_or_default();
        let npc_count = npcs.iter().filter(|npc_owner| **npc_owner == owner).count();
        let quest = gather_daily_food_quest(owner, stockpile, npc_count, &balance);
        let already_ready = matches!(
            quest.objective,
            QuestObjective::StockpileAtLeast {
                kind: QuestResourceKind::Food,
                target,
                ..
            } if stockpile.food >= target
        );
        if already_ready {
            journal.completed.push(completed_quest_stub(
                QuestId::GatherDailyFood,
                "Собрать еду на день",
            ));
        } else {
            journal.offered = Some(quest);
        }
    }
}

fn setup_quest_ui(mut commands: Commands, ui: Res<UiAssets>) {
    commands
        .spawn((
            Name::new("QuestHudRoot"),
            QuestHudRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(84.0),
                left: Val::Px(14.0),
                width: Val::Px(392.0),
                min_height: Val::Px(140.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                padding: UiRect::all(Val::Px(14.0)),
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
                    font_size: 28.0,
                    ..default()
                },
                TextColor(HUD_TEXT_PARCHMENT_TITLE),
            ));
            parent.spawn((
                QuestPanelBody,
                Text::new(""),
                TextFont {
                    font: ui.font.clone(),
                    font_size: 17.0,
                    ..default()
                },
                TextColor(HUD_TEXT_PARCHMENT_BODY),
            ));
            parent.spawn((
                QuestSuggestionText,
                Text::new(""),
                TextFont {
                    font: ui.font.clone(),
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.78, 0.72, 0.58)),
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
                min_height: Val::Px(42.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(color),
            BorderColor::all(Color::srgba(0.85, 0.77, 0.60, 0.38)),
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(label),
                TextFont {
                    font: ui.font_display.clone(),
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::srgb(0.96, 0.92, 0.84)),
            ));
        });
}

fn sync_quest_decoration(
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

fn handle_quest_offer_requests(
    mut journal: ResMut<QuestJournal>,
    buildings: Query<(&PlayerId, &Building)>,
    mut offers: MessageReader<QuestOfferRequested>,
) {
    if !has_open_quest_slot(&journal) {
        return;
    }

    for request in offers.read().copied() {
        if journal.has_seen(request.quest_id) {
            continue;
        }
        let has_candidate = buildings.iter().any(|(building_owner, building)| {
            *building_owner == request.owner && building_definition(building.kind).max_level >= 2
        });
        if !has_candidate {
            continue;
        }
        match request.quest_id {
            QuestId::FirstUpgrade => {
                journal.offered = Some(intro_upgrade_quest(request.owner));
            }
            QuestId::BuildCampfire | QuestId::BuildTent | QuestId::GatherDailyFood => {}
        }
    }
}

fn handle_quest_action_buttons(
    mut journal: ResMut<QuestJournal>,
    mut buttons: Query<(&Interaction, &QuestActionButton), (With<Button>, Changed<Interaction>)>,
) {
    for (interaction, action) in &mut buttons {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match action.0 {
            QuestButtonAction::Accept => accept_offered_quest(&mut journal),
            QuestButtonAction::Decline => decline_offered_quest(&mut journal),
        }
    }
}

fn update_quest_button_visuals(
    mut buttons: Query<
        (&Interaction, &QuestActionButton, &mut BackgroundColor),
        (With<Button>, Changed<Interaction>),
    >,
) {
    for (interaction, action, mut bg) in &mut buttons {
        bg.0 = match (action.0, *interaction) {
            (QuestButtonAction::Accept, Interaction::Hovered | Interaction::Pressed) => {
                QUEST_BUTTON_HOVER
            }
            (QuestButtonAction::Accept, Interaction::None) => QUEST_BUTTON_IDLE,
            (QuestButtonAction::Decline, Interaction::Hovered | Interaction::Pressed) => {
                QUEST_BUTTON_DECLINE_HOVER
            }
            (QuestButtonAction::Decline, Interaction::None) => QUEST_BUTTON_DECLINE_IDLE,
        };
    }
}

fn complete_active_quests(
    mut journal: ResMut<QuestJournal>,
    buildings: Query<(&PlayerId, &Building, &BuildingLevel)>,
    mut players: ParamSet<(
        Query<(&PlayerId, &Stockpile), With<Player>>,
        Query<(&PlayerId, &mut Stockpile), With<Player>>,
    )>,
) {
    let mut completed_indices = Vec::new();
    for (idx, quest) in journal.active.iter().enumerate() {
        let completed = match quest.objective {
            QuestObjective::BuildingOwned { owner, kind } => {
                buildings.iter().any(|(building_owner, building, _)| {
                    building_owner.0 == owner && building.kind == kind
                })
            }
            QuestObjective::StockpileAtLeast {
                owner,
                kind,
                target,
            } => players
                .p0()
                .iter()
                .find(|(player_id, _)| player_id.0 == owner)
                .map(|(_, stockpile)| stockpile_amount(*stockpile, kind) >= target)
                .unwrap_or(false),
            QuestObjective::BuildingLevelReached {
                owner,
                target_level,
            } => buildings.iter().any(|(building_owner, building, level)| {
                building_definition(building.kind).max_level >= target_level
                    && building_owner.0 == owner
                    && level.0 >= target_level
            }),
        };
        if completed {
            if let Some((_, mut stockpile)) = players
                .p1()
                .iter_mut()
                .find(|(player_id, _)| player_id.0 == objective_owner(&quest.objective))
            {
                stockpile.food = stockpile.food.saturating_add(quest.reward.stockpile.food);
                stockpile.wood = stockpile.wood.saturating_add(quest.reward.stockpile.wood);
                stockpile.stone = stockpile.stone.saturating_add(quest.reward.stockpile.stone);
                stockpile.gold = stockpile.gold.saturating_add(quest.reward.stockpile.gold);
            }
            completed_indices.push(idx);
        }
    }

    for idx in completed_indices.into_iter().rev() {
        let quest = journal.active.remove(idx);
        journal.completed.push(CompletedQuest {
            id: quest.id,
            title: quest.title,
        });
    }
}

fn objective_owner(objective: &QuestObjective) -> u32 {
    match *objective {
        QuestObjective::BuildingOwned { owner, .. } => owner,
        QuestObjective::StockpileAtLeast { owner, .. } => owner,
        QuestObjective::BuildingLevelReached { owner, .. } => owner,
    }
}

fn sync_quest_ui(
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
            reward_summary(quest.reward)
        ));
        *suggestion = Text::new(quest_suggestion_text(quest, &players, &balance));
        return;
    }

    if let Some(quest) = journal.active.first() {
        *root_vis = Visibility::Inherited;
        *action_row_vis = Visibility::Hidden;
        *title = Text::new(format!("Active Quest: {}", quest.title));
        *body = Text::new(active_quest_text(quest, &buildings, &players));
        *suggestion = Text::new(quest_suggestion_text(quest, &players, &balance));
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

fn active_quest_text(
    quest: &QuestEntry,
    buildings: &Query<(&PlayerId, &Building, &BuildingLevel)>,
    players: &Query<(&PlayerId, &Stockpile), With<Player>>,
) -> String {
    match quest.objective {
        QuestObjective::BuildingOwned { owner, kind } => {
            let built = buildings.iter().any(|(building_owner, building, _)| {
                building_owner.0 == owner && building.kind == kind
            });
            format!(
                "{}\n\nProgress: {}.",
                quest.description,
                if built {
                    "готово".to_string()
                } else {
                    format!("нужно построить {}", kind.label())
                }
            )
        }
        QuestObjective::StockpileAtLeast {
            owner,
            kind,
            target,
        } => {
            let current = players
                .iter()
                .find(|(player_id, _)| player_id.0 == owner)
                .map(|(_, stockpile)| stockpile_amount(*stockpile, kind))
                .unwrap_or(0);
            format!(
                "{}\n\nProgress: {} / {} {}.",
                quest.description,
                current,
                target,
                resource_kind_label(kind),
            )
        }
        QuestObjective::BuildingLevelReached {
            owner,
            target_level,
        } => {
            let current_best = buildings
                .iter()
                .filter(|(building_owner, building, _)| {
                    building_owner.0 == owner
                        && building_definition(building.kind).max_level >= target_level
                })
                .map(|(_, _, level)| level.0)
                .max()
                .unwrap_or(0);
            format!(
                "{}\n\nProgress: best eligible building level is {}/{}.",
                quest.description,
                current_best.min(target_level),
                target_level
            )
        }
    }
}

fn cleanup_quest_ui(mut commands: Commands, q: Query<Entity, With<QuestHudRoot>>) {
    for entity in &q {
        commands.entity(entity).despawn();
    }
}

fn cleanup_quest_decoration(mut commands: Commands, q: Query<Entity, With<QuestDecoration>>) {
    for entity in &q {
        commands.entity(entity).despawn();
    }
}

fn reset_quest_journal(mut journal: ResMut<QuestJournal>) {
    *journal = QuestJournal::default();
}

fn stockpile_amount(stockpile: Stockpile, kind: QuestResourceKind) -> u32 {
    match kind {
        QuestResourceKind::Food => stockpile.food,
        QuestResourceKind::Wood => stockpile.wood,
        QuestResourceKind::Stone => stockpile.stone,
        QuestResourceKind::Gold => stockpile.gold,
    }
}

fn resource_kind_label(kind: QuestResourceKind) -> &'static str {
    match kind {
        QuestResourceKind::Food => "еды",
        QuestResourceKind::Wood => "древесины",
        QuestResourceKind::Stone => "камня",
        QuestResourceKind::Gold => "золота",
    }
}

fn reward_summary(reward: QuestReward) -> String {
    let mut parts = Vec::new();
    if reward.stockpile.food > 0 {
        parts.push(format!("+{} food", reward.stockpile.food));
    }
    if reward.stockpile.wood > 0 {
        parts.push(format!("+{} wood", reward.stockpile.wood));
    }
    if reward.stockpile.stone > 0 {
        parts.push(format!("+{} stone", reward.stockpile.stone));
    }
    if reward.stockpile.gold > 0 {
        parts.push(format!("+{} gold", reward.stockpile.gold));
    }
    if parts.is_empty() {
        "no direct resource reward".to_string()
    } else {
        parts.join(", ")
    }
}

fn quest_suggestion_text(
    quest: &QuestEntry,
    players: &Query<(&PlayerId, &Stockpile), With<Player>>,
    balance: &GameBalance,
) -> String {
    match quest.objective {
        QuestObjective::StockpileAtLeast { owner, .. } => players
            .iter()
            .find(|(player_id, _)| player_id.0 == owner)
            .map(|(_, stockpile)| {
                let (kind, reason) = next_suggested_resource(*stockpile, balance);
                format!(
                    "Next Suggested Resource: {}. {}",
                    resource_kind_label(kind),
                    reason
                )
            })
            .unwrap_or_default(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buildings::{Building, BuildingKind, BuildingLevel};
    use game_types::GameBalance;

    #[test]
    fn accepting_offer_moves_quest_to_active() {
        let mut journal = QuestJournal {
            offered: Some(build_campfire_quest(PlayerId(0))),
            ..default()
        };

        accept_offered_quest(&mut journal);

        assert!(journal.offered.is_none());
        assert_eq!(journal.active.len(), 1);
        assert_eq!(journal.active[0].id, QuestId::BuildCampfire);
    }

    #[test]
    fn completing_building_quest_grants_reward_once() {
        let mut app = App::new();
        app.init_resource::<QuestJournal>();
        app.add_systems(Update, complete_active_quests);

        app.world_mut().spawn((
            Player,
            PlayerId(0),
            Stockpile {
                food: 10,
                wood: 5,
                stone: 3,
                gold: 1,
            },
        ));
        app.world_mut().spawn((
            Building {
                kind: BuildingKind::Campfire,
            },
            BuildingLevel(1),
            PlayerId(0),
        ));
        app.world_mut()
            .resource_mut::<QuestJournal>()
            .active
            .push(QuestEntry {
                id: QuestId::BuildCampfire,
                title: "Развести костёр".to_string(),
                description: "Поставь костёр.".to_string(),
                objective: QuestObjective::BuildingOwned {
                    owner: 0,
                    kind: BuildingKind::Campfire,
                },
                reward: QuestReward {
                    stockpile: Stockpile {
                        food: 0,
                        wood: 60,
                        stone: 40,
                        gold: 12,
                    },
                },
                decoration_lottie: None,
            });

        app.update();
        app.update();

        let stockpile = {
            let world = app.world_mut();
            let mut query = world.query_filtered::<&Stockpile, With<Player>>();
            *query
                .single(world)
                .expect("single player stockpile should exist")
        };
        let journal = app.world().resource::<QuestJournal>();

        assert_eq!(stockpile.wood, 65);
        assert_eq!(stockpile.stone, 43);
        assert_eq!(stockpile.gold, 13);
        assert!(journal.active.is_empty());
        assert_eq!(journal.completed.len(), 1);
    }

    #[test]
    fn offer_request_creates_offer_once() {
        let mut app = App::new();
        app.init_resource::<QuestJournal>();
        app.add_message::<QuestOfferRequested>();
        app.add_systems(Update, handle_quest_offer_requests);

        app.world_mut().spawn((
            Building {
                kind: BuildingKind::Castle,
            },
            BuildingLevel(1),
            PlayerId(0),
        ));

        app.world_mut().write_message(QuestOfferRequested {
            owner: PlayerId(0),
            quest_id: QuestId::FirstUpgrade,
        });
        app.update();
        app.world_mut().write_message(QuestOfferRequested {
            owner: PlayerId(0),
            quest_id: QuestId::FirstUpgrade,
        });
        app.update();

        let journal = app.world().resource::<QuestJournal>();
        assert!(journal.offered.is_some());
        assert_eq!(journal.active.len(), 0);
        assert_eq!(journal.completed.len(), 0);
    }

    #[test]
    fn starting_flow_offers_campfire_then_tent() {
        let mut app = App::new();
        app.init_resource::<QuestJournal>();
        app.insert_resource(LocalPlayerId(0));
        app.insert_resource(GameBalance::default());
        app.add_systems(
            Update,
            (complete_active_quests, offer_starting_quests).chain(),
        );

        app.world_mut()
            .spawn((Player, PlayerId(0), Stockpile::default()));

        app.update();
        {
            let journal = app.world().resource::<QuestJournal>();
            assert_eq!(
                journal.offered.as_ref().map(|q| q.id),
                Some(QuestId::BuildCampfire)
            );
        }

        {
            let mut journal = app.world_mut().resource_mut::<QuestJournal>();
            accept_offered_quest(&mut journal);
        }
        app.world_mut().spawn((
            Building {
                kind: BuildingKind::Campfire,
            },
            BuildingLevel(1),
            PlayerId(0),
        ));

        app.update();

        let journal = app.world().resource::<QuestJournal>();
        assert_eq!(
            journal.offered.as_ref().map(|q| q.id),
            Some(QuestId::BuildTent)
        );
        assert!(journal
            .completed
            .iter()
            .any(|q| q.id == QuestId::BuildCampfire));
    }

    #[test]
    fn starting_flow_then_offers_daily_food() {
        let mut app = App::new();
        app.init_resource::<QuestJournal>();
        app.insert_resource(LocalPlayerId(0));
        app.insert_resource(GameBalance::default());
        app.add_systems(
            Update,
            (complete_active_quests, offer_starting_quests).chain(),
        );

        app.world_mut().spawn((
            Player,
            PlayerId(0),
            Stockpile {
                food: 18,
                wood: 4,
                stone: 2,
                gold: 0,
            },
        ));
        app.world_mut().spawn((
            Building {
                kind: BuildingKind::Campfire,
            },
            BuildingLevel(1),
            PlayerId(0),
        ));
        app.world_mut().spawn((
            Building {
                kind: BuildingKind::Tent,
            },
            BuildingLevel(1),
            PlayerId(0),
        ));

        app.update();

        let journal = app.world().resource::<QuestJournal>();
        assert_eq!(
            journal.offered.as_ref().map(|q| q.id),
            Some(QuestId::GatherDailyFood)
        );
    }

    #[test]
    fn starter_quests_can_define_lottie_decoration() {
        let owner = PlayerId(0);

        assert_eq!(
            build_campfire_quest(owner).decoration_lottie.as_deref(),
            Some("loading/loader_cat.json")
        );
        assert_eq!(
            build_tent_quest(owner).decoration_lottie.as_deref(),
            Some("loading/loader_cat.json")
        );
        assert_eq!(
            gather_daily_food_quest(owner, Stockpile::default(), 1, &GameBalance::default())
                .decoration_lottie
                .as_deref(),
            Some("loading/loader_cat.json")
        );
    }
}
