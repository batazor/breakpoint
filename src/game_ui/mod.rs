//! Верхняя панель и оверлеи паузы/настроек на стандартном `bevy_ui` + `UiTargetCamera`.

mod components;
mod constants;
mod pause_overlay_spawn;
mod resource_slots;
mod save_observer;
mod settings_panel_spawn;
mod setup;
mod sync_flash;
mod sync_panels;
mod sync_text;
mod sync_toolbar;
mod topbar_right_cluster;
mod topbar_strip;

pub use components::{GameTopbarRoot, SaveGameInProgress};
pub use save_observer::observe_request_save_game;
pub use setup::setup_game_ui;
pub use sync_flash::{animate_topbar_resource_flash, detect_topbar_resource_swings};
pub use sync_panels::{
    sync_dev_scenario_exit_button_visibility, sync_pause_overlay_visibility, sync_topbar_toggles,
};
pub use sync_text::sync_topbar_texts;
pub use sync_toolbar::{sync_save_button_busy, sync_toolbar_button_sprites};
