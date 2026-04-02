//! ECS-предметы и инвентари сущностей.

#![allow(dead_code)]

use bevy::prelude::*;
use game_types::Hp;
use strum::EnumMessage;
use strum_macros::{EnumIter, EnumMessage};

use crate::npcs::{Hunger, Npc};
use crate::resources::{Player, PlayerId, Stockpile};
use crate::{
    buildings::{Building, BuildingLevel, castle_storage_capacity, highest_castle_level_for_owner},
    game_audio::GameplayAudioEvent,
    map::YSort,
};

pub const DEFAULT_ITEM_MAX_STACK: u32 = 999;
pub const NPC_ITEM_PICKUP_RANGE: f32 = 32.0 * 1.2;
const WORLD_ITEM_SIZE: f32 = 16.0;
const WORLD_ITEM_BASE_Z: f32 = 1.58;
const WORLD_ITEM_HP: u32 = 20;

#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Hash,
    EnumMessage,
    EnumIter,
    serde::Serialize,
    serde::Deserialize,
)]
pub enum ItemKind {
    #[strum(message = "Food")]
    Food,
    #[strum(message = "Carrot Sprout")]
    CarrotSapling,
    #[strum(message = "Eggplant Sprout")]
    EggplantSapling,
    #[strum(message = "Pumpkin Sprout")]
    PumpkinSapling,
    #[strum(message = "Tomato Sprout")]
    TomatoSapling,
    #[strum(message = "Pepper Sprout")]
    PepperSapling,
    #[strum(message = "Cabbage Sprout")]
    CabbageSapling,
    #[strum(message = "Lettuce Sprout")]
    LettuceSapling,
    #[strum(message = "Wood")]
    Wood,
    #[strum(message = "Stone")]
    Stone,
    #[strum(message = "Gold")]
    Gold,
    #[strum(message = "Skull")]
    Skull,
    #[strum(message = "Arrow")]
    Arrow,
    #[strum(message = "Dynamite")]
    Dynamite,
    #[strum(message = "Hammer")]
    Hammer,
    #[strum(message = "Axe")]
    Axe,
    #[strum(message = "Sword")]
    Sword,
    #[strum(message = "Pickaxe")]
    Pickaxe,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolKind {
    Hammer,
    Axe,
    Sword,
    Pickaxe,
}

#[derive(Clone, Copy, Debug)]
pub struct ToolSpec {
    pub kind: ToolKind,
    pub build_speed_multiplier: f32,
    pub combat_damage: u32,
    pub cooldown_secs: f32,
    pub can_mine_mountains: bool,
}

impl ItemKind {
    pub fn label(self) -> &'static str {
        self.get_message()
            .expect("ItemKind message must be defined")
    }

    pub const fn max_stack(self) -> u32 {
        match self {
            ItemKind::Food
            | ItemKind::CarrotSapling
            | ItemKind::EggplantSapling
            | ItemKind::PumpkinSapling
            | ItemKind::TomatoSapling
            | ItemKind::PepperSapling
            | ItemKind::CabbageSapling
            | ItemKind::LettuceSapling
            | ItemKind::Wood
            | ItemKind::Stone
            | ItemKind::Gold
            | ItemKind::Arrow
            | ItemKind::Dynamite => DEFAULT_ITEM_MAX_STACK,
            ItemKind::Hammer
            | ItemKind::Axe
            | ItemKind::Sword
            | ItemKind::Pickaxe
            | ItemKind::Skull => 1,
        }
    }

    pub const fn tool_spec(self) -> Option<ToolSpec> {
        match self {
            ItemKind::Hammer => Some(ToolSpec {
                kind: ToolKind::Hammer,
                build_speed_multiplier: 1.45,
                combat_damage: 5,
                cooldown_secs: 1.0,
                can_mine_mountains: false,
            }),
            ItemKind::Axe => Some(ToolSpec {
                kind: ToolKind::Axe,
                build_speed_multiplier: 1.0,
                combat_damage: 16,
                cooldown_secs: 1.95,
                can_mine_mountains: false,
            }),
            ItemKind::Sword => Some(ToolSpec {
                kind: ToolKind::Sword,
                build_speed_multiplier: 1.0,
                combat_damage: 10,
                cooldown_secs: 1.1,
                can_mine_mountains: false,
            }),
            ItemKind::Pickaxe => Some(ToolSpec {
                kind: ToolKind::Pickaxe,
                build_speed_multiplier: 1.0,
                combat_damage: 9,
                cooldown_secs: 2.15,
                can_mine_mountains: true,
            }),
            ItemKind::Food
            | ItemKind::CarrotSapling
            | ItemKind::EggplantSapling
            | ItemKind::PumpkinSapling
            | ItemKind::TomatoSapling
            | ItemKind::PepperSapling
            | ItemKind::CabbageSapling
            | ItemKind::LettuceSapling
            | ItemKind::Wood
            | ItemKind::Stone
            | ItemKind::Gold
            | ItemKind::Skull
            | ItemKind::Arrow
            | ItemKind::Dynamite => None,
        }
    }

    pub const fn trade_value(self) -> i32 {
        match self {
            ItemKind::Food => 2,
            ItemKind::CarrotSapling
            | ItemKind::EggplantSapling
            | ItemKind::PumpkinSapling
            | ItemKind::TomatoSapling
            | ItemKind::PepperSapling
            | ItemKind::CabbageSapling
            | ItemKind::LettuceSapling => 3,
            ItemKind::Wood => 1,
            ItemKind::Stone => 1,
            ItemKind::Gold => 8,
            ItemKind::Skull => 4,
            ItemKind::Arrow => 2,
            ItemKind::Dynamite => 12,
            ItemKind::Hammer => 18,
            ItemKind::Axe => 20,
            ItemKind::Sword => 22,
            ItemKind::Pickaxe => 24,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemStack {
    pub kind: ItemKind,
    pub amount: u32,
}

impl ItemStack {
    pub const fn new(kind: ItemKind, amount: u32) -> Self {
        Self { kind, amount }
    }

    pub const fn is_empty(self) -> bool {
        self.amount == 0
    }

    pub const fn trade_value(self) -> i32 {
        self.kind.trade_value() * self.amount as i32
    }

    /// Категория для экономики и спроса фракций ([`crate::economy::GoodsCategory`]).
    pub const fn goods_category(self) -> crate::economy::GoodsCategory {
        self.kind.goods_category()
    }
}

#[derive(Component, Clone, Debug)]
pub struct Inventory {
    pub stacks: Vec<ItemStack>,
    pub max_slots: usize,
    pub max_stack: u32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct EquippedTool {
    pub kind: ItemKind,
}

impl Inventory {
    pub fn new(max_slots: usize, max_stack: u32) -> Self {
        Self {
            stacks: Vec::new(),
            max_slots,
            max_stack: max_stack.max(1),
        }
    }

    pub fn add_item(&mut self, kind: ItemKind, mut amount: u32) -> u32 {
        if amount == 0 {
            return 0;
        }

        let item_stack_cap = self.max_stack.min(kind.max_stack()).max(1);

        for stack in &mut self.stacks {
            if stack.kind != kind || stack.amount >= item_stack_cap {
                continue;
            }
            let free = item_stack_cap - stack.amount;
            let moved = amount.min(free);
            stack.amount += moved;
            amount -= moved;
            if amount == 0 {
                return 0;
            }
        }

        while amount > 0 && self.stacks.len() < self.max_slots {
            let moved = amount.min(item_stack_cap);
            self.stacks.push(ItemStack::new(kind, moved));
            amount -= moved;
        }

        amount
    }

    pub fn remove_item(&mut self, kind: ItemKind, mut amount: u32) -> u32 {
        if amount == 0 {
            return 0;
        }

        for index in (0..self.stacks.len()).rev() {
            let stack = &mut self.stacks[index];
            if stack.kind != kind {
                continue;
            }
            let moved = amount.min(stack.amount);
            stack.amount -= moved;
            amount -= moved;
            if stack.amount == 0 {
                self.stacks.remove(index);
            }
            if amount == 0 {
                break;
            }
        }

        amount
    }

    pub fn count(&self, kind: ItemKind) -> u32 {
        self.stacks
            .iter()
            .filter(|stack| stack.kind == kind)
            .map(|stack| stack.amount)
            .sum()
    }

    pub fn has_item(&self, kind: ItemKind) -> bool {
        self.stacks
            .iter()
            .any(|stack| stack.kind == kind && stack.amount > 0)
    }

    pub fn has_tool(&self, kind: ItemKind) -> bool {
        kind.tool_spec().is_some() && self.has_item(kind)
    }
}

impl Default for Inventory {
    fn default() -> Self {
        Self::new(8, DEFAULT_ITEM_MAX_STACK)
    }
}

#[derive(Component, Debug)]
pub struct WorldItem;

#[derive(Resource, Clone)]
pub struct WorldItemAssets {
    pub food: Handle<Image>,
    pub wood: Handle<Image>,
    pub stone: Handle<Image>,
    pub gold: Handle<Image>,
    pub skull: Handle<Image>,
    pub arrow: Handle<Image>,
    pub dynamite: Handle<Image>,
    pub dynamite_layout: Handle<TextureAtlasLayout>,
    pub hammer: Handle<Image>,
    pub axe: Handle<Image>,
    pub sword: Handle<Image>,
    pub pickaxe: Handle<Image>,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct InventoryCollector {
    pub pickup_range: f32,
}

impl Default for InventoryCollector {
    fn default() -> Self {
        Self {
            pickup_range: NPC_ITEM_PICKUP_RANGE,
        }
    }
}

pub fn spawn_world_item(
    commands: &mut Commands,
    map_root: Entity,
    kind: ItemKind,
    amount: u32,
    translation: Vec3,
) -> Entity {
    let entity = commands
        .spawn((
            WorldItem,
            ItemStack::new(kind, amount),
            Hp::full(WORLD_ITEM_HP),
            YSort {
                base_z: WORLD_ITEM_BASE_Z,
            },
            Transform::from_translation(translation),
        ))
        .id();
    commands.entity(map_root).add_child(entity);
    entity
}

pub fn sync_world_item_names(
    mut commands: Commands,
    q: Query<(Entity, &ItemStack), (With<WorldItem>, Changed<ItemStack>)>,
) {
    for (entity, stack) in &q {
        commands.entity(entity).insert(Name::new(format!(
            "{} Item x{}",
            stack.kind.label(),
            stack.amount
        )));
    }
}

pub fn sync_world_item_visuals(
    assets: Res<WorldItemAssets>,
    mut commands: Commands,
    q: Query<(Entity, &ItemStack), (With<WorldItem>, Added<WorldItem>)>,
) {
    for (entity, stack) in &q {
        let sprite = match stack.kind {
            ItemKind::Food => Sprite {
                image: assets.food.clone(),
                custom_size: Some(Vec2::splat(WORLD_ITEM_SIZE)),
                ..default()
            },
            ItemKind::CarrotSapling
            | ItemKind::EggplantSapling
            | ItemKind::PumpkinSapling
            | ItemKind::TomatoSapling
            | ItemKind::PepperSapling
            | ItemKind::CabbageSapling
            | ItemKind::LettuceSapling => Sprite {
                image: assets.food.clone(),
                custom_size: Some(Vec2::splat(WORLD_ITEM_SIZE * 0.95)),
                color: Color::srgb(0.72, 0.90, 0.62),
                ..default()
            },
            ItemKind::Wood => Sprite {
                image: assets.wood.clone(),
                custom_size: Some(Vec2::splat(WORLD_ITEM_SIZE)),
                ..default()
            },
            ItemKind::Stone => Sprite {
                image: assets.stone.clone(),
                custom_size: Some(Vec2::splat(WORLD_ITEM_SIZE * 1.05)),
                ..default()
            },
            ItemKind::Gold => Sprite {
                image: assets.gold.clone(),
                custom_size: Some(Vec2::splat(WORLD_ITEM_SIZE)),
                ..default()
            },
            ItemKind::Skull => Sprite {
                image: assets.skull.clone(),
                custom_size: Some(Vec2::splat(WORLD_ITEM_SIZE * 1.2)),
                ..default()
            },
            ItemKind::Arrow => Sprite {
                image: assets.arrow.clone(),
                custom_size: Some(Vec2::splat(WORLD_ITEM_SIZE * 0.95)),
                ..default()
            },
            ItemKind::Dynamite => Sprite {
                image: assets.dynamite.clone(),
                texture_atlas: Some(TextureAtlas {
                    layout: assets.dynamite_layout.clone(),
                    index: 0,
                }),
                custom_size: Some(Vec2::splat(WORLD_ITEM_SIZE)),
                ..default()
            },
            ItemKind::Hammer => Sprite {
                image: assets.hammer.clone(),
                custom_size: Some(Vec2::splat(WORLD_ITEM_SIZE * 1.15)),
                ..default()
            },
            ItemKind::Axe => Sprite {
                image: assets.axe.clone(),
                custom_size: Some(Vec2::splat(WORLD_ITEM_SIZE * 1.15)),
                ..default()
            },
            ItemKind::Sword => Sprite {
                image: assets.sword.clone(),
                custom_size: Some(Vec2::splat(WORLD_ITEM_SIZE * 1.15)),
                ..default()
            },
            ItemKind::Pickaxe => Sprite {
                image: assets.pickaxe.clone(),
                custom_size: Some(Vec2::splat(WORLD_ITEM_SIZE * 1.15)),
                ..default()
            },
        };
        commands.entity(entity).insert(sprite);
    }
}

pub fn despawn_empty_world_items(
    mut commands: Commands,
    q: Query<(Entity, &ItemStack), With<WorldItem>>,
) {
    for (entity, stack) in &q {
        if stack.is_empty() {
            commands.entity(entity).despawn();
        }
    }
}

pub fn npc_pickup_world_items(
    mut commands: Commands,
    mut audio_events: MessageWriter<GameplayAudioEvent>,
    mut npcs: Query<(Entity, &Transform, &InventoryCollector, &mut Inventory), With<Npc>>,
    mut items: Query<(Entity, &Transform, &mut ItemStack), With<WorldItem>>,
) {
    for (npc_entity, npc_tf, collector, mut inventory) in &mut npcs {
        let mut best_item = None;
        let mut best_dist_sq = collector.pickup_range * collector.pickup_range;

        for (item_entity, item_tf, stack) in &items {
            if stack.amount == 0 {
                continue;
            }
            let dist_sq = npc_tf
                .translation
                .truncate()
                .distance_squared(item_tf.translation.truncate());
            if dist_sq <= best_dist_sq {
                best_dist_sq = dist_sq;
                best_item = Some(item_entity);
            }
        }

        let Some(item_entity) = best_item else {
            continue;
        };
        let Ok((_, _, mut stack)) = items.get_mut(item_entity) else {
            continue;
        };

        let leftover = inventory.add_item(stack.kind, stack.amount);
        if leftover == stack.amount {
            continue;
        }

        stack.amount = leftover;
        if stack.kind == ItemKind::Gold {
            audio_events.write(GameplayAudioEvent::Coins);
        }
        if leftover == 0 {
            commands
                .entity(npc_entity)
                .insert(Name::new("Npc Carrying"));
        }
    }
}

pub fn transfer_npc_inventory_to_stockpiles(
    mut audio_events: MessageWriter<GameplayAudioEvent>,
    mut npcs: Query<(&PlayerId, &mut Inventory, Option<&Hunger>), With<Npc>>,
    castles: Query<(&PlayerId, &Building, &BuildingLevel), With<Building>>,
    mut players: Query<(&PlayerId, &mut Stockpile), With<Player>>,
) {
    for (owner, mut inventory, hunger) in &mut npcs {
        if inventory.stacks.is_empty() {
            continue;
        }

        let Some((_, mut stockpile)) = players.iter_mut().find(|(id, _)| *id == owner) else {
            continue;
        };

        let castle_level = highest_castle_level_for_owner(*owner, &castles);
        let stockpile_cap = if castle_level == 0 {
            u32::MAX
        } else {
            castle_storage_capacity(castle_level)
        };
        let food_reserve = hunger
            .map(|hunger| if hunger.food < Hunger::MAX { 1 } else { 0 })
            .unwrap_or(0);
        let mut reserved_food = food_reserve;
        let mut remaining = Vec::new();
        let mut transferred_gold = false;
        for stack in inventory.stacks.drain(..) {
            match stack.kind {
                ItemKind::Food => {
                    let reserve_here = reserved_food.min(stack.amount);
                    reserved_food -= reserve_here;
                    let transferable = stack.amount.saturating_sub(reserve_here);
                    if transferable > 0 {
                        transfer_into_capped_resource(
                            &mut stockpile.food,
                            stockpile_cap,
                            ItemStack::new(stack.kind, transferable),
                            &mut remaining,
                            None,
                        );
                    }
                    if reserve_here > 0 {
                        remaining.push(ItemStack::new(stack.kind, reserve_here));
                    }
                }
                ItemKind::CarrotSapling
                | ItemKind::EggplantSapling
                | ItemKind::PumpkinSapling
                | ItemKind::TomatoSapling
                | ItemKind::PepperSapling
                | ItemKind::CabbageSapling
                | ItemKind::LettuceSapling => remaining.push(stack),
                ItemKind::Wood => transfer_into_capped_resource(
                    &mut stockpile.wood,
                    stockpile_cap,
                    stack,
                    &mut remaining,
                    None,
                ),
                ItemKind::Stone => transfer_into_capped_resource(
                    &mut stockpile.stone,
                    stockpile_cap,
                    stack,
                    &mut remaining,
                    None,
                ),
                ItemKind::Gold => transfer_into_capped_resource(
                    &mut stockpile.gold,
                    stockpile_cap,
                    stack,
                    &mut remaining,
                    Some(&mut transferred_gold),
                ),
                ItemKind::Skull => remaining.push(stack),
                ItemKind::Arrow | ItemKind::Dynamite => remaining.push(stack),
                ItemKind::Hammer | ItemKind::Axe | ItemKind::Sword | ItemKind::Pickaxe => {
                    remaining.push(stack);
                }
            }
        }
        inventory.stacks = remaining;
        if transferred_gold {
            audio_events.write(GameplayAudioEvent::Coins);
        }
    }
}

fn transfer_into_capped_resource(
    current: &mut u32,
    cap: u32,
    stack: ItemStack,
    remaining: &mut Vec<ItemStack>,
    transferred_any: Option<&mut bool>,
) {
    let free = cap.saturating_sub(*current);
    let moved = stack.amount.min(free);
    *current += moved;
    if moved > 0
        && let Some(transferred_any) = transferred_any
    {
        *transferred_any = true;
    }
    let leftover = stack.amount.saturating_sub(moved);
    if leftover > 0 {
        remaining.push(ItemStack::new(stack.kind, leftover));
    }
}

pub fn sync_equipped_tools_with_inventory(
    mut commands: Commands,
    q: Query<(Entity, &Inventory, Option<&EquippedTool>), With<Npc>>,
) {
    for (entity, inventory, equipped) in &q {
        if let Some(equipped) = equipped {
            if inventory.has_tool(equipped.kind) {
                continue;
            }
            commands.entity(entity).remove::<EquippedTool>();
        }
    }
}
