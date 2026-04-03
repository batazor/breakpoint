//! Экран тестирования HUD / UI-kit без игрового мира (кнопки, ресурсы, панель персонажа).

use bevy::ecs::observer::On;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::LineHeight;
use bevy::ui::auto_directional_navigation::AutoDirectionalNavigation;
use bevy::ui::widget::NodeImageMode;
use bevy::ui::FocusPolicy;
use bevy::ui::{BorderRadius, Pressed};
use bevy_ui_widgets::{
    checkbox_self_update, observe, Activate, Button as WidgetsButton, Checkbox,
};
use bevy_vello::prelude::VelloView;
use strum::IntoEnumIterator;

use crate::{
    asset_loading::AppState,
    faction_ai::{
        collect_description_ai_responses, description_cache_key_ui_kit, request_ui_kit_demo_description,
        DescriptionAiRuntime,
    },
    hud::{
        actor_panel::{
            actor_preview_image_for_npc_kind, handle_actor_panel_tab_buttons, sync_actor_panel_body_visibility,
            sync_actor_panel_tab_styles, sync_ui_kit_demo_inventory_slots,
        },
        ui_kit_npc_kind_button_label,
        ActorPanelBody, ActorPanelOptions, ActorPanelRoot, ActorPanelTitle,
        ActorPreviewImage, DeveloperMode, DevModeToggleButton, DevModeToggleText, GameTimeText,
        HudFoodText, HudGoldText, HudResourcesRoot, HudStoneText, HudWoodText, HudTinySwordsBlueButton,
        ResourcesBarOptions, HUD_RIBBON_HEIGHT, hud_ribbon_label_padding,
        HUD_TEXT_STONE_BUTTON, HUD_UI_BUTTON_MIN_HEIGHT, UiKitDemoNpcKind, UiKitNpcKindButton,
        UiKitNpcKindButtonLabel, UiKitTestOwned, UiPointerBlocker, build_actor_panel, build_resources_bar,
        helpers::{spawn_labeled_ribbon_row, RibbonLabelStyle},
    },
    npcs::{NpcAssets, NpcKind, setup_npc_assets},
    ui_assets::UiAssets,
    ui_audio::UiAudioAssets,
    ui_kit_card_pick::{
        handle_ui_kit_card_pick_clicks, spawn_ui_kit_card_pick_overlay, sync_ui_kit_card_visuals,
        sync_ui_kit_card_pick_countdown_text, sync_ui_kit_card_pick_status_text,
        tick_ui_kit_card_pick_countdown, ui_kit_card_pick_keyboard,
        ui_kit_card_pick_reset_on_section_change, UiKitCardPickRoot,
    },
};
use bevy_kira_audio::prelude::{Audio, AudioControl};

/// Состояния заливки для демо [`WidgetsButton`](bevy_ui_widgets::Button).
const UI_KIT_WIDGET_BTN_NORMAL: Color = Color::srgb(0.16, 0.17, 0.20);
const UI_KIT_WIDGET_BTN_HOVER: Color = Color::srgb(0.24, 0.26, 0.30);
const UI_KIT_WIDGET_BTN_PRESSED: Color = Color::srgb(0.32, 0.48, 0.38);

#[derive(Component)]
struct UiKitTestCamera;

/// Какой блок UI-kit показывать (остальные скрыты).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum UiKitSection {
    #[default]
    Resources,
    Actor,
    FactionStrip,
    /// [`bevy_ui_widgets::Button`](https://docs.rs/bevy_ui_widgets/latest/bevy_ui_widgets/struct.Button.html) + [`Activate`].
    WidgetsDebug,
    /// Оверлей выбора карточек (таланты / бонусы).
    CardPick,
    All,
}

#[derive(Resource, Clone, Copy)]
pub(crate) struct UiKitActiveSection(pub(crate) UiKitSection);

impl Default for UiKitActiveSection {
    fn default() -> Self {
        Self(UiKitSection::Resources)
    }
}

#[derive(Component)]
struct UiKitBackButton;

#[derive(Component)]
struct UiKitFactionStripRoot;

/// Отдельное окно выбора типа персонажа (слева); превью и текст — в основной панели справа.
#[derive(Component)]
struct UiKitCharacterPickerRoot;

#[derive(Component)]
struct UiKitWidgetsPanelRoot;

#[derive(Component)]
struct UiKitWidgetsDebugStatusText;

/// Стилизуемые кнопки `bevy_ui_widgets::Button` (hover / Pressed).
#[derive(Component)]
struct UiKitWidgetsStyledButton;

#[derive(Resource, Default)]
struct UiKitWidgetsDebugLog(String);

#[derive(Component, Clone, Copy)]
struct UiKitSectionButton(UiKitSection);

#[derive(Component, Clone, Copy)]
struct UiKitSectionButtonLabel(UiKitSection);

#[derive(Component)]
struct UiKitSelectorBar;

/// Демо-кнопки в полосе «Лента / кнопки»: разные роли (не только подписи).
#[derive(Clone, Copy, PartialEq, Eq)]
enum UiKitHudButtonRole {
    /// Основное действие: спрайт Tiny Swords, без рамки.
    Primary,
    /// Вторичное: тот же спрайт + акцентная обводка.
    Secondary,
    /// Тихая: без спрайта, только заливка и рамка (ghost).
    Ghost,
}

#[derive(Component)]
struct UiKitHudButtonDemo(UiKitHudButtonRole);

pub struct UiKitTestPlugin;

impl Plugin for UiKitTestPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(AppState::UiKitTest),
            (
                setup_npc_assets,
                setup_ui_kit_test_screen,
                sync_ui_kit_section_visibility,
                sync_ui_kit_selector_highlight,
            )
                .chain(),
        )
        .add_systems(OnExit(AppState::UiKitTest), cleanup_ui_kit_test)
        .add_systems(
            Update,
            (
                collect_description_ai_responses,
                request_ui_kit_demo_description,
                handle_ui_kit_npc_kind_buttons,
                handle_actor_panel_tab_buttons,
                sync_ui_kit_actor_demo_panel,
                sync_ui_kit_demo_inventory_slots,
                sync_actor_panel_body_visibility,
                sync_actor_panel_tab_styles,
                sync_ui_kit_hud_demo_buttons,
                ui_kit_apply_demo_texts,
                ui_kit_pick_section,
                sync_ui_kit_section_visibility,
                sync_ui_kit_selector_highlight,
            )
                .run_if(in_state(AppState::UiKitTest)),
        )
        .add_systems(
            Update,
            (
                sync_ui_kit_widgets_debug_status,
                sync_ui_kit_widgets_styled_buttons,
                sync_ui_kit_card_pick_countdown_text,
                sync_ui_kit_card_pick_status_text,
                handle_ui_kit_card_pick_clicks,
                ui_kit_card_pick_keyboard,
                sync_ui_kit_card_visuals,
                close_ui_kit_on_escape,
                ui_kit_back_button,
            )
                .run_if(in_state(AppState::UiKitTest)),
        )
        .add_systems(
            Update,
            (ui_kit_card_pick_reset_on_section_change, tick_ui_kit_card_pick_countdown)
                .chain()
                .run_if(in_state(AppState::UiKitTest)),
        );
    }
}

fn setup_ui_kit_test_screen(
    mut commands: Commands,
    ui_assets: Res<UiAssets>,
    dev_mode: Res<DeveloperMode>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    commands.insert_resource(UiKitActiveSection::default());
    commands.insert_resource(UiKitDemoNpcKind::default());
    commands.insert_resource(UiKitWidgetsDebugLog::default());
    commands.spawn((Camera2d, UiKitTestCamera, VelloView));

    let food_icon = ui_assets.hud_meat.clone();
    let wood_icon = ui_assets.hud_wood.clone();
    let stone_icon = ui_assets.hud_stone.clone();
    let gold_icon = ui_assets.hud_gold.clone();
    let gold_highlight = ui_assets.hud_gold_highlight.clone();
    let gold_highlight_layout = atlas_layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(128),
        6,
        1,
        None,
        None,
    ));

    build_resources_bar(
        &mut commands,
        &ui_assets,
        food_icon,
        wood_icon,
        stone_icon,
        gold_icon,
        gold_highlight,
        gold_highlight_layout,
        ResourcesBarOptions {
            ui_kit_test: true,
            ..Default::default()
        },
    );

    build_actor_panel(
        &mut commands,
        &ui_assets,
        ActorPanelOptions { ui_kit_test: true },
    );

    spawn_ui_kit_character_picker(&mut commands, &ui_assets);

    spawn_ui_kit_widgets_debug_panel(&mut commands, &ui_assets);

    spawn_ui_kit_card_pick_overlay(&mut commands, ui_assets.font.clone());

    // Нижняя полоса: лента «Фракция» + кнопки в стиле Tiny Swords (bevy_ui).
    commands
        .spawn((
            UiKitTestOwned,
            UiKitFactionStripRoot,
            Name::new("UiKitFactionStrip"),
            UiPointerBlocker,
            Interaction::default(),
            FocusPolicy::Block,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(12.0),
                right: Val::Px(12.0),
                bottom: Val::Px(12.0),
                height: Val::Px(168.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                padding: UiRect::all(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.09, 0.11, 0.92)),
        ))
        .with_children(|strip| {
            strip.spawn((
                Text::new("Лента и кнопки (bevy_ui)"),
                TextFont {
                    font: ui_assets.font.clone(),
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.75, 0.72, 0.65)),
            ));
            spawn_labeled_ribbon_row(
                strip,
                &ui_assets,
                ui_assets.ui_ribbon_blue_large.clone(),
                "Фракция (пример)",
                "UiKitFactionRibbon",
                HUD_RIBBON_HEIGHT,
                4.0,
                hud_ribbon_label_padding(),
                16.0,
                false,
                RibbonLabelStyle::stone_on_blue_ribbon(),
                None,
            );
            strip
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        column_gap: Val::Px(10.0),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ))
                .with_children(|row| {
                    let font = ui_assets.font.clone();
                    let slicer = ui_assets.slicer_button_blue.clone();
                    let pressed = ui_assets.ui_button_blue_pressed.clone();

                    row.spawn((
                        UiKitHudButtonDemo(UiKitHudButtonRole::Primary),
                        UiPointerBlocker,
                        Button,
                        Interaction::default(),
                        ImageNode::new(pressed.clone()).with_mode(NodeImageMode::Sliced(
                            slicer.clone(),
                        )),
                        Node {
                            min_width: Val::Px(120.0),
                            min_height: Val::Px(HUD_UI_BUTTON_MIN_HEIGHT),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::ZERO,
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        BorderColor::all(Color::NONE),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new("Primary"),
                            TextFont {
                                font: font.clone(),
                                font_size: 16.0,
                                ..default()
                            },
                            TextColor(crate::hud::HUD_TEXT_STONE_BUTTON),
                        ));
                    });

                    row.spawn((
                        UiKitHudButtonDemo(UiKitHudButtonRole::Secondary),
                        UiPointerBlocker,
                        Button,
                        Interaction::default(),
                        ImageNode::new(pressed.clone()).with_mode(NodeImageMode::Sliced(
                            slicer.clone(),
                        )),
                        Node {
                            min_width: Val::Px(120.0),
                            min_height: Val::Px(HUD_UI_BUTTON_MIN_HEIGHT),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        BorderColor::all(Color::NONE),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new("Secondary"),
                            TextFont {
                                font: font.clone(),
                                font_size: 16.0,
                                ..default()
                            },
                            TextColor(crate::hud::HUD_TEXT_STONE_BUTTON),
                        ));
                    });

                    row.spawn((
                        UiKitHudButtonDemo(UiKitHudButtonRole::Ghost),
                        UiPointerBlocker,
                        Button,
                        Interaction::default(),
                        Node {
                            min_width: Val::Px(120.0),
                            min_height: Val::Px(HUD_UI_BUTTON_MIN_HEIGHT),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            padding: UiRect::horizontal(Val::Px(10.0)),
                            border: UiRect::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.20, 0.22, 0.26, 0.28)),
                        BorderColor::all(Color::srgba(0.50, 0.53, 0.58, 0.45)),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new("Ghost"),
                            TextFont {
                                font: font.clone(),
                                font_size: 16.0,
                                ..default()
                            },
                            TextColor(crate::hud::HUD_TEXT_PARCHMENT_MUTED),
                        ));
                    });
                });
        });

    spawn_ui_kit_selector_bar(&mut commands, &ui_assets, dev_mode.0);
}

/// Панель с [`WidgetsButton`](bevy_ui_widgets::Button): событие [`bevy_ui_widgets::Activate`](https://docs.rs/bevy_ui_widgets/latest/bevy_ui_widgets/struct.Activate.html) через [`observe`].
fn spawn_ui_kit_widgets_debug_panel(commands: &mut Commands, ui_assets: &UiAssets) {
    let font = ui_assets.font.clone();
    commands
        .spawn((
            UiKitTestOwned,
            UiKitWidgetsPanelRoot,
            Name::new("UiKitWidgetsDebug"),
            UiPointerBlocker,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(12.0),
                top: Val::Px(68.0),
                width: Val::Px(300.0),
                padding: UiRect::all(Val::Px(12.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.07, 0.08, 0.10, 0.94)),
            BorderColor::all(Color::srgba(0.42, 0.48, 0.52, 0.45)),
        ))
        .with_children(|panel| {
            panel.spawn((
                Text::new("bevy_ui_widgets::Button"),
                TextFont {
                    font: font.clone(),
                    font_size: 15.0,
                    ..default()
                },
                TextColor(Color::srgb(0.85, 0.82, 0.76)),
            ));
            panel.spawn((
                Text::new(
                    "Кнопки без спрайта: нужны Hovered + ButtonPlugin, срабатывание — Activate.",
                ),
                TextFont {
                    font: font.clone(),
                    font_size: 12.0,
                    ..default()
                },
                TextColor(Color::srgb(0.58, 0.56, 0.52)),
            ));
            panel.spawn((
                UiKitWidgetsDebugStatusText,
                Text::new("Нажмите кнопку ниже."),
                TextFont {
                    font: font.clone(),
                    font_size: 13.0,
                    ..default()
                },
                TextColor(Color::srgb(0.72, 0.78, 0.70)),
                Node {
                    min_height: Val::Px(36.0),
                    ..default()
                },
            ));
            panel
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: Val::Px(8.0),
                        row_gap: Val::Px(8.0),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ))
                .with_children(|row| {
                    row.spawn((
                        UiKitWidgetsStyledButton,
                        WidgetsButton,
                        Hovered::default(),
                        observe(
                            move |_ev: On<Activate>, mut log: ResMut<UiKitWidgetsDebugLog>| {
                                log.0 = "Нажата A (ui_widgets::Button)".to_string();
                            },
                        ),
                        Node {
                            min_width: Val::Px(72.0),
                            min_height: Val::Px(44.0),
                            padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            ..default()
                        },
                        BackgroundColor(UI_KIT_WIDGET_BTN_NORMAL),
                        BorderColor::all(Color::srgba(0.35, 0.38, 0.42, 0.9)),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new("A"),
                            TextFont {
                                font: font.clone(),
                                font_size: 16.0,
                                ..default()
                            },
                            TextColor(Color::srgb(0.92, 0.90, 0.86)),
                        ));
                    });
                    row.spawn((
                        UiKitWidgetsStyledButton,
                        WidgetsButton,
                        Hovered::default(),
                        observe(
                            move |_ev: On<Activate>, mut log: ResMut<UiKitWidgetsDebugLog>| {
                                log.0 = "Нажата B (ui_widgets::Button)".to_string();
                            },
                        ),
                        Node {
                            min_width: Val::Px(72.0),
                            min_height: Val::Px(44.0),
                            padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            ..default()
                        },
                        BackgroundColor(UI_KIT_WIDGET_BTN_NORMAL),
                        BorderColor::all(Color::srgba(0.35, 0.38, 0.42, 0.9)),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new("B"),
                            TextFont {
                                font: font.clone(),
                                font_size: 16.0,
                                ..default()
                            },
                            TextColor(Color::srgb(0.92, 0.90, 0.86)),
                        ));
                    });
                    row.spawn((
                        UiKitWidgetsStyledButton,
                        WidgetsButton,
                        Hovered::default(),
                        observe(
                            move |_ev: On<Activate>, mut log: ResMut<UiKitWidgetsDebugLog>| {
                                log.0 = "Нажата C (ui_widgets::Button)".to_string();
                            },
                        ),
                        Node {
                            min_width: Val::Px(72.0),
                            min_height: Val::Px(44.0),
                            padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            ..default()
                        },
                        BackgroundColor(UI_KIT_WIDGET_BTN_NORMAL),
                        BorderColor::all(Color::srgba(0.35, 0.38, 0.42, 0.9)),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new("C"),
                            TextFont {
                                font: font.clone(),
                                font_size: 16.0,
                                ..default()
                            },
                            TextColor(Color::srgb(0.92, 0.90, 0.86)),
                        ));
                    });
                });
        });
}

fn spawn_ui_kit_character_picker(commands: &mut Commands, ui_assets: &UiAssets) {
    let font = ui_assets.font.clone();
    commands
        .spawn((
            UiKitTestOwned,
            UiKitCharacterPickerRoot,
            Name::new("UiKitCharacterPicker"),
            UiPointerBlocker,
            ZIndex(50),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(12.0),
                top: Val::Px(72.0),
                width: Val::Px(308.0),
                max_height: Val::Vh(78.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                padding: UiRect::all(Val::Px(12.0)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.09, 0.11, 0.94)),
            BorderColor::all(Color::srgba(0.42, 0.48, 0.52, 0.45)),
        ))
        .with_children(|root| {
            spawn_labeled_ribbon_row(
                root,
                ui_assets,
                ui_assets.ui_ribbon_blue_large.clone(),
                "Тип персонажа",
                "UiKitPickerRibbon",
                HUD_RIBBON_HEIGHT,
                4.0,
                hud_ribbon_label_padding(),
                16.0,
                true,
                RibbonLabelStyle::default(),
                None,
            );
            root.spawn((
                Text::new("Превью и описание справа — как в матче (Overview)."),
                TextFont {
                    font: font.clone(),
                    font_size: 12.0,
                    ..default()
                },
                TextColor(Color::srgb(0.58, 0.55, 0.50)),
            ));
            root
                .spawn((
                    Name::new("UiKitNpcKindRow"),
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: Val::Px(6.0),
                        row_gap: Val::Px(6.0),
                        ..default()
                    },
                ))
                .with_children(|row| {
                    for kind in NpcKind::iter() {
                        row.spawn((
                            Name::new(format!("UiKitKind{:?}", kind)),
                            UiKitNpcKindButton(kind),
                            UiPointerBlocker,
                            Button,
                            AutoDirectionalNavigation::default(),
                            Interaction::default(),
                            HudTinySwordsBlueButton,
                            ImageNode::new(ui_assets.ui_button_blue_pressed.clone())
                                .with_mode(NodeImageMode::Sliced(ui_assets.slicer_button_blue.clone())),
                            Node {
                                min_width: Val::Px(72.0),
                                min_height: Val::Px(36.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                padding: UiRect::horizontal(Val::Px(6.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                UiKitNpcKindButtonLabel(kind),
                                Text::new(ui_kit_npc_kind_button_label(kind)),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 13.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.55, 0.52, 0.48)),
                            ));
                        });
                    }
                });
        });
}

fn spawn_ui_kit_selector_bar(commands: &mut Commands, ui_assets: &UiAssets, dev_on: bool) {
    let font = ui_assets.font.clone();
    let dev_label = if dev_on {
        "Dev Mode: On"
    } else {
        "Dev Mode: Off"
    };
    let sections: [(UiKitSection, &str); 6] = [
        (UiKitSection::Resources, "Ресурсы"),
        (UiKitSection::Actor, "Персонаж"),
        (UiKitSection::FactionStrip, "Лента / кнопки"),
        (UiKitSection::WidgetsDebug, "UI widgets"),
        (UiKitSection::CardPick, "Карточки"),
        (UiKitSection::All, "Всё"),
    ];

    commands
        .spawn((
            UiKitTestOwned,
            UiKitSelectorBar,
            Name::new("UiKitSelectorBar"),
            UiPointerBlocker,
            ZIndex(100),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(12.0),
                right: Val::Px(12.0),
                top: Val::Px(8.0),
                height: Val::Px(52.0),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(8.0),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.07, 0.09, 0.94)),
        ))
        .with_children(|bar| {
            bar.spawn((
                Text::new("Секция:"),
                TextFont {
                    font: font.clone(),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgb(0.78, 0.74, 0.66)),
                Node {
                    margin: UiRect::right(Val::Px(6.0)),
                    ..default()
                },
            ));
            for (section, label) in sections {
                bar.spawn((
                    UiKitSectionButton(section),
                    UiPointerBlocker,
                    Button,
                    Interaction::default(),
                    crate::hud::HudTinySwordsBlueButton,
                    ImageNode::new(ui_assets.ui_button_blue_pressed.clone())
                        .with_mode(NodeImageMode::Sliced(ui_assets.slicer_button_blue.clone())),
                    Node {
                        min_width: Val::Px(108.0),
                        min_height: Val::Px(40.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        padding: UiRect::horizontal(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
                ))
                .with_children(|b| {
                    b.spawn((
                        UiKitSectionButtonLabel(section),
                        Text::new(label),
                        TextFont {
                            font: font.clone(),
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.55, 0.52, 0.48)),
                    ));
                });
            }
            bar.spawn((
                Name::new("UiKitDevModeRow"),
                Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(10.0),
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(Val::Px(4.0), Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ))
            .with_children(|row| {
                row.spawn((
                    Name::new("UiKitDevModeCheckbox"),
                    DevModeToggleButton,
                    Checkbox::default(),
                    observe(checkbox_self_update),
                    FocusPolicy::Block,
                    Node {
                        min_width: Val::Px(32.0),
                        min_height: Val::Px(32.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                ));
                row.spawn((
                    DevModeToggleText,
                    Text::new(dev_label),
                    TextFont {
                        font: font.clone(),
                        font_size: 20.0,
                        ..default()
                    },
                    LineHeight::RelativeToFont(1.2),
                    TextColor(HUD_TEXT_STONE_BUTTON),
                ));
            });
            bar.spawn((Node {
                flex_grow: 1.0,
                min_width: Val::Px(8.0),
                ..default()
            },));
            bar.spawn((
                UiKitBackButton,
                UiPointerBlocker,
                Button,
                Interaction::default(),
                crate::hud::HudTinySwordsBlueButton,
                ImageNode::new(ui_assets.ui_button_blue_pressed.clone())
                    .with_mode(NodeImageMode::Sliced(ui_assets.slicer_button_blue.clone())),
                Node {
                    min_width: Val::Px(180.0),
                    min_height: Val::Px(40.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("← Dev scenarios"),
                    TextFont {
                        font: font.clone(),
                        font_size: 16.0,
                        ..default()
                    },
                    TextColor(crate::hud::HUD_TEXT_STONE_BUTTON),
                ));
            });
        });
}

fn section_visible_in_kit(active: UiKitSection, section: UiKitSection) -> bool {
    matches!(active, UiKitSection::All) || active == section
}

fn sync_ui_kit_section_visibility(
    active: Res<UiKitActiveSection>,
    mut vis_q: ParamSet<(
        Query<&mut Visibility, (With<HudResourcesRoot>, With<UiKitTestOwned>)>,
        Query<&mut Visibility, (With<ActorPanelRoot>, With<UiKitTestOwned>)>,
        Query<&mut Visibility, (With<UiKitFactionStripRoot>, With<UiKitTestOwned>)>,
        Query<&mut Visibility, (With<UiKitWidgetsPanelRoot>, With<UiKitTestOwned>)>,
        Query<&mut Visibility, (With<UiKitCharacterPickerRoot>, With<UiKitTestOwned>)>,
        Query<&mut Visibility, (With<UiKitCardPickRoot>, With<UiKitTestOwned>)>,
    )>,
) {
    let a = active.0;
    if let Ok(mut v) = vis_q.p0().single_mut() {
        *v = if section_visible_in_kit(a, UiKitSection::Resources) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut v) = vis_q.p1().single_mut() {
        *v = if section_visible_in_kit(a, UiKitSection::Actor) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut v) = vis_q.p2().single_mut() {
        *v = if section_visible_in_kit(a, UiKitSection::FactionStrip) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut v) = vis_q.p3().single_mut() {
        *v = if section_visible_in_kit(a, UiKitSection::WidgetsDebug) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut v) = vis_q.p4().single_mut() {
        *v = if section_visible_in_kit(a, UiKitSection::Actor) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut v) = vis_q.p5().single_mut() {
        *v = if section_visible_in_kit(a, UiKitSection::CardPick) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

fn ui_kit_pick_section(
    mut active: ResMut<UiKitActiveSection>,
    interactions: Query<(&Interaction, &UiKitSectionButton), (Changed<Interaction>, With<Button>)>,
) {
    for (interaction, btn) in &interactions {
        if *interaction == Interaction::Pressed {
            active.0 = btn.0;
        }
    }
}

fn sync_ui_kit_selector_highlight(
    active: Res<UiKitActiveSection>,
    mut labels: Query<(&UiKitSectionButtonLabel, &mut TextColor)>,
) {
    let a = active.0;
    for (tag, mut color) in &mut labels {
        let on = tag.0 == a;
        color.0 = if on {
            Color::srgb(0.98, 0.95, 0.88)
        } else {
            Color::srgb(0.52, 0.49, 0.44)
        };
    }
}

fn sync_ui_kit_widgets_debug_status(
    log: Res<UiKitWidgetsDebugLog>,
    mut q: Query<&mut Text, With<UiKitWidgetsDebugStatusText>>,
) {
    if !log.is_changed() {
        return;
    }
    for mut t in &mut q {
        **t = log.0.clone();
    }
}

fn sync_ui_kit_widgets_styled_buttons(
    mut q: Query<
        (
            &Hovered,
            Has<Pressed>,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        With<UiKitWidgetsStyledButton>,
    >,
) {
    for (hovered, pressed, mut bg, mut border) in &mut q {
        let h = hovered.get();
        match (h, pressed) {
            (_, true) => {
                *bg = UI_KIT_WIDGET_BTN_PRESSED.into();
                border.set_all(Color::srgb(0.48, 0.72, 0.42));
            }
            (true, false) => {
                *bg = UI_KIT_WIDGET_BTN_HOVER.into();
                border.set_all(Color::srgb(0.55, 0.62, 0.68));
            }
            (false, false) => {
                *bg = UI_KIT_WIDGET_BTN_NORMAL.into();
                border.set_all(Color::srgba(0.35, 0.38, 0.42, 0.9));
            }
        }
    }
}

fn handle_ui_kit_npc_kind_buttons(
    mut demo: ResMut<UiKitDemoNpcKind>,
    interactions: Query<(&Interaction, &UiKitNpcKindButton), (Changed<Interaction>, With<Button>)>,
) {
    for (interaction, btn) in &interactions {
        if *interaction == Interaction::Pressed {
            demo.0 = btn.0;
        }
    }
}

/// В Playing и UI-kit hover для Tiny Swords — `update_tiny_swords_blue_buttons`.
/// Primary / Secondary: смена спрайта; Secondary — без цветной обводки (как Primary); Ghost — заливка+рамка.
fn sync_ui_kit_hud_demo_buttons(
    ui: Res<UiAssets>,
    mut q: Query<
        (
            &UiKitHudButtonDemo,
            &Interaction,
            Option<&mut ImageNode>,
            &mut BackgroundColor,
            &mut BorderColor,
            &mut Node,
        ),
        With<Button>,
    >,
) {
    for (tag, interaction, img, mut bg, mut border, mut node) in &mut q {
        let hovered = matches!(
            *interaction,
            Interaction::Hovered | Interaction::Pressed
        );
        match tag.0 {
            UiKitHudButtonRole::Primary => {
                if let Some(mut img) = img {
                    img.image = if hovered {
                        ui.ui_button_blue.clone()
                    } else {
                        ui.ui_button_blue_pressed.clone()
                    };
                }
                *bg = BackgroundColor(Color::NONE);
                *border = BorderColor::all(Color::NONE);
                node.border = UiRect::ZERO;
            }
            UiKitHudButtonRole::Secondary => {
                if let Some(mut img) = img {
                    img.image = if hovered {
                        ui.ui_button_blue.clone()
                    } else {
                        ui.ui_button_blue_pressed.clone()
                    };
                }
                *bg = BackgroundColor(Color::NONE);
                *border = BorderColor::all(Color::NONE);
                node.border = UiRect::ZERO;
            }
            UiKitHudButtonRole::Ghost => {
                *bg = BackgroundColor(Color::srgba(
                    0.22,
                    0.24,
                    0.28,
                    if hovered { 0.62 } else { 0.28 },
                ));
                *border = BorderColor::all(Color::srgba(
                    0.58,
                    0.62,
                    0.66,
                    if hovered { 0.92 } else { 0.45 },
                ));
                node.border = UiRect::all(Val::Px(2.0));
            }
        }
    }
}

fn ui_kit_ai_description_prefix(descriptions: &DescriptionAiRuntime, kind: NpcKind) -> String {
    let key = description_cache_key_ui_kit(kind);
    if let Some(cached) = descriptions.cache.get(&key) {
        if let Some(err) = &cached.error {
            return format!("Описание (сервис): {err}\n\n");
        }
        if cached.text.is_empty() {
            if descriptions.in_flight.contains(&key) {
                return "Генерация описания…\n\n".to_string();
            }
            return String::new();
        }
        if cached.is_partial && descriptions.in_flight.contains(&key) {
            return format!("{}…\n\n", cached.text);
        }
        return format!("{}\n\n", cached.text);
    }
    if descriptions.in_flight.contains(&key) {
        return "Генерация описания…\n\n".to_string();
    }
    String::new()
}

/// Статблок в духе вкладки Overview в матче (без реальных компонентов ECS).
fn sync_ui_kit_actor_demo_panel(
    demo: Res<UiKitDemoNpcKind>,
    descriptions: Res<DescriptionAiRuntime>,
    ui_assets: Res<UiAssets>,
    npc_assets: Res<NpcAssets>,
    mut text_q: ParamSet<(
        Query<&mut Text, With<ActorPanelTitle>>,
        Query<&mut Text, With<ActorPanelBody>>,
    )>,
    mut preview_q: Query<(&mut ImageNode, &mut Visibility), With<ActorPreviewImage>>,
    mut label_q: Query<(&UiKitNpcKindButtonLabel, &mut TextColor)>,
) {
    let kind = demo.0;
    let desc_block = ui_kit_ai_description_prefix(&descriptions, kind);
    let faction = format!("{:?}", kind.faction_kind());
    let header = format!("Тип: {} · фракция {faction}\n\n", kind.label());

    if let Ok(mut title) = text_q.p0().single_mut() {
        **title = format!("{} (UI kit)", kind.label());
    }
    if let Ok(mut body) = text_q.p1().single_mut() {
        let main = if desc_block.is_empty() {
            "Запрашиваем описание у сервиса (/describe_stream, те же данные, что для NPC в матче)…"
                .to_string()
        } else {
            desc_block
        };
        **body = format!("{header}{main}");
    }
    if let Ok((mut image_node, mut vis)) = preview_q.single_mut() {
        *image_node = actor_preview_image_for_npc_kind(&ui_assets, &npc_assets, kind);
        *vis = Visibility::Inherited;
    }
    for (tag, mut color) in &mut label_q {
        let on = tag.0 == kind;
        color.0 = if on {
            Color::srgb(0.98, 0.95, 0.88)
        } else {
            Color::srgb(0.52, 0.49, 0.44)
        };
    }
}

fn ui_kit_apply_demo_texts(
    mut text_q: ParamSet<(
        Query<&mut Text, With<HudFoodText>>,
        Query<&mut Text, With<HudWoodText>>,
        Query<&mut Text, With<HudStoneText>>,
        Query<&mut Text, With<HudGoldText>>,
        Query<&mut Text, With<GameTimeText>>,
    )>,
) {
    if let Ok(mut t) = text_q.p0().single_mut() {
        **t = "142".into();
    }
    if let Ok(mut t) = text_q.p1().single_mut() {
        **t = "88".into();
    }
    if let Ok(mut t) = text_q.p2().single_mut() {
        **t = "33".into();
    }
    if let Ok(mut t) = text_q.p3().single_mut() {
        **t = "1200".into();
    }
    if let Ok(mut t) = text_q.p4().single_mut() {
        **t = "Day 3  14:30".into();
    }
}

fn ui_kit_back_button(
    mut next: ResMut<NextState<AppState>>,
    q: Query<&Interaction, (Changed<Interaction>, With<UiKitBackButton>)>,
) {
    for i in &q {
        if *i == Interaction::Pressed {
            next.set(AppState::DevScenarioMenu);
            return;
        }
    }
}

fn close_ui_kit_on_escape(
    keys: Res<ButtonInput<KeyCode>>,
    mut next: ResMut<NextState<AppState>>,
    audio: Res<Audio>,
    sounds: Res<UiAudioAssets>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        audio.play(sounds.close.clone()).with_volume(-12.0);
        next.set(AppState::DevScenarioMenu);
    }
}

fn cleanup_ui_kit_test(
    mut commands: Commands,
    cameras: Query<Entity, With<UiKitTestCamera>>,
    owned: Query<Entity, With<UiKitTestOwned>>,
) {
    commands.remove_resource::<crate::ui_kit_card_pick::UiKitCardPickState>();
    for e in &cameras {
        commands.entity(e).despawn();
    }
    for e in &owned {
        commands.entity(e).despawn();
    }
}
