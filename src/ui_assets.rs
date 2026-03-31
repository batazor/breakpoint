use bevy::prelude::*;

pub const UI_FONT_PATH: &str = "fonts/Roboto.ttf";

#[derive(Resource, Clone)]
pub struct UiAssets {
    pub font: Handle<Font>,
    pub actor_avatar_archer: Handle<Image>,
    pub actor_avatar_lancer: Handle<Image>,
    pub actor_avatar_monk: Handle<Image>,
    pub actor_avatar_pawn: Handle<Image>,
    pub actor_avatar_warrior: Handle<Image>,
}

pub fn setup_ui_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(UiAssets {
        font: asset_server.load(UI_FONT_PATH),
        actor_avatar_archer: asset_server.load("ui/avatars/archer.png"),
        actor_avatar_lancer: asset_server.load("ui/avatars/lancer.png"),
        actor_avatar_monk: asset_server.load("ui/avatars/monk.png"),
        actor_avatar_pawn: asset_server.load("ui/avatars/pawn.png"),
        actor_avatar_warrior: asset_server.load("ui/avatars/warrior.png"),
    });
}
