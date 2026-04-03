//! Экранный HUD: запасы выбранного игрока.

pub mod actor_panel;
pub mod combat_dev_spawn;
pub mod context_menu;
pub mod faction_panel;
pub mod helpers;
pub mod resource_modal;
pub mod resources_setup;
pub mod setup;
pub mod style;
pub mod tooltip;
pub mod trade_modal;

pub use resources_setup::{ResourcesBarOptions, build_resources_bar};
pub use setup::{ActorPanelOptions, build_actor_panel, setup_hud};

use crate::{
    animals::{Animal, AnimalKind},
    buildings::{
        Building, BuildingLevel, ConstructionPlacementState, HouseResidence, StationedAt,
        TowerWatchpost, castle_storage_capacity, highest_castle_level_for_owner,
    },
    dialogue::NpcDialogueRunner,
    gold::SelectedGoldMine,
    inventory::{EquippedTool, Inventory, ItemStack},
    npcs::{
        Npc, NpcAge, NpcGender, NpcRole, NpcSkills, ResidentOf, ScheduleActivity, Sleep,
        WorkSchedule,
    },
    resources::{
        Faction, FactionDiplomacy, FactionPower, MatchSetup, Player, PlayerId, Stockpile,
        effective_ai_relation_score_between, effective_ai_status_between,
    },
    time_of_day::{GameClock, GameSpeedPreset},
    ui_assets::UiAssets,
};
use bevy::{
    input::mouse::{MouseScrollUnit, MouseWheel},
    prelude::*,
    ui::Checked,
};
use bevy_ui_widgets::SetChecked;
use bevy_yarnspinner::prelude::DialogueRunner;

pub(crate) const HUD_FOOD_ICON_SIZE: f32 = 34.0;
/// Иконка золота: спрайт в ассете мельче еды/дерева — в UI даём ~3× к «натуральному» размеру,
/// но в той же строке и кнопке, что и остальные ресурсы (`HUD_RESOURCES_ROW_HEIGHT`).
pub(crate) const HUD_GOLD_ICON_SIZE: f32 = HUD_FOOD_ICON_SIZE;
const HUD_GOLD_HIGHLIGHT_FRAMES: usize = 6;
const HUD_GOLD_HIGHLIGHT_FPS: f32 = 4.0;
/// Вертикальный и «базовый» отступ пергаментных панелей.
pub(crate) const HUD_PANEL_PADDING: f32 = 14.0;
/// Горизонтальный отступ контента от левого края среза баннера (пергамент / левая рамка).
pub(crate) const HUD_PARCHMENT_INSET_LEFT: f32 = 48.0;
/// Горизонтальный отступ от правого края панели.
pub(crate) const HUD_PARCHMENT_INSET_RIGHT: f32 = 22.0;
/// Горизонтальный паддинг строк списков (Members, Diplomacy, кнопки вкладок и т.п.).
pub(crate) const HUD_PARCHMENT_ROW_INSET_X: f32 = 12.0;
/// Левый отступ текста на декоративной ленте.
pub(crate) const HUD_RIBBON_TEXT_INSET_LEFT: f32 = 80.0;
/// Верхний отступ текста на ленте.
pub(crate) const HUD_RIBBON_TEXT_INSET_TOP: f32 = 10.0;

#[inline]
pub(crate) fn hud_ribbon_label_padding() -> UiRect {
    UiRect::new(
        Val::Px(HUD_RIBBON_TEXT_INSET_LEFT),
        Val::Px(12.0),
        Val::Px(HUD_RIBBON_TEXT_INSET_TOP),
        Val::Px(6.0),
    )
}
/// Горизонтальная позиция иконки в строке ресурсов (кнопка еды/дерева/…).
pub(crate) const HUD_RESOURCE_ROW_ICON_LEFT: f32 = 12.0;

#[inline]
pub(crate) fn hud_parchment_padding(top: f32, bottom: f32) -> UiRect {
    UiRect {
        left: Val::Px(HUD_PARCHMENT_INSET_LEFT),
        right: Val::Px(HUD_PARCHMENT_INSET_RIGHT),
        top: Val::Px(top),
        bottom: Val::Px(bottom),
    }
}
const HUD_ROW_MIN_WIDTH: f32 = 188.0;
/// Минимальная высота кнопок Tiny Swords (спрайт ~43px).
pub(crate) const HUD_UI_BUTTON_MIN_HEIGHT: f32 = 43.0;
/// Высота строк ресурсов / Dev Mode в левой колонке (выше стандартной кнопки, чтобы текст не обрезался).
pub(crate) const HUD_RESOURCES_ROW_HEIGHT: f32 = 54.0;
/// Лента заголовка «Ресурсы» — выше обычной, чтобы заголовок не прилипал к краям.
pub(crate) const HUD_RESOURCES_RIBBON_HEIGHT: f32 = 52.0;
/// Отступ текста от правого края иконки в строке ресурса (было 14).
pub(crate) const HUD_RESOURCE_TEXT_GAP_AFTER_ICON: f32 = 24.0;
/// Высота декоративной ленты (256×64, 9-slice по ширине).
pub(crate) const HUD_RIBBON_HEIGHT: f32 = 40.0;
const HUD_ROW_FONT_SIZE: f32 = 20.0;
const HUD_GOLD_FONT_SIZE: f32 = 20.0;
const HUD_MODAL_WIDTH: f32 = 320.0;
const ACTOR_PANEL_WIDTH: f32 = 360.0;
const ACTOR_PREVIEW_SIZE: f32 = 120.0;
const ACTOR_RELATION_ROWS: usize = 16;
const FACTION_PANEL_WIDTH: f32 = 448.0;
const FACTION_PANEL_MARGIN: f32 = 12.0;
/// Левая колонка «Ресурсы» не ниже этой высоты (чтобы не перекрывать панель фракции).
pub(crate) const HUD_RESOURCES_MAX_HEIGHT: f32 = 340.0;
/// Верх панели фракции (ниже блока ресурсов).
pub(crate) const FACTION_PANEL_TOP_OFFSET: f32 = 380.0;
const FACTION_MEMBER_ROWS: usize = 12;
const FACTION_DIPLOMACY_ROWS: usize = 8;
const CONSTRUCTION_TILE_WIDTH: f32 = 180.0;
const CONSTRUCTION_TILE_HEIGHT: f32 = 116.0;
const ACTOR_INVENTORY_SLOTS: usize = 12;

/// Текст на светлом пергаменте / ленте (контраст со светлым фоном).
pub(crate) const HUD_TEXT_PARCHMENT_TITLE: Color = Color::srgb(0.14, 0.09, 0.05);
pub(crate) const HUD_TEXT_PARCHMENT_BODY: Color = Color::srgb(0.26, 0.20, 0.13);
pub(crate) const HUD_TEXT_PARCHMENT_MUTED: Color = Color::srgb(0.36, 0.29, 0.20);
/// Подписи на каменных кнопках Tiny Swords.
pub(crate) const HUD_TEXT_STONE_BUTTON: Color = Color::srgb(0.93, 0.88, 0.78);
/// Текст на тёмных строках списков (Members / Diplomacy).
pub(crate) const HUD_TEXT_ON_DARK_ROW: Color = HUD_TEXT_STONE_BUTTON;

/// Тень для светлого текста (камень/крем) поверх карты и полупрозрачных панелей.
#[inline]
pub(crate) fn hud_text_shadow_light_fg() -> TextShadow {
    TextShadow {
        offset: Vec2::new(1.25, 1.25),
        color: Color::srgba(0.0, 0.0, 0.0, 0.55),
    }
}

/// Лёгкая тень для тёмного пергаментного текста на светлом фоне.
#[inline]
pub(crate) fn hud_text_shadow_dark_fg() -> TextShadow {
    TextShadow {
        offset: Vec2::new(1.0, 1.0),
        color: Color::srgba(0.1, 0.08, 0.05, 0.35),
    }
}

#[derive(Resource, Clone, Copy, Default)]
pub struct DeveloperMode(pub bool);

/// Какой `PlayerId` показывать (заглушка до выбора игрока / сети).
#[derive(Resource, Clone, Copy, Default)]
pub struct LocalPlayerId(pub u32);

/// Маркер корней UI, созданных для экрана теста UI-kit, чтобы корректно удалить их при выходе.
#[derive(Component)]
pub struct UiKitTestOwned;

/// Демо-тип NPC на экране UI-kit (панель «Персонаж»): селект + запрос описания у Python-сервиса.
#[derive(Resource, Clone, Copy)]
pub struct UiKitDemoNpcKind(pub crate::npcs::NpcKind);

impl Default for UiKitDemoNpcKind {
    fn default() -> Self {
        Self(crate::npcs::NpcKind::Settler)
    }
}

#[derive(Component)]
pub struct UiKitNpcKindButton(pub crate::npcs::NpcKind);

#[derive(Component)]
pub struct UiKitNpcKindButtonLabel(pub crate::npcs::NpcKind);

/// Подписи кнопок выбора типа NPC (HUD и экран UI-kit).
pub fn ui_kit_npc_kind_button_label(kind: crate::npcs::NpcKind) -> &'static str {
    use crate::npcs::NpcKind;
    match kind {
        NpcKind::Settler => "Settler",
        NpcKind::Archer => "Archer",
        NpcKind::Lancer => "Lancer",
        NpcKind::Monk => "Monk",
        NpcKind::Goblin => "Goblin",
        NpcKind::Warrior => "Warrior",
        NpcKind::Barrel => "Barrel",
        NpcKind::Tnt => "TNT",
        NpcKind::Torch => "Torch",
    }
}

#[derive(Component)]
pub struct HudResourcesRoot;

#[derive(Component)]
pub struct UiPointerBlocker;

#[derive(Component)]
pub struct HudScrollArea;

#[derive(Resource, Default)]
pub struct HudPointerBlock(pub bool);

/// Панель квеста открыта — блокируем клики/ховер по миру (см. `update_hud_pointer_block`).
#[derive(Resource, Default)]
pub struct QuestHudBlocksWorld(pub bool);

/// Верхняя панель: фракция и мини-настройки.
#[derive(Resource, Default, Clone, Copy)]
pub struct GameTopbarState {
    pub faction_open: bool,
    pub settings_open: bool,
}

/// Пауза геймплея (ESC): затемнение и оверлей; время и логика мира останавливаются.
#[derive(Resource, Default)]
pub struct GamePaused(pub bool);

/// Маркер кнопок топбара с 9-slice Tiny Swords (см. `sync_toolbar_button_sprites`).
#[derive(Component)]
pub struct TsToolbarButton;

/// Подсветка выбранной скорости игры на кнопке топбара.
#[derive(Component)]
pub struct TsSpeedPreset(pub GameSpeedPreset);

/// Кнопка с переключением спрайта Tiny Swords (тёмный idle, светлый hover).
#[derive(Component)]
pub struct HudTinySwordsBlueButton;

pub fn update_tiny_swords_blue_buttons(
    mut q: Query<
        (&Interaction, &mut ImageNode),
        (
            With<Button>,
            With<HudTinySwordsBlueButton>,
            Changed<Interaction>,
        ),
    >,
    ui: Res<UiAssets>,
) {
    for (interaction, mut img) in &mut q {
        img.image = match *interaction {
            Interaction::Hovered | Interaction::Pressed => ui.ui_button_blue.clone(),
            Interaction::None => ui.ui_button_blue_pressed.clone(),
        };
    }
}

#[derive(Component)]
pub struct HudFoodText;

#[derive(Component)]
pub struct HudWoodText;

#[derive(Component)]
pub struct HudStoneText;

#[derive(Component)]
pub struct HudGoldText;

#[derive(Component)]
pub struct HudGoldHighlight;

#[derive(Component)]
pub struct HudGoldHighlightAnim {
    timer: Timer,
}

#[derive(Component)]
pub struct DevModeToggleButton;

#[derive(Component)]
pub struct DevModeToggleText;

/// Подпись «Dev Mode» на верхней панели ([`Text`]).
#[derive(Component)]
pub struct TopbarDevModeText;

#[derive(Component)]
pub struct GameTimeText;

#[derive(Component, Clone, Copy)]
pub struct GameSpeedButton(pub GameSpeedPreset);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FactionPanelTab {
    #[default]
    Construction,
    Members,
    Diplomacy,
}

#[derive(Resource, Clone)]
pub struct FactionPanelState {
    pub tab: FactionPanelTab,
    pub member_targets: Vec<Option<Entity>>,
    pub selected_member: Option<Entity>,
}

impl Default for FactionPanelState {
    fn default() -> Self {
        Self {
            tab: FactionPanelTab::Construction,
            member_targets: vec![None; FACTION_MEMBER_ROWS],
            selected_member: None,
        }
    }
}

#[derive(Resource, Default, Clone, Copy)]
pub struct SelectedActor(pub Option<Entity>);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ActorPanelTab {
    #[default]
    Overview,
    Inventory,
    Relations,
    Schedule,
}

#[derive(Resource, Clone)]
pub struct ActorPanelState {
    pub tab: ActorPanelTab,
    pub relation_targets: Vec<Option<Entity>>,
}

impl Default for ActorPanelState {
    fn default() -> Self {
        Self {
            tab: ActorPanelTab::Overview,
            relation_targets: vec![None; ACTOR_RELATION_ROWS],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HudResourceKind {
    Food,
    Wood,
    Stone,
    Gold,
}

/// Запрос открыть модалку правки склада (клик по цифрам в топбаре).
#[derive(Event, Clone, Copy)]
pub struct DevOpenResourceEdit(pub HudResourceKind);

impl HudResourceKind {
    const fn label(self) -> &'static str {
        match self {
            HudResourceKind::Food => "Food",
            HudResourceKind::Wood => "Wood",
            HudResourceKind::Stone => "Stone",
            HudResourceKind::Gold => "Gold",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum ModalEditTarget {
    Resource(HudResourceKind),
    Relation { owner: Entity, target: Entity },
}

#[derive(Resource, Default, Clone)]
pub struct ResourceEditModalState {
    pub open: bool,
    pub target: Option<ModalEditTarget>,
    pub draft: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TradeMode {
    #[default]
    Exchange,
    Trade,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TradePartySide {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TradeSlotArea {
    Inventory,
    Offer,
}

#[derive(Clone, Copy, Debug)]
pub struct TradeDraggedStack {
    pub side: TradePartySide,
    pub area: TradeSlotArea,
    pub index: usize,
    pub stack: ItemStack,
}

#[derive(Resource, Clone, Default)]
pub struct TradeModalState {
    pub open: bool,
    pub left_actor: Option<Entity>,
    pub right_actor: Option<Entity>,
    pub mode: TradeMode,
    pub left_inventory_slots: Vec<Option<ItemStack>>,
    pub right_inventory_slots: Vec<Option<ItemStack>>,
    pub left_offer_slots: Vec<Option<ItemStack>>,
    pub right_offer_slots: Vec<Option<ItemStack>>,
    pub left_max_slots: usize,
    pub right_max_slots: usize,
    pub left_max_stack: u32,
    pub right_max_stack: u32,
    pub dragged: Option<TradeDraggedStack>,
    pub status_message: String,
}

#[derive(Resource, Default, Clone, Copy)]
pub struct NpcContextMenuState {
    pub open: bool,
    pub actor: Option<Entity>,
    pub owner: Option<PlayerId>,
    pub cell: Option<IVec2>,
    pub crop: Option<Entity>,
    pub screen_pos: Vec2,
}

#[derive(Component)]
pub struct HudResourceButton(pub HudResourceKind);

#[derive(Component)]
pub struct ResourceEditModalRoot;

#[derive(Component)]
pub struct ResourceEditModalTitle;

#[derive(Component)]
pub struct ResourceEditModalValue;

#[derive(Component)]
pub struct ResourceEditModalHelp;

#[derive(Component)]
pub struct ResourceEditApplyButton;

#[derive(Component)]
pub struct ResourceEditCancelButton;

#[derive(Component)]
pub struct TradeModalRoot;

#[derive(Component)]
pub struct TradeModalTitle;

#[derive(Component)]
pub struct TradeModalStatus;

#[derive(Component)]
pub struct TradeDragPreview;

#[derive(Component)]
pub struct TradeDragPreviewText;

#[derive(Component)]
pub struct TradeConfirmButton;

#[derive(Component)]
pub struct TradeConfirmButtonText;

#[derive(Component)]
pub struct TradeCancelButton;

#[derive(Component, Clone, Copy)]
pub struct TradeSlotButton {
    pub side: TradePartySide,
    pub area: TradeSlotArea,
    pub index: usize,
}

#[derive(Component)]
pub struct TradeSlotText;

#[derive(Component)]
pub struct NpcContextMenuRoot;

#[derive(Component)]
pub struct NpcContextMenuTitle;

#[derive(Component)]
pub struct NpcContextMenuCampfireButton;

#[derive(Component)]
pub struct NpcContextMenuHarvestButton;

#[derive(Component)]
pub struct ActorPanelRoot;

#[derive(Component)]
pub struct ActorPanelTitle;

#[derive(Component)]
pub struct ActorPanelBody;

#[derive(Component)]
pub struct ActorOverviewRoot;

#[derive(Component)]
pub struct ActorPreviewRoot;

#[derive(Component)]
pub struct ActorPreviewImage;

#[derive(Component)]
pub struct ActorFocusCameraButton;

#[derive(Component)]
pub struct ActorDialogueButton;

#[derive(Component)]
pub struct ActorInventoryRoot;

#[derive(Component)]
pub struct ActorInventoryText;

#[derive(Component)]
pub struct HudHorizontalScrollArea;

#[derive(Component)]
pub struct ActorInventoryGrid;

#[derive(Component)]
pub struct ActorInventorySlot(pub usize);

#[derive(Component, Clone, Copy)]
pub struct ActorInventorySlotText(pub usize);

#[derive(Component, Clone, Copy)]
pub struct ActorInventorySlotButton(pub usize);

#[derive(Component, Clone, Copy)]
pub struct ActorInventorySlotIcon(pub usize);

#[derive(Component)]
pub struct ActorInventoryDragPreview;

#[derive(Component)]
pub struct ActorInventoryDragPreviewIcon;

#[derive(Component)]
pub struct ActorInventoryDragPreviewText;

#[derive(Component)]
pub struct ActorRelationsRoot;

#[derive(Component)]
pub struct ActorScheduleRoot;

#[derive(Component, Clone, Copy)]
pub struct ActorScheduleHourButton(pub usize);

#[derive(Component, Clone, Copy)]
pub struct ActorScheduleHourLabel(pub usize);

#[derive(Component)]
pub struct ActorRelationEmptyText;

#[derive(Component, Clone, Copy)]
pub struct ActorPanelTabButton(pub ActorPanelTab);

#[derive(Component, Clone, Copy)]
pub struct ActorRelationRow(pub usize);

#[derive(Component, Clone, Copy)]
pub struct ActorRelationRowText(pub usize);

#[derive(Component)]
pub struct FactionPanelRoot;

#[derive(Component)]
pub struct FactionTitleText;

#[derive(Component)]
pub struct FactionStartProfileText;

#[derive(Component)]
pub struct FactionDescriptionText;

#[derive(Component, Clone, Copy)]
pub struct FactionTabButton(pub FactionPanelTab);

#[derive(Component)]
pub struct FactionConstructionRoot;

#[derive(Component)]
pub struct FactionConstructionCardsRoot;

#[derive(Component, Clone, Copy)]
pub struct FactionConstructionButton(pub crate::buildings::BuildingKind);

#[derive(Component)]
pub struct FactionMembersRoot;

#[derive(Component)]
pub struct FactionMembersEmptyText;

#[derive(Component, Clone, Copy)]
pub struct FactionMemberRow(pub usize);

#[derive(Component, Clone, Copy)]
pub struct FactionMemberRowText(pub usize);

#[derive(Component)]
pub struct FactionMemberScheduleTitle;

#[derive(Component)]
pub struct FactionDiplomacyRoot;

#[derive(Component)]
pub struct FactionDiplomacyEmptyText;

#[derive(Component, Clone, Copy)]
pub struct FactionDiplomacyRow(pub usize);

#[derive(Component, Clone, Copy)]
pub struct FactionDiplomacyRowText(pub usize);

#[derive(Component, Clone, Copy)]
pub struct FactionScheduleHourButton(pub usize);

#[derive(Component, Clone, Copy)]
pub struct FactionScheduleHourLabel(pub usize);

pub fn update_hud_pointer_block(
    mut block: ResMut<HudPointerBlock>,
    paused: Res<GamePaused>,
    quest_world_block: Res<QuestHudBlocksWorld>,
    all_interactions: Query<&Interaction, With<UiPointerBlocker>>,
    mut modal_vis_q: ParamSet<(
        Query<&Visibility, With<ResourceEditModalRoot>>,
        Query<&Visibility, With<TradeModalRoot>>,
    )>,
    runner_res: Res<NpcDialogueRunner>,
    runners: Query<&DialogueRunner>,
) {
    let resource_modal_open = modal_vis_q
        .p0()
        .single()
        .is_ok_and(|visibility| *visibility != Visibility::Hidden);
    let trade_modal_open = modal_vis_q
        .p1()
        .single()
        .is_ok_and(|visibility| *visibility != Visibility::Hidden);

    let dialogue_blocks_world = runner_res
        .0
        .and_then(|entity| runners.get(entity).ok())
        .is_some_and(|runner| runner.is_running());

    block.0 = paused.0
        || resource_modal_open
        || trade_modal_open
        || dialogue_blocks_world
        || quest_world_block.0
        || all_interactions
            .iter()
            .any(|interaction| matches!(*interaction, Interaction::Hovered | Interaction::Pressed));
}

pub fn close_world_hud_on_escape(
    keys: Res<ButtonInput<KeyCode>>,
    modal: Res<ResourceEditModalState>,
    mut topbar: ResMut<GameTopbarState>,
    mut paused: ResMut<GamePaused>,
    mut trade_modal: ResMut<TradeModalState>,
    mut context_menu: ResMut<NpcContextMenuState>,
    mut selected_actor: ResMut<SelectedActor>,
    mut selected_building: ResMut<crate::buildings::SelectedBuilding>,
    mut selected_gold_mine: ResMut<crate::gold::SelectedGoldMine>,
) {
    if !keys.just_pressed(KeyCode::Escape) {
        return;
    }
    // Модалка ресурсов (dev) закрывается в `edit_resource_modal_keyboard` позже в том же кадре.
    if modal.open {
        return;
    }

    if topbar.faction_open {
        topbar.faction_open = false;
        return;
    }
    if topbar.settings_open {
        topbar.settings_open = false;
        return;
    }

    if trade_modal.open {
        *trade_modal = TradeModalState::default();
        return;
    }

    if context_menu.open {
        *context_menu = NpcContextMenuState::default();
        return;
    }

    if paused.0 {
        paused.0 = false;
        return;
    }

    paused.0 = true;
    topbar.faction_open = false;
    topbar.settings_open = false;
    selected_actor.0 = None;
    selected_building.0 = None;
    selected_gold_mine.0 = None;
}

pub fn scroll_hud_panels(
    mut mouse_wheel: MessageReader<MouseWheel>,
    mut q: Query<(&Interaction, &Node, &ComputedNode, &mut ScrollPosition), With<HudScrollArea>>,
    mut horizontal_q: Query<
        (&Interaction, &Node, &ComputedNode, &mut ScrollPosition),
        (With<HudHorizontalScrollArea>, Without<HudScrollArea>),
    >,
) {
    let mut delta = Vec2::ZERO;
    for wheel in mouse_wheel.read() {
        let mut event_delta = -Vec2::new(wheel.x, wheel.y);
        if wheel.unit == MouseScrollUnit::Line {
            event_delta *= 24.0;
        }
        delta += event_delta;
    }

    if delta == Vec2::ZERO {
        return;
    }

    for (interaction, node, computed, mut scroll) in &mut q {
        if !matches!(*interaction, Interaction::Hovered | Interaction::Pressed) {
            continue;
        }
        let max_offset =
            (computed.content_size() - computed.size()) * computed.inverse_scale_factor();
        if node.overflow.y == OverflowAxis::Scroll && max_offset.y > 0.0 {
            scroll.y = (scroll.y + delta.y).clamp(0.0, max_offset.y);
            break;
        }
    }

    for (interaction, node, computed, mut scroll) in &mut horizontal_q {
        if !matches!(*interaction, Interaction::Hovered | Interaction::Pressed) {
            continue;
        }
        let max_offset =
            (computed.content_size() - computed.size()) * computed.inverse_scale_factor();
        if node.overflow.x == OverflowAxis::Scroll && max_offset.x > 0.0 {
            let x_delta = if delta.x.abs() > f32::EPSILON {
                delta.x
            } else {
                delta.y
            };
            scroll.x = (scroll.x + x_delta).clamp(0.0, max_offset.x);
            break;
        }
    }
}

pub fn animate_hud_gold_icon(
    time: Res<Time>,
    mut q: Query<(&mut HudGoldHighlightAnim, &mut ImageNode), With<HudGoldHighlight>>,
) {
    for (mut anim, mut image) in &mut q {
        anim.timer.tick(time.delta());
        if !anim.timer.just_finished() {
            continue;
        }
        let Some(atlas) = image.texture_atlas.as_mut() else {
            continue;
        };
        atlas.index = (atlas.index + 1) % HUD_GOLD_HIGHLIGHT_FRAMES;
    }
}

pub fn update_hud_resources(
    local: Res<LocalPlayerId>,
    stock: Query<(&PlayerId, &Stockpile), Changed<Stockpile>>,
    castles: Query<(&PlayerId, &Building, &BuildingLevel), With<Building>>,
    mut text_q: ParamSet<(
        Query<&mut Text, With<HudFoodText>>,
        Query<&mut Text, With<HudWoodText>>,
        Query<&mut Text, With<HudStoneText>>,
        Query<&mut Text, With<HudGoldText>>,
    )>,
) {
    let Some((_, sp)) = stock.iter().find(|(id, _)| id.0 == local.0) else {
        return;
    };
    let owner = PlayerId(local.0);
    let castle_level = highest_castle_level_for_owner(owner, &castles);
    let cap = if castle_level == 0 {
        None
    } else {
        Some(castle_storage_capacity(castle_level))
    };
    let food_value = cap.map_or_else(
        || format!("{}", sp.food),
        |cap| format!("{} / {}", sp.food, cap),
    );
    let wood_value = cap.map_or_else(
        || format!("{}", sp.wood),
        |cap| format!("{} / {}", sp.wood, cap),
    );
    let stone_value = cap.map_or_else(
        || format!("{}", sp.stone),
        |cap| format!("{} / {}", sp.stone, cap),
    );
    let gold_value = format!("{}", sp.gold);

    {
        let mut food_q = text_q.p0();
        let Ok(mut food_text) = food_q.single_mut() else {
            return;
        };
        **food_text = food_value;
    }
    {
        let mut wood_q = text_q.p1();
        let Ok(mut wood_text) = wood_q.single_mut() else {
            return;
        };
        **wood_text = wood_value;
    }
    {
        let mut stone_q = text_q.p2();
        let Ok(mut stone_text) = stone_q.single_mut() else {
            return;
        };
        **stone_text = stone_value;
    }
    {
        let mut gold_q = text_q.p3();
        let Ok(mut gold_text) = gold_q.single_mut() else {
            return;
        };
        **gold_text = gold_value;
    }
}

pub fn handle_dev_mode_toggle(
    mut dev_mode: ResMut<DeveloperMode>,
    q: Query<Has<Checked>, (Changed<Checked>, With<DevModeToggleButton>)>,
) {
    for checked in &q {
        dev_mode.0 = checked;
    }
}

pub fn update_dev_mode_label(
    dev_mode: Res<DeveloperMode>,
    mut commands: Commands,
    checkbox_q: Query<(Entity, Has<Checked>), With<DevModeToggleButton>>,
    mut set: ParamSet<(
        Query<&mut Text, With<DevModeToggleText>>,
        Query<&mut Text, With<TopbarDevModeText>>,
    )>,
    mut last_on: Local<Option<bool>>,
) {
    if *last_on == Some(dev_mode.0) {
        return;
    }
    *last_on = Some(dev_mode.0);

    if let Ok((entity, has_checked)) = checkbox_q.single() {
        if has_checked != dev_mode.0 {
            commands.trigger(SetChecked {
                entity,
                checked: dev_mode.0,
            });
        }
    }

    let label = if dev_mode.0 {
        "Dev Mode: On"
    } else {
        "Dev Mode: Off"
    };
    for mut text in &mut set.p0() {
        **text = label.to_string();
    }
    for mut t2 in &mut set.p1() {
        **t2 = label.to_string();
    }
}

pub fn update_game_time_text(
    clock: Res<GameClock>,
    mut q: Query<&mut Text, With<GameTimeText>>,
) {
    if !clock.is_changed() {
        return;
    }
    let Ok(mut text) = q.single_mut() else {
        return;
    };
    **text = clock.format_label();
}
