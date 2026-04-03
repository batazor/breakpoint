//! Направленная навигация по UI (стрелки / геймпад) через Bevy [`AutoDirectionalNavigation`].
//!
//! См. [документацию Bevy 0.18](https://docs.rs/bevy/0.18.0/bevy/ui/auto_directional_navigation/struct.AutoDirectionalNavigation.html).

use bevy::input_focus::directional_navigation::AutoNavigationConfig;
use bevy::math::{CompassOctant, Dir2};
use bevy::prelude::*;
use bevy::ui::auto_directional_navigation::{AutoDirectionalNavigation, AutoDirectionalNavigator};
use bevy::window::PrimaryWindow;

use crate::hud::{GamePaused, HudPointerBlock};

/// Настройки авто-графа навигации (переопределяют дефолт [`AutoNavigationConfig`] из плагина).
pub fn auto_navigation_config() -> AutoNavigationConfig {
    AutoNavigationConfig {
        min_alignment_factor: 0.1,
        max_search_distance: Some(2000.0),
        prefer_aligned: true,
    }
}

/// Стрелки: переход фокуса между элементами с [`AutoDirectionalNavigation`].
/// Первое нажатие стрелки при фокусе на окне выбирает первый подходящий виджет.
pub fn ui_auto_directional_navigate(
    paused: Res<GamePaused>,
    hud_block: Res<HudPointerBlock>,
    window: Single<Entity, With<PrimaryWindow>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut navigator: AutoDirectionalNavigator,
    navigable: Query<Entity, With<AutoDirectionalNavigation>>,
) {
    if paused.0 || hud_block.0 {
        return;
    }

    let window_e = *window;

    let arrow_up = keys.just_pressed(KeyCode::ArrowUp);
    let arrow_down = keys.just_pressed(KeyCode::ArrowDown);
    let arrow_left = keys.just_pressed(KeyCode::ArrowLeft);
    let arrow_right = keys.just_pressed(KeyCode::ArrowRight);
    let any_arrow = arrow_up || arrow_down || arrow_left || arrow_right;

    let focus = navigator.input_focus();
    let ui_has_focus = focus.is_some_and(|e| {
        e != window_e && navigable.get(e).is_ok()
    });

    if !ui_has_focus && any_arrow {
        if let Some(first) = navigable.iter().next() {
            navigator.manual_directional_navigation.focus.set(first);
        }
    }

    if !any_arrow {
        return;
    }

    let net_ew = arrow_right as i8 - arrow_left as i8;
    let net_ns = arrow_up as i8 - arrow_down as i8;
    let Some(dir) = Dir2::from_xy(net_ew as f32, net_ns as f32)
        .ok()
        .map(CompassOctant::from)
    else {
        return;
    };

    let _ = navigator.navigate(dir);
}
