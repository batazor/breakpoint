use bevy::prelude::*;

use crate::asset_loading::{AppState, in_playing_state};
use crate::ui_assets::UiAssets;
use crate::{DeferredStartup, DeferredStartupPhase};

const PANEL_BORDER: Color = Color::srgb(0.56, 0.47, 0.24);
const TRACK: Color = Color::srgb(0.19, 0.18, 0.15);
const FILL_START: Color = Color::srgb(0.92, 0.72, 0.26);
const FILL_END: Color = Color::srgb(0.78, 0.48, 0.16);
const TEXT_MAIN: Color = Color::srgb(0.95, 0.92, 0.84);
const TEXT_MUTED: Color = Color::srgb(0.72, 0.68, 0.58);

#[derive(Component)]
struct WorldgenLoadingRoot;

#[derive(Component)]
struct WorldgenStageText;

#[derive(Component)]
struct WorldgenPercentText;

#[derive(Component)]
struct WorldgenProgressFill;

pub struct WorldgenLoadingPlugin;

impl Plugin for WorldgenLoadingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                ensure_worldgen_loading_ui,
                update_worldgen_loading_ui,
                cleanup_worldgen_loading_ui,
            )
                .chain()
                .run_if(in_state(AppState::Playing))
                .run_if(in_playing_state),
        );
    }
}

fn should_show_worldgen_loading(startup: Option<Res<DeferredStartup>>) -> bool {
    !matches!(
        startup.as_deref(),
        None | Some(DeferredStartup {
            phase: DeferredStartupPhase::Done
        })
    )
}

fn ensure_worldgen_loading_ui(
    mut commands: Commands,
    ui: Res<UiAssets>,
    startup: Option<Res<DeferredStartup>>,
    existing: Query<Entity, With<WorldgenLoadingRoot>>,
) {
    if !should_show_worldgen_loading(startup) {
        return;
    }
    if !existing.is_empty() {
        return;
    }

    commands
        .spawn((
            Name::new("WorldgenLoadingRoot"),
            WorldgenLoadingRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.02, 0.04, 0.72)),
            ZIndex(50),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Percent(92.0),
                    max_width: Val::Px(520.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(22.0)),
                    row_gap: Val::Px(12.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.10, 0.12, 0.14, 0.94)),
                BorderColor::all(PANEL_BORDER),
            ))
            .with_children(|panel| {
                panel.spawn((
                    WorldgenStageText,
                    Text::new("Generating world…"),
                    TextFont {
                        font: ui.font.clone(),
                        font_size: 20.0,
                        ..default()
                    },
                    TextColor(TEXT_MAIN),
                ));
                panel.spawn((
                    WorldgenPercentText,
                    Text::new("0%"),
                    TextFont {
                        font: ui.font.clone(),
                        font_size: 16.0,
                        ..default()
                    },
                    TextColor(TEXT_MUTED),
                ));

                panel
                    .spawn((
                        Node {
                            width: Val::Px(360.0),
                            max_width: Val::Percent(92.0),
                            height: Val::Px(22.0),
                            padding: UiRect::all(Val::Px(3.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(TRACK),
                        BorderColor::all(PANEL_BORDER),
                    ))
                    .with_children(|track| {
                        track.spawn((
                            WorldgenProgressFill,
                            Node {
                                width: Val::Percent(2.0),
                                height: Val::Percent(100.0),
                                ..default()
                            },
                            BackgroundColor(FILL_START.mix(&FILL_END, 0.35)),
                        ));
                    });

                panel.spawn((
                    Text::new("Placing terrain, props, and units…"),
                    TextFont {
                        font: ui.font.clone(),
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(TEXT_MUTED),
                    TextLayout::new_with_justify(Justify::Center),
                    Node {
                        max_width: Val::Px(420.0),
                        ..default()
                    },
                ));
            });
        });
}

fn worldgen_progress_and_label(startup: &DeferredStartup) -> (f32, &'static str) {
    match startup.phase {
        DeferredStartupPhase::ShowLoadingScreen => (0.08, "Preparing world…"),
        DeferredStartupPhase::PopulateWorld => (0.35, "Generating world…"),
        DeferredStartupPhase::FinalizeWorld => (0.85, "Finalizing world…"),
        DeferredStartupPhase::Done => (1.0, "Done"),
    }
}

fn update_worldgen_loading_ui(
    time: Res<Time>,
    startup: Option<Res<DeferredStartup>>,
    mut fill_q: Query<&mut Node, With<WorldgenProgressFill>>,
    mut stage_q: Query<&mut Text, (With<WorldgenStageText>, Without<WorldgenPercentText>)>,
    mut percent_q: Query<&mut Text, (With<WorldgenPercentText>, Without<WorldgenStageText>)>,
) {
    let Some(startup) = startup.as_deref() else {
        return;
    };

    if startup.phase == DeferredStartupPhase::Done {
        return;
    }

    // Add a small animated component so the bar feels alive even for long frames.
    let (base_progress, label) = worldgen_progress_and_label(startup);
    let wobble = (time.elapsed_secs() * 2.2).sin() * 0.015;
    let progress = (base_progress + wobble).clamp(0.02, 0.98);
    let percent = (progress * 100.0).round() as i32;

    if let Ok(mut node) = fill_q.single_mut() {
        node.width = Val::Percent(progress * 100.0);
    }
    if let Ok(mut text) = stage_q.single_mut() {
        **text = label.to_string();
    }
    if let Ok(mut text) = percent_q.single_mut() {
        **text = format!("{percent}%");
    }
}

fn cleanup_worldgen_loading_ui(
    mut commands: Commands,
    startup: Option<Res<DeferredStartup>>,
    roots: Query<Entity, With<WorldgenLoadingRoot>>,
) {
    if should_show_worldgen_loading(startup) {
        return;
    }
    for entity in &roots {
        commands.entity(entity).despawn();
    }
}
