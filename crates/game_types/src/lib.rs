use bevy_ecs::prelude::*;
use bevy_math::Vec2;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

mod ysort;

pub use ysort::{
    YSort, YSortUpdateEachFrame, Y_SORT_SCALE, apply_y_sort_from_translation,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeneratedNameKind {
    Human,
    Sheep,
    Duck,
}

impl GeneratedNameKind {
    const fn title(self) -> &'static str {
        match self {
            Self::Human => "Human",
            Self::Sheep => "Sheep",
            Self::Duck => "Duck",
        }
    }
}

pub fn generated_name(kind: GeneratedNameKind, seed: u64) -> String {
    const HUMAN_FIRST: &[&str] = &[
        "Alden", "Borin", "Celia", "Darian", "Elric", "Faye", "Garen", "Helena", "Ivor", "Jora",
        "Kael", "Lina", "Marek", "Nora", "Oren", "Petra", "Quin", "Rhea", "Soren", "Talia",
        "Ulric", "Vera", "Wren", "Yorik",
    ];
    const HUMAN_LAST: &[&str] = &[
        "Ashfield",
        "Briar",
        "Coldbrook",
        "Dunmere",
        "Emberfall",
        "Fenwick",
        "Graymark",
        "Hollow",
        "Ironwood",
        "Kestrel",
        "Lightfoot",
        "Mornhill",
        "Northpass",
        "Oakridge",
        "Pineward",
        "Ravencrest",
        "Stonewell",
        "Thorn",
        "Vale",
        "Westmere",
    ];
    const SHEEP_NAMES: &[&str] = &[
        "Bramble", "Clover", "Cotton", "Daisy", "Fluff", "Hazel", "Mallow", "Misty", "Nibble",
        "Puff", "Sable", "Snowdrop", "Thistle", "Tuft", "Willow", "Woola",
    ];
    const DUCK_NAMES: &[&str] = &[
        "Bubbles", "Dabble", "Drift", "Marsh", "Nib", "Paddle", "Pebble", "Pond", "Ripple",
        "Sedge", "Skipper", "Splash", "Waddle", "Whistle", "Yarrow", "Zephyr",
    ];

    let mixed = mix_seed(seed);
    match kind {
        GeneratedNameKind::Human => {
            let first = HUMAN_FIRST[(mixed as usize) % HUMAN_FIRST.len()];
            let last = HUMAN_LAST[((mixed >> 11) as usize) % HUMAN_LAST.len()];
            format!("{first} {last}")
        }
        GeneratedNameKind::Sheep => {
            let base = SHEEP_NAMES[(mixed as usize) % SHEEP_NAMES.len()];
            let suffix = 10 + ((mixed >> 9) % 90) as u32;
            format!("{base} {suffix}")
        }
        GeneratedNameKind::Duck => {
            let base = DUCK_NAMES[(mixed as usize) % DUCK_NAMES.len()];
            let suffix = 10 + ((mixed >> 9) % 90) as u32;
            format!("{base} {suffix}")
        }
    }
}

pub fn generated_display_name(kind: GeneratedNameKind, seed: u64) -> String {
    format!("{} {}", kind.title(), generated_name(kind, seed))
}

fn mix_seed(seed: u64) -> u64 {
    let mut x = seed ^ 0x9E37_79B9_7F4A_7C15;
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

#[derive(Component, Clone, Copy, Debug)]
pub struct Hp {
    pub current: u32,
    pub max: u32,
}

impl Hp {
    pub const fn new(current: u32, max: u32) -> Self {
        Self { current, max }
    }

    pub const fn full(max: u32) -> Self {
        Self { current: max, max }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RelationClass {
    Npc,
    Animal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelationTier {
    Hated,
    Hostile,
    Bad,
    Neutral,
    Good,
    Great,
    Best,
}

impl RelationTier {
    pub const fn from_score(score: i16) -> Self {
        match score {
            i16::MIN..=-80 => Self::Hated,
            -79..=-40 => Self::Hostile,
            -39..=-10 => Self::Bad,
            -9..=9 => Self::Neutral,
            10..=39 => Self::Good,
            40..=79 => Self::Great,
            _ => Self::Best,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Hated => "Hated",
            Self::Hostile => "Hostile",
            Self::Bad => "Bad",
            Self::Neutral => "Neutral",
            Self::Good => "Good",
            Self::Great => "Great",
            Self::Best => "Best",
        }
    }

    pub const fn is_hostile(self) -> bool {
        matches!(self, Self::Hated | Self::Hostile)
    }

    pub const fn is_good(self) -> bool {
        matches!(self, Self::Good | Self::Great | Self::Best)
    }
}

#[derive(Component, Clone, Debug, Default)]
pub struct Relations {
    pub npc_default: i16,
    pub animal_default: i16,
    pub explicit: HashMap<Entity, i16>,
}

impl Relations {
    pub const MIN: i16 = -100;
    pub const MAX: i16 = 100;

    pub fn neutral() -> Self {
        Self {
            npc_default: 0,
            animal_default: 0,
            explicit: HashMap::new(),
        }
    }

    pub fn with_defaults(npc_default: i16, animal_default: i16) -> Self {
        let mut relations = Self::neutral();
        relations.npc_default = Self::clamp_score(npc_default);
        relations.animal_default = Self::clamp_score(animal_default);
        relations
    }

    pub fn clamp_score(score: i16) -> i16 {
        score.clamp(Self::MIN, Self::MAX)
    }

    pub fn set(&mut self, entity: Entity, score: i16) {
        self.explicit.insert(entity, Self::clamp_score(score));
    }

    pub fn remove(&mut self, entity: Entity) {
        self.explicit.remove(&entity);
    }

    pub fn score_to_entity(&self, entity: Entity) -> Option<i16> {
        self.explicit.get(&entity).copied()
    }

    pub fn score_to_class(&self, class: RelationClass) -> i16 {
        match class {
            RelationClass::Npc => self.npc_default,
            RelationClass::Animal => self.animal_default,
        }
    }

    pub fn resolved_score(&self, entity: Entity, class: RelationClass) -> i16 {
        self.score_to_entity(entity)
            .unwrap_or_else(|| self.score_to_class(class))
    }

    pub fn tier_to_entity(&self, entity: Entity, class: RelationClass) -> RelationTier {
        RelationTier::from_score(self.resolved_score(entity, class))
    }

    pub fn add_score_to_entity(
        &mut self,
        entity: Entity,
        delta: i16,
        default_class: RelationClass,
    ) -> i16 {
        let base = self.resolved_score(entity, default_class);
        let next = Self::clamp_score(base + delta);
        self.explicit.insert(entity, next);
        next
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct TamedBy(pub Entity);

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct DeathDrops {
    pub food: u32,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct MoveSpeed {
    pub units_per_sec: f32,
}

impl MoveSpeed {
    pub const fn new(units_per_sec: f32) -> Self {
        Self { units_per_sec }
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct Vision {
    pub radius: f32,
    pub fov_deg: f32,
}

impl Vision {
    pub const fn new(radius: f32, fov_deg: f32) -> Self {
        Self { radius, fov_deg }
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct LookDirection {
    pub value: Vec2,
}

impl LookDirection {
    pub const fn new(value: Vec2) -> Self {
        Self { value }
    }

    pub fn normalized_or(self, fallback: Vec2) -> Vec2 {
        self.value.try_normalize().unwrap_or(fallback)
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct SettlerBalance {
    pub hp: u32,
    pub move_speed: f32,
    pub vision_radius: f32,
    pub vision_fov_deg: f32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct DuckBalance {
    pub hp: u32,
    pub move_speed: f32,
    pub vision_radius: f32,
    pub vision_fov_deg: f32,
    pub food_min: u32,
    pub food_max: u32,
    pub peck_damage: u32,
    pub peck_range: f32,
    pub peck_cooldown: f32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct SheepBalance {
    pub hp: u32,
    pub move_speed: f32,
    pub vision_radius: f32,
    pub vision_fov_deg: f32,
    pub ram_damage: u32,
    pub ram_range_cells: f32,
    pub ram_cooldown: f32,
    pub food_drop_min: u32,
    pub food_drop_max: u32,
    pub graze_heal_amount: u32,
    pub graze_heal_tick_secs: f32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct GoldBalance {
    pub amount_min: u32,
    pub amount_max: u32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct TreeBalance {
    pub wood_min: u32,
    pub wood_max: u32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct BushBalance {
    pub wood_min: u32,
    pub wood_max: u32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct RockBalance {
    pub stone_min: u32,
    pub stone_max: u32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct WaterRockBalance {
    pub stone_min: u32,
    pub stone_max: u32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct StartingResources {
    pub food: u32,
    pub wood: u32,
    pub stone: u32,
    pub gold: u32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct StartingResourcesBalance {
    pub human: StartingResources,
    pub orc: StartingResources,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct RelationshipDriftBalance {
    pub faction_daily_step: i16,
    pub default_daily_step: i16,
    pub explicit_daily_step: i16,
    pub same_faction_baseline: i16,
    pub ally_faction_baseline: i16,
    pub enemy_faction_baseline: i16,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct FactionDiplomacyBalance {
    pub human_human: i16,
    pub human_orc: i16,
    pub orc_orc: i16,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct MusicBalance {
    pub menu_volume_db: f32,
    pub gameplay_volume_db: f32,
}

#[derive(Resource, Clone, Debug, Serialize, Deserialize)]
pub struct GameBalance {
    pub settler: SettlerBalance,
    pub duck: DuckBalance,
    pub sheep: SheepBalance,
    pub gold: GoldBalance,
    pub tree: TreeBalance,
    pub bush: BushBalance,
    pub rock: RockBalance,
    pub water_rock: WaterRockBalance,
    pub starting_resources: StartingResourcesBalance,
    pub faction_diplomacy: FactionDiplomacyBalance,
    pub music: MusicBalance,
    pub relationship_drift: RelationshipDriftBalance,
}

impl Default for GameBalance {
    fn default() -> Self {
        Self {
            settler: SettlerBalance {
                hp: 100,
                move_speed: 72.0,
                vision_radius: 32.0 * 6.0,
                vision_fov_deg: 95.0,
            },
            duck: DuckBalance {
                hp: 35,
                move_speed: 15.0,
                vision_radius: 32.0 * 4.5,
                vision_fov_deg: 145.0,
                food_min: 30,
                food_max: 50,
                peck_damage: 4,
                peck_range: 32.0 * 0.95,
                peck_cooldown: 1.35,
            },
            sheep: SheepBalance {
                hp: 45,
                move_speed: 74.0,
                vision_radius: 32.0 * 5.0,
                vision_fov_deg: 115.0,
                ram_damage: 9,
                ram_range_cells: 0.9,
                ram_cooldown: 1.7,
                food_drop_min: 35,
                food_drop_max: 60,
                graze_heal_amount: 2,
                graze_heal_tick_secs: 2.0,
            },
            gold: GoldBalance {
                amount_min: 35,
                amount_max: 90,
            },
            tree: TreeBalance {
                wood_min: 200,
                wood_max: 300,
            },
            bush: BushBalance {
                wood_min: 10,
                wood_max: 20,
            },
            rock: RockBalance {
                stone_min: 20,
                stone_max: 70,
            },
            water_rock: WaterRockBalance {
                stone_min: 20,
                stone_max: 70,
            },
            starting_resources: StartingResourcesBalance {
                human: StartingResources {
                    food: 24,
                    wood: 52,
                    stone: 12,
                    gold: 0,
                },
                orc: StartingResources {
                    food: 20,
                    wood: 44,
                    stone: 10,
                    gold: 0,
                },
            },
            faction_diplomacy: FactionDiplomacyBalance {
                human_human: 55,
                human_orc: -70,
                orc_orc: 35,
            },
            music: MusicBalance {
                menu_volume_db: -17.5,
                gameplay_volume_db: -20.5,
            },
            relationship_drift: RelationshipDriftBalance {
                faction_daily_step: 4,
                default_daily_step: 2,
                explicit_daily_step: 4,
                same_faction_baseline: 28,
                ally_faction_baseline: 14,
                enemy_faction_baseline: -24,
            },
        }
    }
}
