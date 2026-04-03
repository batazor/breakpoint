use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_kira_audio::prelude::{Audio, AudioControl};

use crate::ui_audio::UiAudioAssets;

use super::components::{
    DevScenarioMenuCamera, DevScenarioMenuCat, DevScenarioMenuClick, DevScenarioMenuRoot,
    DevScenarioMenuAction, DevScenarioTooltipHost, DevScenarioTooltipPanel,
};
use super::constants::{DEV_SCENARIO_CAT_RIGHT_INSET, DEV_SCENARIO_CAT_TOP_FROM_CENTER};

pub(crate) fn sync_dev_scenario_cat_layout(
    window: Query<&Window, With<PrimaryWindow>>,
    mut cat: Query<&mut Transform, With<DevScenarioMenuCat>>,
) {
    let Ok(window) = window.single() else {
        return;
    };
    let half_w = window.width() * 0.5;
    let half_h = window.height() * 0.5;
    let x = half_w - DEV_SCENARIO_CAT_RIGHT_INSET;
    let y = half_h - DEV_SCENARIO_CAT_TOP_FROM_CENTER;
    for mut tf in &mut cat {
        tf.translation.x = x;
        tf.translation.y = y;
        tf.translation.z = 10.0;
    }
}

pub(crate) fn sync_dev_scenario_tooltip_visibility(
    hosts: Query<(&Interaction, &Children), With<DevScenarioTooltipHost>>,
    mut panels: Query<&mut Visibility, With<DevScenarioTooltipPanel>>,
) {
    for (interaction, children) in &hosts {
        let vis = if matches!(
            *interaction,
            Interaction::Hovered | Interaction::Pressed
        ) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        for child in children.iter() {
            if let Ok(mut v) = panels.get_mut(child) {
                *v = vis;
            }
        }
    }
}

pub(crate) fn close_dev_scenario_on_escape(
    keys: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    audio: Res<Audio>,
    sounds: Res<UiAudioAssets>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        audio.play(sounds.close.clone()).with_volume(-12.0);
        commands.trigger(DevScenarioMenuClick(DevScenarioMenuAction::Back));
    }
}

pub(crate) fn cleanup_dev_scenario_menu(
    mut commands: Commands,
    roots: Query<Entity, With<DevScenarioMenuRoot>>,
    cameras: Query<Entity, With<DevScenarioMenuCamera>>,
    cats: Query<Entity, With<DevScenarioMenuCat>>,
) {
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    for entity in &cameras {
        commands.entity(entity).despawn();
    }
    for entity in &cats {
        commands.entity(entity).despawn();
    }
}
