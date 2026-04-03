//! Экран тестирования HUD / UI-kit без игрового мира (кнопки, ресурсы, панель персонажа).

use bevy::prelude::*;
use bevy::text::LineHeight;
use bevy::ui::widget::NodeImageMode;
use bevy::ui::FocusPolicy;
use bevy_vello::prelude::VelloView;

use crate::{
    asset_loading::AppState,
    hud::{
        ActorPanelOptions, ActorPanelRoot, ActorPanelTitle, DevModeToggleButton, DevModeToggleText,
        GameTimeText, HudFoodText, HudGoldText, HudResourcesRoot, HudStoneText, HudWoodText,
        ResourcesBarOptions, HUD_RESOURCES_ROW_HEIGHT, HUD_RIBBON_HEIGHT, HUD_RIBBON_TEXT_INSET_LEFT,
        HUD_TEXT_STONE_BUTTON, HUD_UI_BUTTON_MIN_HEIGHT, UiKitTestOwned, UiPointerBlocker,
        build_actor_panel, build_resources_bar,
        helpers::spawn_labeled_ribbon_row,
    },
    ui_assets::UiAssets,
    ui_audio::UiAudioAssets,
};
use bevy_kira_audio::prelude::{Audio, AudioControl};

#[derive(Component)]
struct UiKitTestCamera;

/// Какой блок UI-kit показывать (остальные скрыты).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum UiKitSection {
    #[default]
    Resources,
    Actor,
    FactionStrip,
    All,
}

#[derive(Resource, Clone, Copy)]
struct UiKitActiveSection(UiKitSection);

impl Default for UiKitActiveSection {
    fn default() -> Self {
        Self(UiKitSection::Resources)
    }
}

#[derive(Component)]
struct UiKitBackButton;

#[derive(Component)]
struct UiKitFactionStripRoot;

#[derive(Component, Clone, Copy)]
struct UiKitSectionButton(UiKitSection);

#[derive(Component, Clone, Copy)]
struct UiKitSectionButtonLabel(UiKitSection);

#[derive(Component)]
struct UiKitSelectorBar;

pub struct UiKitTestPlugin;

impl Plugin for UiKitTestPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(AppState::UiKitTest),
            (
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
                ui_kit_apply_demo_texts,
                ui_kit_pick_section,
                sync_ui_kit_section_visibility,
                sync_ui_kit_selector_highlight,
                close_ui_kit_on_escape,
                ui_kit_back_button,
            )
                .chain()
                .run_if(in_state(AppState::UiKitTest)),
        );
    }
}

fn setup_ui_kit_test_screen(
    mut commands: Commands,
    ui_assets: Res<UiAssets>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    commands.insert_resource(UiKitActiveSection::default());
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
        ResourcesBarOptions { ui_kit_test: true, show_dev_mode_row: false },
    );

    build_actor_panel(
        &mut commands,
        &ui_assets,
        ActorPanelOptions { ui_kit_test: true },
    );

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
                UiRect::new(
                    Val::Px(HUD_RIBBON_TEXT_INSET_LEFT),
                    Val::Px(12.0),
                    Val::Px(6.0),
                    Val::Px(6.0),
                ),
                16.0,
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
                    for label in ["Primary", "Secondary", "Ghost"] {
                        row.spawn((
                            UiPointerBlocker,
                            Button,
                            Interaction::default(),
                            crate::hud::HudTinySwordsBlueButton,
                            ImageNode::new(ui_assets.ui_button_blue_pressed.clone()).with_mode(
                                NodeImageMode::Sliced(ui_assets.slicer_button_blue.clone()),
                            ),
                            Node {
                                min_width: Val::Px(120.0),
                                min_height: Val::Px(HUD_UI_BUTTON_MIN_HEIGHT),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::ZERO,
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Text::new(label),
                                TextFont {
                                    font: ui_assets.font.clone(),
                                    font_size: 16.0,
                                    ..default()
                                },
                                TextColor(crate::hud::HUD_TEXT_STONE_BUTTON),
                            ));
                        });
                    }
                });
        });

    spawn_ui_kit_selector_bar(&mut commands, &ui_assets);
}

fn spawn_ui_kit_selector_bar(commands: &mut Commands, ui_assets: &UiAssets) {
    let font = ui_assets.font.clone();
    let sections: [(UiKitSection, &str); 4] = [
        (UiKitSection::Resources, "Ресурсы"),
        (UiKitSection::Actor, "Персонаж"),
        (UiKitSection::FactionStrip, "Лента / кнопки"),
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
                Name::new("UiKitDevMode"),
                DevModeToggleButton,
                UiPointerBlocker,
                Button,
                Interaction::default(),
                FocusPolicy::Block,
                crate::hud::HudTinySwordsBlueButton,
                ImageNode::new(ui_assets.ui_button_blue_pressed.clone())
                    .with_mode(NodeImageMode::Sliced(ui_assets.slicer_button_blue.clone())),
                Node {
                    min_width: Val::Px(200.0),
                    min_height: Val::Px(HUD_RESOURCES_ROW_HEIGHT),
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
            ))
            .with_children(|row| {
                row.spawn((
                    DevModeToggleText,
                    Text::new("Dev Mode: Off"),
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

fn ui_kit_apply_demo_texts(
    mut text_q: ParamSet<(
        Query<&mut Text, With<HudFoodText>>,
        Query<&mut Text, With<HudWoodText>>,
        Query<&mut Text, With<HudStoneText>>,
        Query<&mut Text, With<HudGoldText>>,
        Query<&mut Text, With<ActorPanelTitle>>,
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
        **t = "Scout (UI kit)".into();
    }
    if let Ok(mut t) = text_q.p5().single_mut() {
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
    for e in &cameras {
        commands.entity(e).despawn();
    }
    for e in &owned {
        commands.entity(e).despawn();
    }
}
