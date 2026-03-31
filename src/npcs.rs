//! NPC: поселенец — маркер, вид и клетка на карте.

#![allow(dead_code)] // Часть полей уже нужна как фундамент для следующих систем.

mod archer;
mod animation_plugin;
mod behavior_plugin;
mod lancer;
mod monk;
mod pawn;
mod support_plugin;
mod warrior;

use bevy::prelude::*;
use game_types::{
    GameBalance, GeneratedNameKind, Hp, LookDirection, MoveSpeed, RelationClass, Relations,
    TamedBy, Vision, generated_display_name,
};
use rand::Rng;
use sheep::MoverOccupancy;
use std::collections::HashMap;

use crate::animals::{Animal, AnimalKind};
use crate::buildings::{
    Building, BuildingFootprint, BuildingUpgrade, HouseResidence, MonasteryResidence,
};
use crate::gatherables::{GoldSource, StoneSource, WoodSource};
use crate::inventory::{EquippedTool, Inventory, InventoryCollector, ItemKind, spawn_world_item};
use crate::map::{CELL_SIZE, MapRootEntity, TileMap, YSort, cell_center_local, grass_cells};
use crate::resources::{
    FactionDiplomacy, FactionDiplomacyStatus, FactionPower, Player, PlayerId,
    effective_ai_status_between, faction_raid_aggression_between,
};
use crate::time_of_day::GameClock;

pub use archer::ArcherAssets;
pub use animation_plugin::NpcAnimationPlugin;
pub use behavior_plugin::NpcBehaviorPlugin;
pub use lancer::LancerAssets;
pub use monk::MonkAssets;
pub use pawn::PawnAssets;
pub use support_plugin::NpcSupportPlugin;
pub use warrior::WarriorAssets;

pub const INITIAL_SETTLERS: usize = 7;
pub const INITIAL_OTHER_FACTION_SETTLERS: usize = 3;
pub const INITIAL_ARCHERS: usize = 1;
pub const INITIAL_OTHER_FACTION_ARCHERS: usize = 1;
pub const INITIAL_LANCERS: usize = 1;
pub const INITIAL_OTHER_FACTION_LANCERS: usize = 1;
pub const INITIAL_MONKS: usize = 1;
pub const INITIAL_OTHER_FACTION_MONKS: usize = 1;
pub const INITIAL_PAWNS: usize = 2;
pub const INITIAL_OTHER_FACTION_PAWNS: usize = 1;
pub const INITIAL_WARRIORS: usize = 1;
pub const INITIAL_OTHER_FACTION_WARRIORS: usize = 1;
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
const NPC_HOME_STEP_MIN_SECS: f32 = 0.18;
const NPC_RAID_STEP_MIN_SECS: f32 = 0.16;
const NPC_RAID_SUPPORT_RANGE_CELLS: i32 = 7;

/// Маркер сущности-NPC (общие системы: AI, сохранения).
#[derive(Component, Debug)]
pub struct Npc;

/// Вид NPC.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum NpcKind {
    /// Поселенец.
    Settler,
    /// Первый дальнобойный NPC.
    Archer,
    /// Копейщик ближнего боя.
    Lancer,
    /// Поддержка и лечение союзников.
    Monk,
    /// Крестьянин с инструментами и рабочими анимациями.
    Pawn,
    /// Тяжёлый мечник.
    Warrior,
}

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum NpcRole {
    Settler,
    Archer,
    Lancer,
    Monk,
    Pawn,
    Warrior,
    Miner,
    Soldier,
    Noble,
    Builder,
    Farmer,
    AnimalKeeper,
}

impl NpcRole {
    pub const fn label(self) -> &'static str {
        match self {
            NpcRole::Settler => "Settler",
            NpcRole::Archer => "Archer",
            NpcRole::Lancer => "Lancer",
            NpcRole::Monk => "Monk",
            NpcRole::Pawn => "Pawn",
            NpcRole::Warrior => "Warrior",
            NpcRole::Miner => "Miner",
            NpcRole::Soldier => "Soldier",
            NpcRole::Noble => "Noble",
            NpcRole::Builder => "Builder",
            NpcRole::Farmer => "Farmer",
            NpcRole::AnimalKeeper => "AnimalKeeper",
        }
    }

    pub const fn short_description(self) -> &'static str {
        match self {
            NpcRole::Settler => {
                "Универсальный житель без специализации. Подходит для базовых работ и быстро переучивается под новую задачу."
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
            NpcRole::Pawn => {
                "Крестьянин-работяга. Добывает ресурсы, носит базовые инструменты и помогает стройке."
            }
            NpcRole::Warrior => {
                "Тяжёлый мечник ближнего боя. Держит фронт и использует два разных паттерна удара."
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
            NpcRole::Pawn => None,
            NpcRole::Warrior => Some(ItemKind::Sword),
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
            NpcRole::Settler => Color::srgb(0.62, 0.44, 0.32),
            NpcRole::Archer => Color::WHITE,
            NpcRole::Lancer => Color::WHITE,
            NpcRole::Monk => Color::WHITE,
            NpcRole::Pawn => Color::WHITE,
            NpcRole::Warrior => Color::WHITE,
            NpcRole::Miner => Color::srgb(0.42, 0.50, 0.58),
            NpcRole::Soldier => Color::srgb(0.56, 0.30, 0.28),
            NpcRole::Noble => Color::srgb(0.68, 0.60, 0.34),
            NpcRole::Builder => Color::srgb(0.70, 0.46, 0.24),
            NpcRole::Farmer => Color::srgb(0.46, 0.62, 0.26),
            NpcRole::AnimalKeeper => Color::srgb(0.36, 0.56, 0.44),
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

#[derive(Component, Clone, Debug)]
pub struct WorkSchedule {
    pub sleep_hours: [bool; 24],
}

impl Default for WorkSchedule {
    fn default() -> Self {
        let mut sleep_hours = [false; 24];
        for hour in 0..8 {
            sleep_hours[hour] = true;
        }
        Self { sleep_hours }
    }
}

#[derive(Component, Clone, Debug)]
pub struct NpcMotion {
    pub start: Vec2,
    pub end: Vec2,
    pub target_cell: IVec2,
    pub timer: Timer,
    pub goal: NpcMotionGoal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcMotionGoal {
    SleepHome,
    Raid,
    Tactical,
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
                construction: 2,
                mining: 2,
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
            NpcRole::Pawn => Self {
                melee: 2,
                social: 2,
                intellect: 2,
                shooting: 1,
                construction: 5,
                mining: 5,
            },
            NpcRole::Warrior => Self {
                melee: 10,
                social: 2,
                intellect: 2,
                shooting: 1,
                construction: 1,
                mining: 1,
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
    Run,
    Shoot,
    Attack,
    Defend,
    Heal,
    Work,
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

    pub fn new_pawn() -> Self {
        Self {
            state: NpcAnimationState::Idle,
            frame: 0,
            timer: Timer::from_seconds(1.0 / pawn::idle_fps(), TimerMode::Repeating),
        }
    }

    pub fn new_warrior() -> Self {
        Self {
            state: NpcAnimationState::Idle,
            frame: 0,
            timer: Timer::from_seconds(1.0 / warrior::idle_fps(), TimerMode::Repeating),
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
}

#[derive(Component, Clone, Debug)]
pub struct NpcMeleeFx {
    pub variant: NpcMeleeFxVariant,
    pub timer: Timer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcMeleeFxVariant {
    Lancer,
    WarriorAttack1,
    WarriorAttack2,
}

impl NpcMeleeFx {
    pub fn new_lancer() -> Self {
        Self {
            variant: NpcMeleeFxVariant::Lancer,
            timer: Timer::from_seconds(lancer::attack_duration_secs(), TimerMode::Once),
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
pub struct MonkHealEffectFx {
    pub timer: Timer,
}

#[derive(Component, Clone, Debug)]
pub struct NpcWorkFx {
    pub timer: Timer,
}

impl NpcWorkFx {
    pub fn new_pawn() -> Self {
        Self {
            timer: Timer::from_seconds(pawn::work_duration_secs(), TimerMode::Once),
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
    pub monk: MonkAssets,
    pub pawn: PawnAssets,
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
struct InitialFactionNpcCounts {
    settlers: usize,
    archers: usize,
    lancers: usize,
    monks: usize,
    pawns: usize,
    warriors: usize,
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
        NpcKind::Pawn => role_for_spawn_index(spawn_index),
        NpcKind::Warrior => NpcRole::Warrior,
    }
}

fn initial_counts_for_owner(owner: PlayerId) -> InitialFactionNpcCounts {
    if owner.0 == 0 {
        InitialFactionNpcCounts {
            settlers: INITIAL_SETTLERS,
            archers: INITIAL_ARCHERS,
            lancers: INITIAL_LANCERS,
            monks: INITIAL_MONKS,
            pawns: INITIAL_PAWNS,
            warriors: INITIAL_WARRIORS,
        }
    } else {
        InitialFactionNpcCounts {
            settlers: INITIAL_OTHER_FACTION_SETTLERS,
            archers: INITIAL_OTHER_FACTION_ARCHERS,
            lancers: INITIAL_OTHER_FACTION_LANCERS,
            monks: INITIAL_OTHER_FACTION_MONKS,
            pawns: INITIAL_OTHER_FACTION_PAWNS,
            warriors: INITIAL_OTHER_FACTION_WARRIORS,
        }
    }
}

fn next_free_grass_cell(
    grass: &[IVec2],
    next_cell_index: &mut usize,
    occupancy: &mut MoverOccupancy,
) -> Option<IVec2> {
    while *next_cell_index < grass.len() {
        let cell = grass[*next_cell_index];
        *next_cell_index += 1;
        if occupancy.try_occupy(cell) {
            return Some(cell);
        }
    }
    None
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
    inventory
}

fn sprite_for_npc_kind(kind: NpcKind, role_color: Color, assets: &NpcAssets) -> Sprite {
    match kind {
        NpcKind::Settler => Sprite {
            color: role_color,
            custom_size: Some(CELL_SIZE * 0.55),
            ..default()
        },
        NpcKind::Archer => archer::sprite(assets),
        NpcKind::Lancer => Sprite {
            ..lancer::sprite(assets)
        },
        NpcKind::Monk => monk::sprite(assets),
        NpcKind::Pawn => pawn::sprite(assets),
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
        _ => (NPC_BASE_ATTACK_DAMAGE, NPC_BASE_ATTACK_COOLDOWN, NPC_ATTACK_RANGE),
    };
    NpcSpawnProfile {
        age,
        gender,
        melee_damage,
        melee_cooldown,
        melee_range,
    }
}

fn spawn_initial_group(
    commands: &mut Commands,
    balance: &GameBalance,
    assets: &NpcAssets,
    map_root: Entity,
    occupancy: &mut MoverOccupancy,
    grass: &[IVec2],
    next_cell_index: &mut usize,
    kind: NpcKind,
    count: usize,
    owner: PlayerId,
    spawn_index_base: usize,
) -> usize {
    let mut spawned = 0usize;
    while spawned < count {
        let Some(cell) = next_free_grass_cell(grass, next_cell_index, occupancy) else {
            break;
        };
        let _ = spawn_npc(
            commands,
            map_root,
            balance,
            assets,
            kind,
            cell,
            spawn_index_base + spawned,
            owner,
        );
        spawned += 1;
    }
    spawned
}

fn convert_pawns_into_specialists(
    commands: &mut Commands,
    balance: &GameBalance,
    assets: &NpcAssets,
    map_root: Entity,
    occupancy: &mut MoverOccupancy,
    grass: &[IVec2],
    next_cell_index: &mut usize,
    spawned_pawns: &mut Vec<(Entity, IVec2)>,
    kind: NpcKind,
    count: usize,
    owner: PlayerId,
    spawn_index_base: usize,
) -> usize {
    let mut spawned = 0usize;
    while spawned < count {
        let Some(cell) = next_free_grass_cell(grass, next_cell_index, occupancy) else {
            break;
        };
        let Some((pawn_entity, pawn_cell)) = spawned_pawns.pop() else {
            occupancy.vacate(cell);
            break;
        };
        commands.entity(pawn_entity).despawn();
        occupancy.vacate(pawn_cell);
        let _ = spawn_npc(
            commands,
            map_root,
            balance,
            assets,
            kind,
            cell,
            spawn_index_base + spawned,
            owner,
        );
        spawned += 1;
    }
    spawned
}

pub fn setup_npc_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    commands.insert_resource(NpcAssets {
        archer: archer::load_assets(&asset_server, &mut atlas_layouts),
        monk: monk::load_assets(&asset_server, &mut atlas_layouts),
        pawn: pawn::load_assets(&asset_server, &mut atlas_layouts),
        warrior: warrior::load_assets(&asset_server, &mut atlas_layouts),
        lancer: lancer::load_assets(&asset_server, &mut atlas_layouts),
    });
}

fn spawn_npc(
    commands: &mut Commands,
    map_root: Entity,
    balance: &GameBalance,
    assets: &NpcAssets,
    kind: NpcKind,
    cell: IVec2,
    spawn_index: usize,
    owner: PlayerId,
) -> Entity {
    let mut rng = rand::rng();
    let role = role_for_kind(kind, spawn_index);
    let profile = spawn_profile_for_kind(kind, &mut rng);
    let display_name = generated_display_name(GeneratedNameKind::Human, npc_name_seed(owner, spawn_index, cell));
    let color = role.color();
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
        Transform::from_translation(cell_center_local(cell).extend(1.0)),
    ));
    entity_cmd.insert((
        Vision::new(
            balance.settler.vision_radius,
            balance.settler.vision_fov_deg,
        ),
        LookDirection::new(Vec2::new(1.0, -0.2)),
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
        .insert_if(NpcAnimation::new_pawn(), || matches!(kind, NpcKind::Pawn))
        .insert_if(NpcAnimation::new_warrior(), || matches!(kind, NpcKind::Warrior))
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
        .insert_if(NpcAnimation::new_lancer(), || matches!(kind, NpcKind::Lancer))
        .id();
    commands.entity(map_root).add_child(e);
    e
}

pub fn setup_npcs(
    mut commands: Commands,
    balance: Res<GameBalance>,
    assets: Res<NpcAssets>,
    tilemap: Res<TileMap>,
    map_root: Res<MapRootEntity>,
    players: Query<&PlayerId, With<Player>>,
    mut occupancy: ResMut<MoverOccupancy>,
) {
    let grass = grass_cells(&tilemap);
    let mut next_cell_index = 0usize;
    for (player_index, owner) in players.iter().enumerate() {
        let counts = initial_counts_for_owner(*owner);
        let settler_spawn_index_base = player_index * INITIAL_SETTLERS;
        let _ = spawn_initial_group(
            &mut commands,
            &balance,
            &assets,
            map_root.0,
            &mut occupancy,
            &grass,
            &mut next_cell_index,
            NpcKind::Settler,
            counts.settlers,
            *owner,
            settler_spawn_index_base,
        );

        let pawn_spawn_index_base = settler_spawn_index_base + counts.settlers;
        let pawn_target_count = counts.pawns + counts.archers + counts.lancers + counts.monks;
        let mut spawned_pawns = Vec::new();
        for pawns_spawned in 0..pawn_target_count {
            let Some(cell) = next_free_grass_cell(&grass, &mut next_cell_index, &mut occupancy) else {
                break;
            };
            let pawn_entity = spawn_npc(
                &mut commands,
                map_root.0,
                &balance,
                &assets,
                NpcKind::Pawn,
                cell,
                pawn_spawn_index_base + pawns_spawned,
                *owner,
            );
            spawned_pawns.push((pawn_entity, cell));
        }

        let archer_spawn_index_base = settler_spawn_index_base + counts.settlers;
        let _ = convert_pawns_into_specialists(
            &mut commands,
            &balance,
            &assets,
            map_root.0,
            &mut occupancy,
            &grass,
            &mut next_cell_index,
            &mut spawned_pawns,
            NpcKind::Archer,
            counts.archers,
            *owner,
            archer_spawn_index_base,
        );

        let lancer_spawn_index_base = archer_spawn_index_base + counts.archers;
        let _ = convert_pawns_into_specialists(
            &mut commands,
            &balance,
            &assets,
            map_root.0,
            &mut occupancy,
            &grass,
            &mut next_cell_index,
            &mut spawned_pawns,
            NpcKind::Lancer,
            counts.lancers,
            *owner,
            lancer_spawn_index_base,
        );

        let monk_spawn_index_base = lancer_spawn_index_base + counts.lancers;
        let _ = convert_pawns_into_specialists(
            &mut commands,
            &balance,
            &assets,
            map_root.0,
            &mut occupancy,
            &grass,
            &mut next_cell_index,
            &mut spawned_pawns,
            NpcKind::Monk,
            counts.monks,
            *owner,
            monk_spawn_index_base,
        );

        let warrior_spawn_index_base = monk_spawn_index_base + counts.monks;
        let _ = spawn_initial_group(
            &mut commands,
            &balance,
            &assets,
            map_root.0,
            &mut occupancy,
            &grass,
            &mut next_cell_index,
            NpcKind::Warrior,
            counts.warriors,
            *owner,
            warrior_spawn_index_base,
        );
    }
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

        let Some(footprint) = resident_of.and_then(|resident| residences.get(resident.0).ok()) else {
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
            tf.translation.x = cell_center_local(cell.0).x;
            tf.translation.y = cell_center_local(cell.0).y;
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
                cell.0 = motion.target_cell;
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

        let start = cell_center_local(cell.0);
        let end = cell_center_local(next);
        let direction = (end - start).normalize_or_zero();
        look.value = direction;
        let distance = start.distance(end).max(1.0);
        commands.entity(entity).insert(NpcMotion {
            start,
            end,
            target_cell: next,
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
                cell.0 = motion.target_cell;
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

        let start = cell_center_local(cell.0);
        let end = cell_center_local(next);
        let direction = (end - start).normalize_or_zero();
        look.value = direction;
        let distance = start.distance(end).max(1.0);
        commands.entity(entity).insert(NpcMotion {
            start,
            end,
            target_cell: next,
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
