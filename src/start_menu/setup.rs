use bevy::prelude::*;
use bevy_vello::prelude::{VelloLottie2d, VelloView};

use super::components::{
    StartMenuCamera, StartMenuCat, StartMenuRoot, StartMenuState,
};
use super::setup_layout::spawn_start_menu_ui;

pub(crate) fn setup_start_menu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    ui: Res<crate::ui_assets::UiAssets>,
    mut menu: ResMut<StartMenuState>,
) {
    menu.continue_available = crate::save_game::save_file_exists();
    menu.hint = if menu.continue_available {
        "Выберите действие."
    } else {
        "Нет сохранения — в игре F5, затем Continue."
    };
    menu.continue_loading = false;
    menu.selected_player = crate::factions::PlayerId(0);
    menu.open_diplomacy_on_start = false;
    menu.faction_name_overrides = std::array::from_fn(|_| String::new());

    let camera = commands
        .spawn((Camera2d, StartMenuCamera, VelloView))
        .id();

    commands.spawn((
        Name::new("StartMenuCat"),
        StartMenuCat,
        VelloLottie2d(asset_server.load("loading/loader_cat.json")),
        Transform::from_translation(Vec3::new(0.0, 0.0, 10.0)).with_scale(Vec3::splat(1.98)),
    ));

    commands
        .spawn((
            Name::new("StartMenuRoot"),
            StartMenuRoot,
            UiTargetCamera(camera),
            Pickable::IGNORE,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                ..default()
            },
        ))
        .with_children(|root| {
            spawn_start_menu_ui(root, &ui, &menu, &asset_server);
        });
}
