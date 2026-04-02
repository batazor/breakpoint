use bevy::prelude::*;

/// Путь к шрифту HUD (дублируется в `asset_loading::UiAssetCollection`).
#[allow(dead_code)]
pub const UI_FONT_PATH: &str = "fonts/Roboto.ttf";

/// 9-slice: кнопки и ленты **192×64** (три колонки по 64px).
pub fn ts_slicer_3slides_192x64() -> TextureSlicer {
    // Углы ~52px + вертикальные полосы потолще, чтобы центр не «ломал» декор.
    TextureSlicer {
        border: BorderRect::from([52., 52., 16., 16.]),
        center_scale_mode: SliceScaleMode::Stretch,
        sides_scale_mode: SliceScaleMode::Stretch,
        max_corner_scale: 1.0,
    }
}

/// 9-slice: ленты **256×64** (64 + 128 + 64 по ширине).
pub fn ts_slicer_3slides_256x64() -> TextureSlicer {
    TextureSlicer {
        border: BorderRect::from([56., 56., 12., 12.]),
        center_scale_mode: SliceScaleMode::Stretch,
        sides_scale_mode: SliceScaleMode::Stretch,
        max_corner_scale: 1.0,
    }
}

/// 9-slice: панель **Banner_Connection_Left** 149×130.
pub fn ts_slicer_banner_connection_left() -> TextureSlicer {
    TextureSlicer {
        border: BorderRect::from([34., 34., 26., 26.]),
        center_scale_mode: SliceScaleMode::Stretch,
        sides_scale_mode: SliceScaleMode::Stretch,
        max_corner_scale: 1.0,
    }
}

/// 9-slice: **Banner_Connection_Down** 192×192 (углы ~48px).
pub fn ts_slicer_banner_connection_down() -> TextureSlicer {
    TextureSlicer {
        border: BorderRect::all(48.0),
        center_scale_mode: SliceScaleMode::Stretch,
        sides_scale_mode: SliceScaleMode::Stretch,
        max_corner_scale: 1.0,
    }
}

#[derive(Resource, Clone)]
pub struct UiAssets {
    pub font: Handle<Font>,
    pub ui_banner_connection_left: Handle<Image>,
    /// Нижний баннер и узкая синяя лента — под будущие акценты в HUD.
    #[allow(dead_code)]
    pub ui_banner_connection_down: Handle<Image>,
    pub ui_button_blue: Handle<Image>,
    pub ui_button_blue_pressed: Handle<Image>,
    pub ui_ribbon_yellow: Handle<Image>,
    pub ui_ribbon_blue_large: Handle<Image>,
    #[allow(dead_code)]
    pub ui_ribbon_blue: Handle<Image>,
    pub slicer_button_blue: TextureSlicer,
    pub slicer_banner_left: TextureSlicer,
    #[allow(dead_code)]
    pub slicer_banner_down: TextureSlicer,
    pub slicer_ribbon_256: TextureSlicer,
    #[allow(dead_code)]
    pub slicer_ribbon_192: TextureSlicer,
    pub actor_avatar_archer: Handle<Image>,
    pub actor_avatar_lancer: Handle<Image>,
    pub actor_avatar_monk: Handle<Image>,
    pub actor_avatar_pawn: Handle<Image>,
    pub actor_avatar_warrior: Handle<Image>,
    pub actor_focus_camera_icon: Handle<Image>,
    pub hud_meat: Handle<Image>,
    pub hud_wood: Handle<Image>,
    pub hud_stone: Handle<Image>,
    pub hud_gold: Handle<Image>,
    pub hud_gold_highlight: Handle<Image>,
}
