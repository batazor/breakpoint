//! NPC: поселенец — маркер, вид и клетка на карте.

#![allow(dead_code)] // Часть полей уже нужна как фундамент для следующих систем.

mod animation_plugin;
mod archer;
mod barrel;
mod behavior_plugin;
pub(crate) mod goblin;
mod lancer;
pub(crate) mod monk;
mod pawn;
mod support_plugin;
mod tnt;
mod torch;
mod warrior;

use bevy::prelude::*;
use game_types::{
    GameBalance, GeneratedNameKind, Hp, LookDirection, MoveSpeed, RelationClass, Relations,
    TamedBy, Vision, generated_display_name,
};
use rand::Rng;
use sheep::MoverOccupancy;
use std::collections::HashMap;
use strum::EnumMessage;
use strum_macros::{EnumIter, EnumMessage};

use crate::animals::{Animal, AnimalKind};
use crate::buildings::{
    Building, BuildingFootprint, BuildingUpgrade, HouseResidence, MonasteryResidence,
};
use crate::gatherables::{GoldSource, StoneSource, WoodSource};
use crate::inventory::{
    EquippedTool, Inventory, InventoryCollector, ItemKind, ItemStack, spawn_world_item,
};
use crate::map::{CELL_SIZE, MapGridDimensions, YSort, cell_center_local, world_pos_to_cell};
use crate::npc_balance::{
    NPC_INTENT_COOLDOWN_SCALE_MAX, NPC_INTENT_COOLDOWN_SCALE_MIN, NPC_NEED_THRESHOLD_SCALE_MAX,
    NPC_NEED_THRESHOLD_SCALE_MIN, NPC_UTILITY_SMOOTHING_SCALE_MAX, NPC_UTILITY_SMOOTHING_SCALE_MIN,
};
use crate::resources::{
    FactionDiplomacy, FactionDiplomacyStatus, FactionKind, FactionPower, Player, PlayerId,
    effective_ai_status_between, faction_raid_aggression_between,
};
use crate::time_of_day::GameClock;

pub use animation_plugin::NpcAnimationPlugin;
pub use archer::ArcherAssets;
pub use barrel::{BarrelAssets, NpcBarrelCloseFx, NpcBarrelExploding};
pub use behavior_plugin::NpcBehaviorPlugin;
pub use goblin::GoblinAssets;
pub use lancer::LancerAssets;
pub use monk::MonkAssets;
pub use pawn::PawnAssets;
pub use support_plugin::NpcSupportPlugin;
pub(crate) use support_plugin::monks_heal_allies;
pub use tnt::TntAssets;
pub use torch::TorchAssets;
pub use warrior::WarriorAssets;

pub fn tnt_throw_release_secs() -> f32 {
    tnt::throw_release_secs()
}

pub fn torch_building_bonus_damage() -> u32 {
    torch::BUILDING_BONUS_DAMAGE
}

pub const NPC_ARCHER_LOW_AMMO_THRESHOLD: u32 = 3;
const NPC_BASE_ATTACK_DAMAGE: u32 = 3;
const NPC_BASE_ATTACK_COOLDOWN: f32 = 1.45;
const NPC_ATTACK_RANGE: f32 = CELL_SIZE.x * 0.95;
const NPC_GATHER_RANGE: f32 = CELL_SIZE.x * 1.1;
const NPC_BASE_GATHER_COOLDOWN: f32 = 1.7;
const NPC_BASE_GATHER_AMOUNT: u32 = 10;
const NPC_FEED_RANGE: f32 = CELL_SIZE.x * 1.25;
const NPC_FEED_FOOD_COST: u32 = 1;
const NPC_FEED_HEAL: u32 = 4;
const DUCK_FEED_RELATION_DELTA: i16 = 14;
const SHEEP_FEED_RELATION_DELTA: i16 = 16;
const DUCK_MONK_HEAL_RELATION_DELTA: i16 = 5;
const SHEEP_MONK_HEAL_RELATION_DELTA: i16 = 6;
const CAT_MONK_HEAL_RELATION_DELTA: i16 = 7;
const SHEEP_TAME_THRESHOLD: i16 = 55;
const SLEEP_MAX: f32 = 100.0;
const SLEEP_DECAY_PER_SEC: f32 = 0.55;
const SLEEP_START_THRESHOLD: f32 = 32.0;
const SLEEP_EXHAUSTED_THRESHOLD: f32 = 10.0;
const SLEEP_WAKE_THRESHOLD: f32 = 92.0;
const SLEEP_RECOVERY_HOUSE_PER_SEC: f32 = 12.0;
const SLEEP_RECOVERY_ROUGH_PER_SEC: f32 = 8.0;
const SLEEP_HEAL_HOUSE_PER_SEC: f32 = 0.55;
const SLEEP_HEAL_ROUGH_PER_SEC: f32 = 0.22;
const FREE_REST_RECOVERY_HOUSE_PER_SEC: f32 = 1.8;
const FREE_REST_RECOVERY_ROUGH_PER_SEC: f32 = 0.35;
const FREE_REST_DECAY_PER_SEC: f32 = 0.12;
const HUNGER_MAX: f32 = 100.0;
const NPC_HOME_STEP_MIN_SECS: f32 = 0.18;
const NPC_RAID_STEP_MIN_SECS: f32 = 0.16;
const NPC_RAID_SUPPORT_RANGE_CELLS: i32 = 7;

/// Маркер сущности-NPC (общие системы: AI, сохранения).
#[derive(Component, Debug)]
pub struct Npc;

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct CanSwim;

/// Вид NPC.
#[derive(
    Component,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Debug,
    EnumMessage,
    EnumIter,
    serde::Serialize,
    serde::Deserialize,
)]
pub enum NpcKind {
    /// Поселенец (универсальный рабочий людей; в сохранениях и JSON может встречаться как `Pawn`).
    #[serde(alias = "Pawn")]
    #[strum(message = "Settler")]
    Settler,
    /// Первый дальнобойный NPC.
    #[strum(message = "Archer")]
    Archer,
    /// Копейщик ближнего боя.
    #[strum(message = "Lancer")]
    Lancer,
    /// Поддержка и лечение союзников.
    #[strum(message = "Monk")]
    Monk,
    /// Базовый орочий рабочий.
    #[strum(message = "Goblin")]
    Goblin,
    /// Тяжёлый мечник.
    #[strum(message = "Warrior")]
    Warrior,
    /// Орочий штурмовик в бочке.
    #[strum(message = "Barrel")]
    Barrel,
    /// Орочий метатель динамита.
    #[strum(message = "TNT Goblin")]
    Tnt,
    /// Орочий поджигатель.
    #[strum(message = "Torch Goblin")]
    Torch,
}

impl NpcKind {
    pub const fn faction_kind(self) -> FactionKind {
        match self {
            NpcKind::Settler
            | NpcKind::Archer
            | NpcKind::Lancer
            | NpcKind::Monk
            | NpcKind::Warrior => FactionKind::Human,
            NpcKind::Goblin | NpcKind::Barrel | NpcKind::Tnt | NpcKind::Torch => FactionKind::Orc,
        }
    }

    pub fn label(self) -> &'static str {
        self.get_message().expect("NpcKind message must be defined")
    }
}

#[derive(
    Component,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Debug,
    EnumMessage,
    EnumIter,
    serde::Serialize,
    serde::Deserialize,
)]
pub enum NpcRole {
    /// Базовый гражданский работяга (в сохранениях может быть сериализован как `Pawn`).
    #[serde(alias = "Pawn")]
    #[strum(message = "Settler")]
    Settler,
    #[strum(message = "Archer")]
    Archer,
    #[strum(message = "Lancer")]
    Lancer,
    #[strum(message = "Monk")]
    Monk,
    #[strum(message = "Goblin")]
    Goblin,
    #[strum(message = "Warrior")]
    Warrior,
    #[strum(message = "Barrel")]
    Barrel,
    #[strum(message = "TNT Goblin")]
    Tnt,
    #[strum(message = "Torch Goblin")]
    Torch,
    #[strum(message = "Miner")]
    Miner,
    #[strum(message = "Soldier")]
    Soldier,
    #[strum(message = "Noble")]
    Noble,
    #[strum(message = "Builder")]
    Builder,
    #[strum(message = "Farmer")]
    Farmer,
    #[strum(message = "AnimalKeeper")]
    AnimalKeeper,
}

impl NpcRole {
    pub const fn faction_kind(self) -> FactionKind {
        match self {
            NpcRole::Settler
            | NpcRole::Archer
            | NpcRole::Lancer
            | NpcRole::Monk
            | NpcRole::Warrior
            | NpcRole::Miner
            | NpcRole::Soldier
            | NpcRole::Noble
            | NpcRole::Builder
            | NpcRole::Farmer
            | NpcRole::AnimalKeeper => FactionKind::Human,
            NpcRole::Goblin | NpcRole::Barrel | NpcRole::Tnt | NpcRole::Torch => FactionKind::Orc,
        }
    }

    pub fn label(self) -> &'static str {
        self.get_message().expect("NpcRole message must be defined")
    }

    pub const fn short_description(self) -> &'static str {
        match self {
            NpcRole::Settler => {
                "Крестьянин-работяга. Добывает ресурсы, носит базовые инструменты и помогает стройке."
            }
            NpcRole::Archer => {
                "Дальний боец. Держит дистанцию, расходует стрелы и лучше остальных использует высокий shooting."
            }
            NpcRole::Lancer => {
                "Специализированный ближний боец с длинным древковым оружием. Давит фронт, держит строй и хорошо работает в обороне."
            }
            NpcRole::Monk => {
                "Юнит поддержки. Держится позади фронта, лечит раненых союзников и не рассчитан на прямой ближний бой."
            }
            NpcRole::Goblin => {
                "Базовый гоблин-работяга орков. Строит, копает, рыбачит у берега, плавает и гоняется за утками."
            }
            NpcRole::Warrior => {
                "Тяжёлый мечник ближнего боя. Держит фронт и использует два разных паттерна удара."
            }
            NpcRole::Barrel => {
                "Орочий штурмовик в бочке. Скрывает себя в закрытой бочке, раскрывается в бою и взрывается при смерти."
            }
            NpcRole::Tnt => {
                "Орочий дальнобойный подрывник. Носит связки динамита и бросает их по дуге в толпу и по зданиям."
            }
            NpcRole::Torch => {
                "Орочий поджигатель ближнего боя. Особенно опасен для зданий и быстро превращает их в горящие цели."
            }
            NpcRole::Miner => {
                "Специалист по добыче в горах. Лучше остальных работает с киркой и быстрее приносит камень и золото."
            }
            NpcRole::Soldier => {
                "Боевой поселенец ближнего боя. Сильнее в стычках и полезен для защиты поселения."
            }
            NpcRole::Noble => {
                "Высокостатусный житель с хорошими социальными и интеллектуальными качествами. Лучше подходит для поздних управляющих ролей."
            }
            NpcRole::Builder => {
                "Мастер строительства. Быстрее возводит здания и эффективнее работает с молотком."
            }
            NpcRole::Farmer => {
                "Спокойный работник хозяйства. Хорошо обращается с едой и кормлением мирных животных."
            }
            NpcRole::AnimalKeeper => {
                "Ухаживает за животными, сближается с ними и способен приручать стадо."
            }
        }
    }

    pub const fn starter_tool(self) -> Option<ItemKind> {
        match self {
            NpcRole::Settler => None,
            NpcRole::Archer => None,
            NpcRole::Lancer => None,
            NpcRole::Monk => None,
            NpcRole::Goblin => None,
            NpcRole::Warrior => Some(ItemKind::Sword),
            NpcRole::Barrel => None,
            NpcRole::Tnt => None,
            NpcRole::Torch => None,
            NpcRole::Miner => Some(ItemKind::Pickaxe),
            NpcRole::Soldier => Some(ItemKind::Axe),
            NpcRole::Noble => Some(ItemKind::Sword),
            NpcRole::Builder => Some(ItemKind::Hammer),
            NpcRole::Farmer => None,
            NpcRole::AnimalKeeper => None,
        }
    }

    pub const fn color(self) -> Color {
        match self {
            NpcRole::Settler => Color::WHITE,
            NpcRole::Archer => Color::WHITE,
            NpcRole::Lancer => Color::WHITE,
            NpcRole::Monk => Color::WHITE,
            NpcRole::Goblin => Color::WHITE,
            NpcRole::Warrior => Color::WHITE,
            NpcRole::Barrel => Color::WHITE,
            NpcRole::Tnt => Color::WHITE,
            NpcRole::Torch => Color::WHITE,
            NpcRole::Miner => Color::srgb(0.42, 0.50, 0.58),
            NpcRole::Soldier => Color::srgb(0.56, 0.30, 0.28),
            NpcRole::Noble => Color::srgb(0.68, 0.60, 0.34),
            NpcRole::Builder => Color::srgb(0.70, 0.46, 0.24),
            NpcRole::Farmer => Color::srgb(0.46, 0.62, 0.26),
            NpcRole::AnimalKeeper => Color::srgb(0.36, 0.56, 0.44),
        }
    }

    pub const fn traits(self) -> NpcTraits {
        match self {
            NpcRole::Monk => NpcTraits {
                social_need: 1.2,
                stress_resistance: 1.1,
                appetite: 0.95,
            },
            NpcRole::Noble => NpcTraits {
                social_need: 1.25,
                stress_resistance: 0.9,
                appetite: 1.0,
            },
            NpcRole::Farmer | NpcRole::AnimalKeeper => NpcTraits {
                social_need: 1.0,
                stress_resistance: 1.05,
                appetite: 1.0,
            },
            NpcRole::Goblin | NpcRole::Barrel | NpcRole::Tnt | NpcRole::Torch => NpcTraits {
                social_need: 0.8,
                stress_resistance: 1.1,
                appetite: 1.1,
            },
            _ => NpcTraits {
                social_need: 1.0,
                stress_resistance: 1.0,
                appetite: 1.0,
            },
        }
    }
}

/// Логическая позиция на сетке карты.
#[derive(Component, Clone, Copy, Debug)]
pub struct MapCell(pub IVec2);

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum NpcGender {
    Female,
    Male,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct NpcAge(pub u8);

#[derive(Component, Clone, Copy, Debug)]
pub struct ResidentOf(pub Entity);

#[derive(Component, Clone, Copy, Debug)]
pub struct Sleep {
    pub rest: f32,
    pub sleeping: bool,
    pub heal_bank: f32,
}

impl Default for Sleep {
    fn default() -> Self {
        Self {
            rest: SLEEP_MAX,
            sleeping: false,
            heal_bank: 0.0,
        }
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct Hunger {
    pub food: f32,
    pub damage_bank: f32,
}

impl Hunger {
    pub const MAX: f32 = HUNGER_MAX;

    pub fn ratio(self) -> f32 {
        (self.food / Self::MAX).clamp(0.0, 1.0)
    }
}

impl Default for Hunger {
    fn default() -> Self {
        Self {
            food: HUNGER_MAX,
            damage_bank: 0.0,
        }
    }
}

#[derive(Component, Clone, Debug, Default)]
pub struct NpcMemoryLog {
    pub entries: Vec<NpcMemoryEntry>,
}

#[derive(Clone, Debug)]
pub struct NpcMemoryEntry {
    pub kind: NpcMemoryKind,
    pub subject: Option<Entity>,
    pub age_hours: f32,
    pub duration_hours: f32,
    pub intensity: f32,
    pub source: NpcMemorySource,
}

impl NpcMemoryEntry {
    pub fn is_active(&self) -> bool {
        self.age_hours < self.duration_hours
    }

    pub fn mood_effect(&self) -> f32 {
        self.kind.base_mood_delta()
            * self.intensity
            * (1.0 - self.age_hours / self.duration_hours).max(0.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, EnumMessage)]
pub enum NpcMemoryKind {
    #[strum(message = "Slept well")]
    SleptWell,
    #[strum(message = "Poor sleep")]
    SleptPoorly,
    #[strum(message = "Hungry recently")]
    WasHungry,
    #[strum(message = "Ate food")]
    AteFood,
    #[strum(message = "Pleasant talk")]
    TalkedToNpc,
    #[strum(message = "Petted cat")]
    PettedCat,
    #[strum(message = "Was attacked")]
    WasAttacked,
    #[strum(message = "Panicked near death")]
    NearDeathPanic,
}

impl NpcMemoryKind {
    pub fn label(self) -> &'static str {
        self.get_message()
            .expect("NpcMemoryKind message must be defined")
    }

    pub const fn base_mood_delta(self) -> f32 {
        match self {
            Self::SleptWell => 4.0,
            Self::SleptPoorly => -6.0,
            Self::WasHungry => -5.0,
            Self::AteFood => 2.0,
            Self::TalkedToNpc => 3.0,
            Self::PettedCat => 6.0,
            Self::WasAttacked => -8.0,
            Self::NearDeathPanic => -12.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, EnumMessage)]
pub enum NpcMemorySource {
    #[strum(message = "Need")]
    Need,
    #[strum(message = "Social")]
    Social,
    #[strum(message = "Combat")]
    Combat,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct NpcMood {
    pub current: f32,
    pub target: f32,
}

impl Default for NpcMood {
    fn default() -> Self {
        Self {
            current: 0.0,
            target: 0.0,
        }
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct NpcTraits {
    pub social_need: f32,
    pub stress_resistance: f32,
    pub appetite: f32,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct NpcNeedTuning {
    pub threshold_scale: f32,
    /// Множитель к `npc_balance::INTENT_SWITCH_COOLDOWN_SECS` (выше — реже смена интента).
    pub intent_cooldown_scale: f32,
    /// Множитель к скорости EMA utility-scorers (выше — быстрее реагирует на «сырые» скоры).
    pub utility_smoothing_scale: f32,
}

impl NpcNeedTuning {
    pub fn random(rng: &mut impl Rng) -> Self {
        Self {
            threshold_scale: rng
                .random_range(NPC_NEED_THRESHOLD_SCALE_MIN..=NPC_NEED_THRESHOLD_SCALE_MAX),
            intent_cooldown_scale: rng
                .random_range(NPC_INTENT_COOLDOWN_SCALE_MIN..=NPC_INTENT_COOLDOWN_SCALE_MAX),
            utility_smoothing_scale: rng.random_range(
                NPC_UTILITY_SMOOTHING_SCALE_MIN..=NPC_UTILITY_SMOOTHING_SCALE_MAX,
            ),
        }
    }
}

#[derive(Component, Clone, Debug, Default)]
pub struct NpcSocialMemory {
    pub by_entity: HashMap<Entity, Vec<NpcSocialMemoryEntry>>,
}

#[derive(Clone, Debug)]
pub struct NpcSocialMemoryEntry {
    pub kind: NpcSocialMemoryKind,
    pub age_hours: f32,
    pub impact: i16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, EnumMessage)]
pub enum NpcSocialMemoryKind {
    #[strum(message = "Pleasant talk")]
    PleasantTalk,
    #[strum(message = "Was attacked")]
    WasAttacked,
}

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct NpcMemoryState {
    pub was_hungry: bool,
    pub was_sleep_deprived: bool,
    pub was_sleeping: bool,
    pub was_near_death: bool,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct NpcSocialState {
    pub talk_progress_secs: f32,
    pub talk_cooldown_secs: f32,
    pub talk_partner: Option<Entity>,
}

impl Default for NpcSocialState {
    fn default() -> Self {
        Self {
            talk_progress_secs: 0.0,
            talk_cooldown_secs: 0.0,
            talk_partner: None,
        }
    }
}

#[derive(Message, Clone, Copy, Debug)]
pub struct NpcMemoryEvent {
    pub target: Entity,
    pub kind: NpcMemoryKind,
    pub subject: Option<Entity>,
    pub intensity: f32,
    pub duration_hours: f32,
    pub source: NpcMemorySource,
}

#[derive(Component, Clone, Debug)]
pub struct WorkSchedule {
    pub sleep_hours: [bool; 24],
    pub free_hours: [bool; 24],
}

impl WorkSchedule {
    pub fn activity_at(&self, hour: usize) -> ScheduleActivity {
        if self.sleep_hours[hour] {
            ScheduleActivity::Sleep
        } else if self.free_hours[hour] {
            ScheduleActivity::Free
        } else {
            ScheduleActivity::Work
        }
    }

    pub fn set_activity(&mut self, hour: usize, activity: ScheduleActivity) {
        match activity {
            ScheduleActivity::Sleep => {
                self.sleep_hours[hour] = true;
                self.free_hours[hour] = false;
            }
            ScheduleActivity::Work => {
                self.sleep_hours[hour] = false;
                self.free_hours[hour] = false;
            }
            ScheduleActivity::Free => {
                self.sleep_hours[hour] = false;
                self.free_hours[hour] = true;
            }
        }
    }

    pub fn cycle_hour(&mut self, hour: usize) {
        let next = match self.activity_at(hour) {
            ScheduleActivity::Work => ScheduleActivity::Sleep,
            ScheduleActivity::Sleep => ScheduleActivity::Free,
            ScheduleActivity::Free => ScheduleActivity::Work,
        };
        self.set_activity(hour, next);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, EnumMessage)]
pub enum ScheduleActivity {
    #[strum(message = "Sleep")]
    Sleep,
    #[strum(message = "Work")]
    Work,
    #[strum(message = "Free")]
    Free,
}

impl NpcMemorySource {
    pub fn label(self) -> &'static str {
        self.get_message()
            .expect("NpcMemorySource message must be defined")
    }
}

impl NpcSocialMemoryKind {
    pub fn label(self) -> &'static str {
        self.get_message()
            .expect("NpcSocialMemoryKind message must be defined")
    }
}

impl ScheduleActivity {
    pub fn label(self) -> &'static str {
        self.get_message()
            .expect("ScheduleActivity message must be defined")
    }
}

impl Default for WorkSchedule {
    fn default() -> Self {
        let mut sleep_hours = [false; 24];
        let free_hours = [false; 24];
        for hour in 0..8 {
            sleep_hours[hour] = true;
        }
        Self {
            sleep_hours,
            free_hours,
        }
    }
}

#[derive(Component, Clone, Debug)]
pub struct NpcMotion {
    pub start: Vec2,
    pub end: Vec2,
    pub timer: Timer,
    pub goal: NpcMotionGoal,
}

/// Длительность фазы «броска» при выбрасывании предмета на карту (секунды).
pub const NPC_WORLD_DROP_THROW_SECS: f32 = 0.48;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcWorldItemDropPhase {
    Walking,
    Throwing,
}

/// Игрок перетащил стек из инвентаря на карту: NPC идёт к клетке, играет анимацию, спавнит `WorldItem`.
#[derive(Component, Debug, Clone)]
pub struct NpcWorldItemDrop {
    pub stack: ItemStack,
    pub drop_cell: IVec2,
    pub drop_position: Vec2,
    pub phase: NpcWorldItemDropPhase,
    pub throw_timer: Option<Timer>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcMotionGoal {
    SleepHome,
    FreeTime,
    AcquireFood,
    Farm,
    /// Идти к активной стройплощадке союзника.
    Construction,
    Raid,
    Tactical,
    ManualOrder,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct NpcSkills {
    pub melee: u8,
    pub social: u8,
    pub intellect: u8,
    pub shooting: u8,
    pub construction: u8,
    pub mining: u8,
}

impl NpcSkills {
    pub const MELEE_DESCRIPTION: &'static str =
        "Сила и техника ближнего боя. Повышает урон в рукопашной.";
    pub const SOCIAL_DESCRIPTION: &'static str = "Красноречие и умение договариваться. Позже пригодится для дипломатии и социальных действий.";
    pub const INTELLECT_DESCRIPTION: &'static str =
        "Общая сообразительность и обучаемость. Позже пригодится для сложных задач и исследований.";
    pub const SHOOTING_DESCRIPTION: &'static str =
        "Меткость и контроль оружия дальнего боя. Позже влияет на лучников и огнестрел.";
    pub const CONSTRUCTION_DESCRIPTION: &'static str =
        "Навык строительства. Ускоряет стройку и позже будет открывать более сложные здания.";
    pub const MINING_DESCRIPTION: &'static str =
        "Навык горного дела. Ускоряет добычу и повышает выход ресурсов в горах.";

    pub const fn from_role(role: NpcRole) -> Self {
        match role {
            NpcRole::Settler => Self {
                melee: 2,
                social: 2,
                intellect: 2,
                shooting: 1,
                construction: 5,
                mining: 5,
            },
            NpcRole::Archer => Self {
                melee: 2,
                social: 2,
                intellect: 2,
                shooting: 8,
                construction: 1,
                mining: 1,
            },
            NpcRole::Lancer => Self {
                melee: 9,
                social: 2,
                intellect: 2,
                shooting: 1,
                construction: 1,
                mining: 1,
            },
            NpcRole::Monk => Self {
                melee: 1,
                social: 7,
                intellect: 6,
                shooting: 1,
                construction: 1,
                mining: 1,
            },
            NpcRole::Goblin => Self {
                melee: 4,
                social: 1,
                intellect: 2,
                shooting: 1,
                construction: 6,
                mining: 6,
            },
            NpcRole::Warrior => Self {
                melee: 10,
                social: 2,
                intellect: 2,
                shooting: 1,
                construction: 1,
                mining: 1,
            },
            NpcRole::Barrel => Self {
                melee: 8,
                social: 1,
                intellect: 1,
                shooting: 0,
                construction: 0,
                mining: 0,
            },
            NpcRole::Tnt => Self {
                melee: 2,
                social: 1,
                intellect: 2,
                shooting: 8,
                construction: 0,
                mining: 0,
            },
            NpcRole::Torch => Self {
                melee: 7,
                social: 1,
                intellect: 1,
                shooting: 1,
                construction: 0,
                mining: 0,
            },
            NpcRole::Miner => Self {
                melee: 3,
                social: 1,
                intellect: 2,
                shooting: 1,
                construction: 2,
                mining: 8,
            },
            NpcRole::Soldier => Self {
                melee: 8,
                social: 2,
                intellect: 2,
                shooting: 3,
                construction: 1,
                mining: 2,
            },
            NpcRole::Noble => Self {
                melee: 5,
                social: 8,
                intellect: 6,
                shooting: 2,
                construction: 1,
                mining: 1,
            },
            NpcRole::Builder => Self {
                melee: 3,
                social: 2,
                intellect: 4,
                shooting: 1,
                construction: 8,
                mining: 3,
            },
            NpcRole::Farmer => Self {
                melee: 2,
                social: 4,
                intellect: 3,
                shooting: 1,
                construction: 2,
                mining: 2,
            },
            NpcRole::AnimalKeeper => Self {
                melee: 2,
                social: 6,
                intellect: 3,
                shooting: 1,
                construction: 2,
                mining: 1,
            },
        }
    }

    pub fn melee_damage_bonus(self) -> u32 {
        self.melee as u32
    }

    pub fn construction_speed_multiplier(self) -> f32 {
        1.0 + self.construction as f32 * 0.08
    }

    pub fn mining_speed_multiplier(self) -> f32 {
        1.0 + self.mining as f32 * 0.09
    }

    pub fn mining_yield_bonus(self) -> u32 {
        self.mining as u32 * 2
    }
}

#[derive(Component, Clone, Debug)]
pub struct NpcMeleeAttack {
    pub base_damage: u32,
    pub base_cooldown_secs: f32,
    pub range: f32,
    pub cooldown: Timer,
}

impl NpcMeleeAttack {
    pub fn new(base_damage: u32, base_cooldown_secs: f32, range: f32) -> Self {
        Self {
            base_damage,
            base_cooldown_secs,
            range,
            cooldown: Timer::from_seconds(base_cooldown_secs, TimerMode::Repeating),
        }
    }
}

#[derive(Component, Clone, Debug)]
pub struct NpcRangedAttack {
    pub base_damage: u32,
    pub base_cooldown_secs: f32,
    pub range: f32,
    pub ammo_kind: ItemKind,
    pub ammo_per_shot: u32,
    pub projectile_kind: crate::combat::ArrowProjectileKind,
    pub cooldown: Timer,
}

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct NpcFireArrowSkill;

impl NpcRangedAttack {
    pub fn new(
        base_damage: u32,
        base_cooldown_secs: f32,
        range: f32,
        ammo_kind: ItemKind,
        ammo_per_shot: u32,
        projectile_kind: crate::combat::ArrowProjectileKind,
    ) -> Self {
        Self {
            base_damage,
            base_cooldown_secs,
            range,
            ammo_kind,
            ammo_per_shot,
            projectile_kind,
            cooldown: Timer::from_seconds(base_cooldown_secs, TimerMode::Repeating),
        }
    }
}

#[derive(Component, Clone, Debug)]
pub struct NpcGathering {
    pub base_amount: u32,
    pub base_cooldown_secs: f32,
    pub cooldown: Timer,
    pub range: f32,
}

impl NpcGathering {
    pub fn new(base_amount: u32, base_cooldown_secs: f32, range: f32) -> Self {
        Self {
            base_amount,
            base_cooldown_secs,
            cooldown: Timer::from_seconds(base_cooldown_secs, TimerMode::Repeating),
            range,
        }
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct NpcBuildPower {
    pub speed_multiplier: f32,
}

#[derive(Component, Clone, Debug)]
pub struct NpcAnimalCare {
    pub range: f32,
    pub feed_cooldown: Timer,
    pub tame_cooldown: Timer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcAnimationState {
    Idle,
    Walk,
    Run,
    Roll,
    Swim,
    Shoot,
    Attack,
    Defend,
    Heal,
    Work,
    Carry,
    FishWait,
    Hurt,
    Sleep,
    Death,
    Jump,
}

#[derive(Component, Clone, Debug)]
pub struct NpcAnimation {
    pub state: NpcAnimationState,
    pub frame: usize,
    pub timer: Timer,
}

impl NpcAnimation {
    pub fn new_archer() -> Self {
        Self {
            state: NpcAnimationState::Idle,
            frame: 0,
            timer: Timer::from_seconds(1.0 / archer::idle_fps(), TimerMode::Repeating),
        }
    }

    pub fn new_lancer() -> Self {
        Self {
            state: NpcAnimationState::Idle,
            frame: 0,
            timer: Timer::from_seconds(1.0 / lancer::idle_fps(), TimerMode::Repeating),
        }
    }

    pub fn new_monk() -> Self {
        Self {
            state: NpcAnimationState::Idle,
            frame: 0,
            timer: Timer::from_seconds(1.0 / monk::idle_fps(), TimerMode::Repeating),
        }
    }

    pub fn new_settler() -> Self {
        Self {
            state: NpcAnimationState::Idle,
            frame: 0,
            timer: Timer::from_seconds(1.0 / pawn::idle_fps(), TimerMode::Repeating),
        }
    }

    pub fn new_goblin() -> Self {
        Self {
            state: NpcAnimationState::Idle,
            frame: 0,
            timer: Timer::from_seconds(1.0 / goblin::idle_fps(), TimerMode::Repeating),
        }
    }

    pub fn new_warrior() -> Self {
        Self {
            state: NpcAnimationState::Idle,
            frame: 0,
            timer: Timer::from_seconds(1.0 / warrior::idle_fps(), TimerMode::Repeating),
        }
    }

    pub fn new_barrel() -> Self {
        Self {
            state: NpcAnimationState::Idle,
            frame: 0,
            timer: Timer::from_seconds(1.0 / barrel::idle_fps(), TimerMode::Repeating),
        }
    }

    pub fn new_tnt() -> Self {
        Self {
            state: NpcAnimationState::Idle,
            frame: 0,
            timer: Timer::from_seconds(1.0 / tnt::idle_fps(), TimerMode::Repeating),
        }
    }

    pub fn new_torch() -> Self {
        Self {
            state: NpcAnimationState::Idle,
            frame: 0,
            timer: Timer::from_seconds(1.0 / torch::idle_fps(), TimerMode::Repeating),
        }
    }
}

#[derive(Component, Clone, Debug)]
pub struct NpcShootFx {
    pub timer: Timer,
}

impl NpcShootFx {
    pub fn new_archer() -> Self {
        Self {
            timer: Timer::from_seconds(archer::shoot_duration_secs(), TimerMode::Once),
        }
    }

    pub fn new_tnt() -> Self {
        Self {
            timer: Timer::from_seconds(tnt::shoot_duration_secs(), TimerMode::Once),
        }
    }
}

#[derive(Component, Clone, Debug)]
pub struct NpcPendingThrow {
    pub target: Entity,
    pub owner: PlayerId,
    pub damage: u32,
    pub end: Vec3,
    pub fallback_end: Vec3,
    pub release_after_secs: f32,
    pub released: bool,
}

#[derive(Component, Clone, Debug)]
pub struct NpcMeleeFx {
    pub variant: NpcMeleeFxVariant,
    pub timer: Timer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcMeleeFxVariant {
    BarrelOpen,
    GoblinSword,
    GoblinAxe,
    GoblinHammer,
    Lancer,
    Torch,
    WarriorAttack1,
    WarriorAttack2,
}

impl NpcMeleeFx {
    pub fn new_barrel() -> Self {
        Self {
            variant: NpcMeleeFxVariant::BarrelOpen,
            timer: Timer::from_seconds(barrel::melee_fx_duration_secs(), TimerMode::Once),
        }
    }

    pub fn new_lancer() -> Self {
        Self {
            variant: NpcMeleeFxVariant::Lancer,
            timer: Timer::from_seconds(lancer::attack_duration_secs(), TimerMode::Once),
        }
    }

    pub fn new_goblin(variant: NpcMeleeFxVariant) -> Self {
        Self {
            variant,
            timer: Timer::from_seconds(goblin::melee_fx_duration_secs(variant), TimerMode::Once),
        }
    }

    pub fn new_torch() -> Self {
        Self {
            variant: NpcMeleeFxVariant::Torch,
            timer: Timer::from_seconds(torch::attack_duration_secs(), TimerMode::Once),
        }
    }

    pub fn new_warrior(variant: NpcMeleeFxVariant) -> Self {
        Self {
            variant,
            timer: Timer::from_seconds(warrior::melee_fx_duration_secs(variant), TimerMode::Once),
        }
    }
}

#[derive(Component, Clone, Debug)]
pub struct NpcHealAbility {
    pub base_amount: u32,
    pub base_cooldown_secs: f32,
    pub range: f32,
    pub cooldown: Timer,
}

impl NpcHealAbility {
    pub fn new(base_amount: u32, base_cooldown_secs: f32, range: f32) -> Self {
        Self {
            base_amount,
            base_cooldown_secs,
            range,
            cooldown: Timer::from_seconds(base_cooldown_secs, TimerMode::Repeating),
        }
    }
}

#[derive(Component, Clone, Debug)]
pub struct NpcHealFx {
    pub timer: Timer,
}

impl NpcHealFx {
    pub fn new_monk() -> Self {
        Self {
            timer: Timer::from_seconds(monk::heal_duration_secs(), TimerMode::Once),
        }
    }
}

#[derive(Component, Clone, Debug)]
pub struct NpcWorkFx {
    pub timer: Timer,
    pub variant: NpcWorkFxVariant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcWorkFxVariant {
    Settler,
    GoblinFishCast,
    GoblinDig,
    GoblinWater,
    GoblinMine,
    GoblinHammer,
}

impl NpcWorkFx {
    pub fn new_settler() -> Self {
        Self {
            timer: Timer::from_seconds(pawn::work_duration_secs(), TimerMode::Once),
            variant: NpcWorkFxVariant::Settler,
        }
    }

    pub fn new_goblin_fish_cast() -> Self {
        Self {
            timer: Timer::from_seconds(goblin::casting_duration_secs(), TimerMode::Once),
            variant: NpcWorkFxVariant::GoblinFishCast,
        }
    }

    pub fn new_goblin_dig() -> Self {
        Self {
            timer: Timer::from_seconds(goblin::dig_duration_secs(), TimerMode::Once),
            variant: NpcWorkFxVariant::GoblinDig,
        }
    }

    pub fn new_goblin_water() -> Self {
        Self {
            timer: Timer::from_seconds(goblin::watering_duration_secs(), TimerMode::Once),
            variant: NpcWorkFxVariant::GoblinWater,
        }
    }

    pub fn new_goblin_mine() -> Self {
        Self {
            timer: Timer::from_seconds(goblin::mining_duration_secs(), TimerMode::Once),
            variant: NpcWorkFxVariant::GoblinMine,
        }
    }

    pub fn new_goblin_hammer() -> Self {
        Self {
            timer: Timer::from_seconds(goblin::hammer_duration_secs(), TimerMode::Once),
            variant: NpcWorkFxVariant::GoblinHammer,
        }
    }
}

#[derive(Component, Clone, Debug)]
pub struct NpcHurtFx {
    pub timer: Timer,
}

impl NpcHurtFx {
    pub fn new_goblin() -> Self {
        Self {
            timer: Timer::from_seconds(goblin::hurt_duration_secs(), TimerMode::Once),
        }
    }
}

#[derive(Component, Clone, Debug)]
pub struct GoblinDeathFx {
    pub frame: usize,
    pub timer: Timer,
}

impl GoblinDeathFx {
    pub fn new() -> Self {
        Self {
            frame: 0,
            timer: Timer::from_seconds(1.0 / goblin::death_fps(), TimerMode::Repeating),
        }
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct NpcCombatAlert;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcFacingDirection {
    Down,
    DownRight,
    Right,
    UpRight,
    Up,
}

#[derive(Resource, Clone)]
pub struct NpcAssets {
    pub archer: ArcherAssets,
    pub barrel: BarrelAssets,
    pub goblin: GoblinAssets,
    pub monk: MonkAssets,
    pub pawn: PawnAssets,
    pub tnt: TntAssets,
    pub torch: TorchAssets,
    pub warrior: WarriorAssets,
    pub lancer: LancerAssets,
}

impl Default for NpcAnimalCare {
    fn default() -> Self {
        Self {
            range: NPC_FEED_RANGE,
            feed_cooldown: Timer::from_seconds(2.2, TimerMode::Repeating),
            tame_cooldown: Timer::from_seconds(5.0, TimerMode::Repeating),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct NpcSpawnProfile {
    age: NpcAge,
    gender: NpcGender,
    melee_damage: u32,
    melee_cooldown: f32,
    melee_range: f32,
}

fn role_for_spawn_index(index: usize) -> NpcRole {
    match index % 7 {
        0 => NpcRole::Settler,
        1 => NpcRole::Miner,
        2 => NpcRole::Soldier,
        3 => NpcRole::Noble,
        4 => NpcRole::Builder,
        5 => NpcRole::Farmer,
        _ => NpcRole::AnimalKeeper,
    }
}

fn role_for_kind(kind: NpcKind, spawn_index: usize) -> NpcRole {
    match kind {
        NpcKind::Settler => role_for_spawn_index(spawn_index),
        NpcKind::Archer => NpcRole::Archer,
        NpcKind::Lancer => NpcRole::Lancer,
        NpcKind::Monk => NpcRole::Monk,
        NpcKind::Goblin => NpcRole::Goblin,
        NpcKind::Warrior => NpcRole::Warrior,
        NpcKind::Barrel => NpcRole::Barrel,
        NpcKind::Tnt => NpcRole::Tnt,
        NpcKind::Torch => NpcRole::Torch,
    }
}

fn random_age_gender(rng: &mut impl Rng) -> (NpcAge, NpcGender) {
    let age = NpcAge(rng.random_range(18..=60));
    let gender = if rng.random_bool(0.5) {
        NpcGender::Female
    } else {
        NpcGender::Male
    };
    (age, gender)
}

fn npc_name_seed(owner: PlayerId, spawn_index: usize, cell: IVec2) -> u64 {
    ((owner.0 as u64) << 32)
        ^ ((spawn_index as u64) << 16)
        ^ (cell.x as u64)
        ^ ((cell.y as u64) << 8)
}

fn starter_inventory_for_kind(kind: NpcKind, starter_tool: Option<ItemKind>) -> Inventory {
    let mut inventory = Inventory::default();
    if let Some(tool) = starter_tool {
        let _ = inventory.add_item(tool, 1);
    }
    if matches!(kind, NpcKind::Archer) {
        let _ = inventory.add_item(archer::AMMO_KIND, archer::STARTING_ARROWS);
    }
    if matches!(kind, NpcKind::Tnt) {
        let _ = inventory.add_item(tnt::AMMO_KIND, tnt::STARTING_DYNAMITE);
    }
    inventory
}

fn sprite_for_npc_kind(kind: NpcKind, role_color: Color, assets: &NpcAssets) -> Sprite {
    match kind {
        NpcKind::Settler => {
            let mut sprite = pawn::sprite(assets);
            sprite.color = role_color;
            sprite
        }
        NpcKind::Archer => archer::sprite(assets),
        NpcKind::Barrel => barrel::sprite(assets),
        NpcKind::Goblin => goblin::sprite(assets),
        NpcKind::Torch => torch::sprite(assets),
        NpcKind::Lancer => Sprite {
            ..lancer::sprite(assets)
        },
        NpcKind::Monk => monk::sprite(assets),
        NpcKind::Tnt => tnt::sprite(assets),
        NpcKind::Warrior => warrior::sprite(assets),
    }
}

fn spawn_profile_for_kind(kind: NpcKind, rng: &mut impl Rng) -> NpcSpawnProfile {
    let (age, gender) = random_age_gender(rng);
    let (melee_damage, melee_cooldown, melee_range) = match kind {
        NpcKind::Lancer => (
            lancer::BASE_ATTACK_DAMAGE,
            lancer::BASE_ATTACK_COOLDOWN,
            lancer::ATTACK_RANGE,
        ),
        NpcKind::Warrior => (
            warrior::BASE_ATTACK_DAMAGE,
            warrior::BASE_ATTACK_COOLDOWN,
            warrior::ATTACK_RANGE,
        ),
        NpcKind::Barrel => (
            barrel::BASE_ATTACK_DAMAGE,
            barrel::BASE_ATTACK_COOLDOWN,
            barrel::ATTACK_RANGE,
        ),
        NpcKind::Tnt => (
            NPC_BASE_ATTACK_DAMAGE,
            NPC_BASE_ATTACK_COOLDOWN,
            NPC_ATTACK_RANGE,
        ),
        NpcKind::Torch => (
            torch::BASE_ATTACK_DAMAGE,
            torch::BASE_ATTACK_COOLDOWN,
            torch::ATTACK_RANGE,
        ),
        _ => (
            NPC_BASE_ATTACK_DAMAGE,
            NPC_BASE_ATTACK_COOLDOWN,
            NPC_ATTACK_RANGE,
        ),
    };
    NpcSpawnProfile {
        age,
        gender,
        melee_damage,
        melee_cooldown,
        melee_range,
    }
}

pub fn setup_npc_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    commands.insert_resource(NpcAssets {
        archer: archer::load_assets(&asset_server, &mut atlas_layouts),
        barrel: barrel::load_assets(&asset_server, &mut atlas_layouts),
        goblin: goblin::load_assets(&asset_server, &mut atlas_layouts),
        monk: monk::load_assets(&asset_server, &mut atlas_layouts),
        pawn: pawn::load_assets(&asset_server, &mut atlas_layouts),
        tnt: tnt::load_assets(&asset_server, &mut atlas_layouts),
        torch: torch::load_assets(&asset_server, &mut atlas_layouts),
        warrior: warrior::load_assets(&asset_server, &mut atlas_layouts),
        lancer: lancer::load_assets(&asset_server, &mut atlas_layouts),
    });
}

pub(crate) fn spawn_npc(
    commands: &mut Commands,
    map_root: Entity,
    balance: &GameBalance,
    assets: &NpcAssets,
    kind: NpcKind,
    cell: IVec2,
    spawn_index: usize,
    owner: PlayerId,
    grid: &MapGridDimensions,
) -> Entity {
    let mut rng = rand::rng();
    let role = role_for_kind(kind, spawn_index);
    let profile = spawn_profile_for_kind(kind, &mut rng);
    let display_name = if matches!(kind, NpcKind::Barrel) {
        format!("Mr Barrel {}", spawn_index + 1)
    } else if matches!(kind, NpcKind::Tnt) {
        format!("TNT Goblin {}", spawn_index + 1)
    } else if matches!(kind, NpcKind::Torch) {
        format!("Torch Goblin {}", spawn_index + 1)
    } else if matches!(kind, NpcKind::Goblin) {
        format!("Goblin {}", spawn_index + 1)
    } else {
        generated_display_name(
            GeneratedNameKind::Human,
            npc_name_seed(owner, spawn_index, cell),
        )
    };
    let color = role.color();
    let traits = role.traits();
    let need_tuning = NpcNeedTuning::random(&mut rng);
    let starter_tool = role.starter_tool();
    let skills = NpcSkills::from_role(role);
    let inventory = starter_inventory_for_kind(kind, starter_tool);
    let sprite = sprite_for_npc_kind(kind, color, assets);

    let mut entity_cmd = commands.spawn((
        Name::new(display_name),
        Npc,
        kind,
        role,
        skills,
        owner,
        profile.age,
        profile.gender,
        MoveSpeed::new(balance.settler.move_speed),
        inventory,
        InventoryCollector::default(),
        MapCell(cell),
        sprite,
        YSort { base_z: 1.75 },
        Transform::from_translation(cell_center_local(cell, grid).extend(1.0)),
    ));
    entity_cmd.insert((
        Vision::new(
            balance.settler.vision_radius,
            balance.settler.vision_fov_deg,
        ),
        LookDirection::new(Vec2::new(1.0, -0.2)),
        Hunger::default(),
        NpcMemoryLog::default(),
        NpcMood::default(),
        NpcSocialMemory::default(),
        NpcMemoryState::default(),
        NpcSocialState::default(),
        traits,
        need_tuning,
        Sleep::default(),
        WorkSchedule::default(),
    ));
    entity_cmd.insert((
        Hp::full(balance.settler.hp),
        RelationClass::Npc,
        Relations::with_defaults(24, 0),
    ));

    if let Some(tool) = starter_tool {
        entity_cmd.insert(EquippedTool { kind: tool });
    }

    let e = entity_cmd
        .insert((
            NpcMeleeAttack::new(
                profile.melee_damage,
                profile.melee_cooldown,
                profile.melee_range,
            ),
            NpcGathering::new(
                NPC_BASE_GATHER_AMOUNT,
                NPC_BASE_GATHER_COOLDOWN,
                NPC_GATHER_RANGE,
            ),
            NpcBuildPower {
                speed_multiplier: starter_tool
                    .and_then(|tool| tool.tool_spec())
                    .map(|spec| spec.build_speed_multiplier)
                    .unwrap_or(1.0)
                    * skills.construction_speed_multiplier(),
            },
            NpcAnimalCare::default(),
        ))
        .insert_if(
            (
                NpcHealAbility::new(
                    monk::BASE_HEAL_AMOUNT,
                    monk::BASE_HEAL_COOLDOWN,
                    monk::HEAL_RANGE,
                ),
                NpcAnimation::new_monk(),
            ),
            || matches!(kind, NpcKind::Monk),
        )
        .insert_if(NpcAnimation::new_settler(), || matches!(kind, NpcKind::Settler))
        .insert_if(NpcAnimation::new_goblin(), || {
            matches!(kind, NpcKind::Goblin)
        })
        .insert_if(CanSwim, || matches!(kind, NpcKind::Goblin))
        .insert_if(NpcAnimation::new_warrior(), || {
            matches!(kind, NpcKind::Warrior)
        })
        .insert_if(NpcAnimation::new_barrel(), || {
            matches!(kind, NpcKind::Barrel)
        })
        .insert_if(NpcAnimation::new_tnt(), || matches!(kind, NpcKind::Tnt))
        .insert_if(NpcAnimation::new_torch(), || matches!(kind, NpcKind::Torch))
        .insert_if(
            (
                NpcRangedAttack::new(
                    archer::BASE_ATTACK_DAMAGE,
                    archer::BASE_ATTACK_COOLDOWN,
                    archer::ATTACK_RANGE,
                    archer::AMMO_KIND,
                    1,
                    crate::combat::ArrowProjectileKind::Normal,
                ),
                NpcAnimation::new_archer(),
            ),
            || matches!(kind, NpcKind::Archer),
        )
        .insert_if(
            NpcRangedAttack::new(
                tnt::BASE_ATTACK_DAMAGE,
                tnt::BASE_ATTACK_COOLDOWN,
                tnt::ATTACK_RANGE,
                tnt::AMMO_KIND,
                1,
                crate::combat::ArrowProjectileKind::Dynamite,
            ),
            || matches!(kind, NpcKind::Tnt),
        )
        .insert_if(NpcAnimation::new_lancer(), || {
            matches!(kind, NpcKind::Lancer)
        })
        .id();
    commands.entity(map_root).add_child(e);
    e
}

fn facing_direction_for_look(look: Vec2) -> NpcFacingDirection {
    let dir = look.normalize_or_zero();
    let ax = dir.x.abs();
    let ay = dir.y.abs();
    if ay >= 0.82 && ax <= 0.35 {
        if dir.y >= 0.0 {
            NpcFacingDirection::Up
        } else {
            NpcFacingDirection::Down
        }
    } else if ax >= 0.88 && ay <= 0.28 {
        NpcFacingDirection::Right
    } else if dir.y >= 0.0 {
        NpcFacingDirection::UpRight
    } else {
        NpcFacingDirection::DownRight
    }
}

pub fn npc_go_home_to_sleep(
    mut commands: Commands,
    time: Res<Time>,
    grid: Res<MapGridDimensions>,
    residences: Query<
        &crate::buildings::BuildingFootprint,
        (
            With<Building>,
            Or<(With<HouseResidence>, With<MonasteryResidence>)>,
            Without<BuildingUpgrade>,
        ),
    >,
    mut occupancy: ResMut<MoverOccupancy>,
    mut npcs: Query<
        (
            Entity,
            &MoveSpeed,
            &mut MapCell,
            &mut Transform,
            &mut LookDirection,
            &Sleep,
            Option<&ResidentOf>,
            Option<&mut NpcMotion>,
        ),
        With<Npc>,
    >,
) {
    for (entity, move_speed, mut cell, mut tf, mut look, sleep, resident_of, motion) in &mut npcs {
        if sleep.rest <= SLEEP_EXHAUSTED_THRESHOLD {
            if motion
                .as_ref()
                .is_some_and(|motion| motion.goal == NpcMotionGoal::SleepHome)
            {
                commands.entity(entity).remove::<NpcMotion>();
            }
            continue;
        }

        let Some(footprint) = resident_of.and_then(|resident| residences.get(resident.0).ok())
        else {
            if motion
                .as_ref()
                .is_some_and(|motion| motion.goal == NpcMotionGoal::SleepHome)
            {
                commands.entity(entity).remove::<NpcMotion>();
            }
            continue;
        };

        if !sleep.sleeping {
            if motion
                .as_ref()
                .is_some_and(|motion| motion.goal == NpcMotionGoal::SleepHome)
            {
                commands.entity(entity).remove::<NpcMotion>();
            }
            continue;
        }

        let target_cell = nearest_footprint_cell(footprint, cell.0);
        if footprint.cells().any(|occupied| occupied == cell.0) {
            if motion
                .as_ref()
                .is_some_and(|motion| motion.goal == NpcMotionGoal::SleepHome)
            {
                commands.entity(entity).remove::<NpcMotion>();
            }
            tf.translation.x = cell_center_local(cell.0, &grid).x;
            tf.translation.y = cell_center_local(cell.0, &grid).y;
            continue;
        }

        if let Some(mut motion) = motion {
            if motion.goal != NpcMotionGoal::SleepHome {
                continue;
            }
            motion.timer.tick(time.delta());
            let duration = motion.timer.duration().as_secs_f32().max(f32::EPSILON);
            let t = (motion.timer.elapsed_secs() / duration).clamp(0.0, 1.0);
            let eased = t * t * (3.0 - 2.0 * t);
            let pos = motion.start.lerp(motion.end, eased);
            tf.translation.x = pos.x;
            tf.translation.y = pos.y;
            if motion.timer.just_finished() {
                if let Some(arrived_cell) = world_pos_to_cell(motion.end, &grid) {
                    cell.0 = arrived_cell;
                }
                tf.translation.x = motion.end.x;
                tf.translation.y = motion.end.y;
                commands.entity(entity).remove::<NpcMotion>();
            }
            continue;
        }

        let delta = target_cell - cell.0;
        let step = if delta.x.abs() >= delta.y.abs() && delta.x != 0 {
            IVec2::new(delta.x.signum(), 0)
        } else if delta.y != 0 {
            IVec2::new(0, delta.y.signum())
        } else {
            IVec2::ZERO
        };
        if step == IVec2::ZERO {
            continue;
        }

        let next = cell.0 + step;
        if !occupancy.move_occupant(cell.0, next) {
            continue;
        }

        let start = cell_center_local(cell.0, &grid);
        let end = cell_center_local(next, &grid);
        let direction = (end - start).normalize_or_zero();
        look.value = direction;
        let distance = start.distance(end).max(1.0);
        commands.entity(entity).insert(NpcMotion {
            start,
            end,
            timer: Timer::from_seconds(
                (distance / move_speed.units_per_sec).max(NPC_HOME_STEP_MIN_SECS),
                TimerMode::Once,
            ),
            goal: NpcMotionGoal::SleepHome,
        });
    }
}

pub fn npc_raid_enemy_factions(
    mut commands: Commands,
    time: Res<Time>,
    grid: Res<MapGridDimensions>,
    faction_diplomacy: Query<(&PlayerId, &FactionDiplomacy), With<Player>>,
    faction_power: Query<(&PlayerId, &FactionPower), With<Player>>,
    mut occupancy: ResMut<MoverOccupancy>,
    mut npcs: ParamSet<(
        Query<
            (
                Entity,
                &PlayerId,
                &MoveSpeed,
                &Sleep,
                &mut MapCell,
                &mut Transform,
                &mut LookDirection,
                Option<&mut NpcMotion>,
            ),
            With<Npc>,
        >,
        Query<(Entity, &PlayerId, &MapCell), With<Npc>>,
    )>,
    hostile_buildings: Query<
        (&PlayerId, &BuildingFootprint),
        (With<Building>, Without<BuildingUpgrade>),
    >,
) {
    let raid_target_npcs = npcs
        .p1()
        .iter()
        .map(|(entity, owner, cell)| (entity, *owner, cell.0))
        .collect::<Vec<_>>();

    for (entity, owner, move_speed, sleep, mut cell, mut tf, mut look, motion) in &mut npcs.p0() {
        if sleep.sleeping {
            if motion
                .as_ref()
                .is_some_and(|motion| motion.goal == NpcMotionGoal::Raid)
            {
                commands.entity(entity).remove::<NpcMotion>();
            }
            continue;
        }

        if let Some(mut motion) = motion {
            if motion.goal != NpcMotionGoal::Raid {
                continue;
            }

            motion.timer.tick(time.delta());
            let duration = motion.timer.duration().as_secs_f32().max(f32::EPSILON);
            let t = (motion.timer.elapsed_secs() / duration).clamp(0.0, 1.0);
            let eased = t * t * (3.0 - 2.0 * t);
            let pos = motion.start.lerp(motion.end, eased);
            tf.translation.x = pos.x;
            tf.translation.y = pos.y;

            if motion.timer.just_finished() {
                if let Some(arrived_cell) = world_pos_to_cell(motion.end, &grid) {
                    cell.0 = arrived_cell;
                }
                tf.translation.x = motion.end.x;
                tf.translation.y = motion.end.y;
                commands.entity(entity).remove::<NpcMotion>();
            }
            continue;
        }

        let mut target_cell = None;
        let mut best_score = i32::MAX;

        for (target_entity, target_owner, target_npc_cell) in &raid_target_npcs {
            if *target_entity == entity {
                continue;
            }
            if faction_raid_aggression_between(
                *owner,
                *target_owner,
                &faction_diplomacy,
                &faction_power,
            ) < 0.42
            {
                continue;
            }
            if !matches!(
                effective_ai_status_between(
                    *owner,
                    *target_owner,
                    &faction_diplomacy,
                    &faction_power,
                ),
                FactionDiplomacyStatus::Enemy
            ) {
                continue;
            }

            let delta = *target_npc_cell - cell.0;
            let score = delta.x.abs() + delta.y.abs();
            if score < best_score {
                best_score = score;
                target_cell = Some(*target_npc_cell);
            }
        }

        for (target_owner, footprint) in &hostile_buildings {
            if faction_raid_aggression_between(
                *owner,
                *target_owner,
                &faction_diplomacy,
                &faction_power,
            ) < 0.42
            {
                continue;
            }
            if !matches!(
                effective_ai_status_between(
                    *owner,
                    *target_owner,
                    &faction_diplomacy,
                    &faction_power,
                ),
                FactionDiplomacyStatus::Enemy
            ) {
                continue;
            }

            let raid_cell = nearest_footprint_cell(footprint, cell.0);
            let delta = raid_cell - cell.0;
            let score = delta.x.abs() + delta.y.abs() - 1;
            if score < best_score {
                best_score = score;
                target_cell = Some(raid_cell);
            }
        }

        let Some(target_cell) = target_cell else {
            continue;
        };

        let delta = target_cell - cell.0;
        let engaged = delta.x.abs() <= 1 && delta.y.abs() <= 1;
        if engaged {
            continue;
        }

        let step = if delta.x.abs() >= delta.y.abs() && delta.x != 0 {
            IVec2::new(delta.x.signum(), 0)
        } else if delta.y != 0 {
            IVec2::new(0, delta.y.signum())
        } else {
            IVec2::ZERO
        };
        if step == IVec2::ZERO {
            continue;
        }

        let next = cell.0 + step;
        if !occupancy.move_occupant(cell.0, next) {
            continue;
        }

        let start = cell_center_local(cell.0, &grid);
        let end = cell_center_local(next, &grid);
        let direction = (end - start).normalize_or_zero();
        look.value = direction;
        let distance = start.distance(end).max(1.0);
        commands.entity(entity).insert(NpcMotion {
            start,
            end,
            timer: Timer::from_seconds(
                (distance / move_speed.units_per_sec).max(NPC_RAID_STEP_MIN_SECS),
                TimerMode::Once,
            ),
            goal: NpcMotionGoal::Raid,
        });
    }
}

fn nearest_footprint_cell(footprint: &crate::buildings::BuildingFootprint, from: IVec2) -> IVec2 {
    footprint
        .cells()
        .min_by_key(|cell| {
            let delta = *cell - from;
            delta.x.abs() + delta.y.abs()
        })
        .unwrap_or(from)
}
