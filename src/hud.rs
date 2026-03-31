//! Экранный HUD: запасы выбранного игрока.

use bevy::{
    input::mouse::{MouseScrollUnit, MouseWheel},
    prelude::*,
    ui::FocusPolicy,
};
use game_types::{Hp, RelationClass, RelationTier, Relations, TamedBy};

use crate::{
    animals::{Animal, AnimalKind},
    buildings::{
        Building, BuildingLevel, ConstructionPlacementState, HouseResidence, StationedAt,
        TowerWatchpost, castle_storage_capacity, highest_castle_level_for_owner,
    },
    inventory::{EquippedTool, Inventory},
    npcs::{Npc, NpcAge, NpcGender, NpcRole, NpcSkills, ResidentOf, Sleep, WorkSchedule},
    resources::{
        Faction, FactionDiplomacy, FactionPower, Player, PlayerId, Stockpile,
        effective_ai_relation_score_between, effective_ai_status_between,
    },
    time_of_day::{GameClock, GameSpeedPreset},
    ui_assets::UiAssets,
};

const HUD_FOOD_ICON_SIZE: f32 = 34.0;
const HUD_GOLD_ICON_SIZE: f32 = 96.0;
const HUD_GOLD_HIGHLIGHT_FRAMES: usize = 6;
const HUD_GOLD_HIGHLIGHT_FPS: f32 = 4.0;
const HUD_PANEL_BORDER: f32 = 2.0;
const HUD_ROW_MIN_WIDTH: f32 = 188.0;
const HUD_ROW_HEIGHT: f32 = 40.0;
const HUD_ROW_FONT_SIZE: f32 = 20.0;
const HUD_GOLD_FONT_SIZE: f32 = 20.0;
const HUD_MODAL_WIDTH: f32 = 320.0;
const ACTOR_PANEL_WIDTH: f32 = 360.0;
const ACTOR_PREVIEW_SIZE: f32 = 120.0;
const ACTOR_RELATION_ROWS: usize = 16;
const FACTION_PANEL_WIDTH: f32 = 420.0;
const FACTION_MEMBER_ROWS: usize = 12;
const FACTION_DIPLOMACY_ROWS: usize = 8;
const CONSTRUCTION_TILE_WIDTH: f32 = 180.0;
const CONSTRUCTION_TILE_HEIGHT: f32 = 116.0;

#[derive(Resource, Clone, Copy, Default)]
pub struct DeveloperMode(pub bool);

/// Какой `PlayerId` показывать (заглушка до выбора игрока / сети).
#[derive(Resource, Clone, Copy, Default)]
pub struct LocalPlayerId(pub u32);

#[derive(Component)]
pub struct HudResourcesRoot;

#[derive(Component)]
pub struct UiPointerBlocker;

#[derive(Component)]
pub struct HudScrollArea;

#[derive(Resource, Default)]
pub struct HudPointerBlock(pub bool);

#[derive(Component, Clone, Copy)]
pub(crate) struct HudHoverTint {
    idle: Color,
    hover: Color,
}

#[derive(Component)]
pub struct HudFoodText;

#[derive(Component)]
pub struct HudWoodText;

#[derive(Component)]
pub struct HudStoneText;

#[derive(Component)]
pub struct HudGoldText;

#[derive(Component)]
pub struct HudGoldHighlight;

#[derive(Component)]
pub struct HudGoldHighlightAnim {
    timer: Timer,
}

#[derive(Component)]
pub struct DevModeToggleButton;

#[derive(Component)]
pub struct DevModeToggleText;

#[derive(Component)]
pub struct GameTimeText;

#[derive(Component, Clone, Copy)]
pub struct GameSpeedButton(pub GameSpeedPreset);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FactionPanelTab {
    #[default]
    Construction,
    Members,
    Diplomacy,
}

#[derive(Resource, Clone)]
pub struct FactionPanelState {
    pub tab: FactionPanelTab,
    pub member_targets: Vec<Option<Entity>>,
    pub selected_member: Option<Entity>,
}

impl Default for FactionPanelState {
    fn default() -> Self {
        Self {
            tab: FactionPanelTab::Construction,
            member_targets: vec![None; FACTION_MEMBER_ROWS],
            selected_member: None,
        }
    }
}

#[derive(Resource, Default, Clone, Copy)]
pub struct SelectedActor(pub Option<Entity>);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ActorPanelTab {
    #[default]
    Overview,
    Inventory,
    Relations,
    Schedule,
}

#[derive(Resource, Clone)]
pub struct ActorPanelState {
    pub tab: ActorPanelTab,
    pub relation_targets: Vec<Option<Entity>>,
}

impl Default for ActorPanelState {
    fn default() -> Self {
        Self {
            tab: ActorPanelTab::Overview,
            relation_targets: vec![None; ACTOR_RELATION_ROWS],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HudResourceKind {
    Food,
    Wood,
    Stone,
    Gold,
}

impl HudResourceKind {
    const fn label(self) -> &'static str {
        match self {
            HudResourceKind::Food => "Food",
            HudResourceKind::Wood => "Wood",
            HudResourceKind::Stone => "Stone",
            HudResourceKind::Gold => "Gold",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum ModalEditTarget {
    Resource(HudResourceKind),
    Relation { owner: Entity, target: Entity },
}

#[derive(Resource, Default, Clone)]
pub struct ResourceEditModalState {
    pub open: bool,
    pub target: Option<ModalEditTarget>,
    pub draft: String,
}

#[derive(Component)]
pub struct HudResourceButton(pub HudResourceKind);

#[derive(Component)]
pub struct ResourceEditModalRoot;

#[derive(Component)]
pub struct ResourceEditModalTitle;

#[derive(Component)]
pub struct ResourceEditModalValue;

#[derive(Component)]
pub struct ResourceEditModalHelp;

#[derive(Component)]
pub struct ResourceEditApplyButton;

#[derive(Component)]
pub struct ResourceEditCancelButton;

#[derive(Component)]
pub struct ActorPanelRoot;

#[derive(Component)]
pub struct ActorPanelTitle;

#[derive(Component)]
pub struct ActorPanelBody;

#[derive(Component)]
pub struct ActorOverviewRoot;

#[derive(Component)]
pub struct ActorPreviewRoot;

#[derive(Component)]
pub struct ActorPreviewImage;

#[derive(Component)]
pub struct ActorInventoryRoot;

#[derive(Component)]
pub struct ActorInventoryText;

#[derive(Component)]
pub struct ActorRelationsRoot;

#[derive(Component)]
pub struct ActorScheduleRoot;

#[derive(Component, Clone, Copy)]
pub struct ActorScheduleHourButton(pub usize);

#[derive(Component, Clone, Copy)]
pub struct ActorScheduleHourLabel(pub usize);

#[derive(Component)]
pub struct ActorRelationEmptyText;

#[derive(Component, Clone, Copy)]
pub struct ActorPanelTabButton(pub ActorPanelTab);

#[derive(Component, Clone, Copy)]
pub struct ActorRelationRow(pub usize);

#[derive(Component, Clone, Copy)]
pub struct ActorRelationRowText(pub usize);

#[derive(Component)]
pub struct FactionPanelRoot;

#[derive(Component)]
pub struct FactionTitleText;

#[derive(Component, Clone, Copy)]
pub struct FactionTabButton(pub FactionPanelTab);

#[derive(Component)]
pub struct FactionConstructionRoot;

#[derive(Component, Clone, Copy)]
pub struct FactionConstructionButton(pub crate::buildings::BuildingKind);

#[derive(Component)]
pub struct FactionMembersRoot;

#[derive(Component)]
pub struct FactionMembersEmptyText;

#[derive(Component, Clone, Copy)]
pub struct FactionMemberRow(pub usize);

#[derive(Component, Clone, Copy)]
pub struct FactionMemberRowText(pub usize);

#[derive(Component)]
pub struct FactionMemberScheduleTitle;

#[derive(Component)]
pub struct FactionDiplomacyRoot;

#[derive(Component)]
pub struct FactionDiplomacyEmptyText;

#[derive(Component, Clone, Copy)]
pub struct FactionDiplomacyRow(pub usize);

#[derive(Component, Clone, Copy)]
pub struct FactionDiplomacyRowText(pub usize);

#[derive(Component, Clone, Copy)]
pub struct FactionScheduleHourButton(pub usize);

#[derive(Component, Clone, Copy)]
pub struct FactionScheduleHourLabel(pub usize);

pub fn setup_hud(
    mut commands: Commands,
    ui_assets: Res<UiAssets>,
    asset_server: Res<AssetServer>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let food_icon = asset_server.load("hud/Meat_Resource.png");
    let wood_icon = asset_server.load("hud/Wood_Resource.png");
    let stone_icon = asset_server.load("hud/Stone_Resource.png");
    let gold_icon = asset_server.load("hud/Gold_Resource.png");
    let house_preview = asset_server.load("buildings/House1.png");
    let archery_preview = asset_server.load("buildings/Archery.png");
    let barracks_preview = asset_server.load("buildings/Barracks.png");
    let castle_preview = asset_server.load("buildings/Castle.png");
    let monastery_preview = asset_server.load("buildings/Monastery.png");
    let tower_preview = asset_server.load("buildings/Tower.png");
    let gold_highlight = asset_server.load("hud/Gold_Resource_Highlight.png");
    let gold_highlight_layout = atlas_layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(128),
        HUD_GOLD_HIGHLIGHT_FRAMES as u32,
        1,
        None,
        None,
    ));

    commands
        .spawn((
            Name::new("HudResources"),
            HudResourcesRoot,
            UiPointerBlocker,
            Interaction::default(),
            FocusPolicy::Block,
            HudHoverTint {
                idle: Color::srgba(0.10, 0.08, 0.05, 0.92),
                hover: Color::srgba(0.16, 0.12, 0.08, 0.96),
            },
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                left: Val::Px(12.0),
                max_height: Val::Vh(92.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                padding: UiRect::all(Val::Px(12.0)),
                border: UiRect::all(Val::Px(HUD_PANEL_BORDER)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
            HudScrollArea,
            BackgroundColor(Color::srgba(0.10, 0.08, 0.05, 0.92)),
            BorderColor::all(Color::srgb(0.78, 0.63, 0.24)),
        ))
        .with_children(|parent| {
            spawn_resource_text_with_icon(
                parent,
                "Food: 0",
                HudFoodText,
                HudResourceKind::Food,
                food_icon,
                ui_assets.font.clone(),
                "HudFoodRow",
                "HudFoodIcon",
            );
            spawn_resource_text_with_icon(
                parent,
                "Wood: 0",
                HudWoodText,
                HudResourceKind::Wood,
                wood_icon,
                ui_assets.font.clone(),
                "HudWoodRow",
                "HudWoodIcon",
            );
            spawn_resource_text_with_icon(
                parent,
                "Stone: 0",
                HudStoneText,
                HudResourceKind::Stone,
                stone_icon,
                ui_assets.font.clone(),
                "HudStoneRow",
                "HudStoneIcon",
            );

            parent
                .spawn((
                    Name::new("HudGoldRow"),
                    HudResourceButton(HudResourceKind::Gold),
                    UiPointerBlocker,
                    Button,
                    Interaction::default(),
                    FocusPolicy::Block,
                    HudHoverTint {
                        idle: Color::srgba(0.24, 0.18, 0.05, 0.90),
                        hover: Color::srgba(0.30, 0.22, 0.08, 0.94),
                    },
                    Node {
                        align_items: AlignItems::Center,
                        min_width: Val::Px(HUD_ROW_MIN_WIDTH),
                        min_height: Val::Px(HUD_ROW_HEIGHT),
                        padding: UiRect::new(
                            Val::Px(HUD_GOLD_ICON_SIZE * 0.72),
                            Val::Px(10.0),
                            Val::Px(6.0),
                            Val::Px(6.0),
                        ),
                        border: UiRect::all(Val::Px(1.0)),
                        position_type: PositionType::Relative,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.24, 0.18, 0.05, 0.90)),
                    BorderColor::all(Color::srgb(0.78, 0.63, 0.24)),
                ))
                .with_children(|row| {
                    row.spawn((
                        Name::new("HudGoldIconRoot"),
                        Node {
                            width: Val::Px(HUD_GOLD_ICON_SIZE),
                            height: Val::Px(HUD_GOLD_ICON_SIZE),
                            position_type: PositionType::Absolute,
                            left: Val::Px(-8.0),
                            top: Val::Px(-(HUD_GOLD_ICON_SIZE - HUD_ROW_HEIGHT) * 0.5),
                            ..default()
                        },
                    ))
                    .with_children(|icon| {
                        icon.spawn((
                            Name::new("HudGoldIcon"),
                            ImageNode::new(gold_icon),
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Percent(100.0),
                                position_type: PositionType::Absolute,
                                left: Val::Px(0.0),
                                top: Val::Px(0.0),
                                ..default()
                            },
                        ));
                        icon.spawn((
                            Name::new("HudGoldHighlight"),
                            HudGoldHighlight,
                            HudGoldHighlightAnim {
                                timer: Timer::from_seconds(
                                    1.0 / HUD_GOLD_HIGHLIGHT_FPS,
                                    TimerMode::Repeating,
                                ),
                            },
                            ImageNode::from_atlas_image(
                                gold_highlight,
                                TextureAtlas {
                                    layout: gold_highlight_layout,
                                    index: 0,
                                },
                            ),
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Percent(100.0),
                                position_type: PositionType::Absolute,
                                left: Val::Px(0.0),
                                top: Val::Px(0.0),
                                ..default()
                            },
                        ));
                    });
                    row.spawn((
                        Name::new("HudGoldText"),
                        HudGoldText,
                        Text::new("Gold: 0"),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: HUD_GOLD_FONT_SIZE,
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.92, 0.42)),
                    ));
                });

            parent
                .spawn((
                    Name::new("HudResourceEditModal"),
                    ResourceEditModalRoot,
                    UiPointerBlocker,
                    Visibility::Hidden,
                    Interaction::default(),
                    FocusPolicy::Block,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(220.0),
                        top: Val::Px(20.0),
                        width: Val::Px(HUD_MODAL_WIDTH),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(10.0),
                        padding: UiRect::all(Val::Px(12.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.08, 0.08, 0.07, 0.97)),
                    BorderColor::all(Color::srgb(0.76, 0.63, 0.24)),
                ))
                .with_children(|modal| {
                    modal.spawn((
                        ResourceEditModalTitle,
                        Text::new("Set Resource"),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 22.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.98, 0.92, 0.72)),
                    ));
                    modal.spawn((
                        ResourceEditModalValue,
                        Text::new("Value: 0|"),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 26.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.92, 0.95, 0.98)),
                        Node {
                            padding: UiRect::all(Val::Px(8.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.13, 0.13, 0.11, 0.94)),
                        BorderColor::all(Color::srgb(0.40, 0.38, 0.32)),
                    ));
                    modal.spawn((
                        ResourceEditModalHelp,
                        Text::new(
                            "Only digits 0-9. Backspace deletes. Enter applies. Esc cancels.",
                        ),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.76, 0.76, 0.72)),
                    ));
                    modal
                        .spawn((Node {
                            width: Val::Percent(100.0),
                            column_gap: Val::Px(8.0),
                            ..default()
                        },))
                        .with_children(|buttons| {
                            buttons
                                .spawn((
                                    ResourceEditApplyButton,
                                    UiPointerBlocker,
                                    Button,
                                    Interaction::default(),
                                    Node {
                                        min_width: Val::Px(140.0),
                                        min_height: Val::Px(40.0),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(Val::Px(1.0)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.20, 0.28, 0.12, 0.95)),
                                    BorderColor::all(Color::srgb(0.56, 0.70, 0.30)),
                                ))
                                .with_children(|button| {
                                    button.spawn((
                                        Text::new("Apply"),
                                        TextFont {
                                            font: ui_assets.font.clone(),
                                            font_size: 18.0,
                                            ..default()
                                        },
                                        TextColor(Color::WHITE),
                                    ));
                                });
                            buttons
                                .spawn((
                                    ResourceEditCancelButton,
                                    UiPointerBlocker,
                                    Button,
                                    Interaction::default(),
                                    Node {
                                        min_width: Val::Px(140.0),
                                        min_height: Val::Px(40.0),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(Val::Px(1.0)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.24, 0.14, 0.12, 0.95)),
                                    BorderColor::all(Color::srgb(0.68, 0.34, 0.30)),
                                ))
                                .with_children(|button| {
                                    button.spawn((
                                        Text::new("Cancel"),
                                        TextFont {
                                            font: ui_assets.font.clone(),
                                            font_size: 18.0,
                                            ..default()
                                        },
                                        TextColor(Color::WHITE),
                                    ));
                                });
                        });
                });

            parent
                .spawn((
                    Name::new("HudDevModeRow"),
                    DevModeToggleButton,
                    UiPointerBlocker,
                    Button,
                    Interaction::default(),
                    FocusPolicy::Block,
                    HudHoverTint {
                        idle: Color::srgba(0.14, 0.11, 0.16, 0.92),
                        hover: Color::srgba(0.20, 0.15, 0.23, 0.96),
                    },
                    Node {
                        min_width: Val::Px(HUD_ROW_MIN_WIDTH),
                        min_height: Val::Px(HUD_ROW_HEIGHT),
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.14, 0.11, 0.16, 0.92)),
                    BorderColor::all(Color::srgb(0.43, 0.37, 0.54)),
                ))
                .with_children(|row| {
                    row.spawn((
                        DevModeToggleText,
                        Text::new("Dev Mode: Off"),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: HUD_ROW_FONT_SIZE - 1.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.88, 0.86, 0.96)),
                    ));
                });

            parent.spawn((
                GameTimeText,
                Text::new("Day 1  06:00"),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: HUD_ROW_FONT_SIZE - 1.0,
                    ..default()
                },
                TextColor(Color::srgb(0.90, 0.88, 0.78)),
            ));

            parent
                .spawn((Node {
                    width: Val::Percent(100.0),
                    column_gap: Val::Px(6.0),
                    ..default()
                },))
                .with_children(|speeds| {
                    for preset in [
                        GameSpeedPreset::Normal,
                        GameSpeedPreset::Fast,
                        GameSpeedPreset::VeryFast,
                    ] {
                        speeds
                            .spawn((
                                Name::new(format!("GameSpeed{}", preset.label())),
                                GameSpeedButton(preset),
                                UiPointerBlocker,
                                Button,
                                Interaction::default(),
                                FocusPolicy::Block,
                                Node {
                                    min_width: Val::Px(56.0),
                                    min_height: Val::Px(34.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    border: UiRect::all(Val::Px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.14, 0.11, 0.08, 0.92)),
                                BorderColor::all(Color::srgb(0.42, 0.35, 0.22)),
                            ))
                            .with_children(|button| {
                                button.spawn((
                                    Text::new(preset.label()),
                                    TextFont {
                                        font: ui_assets.font.clone(),
                                        font_size: 16.0,
                                        ..default()
                                    },
                                    TextColor(Color::srgb(0.94, 0.90, 0.78)),
                                ));
                            });
                    }
                });
        });

    commands
        .spawn((
            Name::new("ActorPanel"),
            ActorPanelRoot,
            UiPointerBlocker,
            Visibility::Hidden,
            Interaction::default(),
            FocusPolicy::Block,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                right: Val::Px(12.0),
                width: Val::Px(ACTOR_PANEL_WIDTH),
                max_height: Val::Vh(92.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                padding: UiRect::all(Val::Px(12.0)),
                border: UiRect::all(Val::Px(2.0)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
            HudScrollArea,
            BackgroundColor(Color::srgba(0.09, 0.08, 0.06, 0.96)),
            BorderColor::all(Color::srgb(0.62, 0.58, 0.26)),
        ))
        .with_children(|panel| {
            panel.spawn((
                ActorPanelTitle,
                Text::new("Actor"),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::srgb(0.98, 0.92, 0.72)),
            ));

            panel
                .spawn((Node {
                    width: Val::Percent(100.0),
                    column_gap: Val::Px(8.0),
                    ..default()
                },))
                .with_children(|tabs| {
                    for (label, tab) in [
                        ("Overview", ActorPanelTab::Overview),
                        ("Inventory", ActorPanelTab::Inventory),
                        ("Relations", ActorPanelTab::Relations),
                        ("Schedule", ActorPanelTab::Schedule),
                    ] {
                        tabs.spawn((
                            Name::new(format!("ActorTab{label}")),
                            ActorPanelTabButton(tab),
                            UiPointerBlocker,
                            Button,
                            Interaction::default(),
                            Node {
                                min_width: Val::Px(104.0),
                                min_height: Val::Px(36.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.15, 0.13, 0.10, 0.92)),
                            BorderColor::all(Color::srgb(0.40, 0.35, 0.26)),
                        ))
                        .with_children(|button| {
                            button.spawn((
                                Text::new(label),
                                TextFont {
                                    font: ui_assets.font.clone(),
                                    font_size: 16.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.94, 0.90, 0.78)),
                            ));
                        });
                    }
                });

            panel
                .spawn((
                    ActorOverviewRoot,
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(10.0),
                        ..default()
                    },
                ))
                .with_children(|overview| {
                    overview
                        .spawn((
                            ActorPreviewRoot,
                            Node {
                                width: Val::Percent(100.0),
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                        ))
                        .with_children(|preview_root| {
                            preview_root.spawn((
                                ActorPreviewImage,
                                ImageNode::default(),
                                Node {
                                    width: Val::Px(ACTOR_PREVIEW_SIZE),
                                    height: Val::Px(ACTOR_PREVIEW_SIZE),
                                    border: UiRect::all(Val::Px(2.0)),
                                    padding: UiRect::all(Val::Px(4.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.16, 0.13, 0.10, 0.96)),
                                BorderColor::all(Color::srgb(0.58, 0.50, 0.28)),
                            ));
                        });

                    overview.spawn((
                        ActorPanelBody,
                        Text::new(""),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 16.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.88, 0.85, 0.78)),
                    ));
                });

            panel.spawn((
                ActorInventoryRoot,
                Visibility::Hidden,
                ActorInventoryText,
                Text::new(""),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgb(0.88, 0.85, 0.78)),
            ));

            panel
                .spawn((
                    ActorRelationsRoot,
                    Visibility::Hidden,
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.0),
                        ..default()
                    },
                ))
                .with_children(|relations| {
                    relations.spawn((
                        ActorRelationEmptyText,
                        Text::new("No non-zero relations yet."),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.74, 0.74, 0.70)),
                    ));

                    for row in 0..ACTOR_RELATION_ROWS {
                        relations
                            .spawn((
                                Name::new(format!("ActorRelationRow{row}")),
                                ActorRelationRow(row),
                                UiPointerBlocker,
                                Button,
                                Interaction::default(),
                                Visibility::Hidden,
                                Node {
                                    width: Val::Percent(100.0),
                                    min_height: Val::Px(36.0),
                                    align_items: AlignItems::Center,
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.13, 0.11, 0.09, 0.92)),
                                BorderColor::all(Color::srgb(0.38, 0.32, 0.24)),
                            ))
                            .with_children(|row_parent| {
                                row_parent.spawn((
                                    ActorRelationRowText(row),
                                    Text::new(""),
                                    TextFont {
                                        font: ui_assets.font.clone(),
                                        font_size: 15.0,
                                        ..default()
                                    },
                                    TextColor(Color::srgb(0.92, 0.90, 0.82)),
                                ));
                            });
                    }
                });

            panel
                .spawn((
                    ActorScheduleRoot,
                    Visibility::Hidden,
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        ..default()
                    },
                ))
                .with_children(|schedule| {
                    schedule.spawn((
                        Text::new("24 hours. Click cells to toggle Sleep/Work."),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.78, 0.76, 0.70)),
                    ));

                    for row in 0..4 {
                        schedule
                            .spawn((Node {
                                width: Val::Percent(100.0),
                                column_gap: Val::Px(6.0),
                                ..default()
                            },))
                            .with_children(|row_parent| {
                                for col in 0..6 {
                                    let hour = row * 6 + col;
                                    row_parent
                                        .spawn((
                                            Name::new(format!("ActorScheduleHour{hour}")),
                                            ActorScheduleHourButton(hour),
                                            UiPointerBlocker,
                                            Button,
                                            Interaction::default(),
                                            Node {
                                                min_width: Val::Px(48.0),
                                                min_height: Val::Px(40.0),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                border: UiRect::all(Val::Px(1.0)),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(0.15, 0.13, 0.10, 0.92)),
                                            BorderColor::all(Color::srgb(0.40, 0.35, 0.26)),
                                        ))
                                        .with_children(|button| {
                                            button.spawn((
                                                ActorScheduleHourLabel(hour),
                                                Text::new(format!("{hour:02}")),
                                                TextFont {
                                                    font: ui_assets.font.clone(),
                                                    font_size: 15.0,
                                                    ..default()
                                                },
                                                TextColor(Color::srgb(0.94, 0.90, 0.78)),
                                            ));
                                        });
                                }
                            });
                    }
                });
        });

    commands
        .spawn((
            Name::new("FactionPanel"),
            FactionPanelRoot,
            UiPointerBlocker,
            Interaction::default(),
            FocusPolicy::Block,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(360.0),
                left: Val::Px(12.0),
                width: Val::Px(FACTION_PANEL_WIDTH),
                max_height: Val::Vh(52.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                padding: UiRect::all(Val::Px(12.0)),
                border: UiRect::all(Val::Px(2.0)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
            HudScrollArea,
            BackgroundColor(Color::srgba(0.09, 0.08, 0.06, 0.96)),
            BorderColor::all(Color::srgb(0.62, 0.58, 0.26)),
        ))
        .with_children(|panel| {
            panel.spawn((
                FactionTitleText,
                Text::new("Faction"),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 22.0,
                    ..default()
                },
                TextColor(Color::srgb(0.98, 0.92, 0.72)),
            ));

            panel
                .spawn((Node {
                    width: Val::Percent(100.0),
                    column_gap: Val::Px(8.0),
                    ..default()
                },))
                .with_children(|tabs| {
                    for (label, tab) in [
                        ("Construction", FactionPanelTab::Construction),
                        ("Members", FactionPanelTab::Members),
                        ("Diplomacy", FactionPanelTab::Diplomacy),
                    ] {
                        tabs.spawn((
                            FactionTabButton(tab),
                            UiPointerBlocker,
                            Button,
                            Interaction::default(),
                            Node {
                                min_width: Val::Px(110.0),
                                min_height: Val::Px(34.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.15, 0.13, 0.10, 0.92)),
                            BorderColor::all(Color::srgb(0.40, 0.35, 0.26)),
                        ))
                        .with_children(|button| {
                            button.spawn((
                                Text::new(label),
                                TextFont {
                                    font: ui_assets.font.clone(),
                                    font_size: 15.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.94, 0.90, 0.78)),
                            ));
                        });
                    }
                });

            panel
                .spawn((
                    FactionConstructionRoot,
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: Val::Px(8.0),
                        row_gap: Val::Px(6.0),
                        ..default()
                    },
                ))
                .with_children(|root| {
                    root.spawn((
                        Text::new("Choose a building to place a new construction site."),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.80, 0.78, 0.72)),
                    ));

                    for (kind, preview) in [
                        (crate::buildings::BuildingKind::House, house_preview),
                        (crate::buildings::BuildingKind::Archery, archery_preview),
                        (crate::buildings::BuildingKind::Barracks, barracks_preview),
                        (crate::buildings::BuildingKind::Castle, castle_preview),
                        (crate::buildings::BuildingKind::Monastery, monastery_preview),
                        (crate::buildings::BuildingKind::Tower, tower_preview),
                    ] {
                        root.spawn((
                            FactionConstructionButton(kind),
                            UiPointerBlocker,
                            Button,
                            Interaction::default(),
                            Node {
                                width: Val::Px(CONSTRUCTION_TILE_WIDTH),
                                min_height: Val::Px(CONSTRUCTION_TILE_HEIGHT),
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::FlexStart,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.0)),
                                padding: UiRect::all(Val::Px(8.0)),
                                row_gap: Val::Px(6.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.16, 0.12, 0.08, 0.92)),
                            BorderColor::all(Color::srgb(0.46, 0.37, 0.21)),
                        ))
                        .with_children(|button| {
                            button.spawn((
                                ImageNode::new(preview),
                                Node {
                                    width: Val::Px(112.0),
                                    height: Val::Px(64.0),
                                    ..default()
                                },
                            ));
                            button.spawn((
                                Text::new(kind.label()),
                                TextFont {
                                    font: ui_assets.font.clone(),
                                    font_size: 16.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.95, 0.90, 0.78)),
                            ));
                        });
                    }
                });

            panel
                .spawn((
                    FactionMembersRoot,
                    Visibility::Hidden,
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.0),
                        ..default()
                    },
                ))
                .with_children(|root| {
                    root.spawn((
                        FactionMembersEmptyText,
                        Text::new("No members in faction."),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.74, 0.74, 0.70)),
                    ));
                    for row in 0..FACTION_MEMBER_ROWS {
                        root.spawn((
                            FactionMemberRow(row),
                            UiPointerBlocker,
                            Button,
                            Interaction::default(),
                            Visibility::Hidden,
                            Node {
                                width: Val::Percent(100.0),
                                min_height: Val::Px(34.0),
                                align_items: AlignItems::Center,
                                padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.13, 0.11, 0.09, 0.92)),
                            BorderColor::all(Color::srgb(0.38, 0.32, 0.24)),
                        ))
                        .with_children(|row_parent| {
                            row_parent.spawn((
                                FactionMemberRowText(row),
                                Text::new(""),
                                TextFont {
                                    font: ui_assets.font.clone(),
                                    font_size: 15.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.92, 0.90, 0.82)),
                            ));
                        });
                    }

                    root.spawn((
                        FactionMemberScheduleTitle,
                        Text::new("Select a member to edit schedule."),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.82, 0.80, 0.74)),
                    ));

                    for row in 0..4 {
                        root.spawn((Node {
                            width: Val::Percent(100.0),
                            column_gap: Val::Px(6.0),
                            ..default()
                        },))
                            .with_children(|row_parent| {
                                for col in 0..6 {
                                    let hour = row * 6 + col;
                                    row_parent
                                        .spawn((
                                            FactionScheduleHourButton(hour),
                                            UiPointerBlocker,
                                            Button,
                                            Interaction::default(),
                                            Node {
                                                min_width: Val::Px(52.0),
                                                min_height: Val::Px(38.0),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                border: UiRect::all(Val::Px(1.0)),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(0.15, 0.13, 0.10, 0.92)),
                                            BorderColor::all(Color::srgb(0.40, 0.35, 0.26)),
                                        ))
                                        .with_children(|button| {
                                            button.spawn((
                                                FactionScheduleHourLabel(hour),
                                                Text::new(format!("{hour:02}")),
                                                TextFont {
                                                    font: ui_assets.font.clone(),
                                                    font_size: 14.0,
                                                    ..default()
                                                },
                                                TextColor(Color::srgb(0.94, 0.90, 0.78)),
                                            ));
                                        });
                                }
                            });
                    }
                });

            panel
                .spawn((
                    FactionDiplomacyRoot,
                    Visibility::Hidden,
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.0),
                        ..default()
                    },
                ))
                .with_children(|root| {
                    root.spawn((
                        FactionDiplomacyEmptyText,
                        Text::new("No other factions."),
                        TextFont {
                            font: ui_assets.font.clone(),
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.74, 0.74, 0.70)),
                    ));
                    for row in 0..FACTION_DIPLOMACY_ROWS {
                        root.spawn((
                            FactionDiplomacyRow(row),
                            Visibility::Hidden,
                            Node {
                                width: Val::Percent(100.0),
                                min_height: Val::Px(34.0),
                                align_items: AlignItems::Center,
                                padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.13, 0.11, 0.09, 0.92)),
                            BorderColor::all(Color::srgb(0.38, 0.32, 0.24)),
                        ))
                        .with_children(|row_parent| {
                            row_parent.spawn((
                                FactionDiplomacyRowText(row),
                                Text::new(""),
                                TextFont {
                                    font: ui_assets.font.clone(),
                                    font_size: 15.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.92, 0.90, 0.82)),
                            ));
                        });
                    }
                });
        });
}

fn spawn_resource_text_with_icon<T: Component>(
    parent: &mut ChildSpawnerCommands,
    value: &str,
    marker: T,
    kind: HudResourceKind,
    icon: Handle<Image>,
    font: Handle<Font>,
    row_name: &'static str,
    icon_name: &'static str,
) {
    parent
        .spawn((
            Name::new(row_name),
            HudResourceButton(kind),
            UiPointerBlocker,
            Button,
            Interaction::default(),
            FocusPolicy::Block,
            HudHoverTint {
                idle: Color::srgba(0.16, 0.12, 0.08, 0.90),
                hover: Color::srgba(0.22, 0.16, 0.11, 0.94),
            },
            Node {
                min_width: Val::Px(HUD_ROW_MIN_WIDTH),
                min_height: Val::Px(HUD_ROW_HEIGHT),
                padding: UiRect::new(
                    Val::Px(HUD_FOOD_ICON_SIZE + 14.0),
                    Val::Px(10.0),
                    Val::Px(6.0),
                    Val::Px(6.0),
                ),
                border: UiRect::all(Val::Px(1.0)),
                align_items: AlignItems::Center,
                position_type: PositionType::Relative,
                ..default()
            },
            BackgroundColor(Color::srgba(0.16, 0.12, 0.08, 0.90)),
            BorderColor::all(Color::srgb(0.46, 0.37, 0.21)),
        ))
        .with_children(|row| {
            row.spawn((
                Name::new(icon_name),
                ImageNode::new(icon),
                Node {
                    width: Val::Px(HUD_FOOD_ICON_SIZE),
                    height: Val::Px(HUD_FOOD_ICON_SIZE),
                    position_type: PositionType::Absolute,
                    left: Val::Px(6.0),
                    top: Val::Px((HUD_ROW_HEIGHT - HUD_FOOD_ICON_SIZE) * 0.5),
                    ..default()
                },
            ));
            row.spawn((
                marker,
                Text::new(value),
                TextFont {
                    font,
                    font_size: HUD_ROW_FONT_SIZE,
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.9, 0.78)),
                Node::default(),
            ));
        });
}

pub fn update_hud_hover(
    mut block: ResMut<HudPointerBlock>,
    mut q: Query<(&Interaction, &HudHoverTint, &mut BackgroundColor), Changed<Interaction>>,
    all_interactions: Query<&Interaction, With<UiPointerBlocker>>,
    modal_vis_q: Query<&Visibility, With<ResourceEditModalRoot>>,
) {
    for (interaction, tint, mut bg) in &mut q {
        *bg = match *interaction {
            Interaction::Hovered | Interaction::Pressed => BackgroundColor(tint.hover),
            Interaction::None => BackgroundColor(tint.idle),
        };
    }

    let modal_open = modal_vis_q
        .single()
        .is_ok_and(|visibility| *visibility != Visibility::Hidden);

    block.0 = modal_open
        || all_interactions
            .iter()
            .any(|interaction| matches!(*interaction, Interaction::Hovered | Interaction::Pressed));
}

pub fn scroll_hud_panels(
    mut mouse_wheel: MessageReader<MouseWheel>,
    mut q: Query<(&Interaction, &Node, &ComputedNode, &mut ScrollPosition), With<HudScrollArea>>,
) {
    let mut delta = Vec2::ZERO;
    for wheel in mouse_wheel.read() {
        let mut event_delta = -Vec2::new(wheel.x, wheel.y);
        if wheel.unit == MouseScrollUnit::Line {
            event_delta *= 24.0;
        }
        delta += event_delta;
    }

    if delta == Vec2::ZERO {
        return;
    }

    for (interaction, node, computed, mut scroll) in &mut q {
        if !matches!(*interaction, Interaction::Hovered | Interaction::Pressed) {
            continue;
        }
        let max_offset =
            (computed.content_size() - computed.size()) * computed.inverse_scale_factor();
        if node.overflow.y == OverflowAxis::Scroll && max_offset.y > 0.0 {
            scroll.y = (scroll.y + delta.y).clamp(0.0, max_offset.y);
            break;
        }
    }
}

pub fn animate_hud_gold_icon(
    time: Res<Time>,
    mut q: Query<(&mut HudGoldHighlightAnim, &mut ImageNode), With<HudGoldHighlight>>,
) {
    for (mut anim, mut image) in &mut q {
        anim.timer.tick(time.delta());
        if !anim.timer.just_finished() {
            continue;
        }
        let Some(atlas) = image.texture_atlas.as_mut() else {
            continue;
        };
        atlas.index = (atlas.index + 1) % HUD_GOLD_HIGHLIGHT_FRAMES;
    }
}

pub fn update_hud_resources(
    local: Res<LocalPlayerId>,
    stock: Query<(&PlayerId, &Stockpile)>,
    castles: Query<(&PlayerId, &Building, &BuildingLevel), With<Building>>,
    mut text_q: ParamSet<(
        Query<&mut Text, With<HudFoodText>>,
        Query<&mut Text, With<HudWoodText>>,
        Query<&mut Text, With<HudStoneText>>,
        Query<&mut Text, With<HudGoldText>>,
    )>,
) {
    let Some((_, sp)) = stock.iter().find(|(id, _)| id.0 == local.0) else {
        return;
    };
    let owner = PlayerId(local.0);
    let castle_level = highest_castle_level_for_owner(owner, &castles);
    let cap = if castle_level == 0 {
        None
    } else {
        Some(castle_storage_capacity(castle_level))
    };
    let food_value = cap.map_or_else(
        || format!("Food: {}", sp.food),
        |cap| format!("Food: {} / {}", sp.food, cap),
    );
    let wood_value = cap.map_or_else(
        || format!("Wood: {}", sp.wood),
        |cap| format!("Wood: {} / {}", sp.wood, cap),
    );
    let stone_value = cap.map_or_else(
        || format!("Stone: {}", sp.stone),
        |cap| format!("Stone: {} / {}", sp.stone, cap),
    );
    let gold_value = cap.map_or_else(
        || format!("Gold: {}", sp.gold),
        |cap| format!("Gold: {} / {}", sp.gold, cap),
    );

    {
        let mut food_q = text_q.p0();
        let Ok(mut food_text) = food_q.single_mut() else {
            return;
        };
        **food_text = food_value;
    }
    {
        let mut wood_q = text_q.p1();
        let Ok(mut wood_text) = wood_q.single_mut() else {
            return;
        };
        **wood_text = wood_value;
    }
    {
        let mut stone_q = text_q.p2();
        let Ok(mut stone_text) = stone_q.single_mut() else {
            return;
        };
        **stone_text = stone_value;
    }
    {
        let mut gold_q = text_q.p3();
        let Ok(mut gold_text) = gold_q.single_mut() else {
            return;
        };
        **gold_text = gold_value;
    }
}

pub fn handle_dev_mode_toggle(
    mut dev_mode: ResMut<DeveloperMode>,
    q: Query<&Interaction, (Changed<Interaction>, With<DevModeToggleButton>)>,
) {
    let Ok(interaction) = q.single() else {
        return;
    };
    if *interaction == Interaction::Pressed {
        dev_mode.0 = !dev_mode.0;
    }
}

pub fn update_dev_mode_label(
    dev_mode: Res<DeveloperMode>,
    mut q: Query<&mut Text, With<DevModeToggleText>>,
) {
    if !dev_mode.is_changed() {
        return;
    }
    let Ok(mut text) = q.single_mut() else {
        return;
    };
    **text = if dev_mode.0 {
        "Dev Mode: On".to_string()
    } else {
        "Dev Mode: Off".to_string()
    };
}

pub fn open_resource_edit_modal(
    dev_mode: Res<DeveloperMode>,
    local: Res<LocalPlayerId>,
    stock: Query<(&PlayerId, &Stockpile)>,
    mut modal: ResMut<ResourceEditModalState>,
    q: Query<(&Interaction, &HudResourceButton), Changed<Interaction>>,
) {
    if !dev_mode.0 {
        return;
    }
    let Some((_, stockpile)) = stock.iter().find(|(id, _)| id.0 == local.0) else {
        return;
    };

    for (interaction, button) in &q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let current = match button.0 {
            HudResourceKind::Food => stockpile.food,
            HudResourceKind::Wood => stockpile.wood,
            HudResourceKind::Stone => stockpile.stone,
            HudResourceKind::Gold => stockpile.gold,
        };
        modal.open = true;
        modal.target = Some(ModalEditTarget::Resource(button.0));
        modal.draft = current.to_string();
    }
}

pub fn update_game_time_text(clock: Res<GameClock>, mut q: Query<&mut Text, With<GameTimeText>>) {
    let Ok(mut text) = q.single_mut() else {
        return;
    };
    **text = clock.format_label();
}

pub fn update_faction_title(
    local_player: Res<LocalPlayerId>,
    factions: Query<(&PlayerId, &Faction, Option<&FactionPower>), With<Player>>,
    mut q: Query<&mut Text, With<FactionTitleText>>,
) {
    let Ok(mut text) = q.single_mut() else {
        return;
    };
    let title = factions
        .iter()
        .find(|(id, _, _)| id.0 == local_player.0)
        .map(|(_, faction, power)| {
            format!(
                "Faction: {}  |  Power: {}",
                faction.name,
                power.map(|power| power.current).unwrap_or(0)
            )
        })
        .unwrap_or_else(|| "Faction".to_string());
    **text = title;
}

pub fn handle_game_speed_buttons(
    mut speed: ResMut<GameSpeedPreset>,
    q: Query<(&Interaction, &GameSpeedButton), Changed<Interaction>>,
) {
    for (interaction, button) in &q {
        if *interaction == Interaction::Pressed {
            *speed = button.0;
        }
    }
}

pub fn handle_faction_tab_buttons(
    mut state: ResMut<FactionPanelState>,
    q: Query<(&Interaction, &FactionTabButton), Changed<Interaction>>,
) {
    for (interaction, button) in &q {
        if *interaction == Interaction::Pressed {
            state.tab = button.0;
        }
    }
}

pub fn sync_faction_tab_styles(
    state: Res<FactionPanelState>,
    mut q: Query<(&FactionTabButton, &mut BackgroundColor, &mut BorderColor)>,
) {
    for (button, mut bg, mut border) in &mut q {
        let active = button.0 == state.tab;
        *bg = if active {
            BackgroundColor(Color::srgba(0.28, 0.22, 0.09, 0.96))
        } else {
            BackgroundColor(Color::srgba(0.15, 0.13, 0.10, 0.92))
        };
        *border = if active {
            BorderColor::all(Color::srgb(0.76, 0.63, 0.24))
        } else {
            BorderColor::all(Color::srgb(0.40, 0.35, 0.26))
        };
    }
}

pub fn sync_faction_panel_visibility(
    state: Res<FactionPanelState>,
    mut vis_q: ParamSet<(
        Query<&mut Visibility, With<FactionConstructionRoot>>,
        Query<&mut Visibility, With<FactionMembersRoot>>,
        Query<&mut Visibility, With<FactionDiplomacyRoot>>,
    )>,
) {
    if let Ok(mut vis) = vis_q.p0().single_mut() {
        *vis = if matches!(state.tab, FactionPanelTab::Construction) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut vis) = vis_q.p1().single_mut() {
        *vis = if matches!(state.tab, FactionPanelTab::Members) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut vis) = vis_q.p2().single_mut() {
        *vis = if matches!(state.tab, FactionPanelTab::Diplomacy) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

pub fn update_faction_diplomacy_rows(
    local_player: Res<LocalPlayerId>,
    factions: Query<(&PlayerId, &Faction), With<Player>>,
    diplomacy_q: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    power_q: Query<(&PlayerId, &FactionPower), With<Player>>,
    mut text_q: ParamSet<(
        Query<&mut Text, With<FactionDiplomacyEmptyText>>,
        Query<(&FactionDiplomacyRowText, &mut Text)>,
    )>,
) {
    let own_diplomacy = diplomacy_q
        .iter()
        .find(|(id, _)| id.0 == local_player.0)
        .map(|(_, diplomacy)| diplomacy.clone());

    let mut entries = factions
        .iter()
        .filter(|(id, _)| id.0 != local_player.0)
        .map(|(id, faction)| {
            let base_score = own_diplomacy
                .as_ref()
                .and_then(|diplomacy| diplomacy.scores.get(id).copied())
                .unwrap_or(0);
            let effective_score = effective_ai_relation_score_between(
                PlayerId(local_player.0),
                *id,
                &diplomacy_q,
                &power_q,
            );
            let status =
                effective_ai_status_between(PlayerId(local_player.0), *id, &diplomacy_q, &power_q);
            (faction.name.clone(), base_score, effective_score, status)
        })
        .collect::<Vec<_>>();
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    if let Ok(mut empty_text) = text_q.p0().single_mut() {
        **empty_text = if entries.is_empty() {
            "No other factions.".to_string()
        } else {
            format!("Known factions: {}", entries.len())
        };
    }

    for (marker, mut text) in &mut text_q.p1() {
        let Some((name, base_score, effective_score, status)) = entries.get(marker.0) else {
            **text = String::new();
            continue;
        };
        **text = format!(
            "{name}  |  base {base_score:+}  |  ai {effective_score:+}  |  {}",
            status.label()
        );
    }
}

pub fn sync_faction_diplomacy_row_visibility(
    local_player: Res<LocalPlayerId>,
    factions: Query<&PlayerId, With<Player>>,
    mut q: Query<(&FactionDiplomacyRow, &mut Visibility, &mut BorderColor)>,
) {
    let other_count = factions.iter().filter(|id| id.0 != local_player.0).count();
    for (row, mut vis, mut border) in &mut q {
        *vis = if row.0 < other_count {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        *border = BorderColor::all(Color::srgb(0.38, 0.32, 0.24));
    }
}

pub fn handle_faction_construction_buttons(
    mut placement: ResMut<ConstructionPlacementState>,
    mut selected_actor: ResMut<SelectedActor>,
    mut selected_building: ResMut<crate::buildings::SelectedBuilding>,
    q: Query<(&Interaction, &FactionConstructionButton), Changed<Interaction>>,
) {
    for (interaction, button) in &q {
        if *interaction == Interaction::Pressed {
            if placement.selected_kind == Some(button.0) {
                placement.selected_kind = None;
            } else {
                placement.selected_kind = Some(button.0);
                selected_actor.0 = None;
                selected_building.0 = None;
            }
        }
    }
}

pub fn sync_faction_construction_button_styles(
    placement: Res<ConstructionPlacementState>,
    mut q: Query<
        (
            &FactionConstructionButton,
            &Interaction,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        With<Button>,
    >,
) {
    for (button, interaction, mut bg, mut border) in &mut q {
        let selected = placement.selected_kind == Some(button.0);
        let hovered = matches!(*interaction, Interaction::Hovered | Interaction::Pressed);
        *bg = if selected {
            BackgroundColor(Color::srgba(0.30, 0.23, 0.08, 0.96))
        } else if hovered {
            BackgroundColor(Color::srgba(0.22, 0.16, 0.10, 0.95))
        } else {
            BackgroundColor(Color::srgba(0.16, 0.12, 0.08, 0.92))
        };
        *border = if selected {
            BorderColor::all(Color::srgb(0.98, 0.86, 0.34))
        } else {
            BorderColor::all(Color::srgb(0.46, 0.37, 0.21))
        };
    }
}

pub fn update_faction_members_rows(
    local_player: Res<LocalPlayerId>,
    mut state: ResMut<FactionPanelState>,
    npcs: Query<(Entity, &PlayerId, &Name, &NpcRole, &Sleep), With<Npc>>,
    mut text_q: ParamSet<(
        Query<&mut Text, With<FactionMembersEmptyText>>,
        Query<(&FactionMemberRowText, &mut Text)>,
    )>,
) {
    for slot in &mut state.member_targets {
        *slot = None;
    }

    let mut entries = npcs
        .iter()
        .filter(|(_, owner, _, _, _)| owner.0 == local_player.0)
        .map(|(entity, _, name, role, sleep)| {
            (
                entity,
                name.as_str().to_string(),
                role.label().to_string(),
                sleep.rest,
                sleep.sleeping,
            )
        })
        .collect::<Vec<_>>();
    entries.sort_by(|a, b| a.1.cmp(&b.1));

    if let Ok(mut empty_text) = text_q.p0().single_mut() {
        **empty_text = if entries.is_empty() {
            "No members in faction.".to_string()
        } else {
            format!("Members: {}", entries.len())
        };
    }

    for (marker, mut text) in &mut text_q.p1() {
        let slot = marker.0;
        let Some((entity, name, role, rest, sleeping)) = entries.get(slot) else {
            **text = String::new();
            continue;
        };
        state.member_targets[slot] = Some(*entity);
        **text = format!(
            "{}  |  {}  |  Rest {:.0}  |  {}",
            name,
            role,
            rest,
            if *sleeping { "Sleeping" } else { "Awake" }
        );
    }

    if let Some(selected) = state.selected_member
        && !entries.iter().any(|(entity, ..)| *entity == selected)
    {
        state.selected_member = entries.first().map(|(entity, ..)| *entity);
    } else if state.selected_member.is_none() {
        state.selected_member = entries.first().map(|(entity, ..)| *entity);
    }
}

pub fn sync_faction_member_row_visibility(
    state: Res<FactionPanelState>,
    mut q: Query<(
        &FactionMemberRow,
        &mut Visibility,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
) {
    for (row, mut vis, mut bg, mut border) in &mut q {
        let target = state.member_targets.get(row.0).and_then(|target| *target);
        *vis = if target.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let active = target.is_some_and(|entity| Some(entity) == state.selected_member);
        *bg = if active {
            BackgroundColor(Color::srgba(0.24, 0.18, 0.08, 0.96))
        } else {
            BackgroundColor(Color::srgba(0.13, 0.11, 0.09, 0.92))
        };
        *border = if active {
            BorderColor::all(Color::srgb(0.82, 0.66, 0.24))
        } else {
            BorderColor::all(Color::srgb(0.38, 0.32, 0.24))
        };
    }
}

pub fn handle_faction_member_buttons(
    mut state: ResMut<FactionPanelState>,
    q: Query<(&Interaction, &FactionMemberRow), Changed<Interaction>>,
) {
    for (interaction, row) in &q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        state.selected_member = state.member_targets.get(row.0).and_then(|target| *target);
    }
}

pub fn update_faction_schedule_title(
    state: Res<FactionPanelState>,
    names: Query<&Name>,
    mut q: Query<&mut Text, With<FactionMemberScheduleTitle>>,
) {
    let Ok(mut text) = q.single_mut() else {
        return;
    };
    **text = state
        .selected_member
        .and_then(|entity| names.get(entity).ok().map(|name| name.as_str().to_string()))
        .map(|name| format!("Schedule: {name}"))
        .unwrap_or_else(|| "Select a member to edit schedule.".to_string());
}

pub fn sync_faction_schedule_buttons(
    state: Res<FactionPanelState>,
    clock: Res<GameClock>,
    schedules: Query<&WorkSchedule, With<Npc>>,
    mut buttons: Query<(
        &FactionScheduleHourButton,
        &Children,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
    mut labels: Query<(&FactionScheduleHourLabel, &mut Text)>,
) {
    let active_schedule = state
        .selected_member
        .and_then(|entity| schedules.get(entity).ok());
    let current_hour = clock.current_hour_slot();

    for (button, children, mut bg, mut border) in &mut buttons {
        let sleeping = active_schedule
            .map(|schedule| schedule.sleep_hours[button.0])
            .unwrap_or(false);
        *bg = if sleeping {
            BackgroundColor(Color::srgba(0.16, 0.24, 0.42, 0.96))
        } else {
            BackgroundColor(Color::srgba(0.26, 0.18, 0.09, 0.94))
        };
        *border = if button.0 == current_hour {
            BorderColor::all(Color::srgb(0.98, 0.96, 0.70))
        } else if sleeping {
            BorderColor::all(Color::srgb(0.56, 0.74, 0.98))
        } else {
            BorderColor::all(Color::srgb(0.62, 0.48, 0.22))
        };

        for child in children.iter() {
            if let Ok((label, mut text)) = labels.get_mut(child)
                && label.0 == button.0
            {
                **text = format!(
                    "{}{:02}\n{}",
                    if button.0 == current_hour { ">" } else { "" },
                    button.0,
                    if sleeping { "Sleep" } else { "Work" }
                );
            }
        }
    }
}

pub fn handle_faction_schedule_buttons(
    state: Res<FactionPanelState>,
    mut schedules: Query<&mut WorkSchedule, With<Npc>>,
    q: Query<(&Interaction, &FactionScheduleHourButton), Changed<Interaction>>,
) {
    let Some(entity) = state.selected_member else {
        return;
    };
    let Ok(mut schedule) = schedules.get_mut(entity) else {
        return;
    };

    for (interaction, button) in &q {
        if *interaction == Interaction::Pressed {
            schedule.sleep_hours[button.0] = !schedule.sleep_hours[button.0];
        }
    }
}

pub fn sync_game_speed_buttons(
    speed: Res<GameSpeedPreset>,
    mut q: Query<(&GameSpeedButton, &mut BackgroundColor, &mut BorderColor)>,
) {
    for (button, mut bg, mut border) in &mut q {
        let active = button.0 == *speed;
        *bg = if active {
            BackgroundColor(Color::srgba(0.32, 0.24, 0.08, 0.98))
        } else {
            BackgroundColor(Color::srgba(0.14, 0.11, 0.08, 0.92))
        };
        *border = if active {
            BorderColor::all(Color::srgb(0.94, 0.74, 0.22))
        } else {
            BorderColor::all(Color::srgb(0.42, 0.35, 0.22))
        };
    }
}

pub fn edit_resource_modal_keyboard(
    dev_mode: Res<DeveloperMode>,
    keys: Res<ButtonInput<KeyCode>>,
    mut modal: ResMut<ResourceEditModalState>,
) {
    if !dev_mode.0 || !modal.open {
        return;
    }

    let digit_keys = [
        (KeyCode::Digit0, '0'),
        (KeyCode::Digit1, '1'),
        (KeyCode::Digit2, '2'),
        (KeyCode::Digit3, '3'),
        (KeyCode::Digit4, '4'),
        (KeyCode::Digit5, '5'),
        (KeyCode::Digit6, '6'),
        (KeyCode::Digit7, '7'),
        (KeyCode::Digit8, '8'),
        (KeyCode::Digit9, '9'),
        (KeyCode::Numpad0, '0'),
        (KeyCode::Numpad1, '1'),
        (KeyCode::Numpad2, '2'),
        (KeyCode::Numpad3, '3'),
        (KeyCode::Numpad4, '4'),
        (KeyCode::Numpad5, '5'),
        (KeyCode::Numpad6, '6'),
        (KeyCode::Numpad7, '7'),
        (KeyCode::Numpad8, '8'),
        (KeyCode::Numpad9, '9'),
    ];

    for (key, ch) in digit_keys {
        if keys.just_pressed(key) {
            if modal.draft == "0" {
                modal.draft.clear();
            } else if modal.draft == "-0" {
                modal.draft = "-".to_string();
            }
            modal.draft.push(ch);
        }
    }

    let allows_negative = matches!(modal.target, Some(ModalEditTarget::Relation { .. }));
    if allows_negative
        && (keys.just_pressed(KeyCode::Minus) || keys.just_pressed(KeyCode::NumpadSubtract))
    {
        if modal.draft.starts_with('-') {
            modal.draft.remove(0);
        } else {
            modal.draft.insert(0, '-');
        }
    }

    if keys.just_pressed(KeyCode::Backspace) {
        modal.draft.pop();
    }

    if modal.draft.is_empty() {
        modal.draft = if allows_negative {
            "0".to_string()
        } else {
            "0".to_string()
        };
    }

    if keys.just_pressed(KeyCode::Escape) {
        modal.open = false;
    }
}

pub fn sync_resource_edit_modal(
    modal: Res<ResourceEditModalState>,
    mut root_q: Query<&mut Visibility, With<ResourceEditModalRoot>>,
    mut text_q: ParamSet<(
        Query<&mut Text, With<ResourceEditModalTitle>>,
        Query<&mut Text, With<ResourceEditModalValue>>,
        Query<&mut Text, With<ResourceEditModalHelp>>,
    )>,
    names: Query<&Name>,
) {
    let Ok(mut root_vis) = root_q.single_mut() else {
        return;
    };
    *root_vis = if modal.open {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };

    if !modal.open {
        return;
    }
    if let Ok(mut title) = text_q.p0().single_mut() {
        **title = match modal.target {
            Some(ModalEditTarget::Resource(kind)) => format!("Set {}", kind.label()),
            Some(ModalEditTarget::Relation { target, .. }) => {
                let name = names
                    .get(target)
                    .map(|name| name.as_str().to_string())
                    .unwrap_or_else(|_| format!("Entity {:?}", target));
                format!("Set relation to {name}")
            }
            None => "Set Value".to_string(),
        };
    }
    if let Ok(mut value) = text_q.p1().single_mut() {
        **value = format!("Value: {}|", modal.draft);
    }
    if let Ok(mut help) = text_q.p2().single_mut() {
        **help = match modal.target {
            Some(ModalEditTarget::Relation { .. }) => {
                "Enter a value from -100 to 100. Minus toggles sign. Backspace deletes. Enter applies. Esc cancels."
                    .to_string()
            }
            _ => "Only digits 0-9. Backspace deletes. Enter applies. Esc cancels.".to_string(),
        };
    }
}

pub fn handle_resource_edit_modal_buttons(
    keys: Res<ButtonInput<KeyCode>>,
    local: Res<LocalPlayerId>,
    mut modal: ResMut<ResourceEditModalState>,
    mut stock_q: Query<(&PlayerId, &mut Stockpile)>,
    mut relations_q: Query<&mut Relations>,
    apply_q: Query<&Interaction, (Changed<Interaction>, With<ResourceEditApplyButton>)>,
    cancel_q: Query<&Interaction, (Changed<Interaction>, With<ResourceEditCancelButton>)>,
) {
    if !modal.open {
        return;
    }

    let cancel_pressed = cancel_q
        .iter()
        .any(|interaction| *interaction == Interaction::Pressed);
    if cancel_pressed {
        modal.open = false;
        return;
    }

    let apply_pressed = apply_q
        .iter()
        .any(|interaction| *interaction == Interaction::Pressed)
        || keys.just_pressed(KeyCode::Enter)
        || keys.just_pressed(KeyCode::NumpadEnter);
    if !apply_pressed {
        return;
    }

    let Some(target) = modal.target else {
        modal.open = false;
        return;
    };
    match target {
        ModalEditTarget::Resource(kind) => {
            let Ok(value) = modal.draft.parse::<u32>() else {
                return;
            };
            let Some((_, mut stockpile)) = stock_q.iter_mut().find(|(id, _)| id.0 == local.0)
            else {
                return;
            };
            match kind {
                HudResourceKind::Food => stockpile.food = value,
                HudResourceKind::Wood => stockpile.wood = value,
                HudResourceKind::Stone => stockpile.stone = value,
                HudResourceKind::Gold => stockpile.gold = value,
            }
        }
        ModalEditTarget::Relation { owner, target } => {
            let Ok(value) = modal.draft.parse::<i16>() else {
                return;
            };
            let Ok(mut relations) = relations_q.get_mut(owner) else {
                modal.open = false;
                return;
            };
            let value = value.clamp(Relations::MIN, Relations::MAX);
            if value == 0 {
                relations.remove(target);
            } else {
                relations.set(target, value);
            }
        }
    }
    modal.open = false;
}

pub fn clear_invalid_selected_actor(
    mut selected: ResMut<SelectedActor>,
    npcs: Query<(), With<Npc>>,
    animals: Query<(), With<Animal>>,
) {
    if let Some(entity) = selected.0 {
        if npcs.get(entity).is_err() && animals.get(entity).is_err() {
            selected.0 = None;
        }
    }
}

pub fn select_actor_on_click(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    hud_block: Res<HudPointerBlock>,
    hovered: Res<crate::map::HoveredCell>,
    dev_mode: Res<DeveloperMode>,
    placement: Res<ConstructionPlacementState>,
    mut selected_actor: ResMut<SelectedActor>,
    mut selected_building: ResMut<crate::buildings::SelectedBuilding>,
    npcs: Query<(Entity, &crate::npcs::MapCell), With<Npc>>,
    animals: Query<(Entity, &Transform), (With<Animal>, Without<Npc>)>,
) {
    if !mouse_buttons.just_pressed(MouseButton::Left)
        || hud_block.0
        || placement.selected_kind.is_some()
    {
        return;
    }

    let Some(cell) = hovered.0 else {
        selected_actor.0 = None;
        return;
    };

    let hovered_world = crate::map::cell_center_local(cell);
    let npc_hit = npcs
        .iter()
        .find(|(_, npc_cell)| npc_cell.0 == cell)
        .map(|(entity, _)| entity);
    let animal_hit = animals
        .iter()
        .filter(|(_, tf)| crate::map::world_pos_to_cell(tf.translation.truncate()) == Some(cell))
        .min_by(|(_, a), (_, b)| {
            hovered_world
                .distance_squared(a.translation.truncate())
                .total_cmp(&hovered_world.distance_squared(b.translation.truncate()))
        })
        .map(|(entity, _)| entity);

    let hit = npc_hit.or_else(|| {
        if dev_mode.0 {
            animal_hit
        } else {
            None
        }
    });

    selected_actor.0 = hit;
    if hit.is_some() {
        selected_building.0 = None;
    }
}

pub fn handle_actor_panel_tab_buttons(
    mut state: ResMut<ActorPanelState>,
    q: Query<(&Interaction, &ActorPanelTabButton), Changed<Interaction>>,
) {
    for (interaction, button) in &q {
        if *interaction == Interaction::Pressed {
            state.tab = button.0;
        }
    }
}

fn selected_actor_kind(
    selected: Option<Entity>,
    npc_q: &Query<(), With<Npc>>,
    animal_q: &Query<(), With<Animal>>,
) -> Option<(Entity, bool, bool)> {
    let entity = selected?;
    let is_npc = npc_q.get(entity).is_ok();
    let is_animal = animal_q.get(entity).is_ok();
    (is_npc || is_animal).then_some((entity, is_npc, is_animal))
}

pub fn update_actor_panel_root(
    selected: Res<SelectedActor>,
    npc_q: Query<(), With<Npc>>,
    animal_q: Query<(), With<Animal>>,
    mut root_q: Query<&mut Visibility, With<ActorPanelRoot>>,
) {
    let Ok(mut root_vis) = root_q.single_mut() else {
        return;
    };
    *root_vis = if selected_actor_kind(selected.0, &npc_q, &animal_q).is_some() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
}

pub fn clamp_actor_panel_tab(
    selected: Res<SelectedActor>,
    dev_mode: Res<DeveloperMode>,
    npc_q: Query<(), With<Npc>>,
    animal_q: Query<(), With<Animal>>,
    mut state: ResMut<ActorPanelState>,
) {
    let Some((_, is_npc, _)) = selected_actor_kind(selected.0, &npc_q, &animal_q) else {
        return;
    };
    if !is_npc && matches!(state.tab, ActorPanelTab::Inventory) {
        state.tab = ActorPanelTab::Relations;
    }
    if !is_npc && matches!(state.tab, ActorPanelTab::Schedule) {
        state.tab = ActorPanelTab::Relations;
    }
    if !is_npc && matches!(state.tab, ActorPanelTab::Overview) && dev_mode.0 {
        state.tab = ActorPanelTab::Relations;
    }
}

pub fn update_actor_panel_texts(
    selected: Res<SelectedActor>,
    names: Query<&Name>,
    hp_q: Query<&Hp>,
    tamed_by_q: Query<&TamedBy>,
    sleep_q: Query<&Sleep, With<Npc>>,
    resident_q: Query<&ResidentOf, With<Npc>>,
    houses_q: Query<&HouseResidence, With<Building>>,
    stationed_q: Query<&StationedAt, With<Npc>>,
    towers_q: Query<&TowerWatchpost, With<Building>>,
    npc_q: Query<(&NpcRole, &NpcSkills, &NpcAge, &NpcGender), With<Npc>>,
    inventory_q: Query<(&Inventory, Option<&EquippedTool>), With<Npc>>,
    animal_q: Query<&AnimalKind, With<Animal>>,
    mut text_q: ParamSet<(
        Query<&mut Text, With<ActorPanelTitle>>,
        Query<&mut Text, With<ActorPanelBody>>,
        Query<&mut Text, With<ActorInventoryText>>,
    )>,
) {
    let Some(entity) = selected.0 else {
        return;
    };
    let is_npc = npc_q.get(entity).is_ok();
    let animal_kind = animal_q.get(entity).ok().copied();
    if !is_npc && animal_kind.is_none() {
        return;
    }

    let name = names
        .get(entity)
        .map(|name| name.as_str().to_string())
        .unwrap_or_else(|_| "Actor".to_string());
    let hp = hp_q.get(entity).copied().unwrap_or(Hp::new(0, 0));

    if let Ok(mut title) = text_q.p0().single_mut() {
        **title = name;
    }

    if let Ok(mut body) = text_q.p1().single_mut() {
        **body = if let Ok((role, skills, age, gender)) = npc_q.get(entity) {
            let sleep_line = sleep_q
                .get(entity)
                .map(|sleep| {
                    format!(
                        "Sleep: {:.0}/100 ({})",
                        sleep.rest,
                        if sleep.sleeping { "Sleeping" } else { "Awake" }
                    )
                })
                .unwrap_or_else(|_| "Sleep: n/a".to_string());
            let home_line = resident_q
                .get(entity)
                .ok()
                .and_then(|resident| {
                    houses_q
                        .get(resident.0)
                        .ok()
                        .map(|house| format!("Home: assigned house ({})", house.capacity))
                })
                .unwrap_or_else(|| "Home: independent".to_string());
            let tower_line = stationed_q
                .get(entity)
                .ok()
                .and_then(|stationed| {
                    towers_q
                        .get(stationed.0)
                        .ok()
                        .map(|tower| format!("Tower: assigned watchpost ({})", tower.capacity))
                })
                .unwrap_or_else(|| "Tower: none".to_string());
            format!(
                "Role: {}\nGender: {}\nAge: {}\nHealth: {}/{}\n{}\n{}\n{}\n\n{}\n\nSkills\nMelee: {}\n{}\n\nSocial: {}\n{}\n\nIntellect: {}\n{}\n\nShooting: {}\n{}\n\nConstruction: {}\n{}\n\nMining: {}\n{}",
                role.label(),
                match gender {
                    NpcGender::Female => "Female",
                    NpcGender::Male => "Male",
                },
                age.0,
                hp.current,
                hp.max,
                sleep_line,
                home_line,
                tower_line,
                role.short_description(),
                skills.melee,
                NpcSkills::MELEE_DESCRIPTION,
                skills.social,
                NpcSkills::SOCIAL_DESCRIPTION,
                skills.intellect,
                NpcSkills::INTELLECT_DESCRIPTION,
                skills.shooting,
                NpcSkills::SHOOTING_DESCRIPTION,
                skills.construction,
                NpcSkills::CONSTRUCTION_DESCRIPTION,
                skills.mining,
                NpcSkills::MINING_DESCRIPTION,
            )
        } else {
            let species = animal_kind.map(AnimalKind::label).unwrap_or("Animal");
            let owner = tamed_by_q
                .get(entity)
                .ok()
                .and_then(|tamed| {
                    names
                        .get(tamed.0)
                        .ok()
                        .map(|name| name.as_str().to_string())
                })
                .unwrap_or_else(|| "None".to_string());
            format!(
                "Type: {species}\nHealth: {}/{}\nTamed by: {}",
                hp.current, hp.max, owner
            )
        };
    }

    if let Ok(mut inventory_text) = text_q.p2().single_mut() {
        **inventory_text = if let Ok((inventory, equipped)) = inventory_q.get(entity) {
            let equipped_label = equipped.map(|tool| tool.kind.label()).unwrap_or("None");
            let mut lines = vec![
                format!("Equipped: {equipped_label}"),
                format!("Slots: {}/{}", inventory.stacks.len(), inventory.max_slots),
                String::new(),
            ];
            if inventory.stacks.is_empty() {
                lines.push("Inventory is empty.".to_string());
            } else {
                lines.push("Items".to_string());
                for stack in &inventory.stacks {
                    lines.push(format!("- {} x{}", stack.kind.label(), stack.amount));
                }
            }
            lines.join("\n")
        } else if is_npc {
            "Inventory is empty.".to_string()
        } else {
            "This actor has no inventory.".to_string()
        };
    }
}

pub fn update_actor_panel_preview(
    selected: Res<SelectedActor>,
    ui_assets: Res<UiAssets>,
    npc_kinds: Query<&crate::npcs::NpcKind, With<Npc>>,
    sprites: Query<&Sprite>,
    mut preview_q: Query<(&mut ImageNode, &mut Visibility), With<ActorPreviewImage>>,
) {
    let Ok((mut image_node, mut visibility)) = preview_q.single_mut() else {
        return;
    };

    let preview_image = selected.0.and_then(|entity| {
        if let Ok(kind) = npc_kinds.get(entity) {
            Some(match kind {
                crate::npcs::NpcKind::Archer => ui_assets.actor_avatar_archer.clone(),
                crate::npcs::NpcKind::Lancer => ui_assets.actor_avatar_lancer.clone(),
                crate::npcs::NpcKind::Monk => ui_assets.actor_avatar_monk.clone(),
                crate::npcs::NpcKind::Pawn => ui_assets.actor_avatar_pawn.clone(),
                crate::npcs::NpcKind::Warrior => ui_assets.actor_avatar_warrior.clone(),
                _ => sprites.get(entity).ok()?.image.clone(),
            })
        } else {
            let sprite = sprites.get(entity).ok()?;
            (sprite.image != Handle::default()).then(|| sprite.image.clone())
        }
    });

    if let Some(preview_image) = preview_image {
        *image_node = ImageNode::new(preview_image);
        *visibility = Visibility::Inherited;
    } else {
        *visibility = Visibility::Hidden;
    }
}

pub fn sync_actor_panel_body_visibility(
    state: Res<ActorPanelState>,
    mut vis_q: ParamSet<(
        Query<&mut Visibility, With<ActorOverviewRoot>>,
        Query<&mut Visibility, With<ActorInventoryRoot>>,
        Query<&mut Visibility, With<ActorRelationsRoot>>,
        Query<&mut Visibility, With<ActorScheduleRoot>>,
    )>,
) {
    if let Ok(mut overview_vis) = vis_q.p0().single_mut() {
        *overview_vis = if matches!(state.tab, ActorPanelTab::Overview) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut inventory_vis) = vis_q.p1().single_mut() {
        *inventory_vis = if matches!(state.tab, ActorPanelTab::Inventory) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut relations_vis) = vis_q.p2().single_mut() {
        *relations_vis = if matches!(state.tab, ActorPanelTab::Relations) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut schedule_vis) = vis_q.p3().single_mut() {
        *schedule_vis = if matches!(state.tab, ActorPanelTab::Schedule) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

pub fn update_actor_relations_text(
    selected: Res<SelectedActor>,
    mut state: ResMut<ActorPanelState>,
    dev_mode: Res<DeveloperMode>,
    names: Query<&Name>,
    relations_q: Query<&Relations>,
    class_q: Query<&RelationClass>,
    npc_q: Query<(), With<Npc>>,
    animal_q: Query<(), With<Animal>>,
    mut text_q: ParamSet<(
        Query<&mut Text, With<ActorRelationEmptyText>>,
        Query<(&ActorRelationRowText, &mut Text)>,
    )>,
) {
    let Some((entity, _, _)) = selected_actor_kind(selected.0, &npc_q, &animal_q) else {
        return;
    };

    for slot in &mut state.relation_targets {
        *slot = None;
    }

    let mut entries: Vec<(Entity, i16, RelationTier, String)> = Vec::new();
    if let Ok(relations) = relations_q.get(entity) {
        for (&target, &score) in &relations.explicit {
            if score == 0 {
                continue;
            }
            let target_class = class_q.get(target).copied().unwrap_or(RelationClass::Npc);
            let tier = RelationTier::from_score(relations.resolved_score(target, target_class));
            let target_name = names
                .get(target)
                .map(|name| name.as_str().to_string())
                .unwrap_or_else(|_| format!("Entity {:?}", target));
            entries.push((target, score, tier, target_name));
        }
    }
    entries.sort_by(|a, b| b.1.abs().cmp(&a.1.abs()).then_with(|| a.3.cmp(&b.3)));

    if let Ok(mut empty_text) = text_q.p0().single_mut() {
        **empty_text = if entries.is_empty() {
            if dev_mode.0 {
                "No non-zero relations yet.".to_string()
            } else {
                "No visible relations yet.".to_string()
            }
        } else {
            format!(
                "{} relation{}{}",
                entries.len(),
                if entries.len() == 1 { "" } else { "s" },
                if dev_mode.0 {
                    "  Click a row to edit."
                } else {
                    ""
                }
            )
        };
    }

    for (marker, mut text) in &mut text_q.p1() {
        let slot = marker.0;
        let Some((target, score, tier, target_name)) = entries.get(slot) else {
            **text = String::new();
            continue;
        };
        state.relation_targets[slot] = Some(*target);
        **text = format!(
            "{}: {} ({}){}",
            target_name,
            score,
            tier.label(),
            if dev_mode.0 { "  [edit]" } else { "" }
        );
    }
}

pub fn sync_actor_panel_tab_styles(
    state: Res<ActorPanelState>,
    mut tab_button_q: Query<(&ActorPanelTabButton, &mut BackgroundColor, &mut BorderColor)>,
) {
    for (button, mut bg, mut border) in &mut tab_button_q {
        let active = button.0 == state.tab;
        *bg = if active {
            BackgroundColor(Color::srgba(0.28, 0.22, 0.09, 0.96))
        } else {
            BackgroundColor(Color::srgba(0.15, 0.13, 0.10, 0.92))
        };
        *border = if active {
            BorderColor::all(Color::srgb(0.76, 0.63, 0.24))
        } else {
            BorderColor::all(Color::srgb(0.40, 0.35, 0.26))
        };
    }
}

pub fn sync_actor_schedule_buttons(
    selected: Res<SelectedActor>,
    clock: Res<GameClock>,
    schedules: Query<&WorkSchedule, With<Npc>>,
    mut buttons: Query<(
        &ActorScheduleHourButton,
        &Children,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
    mut labels: Query<(&ActorScheduleHourLabel, &mut Text)>,
) {
    let active_schedule = selected.0.and_then(|entity| schedules.get(entity).ok());
    let current_hour = clock.current_hour_slot();

    for (button, children, mut bg, mut border) in &mut buttons {
        let sleeping = active_schedule
            .map(|schedule| schedule.sleep_hours[button.0])
            .unwrap_or(false);
        *bg = if sleeping {
            BackgroundColor(Color::srgba(0.16, 0.24, 0.42, 0.96))
        } else {
            BackgroundColor(Color::srgba(0.26, 0.18, 0.09, 0.94))
        };
        *border = if button.0 == current_hour {
            BorderColor::all(Color::srgb(0.98, 0.96, 0.70))
        } else if sleeping {
            BorderColor::all(Color::srgb(0.56, 0.74, 0.98))
        } else {
            BorderColor::all(Color::srgb(0.62, 0.48, 0.22))
        };

        for child in children.iter() {
            if let Ok((label, mut text)) = labels.get_mut(child) {
                if label.0 == button.0 {
                    **text = format!(
                        "{}{:02}\n{}",
                        if button.0 == current_hour { ">" } else { "" },
                        button.0,
                        if sleeping { "Sleep" } else { "Work" }
                    );
                }
            }
        }
    }
}

pub fn handle_actor_schedule_buttons(
    selected: Res<SelectedActor>,
    mut schedules: Query<&mut WorkSchedule, With<Npc>>,
    q: Query<(&Interaction, &ActorScheduleHourButton), Changed<Interaction>>,
) {
    let Some(entity) = selected.0 else {
        return;
    };
    let Ok(mut schedule) = schedules.get_mut(entity) else {
        return;
    };

    for (interaction, button) in &q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        schedule.sleep_hours[button.0] = !schedule.sleep_hours[button.0];
    }
}

pub fn sync_actor_relation_row_visibility(
    state: Res<ActorPanelState>,
    mut row_q: Query<(&ActorRelationRow, &mut Visibility)>,
) {
    for (row, mut vis) in &mut row_q {
        *vis = if state
            .relation_targets
            .get(row.0)
            .and_then(|target| *target)
            .is_some()
        {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

pub fn open_relation_edit_modal(
    dev_mode: Res<DeveloperMode>,
    selected: Res<SelectedActor>,
    state: Res<ActorPanelState>,
    relations_q: Query<&Relations>,
    mut modal: ResMut<ResourceEditModalState>,
    q: Query<(&Interaction, &ActorRelationRow), Changed<Interaction>>,
) {
    if !dev_mode.0 {
        return;
    }
    let Some(owner) = selected.0 else {
        return;
    };
    let Ok(relations) = relations_q.get(owner) else {
        return;
    };

    for (interaction, row) in &q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let Some(Some(target)) = state.relation_targets.get(row.0) else {
            continue;
        };
        let current = relations.score_to_entity(*target).unwrap_or(0);
        modal.open = true;
        modal.target = Some(ModalEditTarget::Relation {
            owner,
            target: *target,
        });
        modal.draft = current.to_string();
    }
}
