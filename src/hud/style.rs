use bevy::prelude::*;

use crate::ui_assets::UiAssets;

use super::ScheduleActivity;

/// Centered section header used across UI screens (e.g. Settings, New Game).
pub fn section_title(ui: &UiAssets, title: &str, accent: Color) -> impl Bundle {
    (
        Node {
            width: Val::Percent(100.0),
            margin: UiRect::top(Val::Px(6.0)),
            // A bit of extra headroom so the centered text doesn't feel cramped.
            padding: UiRect::new(Val::Px(10.0), Val::Px(10.0), Val::Px(16.0), Val::Px(6.0)),
            border: UiRect::left(Val::Px(4.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.13, 0.15, 0.17, 0.90)),
        BorderColor {
            left: accent,
            top: Color::NONE,
            right: Color::NONE,
            bottom: Color::NONE,
        },
        Text::new(title),
        TextFont {
            font: ui.font.clone(),
            font_size: 17.0,
            ..default()
        },
        TextColor(Color::srgb(0.96, 0.91, 0.77)),
        TextLayout::new_with_justify(Justify::Center),
    )
}

/// Tiny Swords–style tab: bright when pressed or hovered.
pub fn apply_tab_button_tiny_swords(
    active: bool,
    hovered: bool,
    img: &mut ImageNode,
    border: &mut BorderColor,
    ui: &UiAssets,
) {
    let bright = active || hovered;
    img.image = if bright {
        ui.ui_button_blue.clone()
    } else {
        ui.ui_button_blue_pressed.clone()
    };
    // Без цветной рамки у вкладок — только спрайт кнопки меняется.
    *border = BorderColor::all(Color::NONE);
}

pub fn apply_schedule_button_style(
    activity: ScheduleActivity,
    is_current_hour: bool,
    bg: &mut BackgroundColor,
    border: &mut BorderColor,
) {
    *bg = match activity {
        ScheduleActivity::Sleep => BackgroundColor(Color::srgba(0.16, 0.24, 0.42, 0.96)),
        ScheduleActivity::Free => BackgroundColor(Color::srgba(0.18, 0.28, 0.18, 0.96)),
        ScheduleActivity::Work => BackgroundColor(Color::srgba(0.26, 0.18, 0.09, 0.94)),
    };
    *border = if is_current_hour {
        BorderColor::all(Color::srgb(0.55, 0.62, 0.74))
    } else if matches!(activity, ScheduleActivity::Sleep) {
        BorderColor::all(Color::srgb(0.56, 0.74, 0.98))
    } else if matches!(activity, ScheduleActivity::Free) {
        BorderColor::all(Color::srgb(0.54, 0.84, 0.54))
    } else {
        BorderColor::all(Color::srgb(0.36, 0.30, 0.24))
    };
}

pub fn schedule_button_label(
    hour: usize,
    activity: ScheduleActivity,
    is_current_hour: bool,
) -> String {
    format!(
        "{}{:02}\n{}",
        if is_current_hour { ">" } else { "" },
        hour,
        activity.label()
    )
}
