//! Демо оверлея «выбор карточки» (таланты, бонусы и т.п.) для экрана UI-kit.

use bevy::prelude::*;
use bevy::text::LineHeight;
use bevy::ui::BorderRadius;
use rand::Rng;

use crate::ui_kit_test::{UiKitActiveSection, UiKitSection};

use crate::hud::{UiKitTestOwned, UiPointerBlocker};

/// Корень оверлея с карточками (показывается только в секции CardPick).
#[derive(Component)]
pub struct UiKitCardPickRoot;

#[derive(Component)]
pub struct UiKitCardPickCountdownText;

#[derive(Component)]
pub struct UiKitCardPickStatusText;

#[derive(Component, Clone, Copy)]
pub struct UiKitCardPickCard(pub usize);

#[derive(Resource)]
pub struct UiKitCardPickState {
    /// Оставшееся время выбора (сек).
    pub remaining_secs: f32,
    pub total_secs: f32,
    /// Подтверждённый индекс 0..4 или случайный по таймауту.
    pub resolved_index: Option<usize>,
    /// После резолва таймер не тикает.
    pub resolved: bool,
}

impl Default for UiKitCardPickState {
    fn default() -> Self {
        Self {
            remaining_secs: 8.0,
            total_secs: 8.0,
            resolved_index: None,
            resolved: false,
        }
    }
}

impl UiKitCardPickState {
    fn reset(&mut self) {
        self.remaining_secs = self.total_secs;
        self.resolved_index = None;
        self.resolved = false;
    }
}

pub struct CardPickDef {
    pub hotkeys: &'static str,
    pub icon: &'static str,
    pub title: &'static str,
    pub body: &'static str,
}

pub const UI_KIT_CARD_PICK_DEFS: &[CardPickDef] = &[
    CardPickDef {
        hotkeys: "3",
        icon: "◉",
        title: "Слепое зрение",
        body: "Враги не скрываются за укрытиями в радиусе обзора. Длительность эффектов +15%.",
    },
    CardPickDef {
        hotkeys: "1 2",
        icon: "◇",
        title: "Трансцендентность",
        body: "Один раз за бой: игнорируйте контроль и получите щит на 3 с.",
    },
    CardPickDef {
        hotkeys: "4",
        icon: "⬡",
        title: "Реконструировать",
        body: "При убийстве восстанавливайте 8% максимального запаса брони.",
    },
    CardPickDef {
        hotkeys: "—",
        icon: "◎",
        title: "Простор",
        body: "Скорость передвижения +12%. Союзники в радиусе 6 м получают половину бонуса.",
    },
];

const OVERLAY_BG: Color = Color::srgba(0.04, 0.045, 0.055, 0.88);
const CARD_BG: Color = Color::srgba(0.10, 0.11, 0.13, 0.82);
const CARD_BG_HOVER: Color = Color::srgba(0.14, 0.15, 0.18, 0.88);
const CARD_BORDER_IDLE: Color = Color::srgba(0.35, 0.38, 0.42, 0.55);
const CARD_BORDER_HOVER: Color = Color::srgba(0.85, 0.88, 0.92, 0.75);
const CARD_BORDER_SELECTED: Color = Color::srgba(0.95, 0.92, 0.78, 0.95);

pub fn spawn_ui_kit_card_pick_overlay(commands: &mut Commands, font: Handle<Font>) {
    commands.insert_resource(UiKitCardPickState::default());

    commands
        .spawn((
            UiKitTestOwned,
            UiKitCardPickRoot,
            Name::new("UiKitCardPickOverlay"),
            UiPointerBlocker,
            ZIndex(60),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(64.0),
                bottom: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexStart,
                padding: UiRect::axes(Val::Px(24.0), Val::Px(20.0)),
                row_gap: Val::Px(16.0),
                ..default()
            },
            BackgroundColor(OVERLAY_BG),
        ))
        .with_children(|root| {
            root.spawn((
                UiKitCardPickCountdownText,
                Text::new("8"),
                TextFont {
                    font: font.clone(),
                    font_size: 56.0,
                    ..default()
                },
                TextColor(Color::srgb(0.96, 0.94, 0.90)),
            ));
            root.spawn((
                Text::new(
                    "Если выбор не будет сделан до окончания обратного отсчёта, эффект будет выбран случайным образом.",
                ),
                TextFont {
                    font: font.clone(),
                    font_size: 13.0,
                    ..default()
                },
                TextColor(Color::srgba(0.72, 0.70, 0.66, 0.92)),
                Node {
                    max_width: Val::Px(640.0),
                    ..default()
                },
            ));
            root.spawn((
                UiKitCardPickStatusText,
                Text::new("Выберите карточку или дождитесь случайного выбора."),
                TextFont {
                    font: font.clone(),
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgba(0.55, 0.78, 0.62, 0.95)),
            ));

            root
                .spawn((
                    Name::new("UiKitCardPickRow"),
                    Node {
                        width: Val::Percent(100.0),
                        max_width: Val::Px(920.0),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: Val::Px(14.0),
                        row_gap: Val::Px(14.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Stretch,
                        margin: UiRect::top(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ))
                .with_children(|row| {
                    for (i, def) in UI_KIT_CARD_PICK_DEFS.iter().enumerate() {
                        row.spawn((
                            UiKitCardPickCard(i),
                            UiPointerBlocker,
                            Button,
                            Interaction::default(),
                            Node {
                                width: Val::Px(200.0),
                                min_height: Val::Px(280.0),
                                flex_direction: FlexDirection::Column,
                                padding: UiRect::all(Val::Px(12.0)),
                                row_gap: Val::Px(8.0),
                                border: UiRect::all(Val::Px(2.0)),
                                border_radius: BorderRadius::all(Val::Px(4.0)),
                                ..default()
                            },
                            BackgroundColor(CARD_BG),
                            BorderColor::all(CARD_BORDER_IDLE),
                        ))
                        .with_children(|card| {
                            card.spawn((
                                Text::new(def.hotkeys),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 11.0,
                                    ..default()
                                },
                                TextColor(Color::srgba(0.55, 0.58, 0.62, 0.9)),
                                Node {
                                    align_self: AlignSelf::FlexStart,
                                    ..default()
                                },
                            ));
                            card.spawn((
                                Text::new(def.icon),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 42.0,
                                    ..default()
                                },
                                TextColor(Color::srgba(0.92, 0.90, 0.86, 0.95)),
                                Node {
                                    min_height: Val::Px(52.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                            ));
                            card.spawn((
                                Text::new(def.title),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 17.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.95, 0.93, 0.88)),
                            ));
                            card.spawn((
                                Text::new(def.body),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 12.5,
                                    ..default()
                                },
                                TextColor(Color::srgba(0.68, 0.66, 0.62, 0.95)),
                                LineHeight::Px(16.0),
                                Node {
                                    flex_grow: 1.0,
                                    ..default()
                                },
                            ));
                        });
                    }
                });
        });
}

pub fn ui_kit_card_pick_reset_on_section_change(
    active: Res<UiKitActiveSection>,
    mut state: ResMut<UiKitCardPickState>,
) {
    if active.is_changed() && active.0 == UiKitSection::CardPick {
        state.reset();
    }
}

pub fn tick_ui_kit_card_pick_countdown(
    time: Res<Time>,
    active: Res<UiKitActiveSection>,
    mut state: ResMut<UiKitCardPickState>,
) {
    if active.0 != UiKitSection::CardPick {
        return;
    }
    if state.resolved {
        return;
    }
    state.remaining_secs -= time.delta_secs();
    if state.remaining_secs <= 0.0 {
        state.remaining_secs = 0.0;
        if state.resolved_index.is_none() {
            let mut rng = rand::rng();
            state.resolved_index = Some(rng.random_range(0..UI_KIT_CARD_PICK_DEFS.len()));
        }
        state.resolved = true;
    }
}

pub fn sync_ui_kit_card_pick_countdown_text(
    active: Res<UiKitActiveSection>,
    state: Res<UiKitCardPickState>,
    mut q: Query<&mut Text, With<UiKitCardPickCountdownText>>,
) {
    if active.0 != UiKitSection::CardPick {
        return;
    }
    let n = state.remaining_secs.ceil().max(0.0) as i32;
    for mut t in &mut q {
        **t = format!("{n}");
    }
}

pub fn sync_ui_kit_card_pick_status_text(
    active: Res<UiKitActiveSection>,
    state: Res<UiKitCardPickState>,
    mut q: Query<&mut Text, With<UiKitCardPickStatusText>>,
) {
    if active.0 != UiKitSection::CardPick {
        return;
    }
    if !state.is_changed() && !active.is_changed() {
        return;
    }
    let msg = match (state.resolved, state.resolved_index) {
        (true, Some(i)) if i < UI_KIT_CARD_PICK_DEFS.len() => {
            format!(
                "Эффект: «{}» — можно подключить к логике талантов.",
                UI_KIT_CARD_PICK_DEFS[i].title
            )
        }
        (true, _) => "Случайный выбор зафиксирован.".to_string(),
        _ => "Выберите карточку или дождитесь случайного выбора.".to_string(),
    };
    for mut t in &mut q {
        **t = msg.clone();
    }
}

pub fn handle_ui_kit_card_pick_clicks(
    active: Res<UiKitActiveSection>,
    mut state: ResMut<UiKitCardPickState>,
    interactions: Query<
        (&Interaction, &UiKitCardPickCard),
        (Changed<Interaction>, With<Button>),
    >,
) {
    if active.0 != UiKitSection::CardPick || state.resolved {
        return;
    }
    for (interaction, tag) in &interactions {
        if *interaction == Interaction::Pressed {
            state.resolved_index = Some(tag.0);
            state.resolved = true;
            state.remaining_secs = state.remaining_secs.min(0.0);
        }
    }
}

pub fn ui_kit_card_pick_keyboard(
    active: Res<UiKitActiveSection>,
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<UiKitCardPickState>,
) {
    if active.0 != UiKitSection::CardPick || state.resolved {
        return;
    }
    let pick = if keys.just_pressed(KeyCode::Digit1) {
        Some(0)
    } else if keys.just_pressed(KeyCode::Digit2) {
        Some(1)
    } else if keys.just_pressed(KeyCode::Digit3) {
        Some(2)
    } else if keys.just_pressed(KeyCode::Digit4) {
        Some(3)
    } else {
        None
    };
    if let Some(i) = pick {
        state.resolved_index = Some(i);
        state.resolved = true;
    }
}

pub fn sync_ui_kit_card_visuals(
    active: Res<UiKitActiveSection>,
    state: Res<UiKitCardPickState>,
    mut q: Query<
        (
            &UiKitCardPickCard,
            &Interaction,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        With<Button>,
    >,
) {
    if active.0 != UiKitSection::CardPick {
        return;
    }
    let selected = state.resolved_index;
    for (tag, interaction, mut bg, mut border) in &mut q {
        let is_sel = selected == Some(tag.0);
        let hovered = matches!(
            *interaction,
            Interaction::Hovered | Interaction::Pressed
        );
        let border_c = if is_sel {
            CARD_BORDER_SELECTED
        } else if hovered {
            CARD_BORDER_HOVER
        } else {
            CARD_BORDER_IDLE
        };
        *bg = if is_sel {
            BackgroundColor(Color::srgba(0.16, 0.17, 0.20, 0.92))
        } else if hovered {
            BackgroundColor(CARD_BG_HOVER)
        } else {
            BackgroundColor(CARD_BG)
        };
        border.set_all(border_c);
    }
}
