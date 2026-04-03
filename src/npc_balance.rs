pub const WORKER_INTENT_THRESHOLD: f32 = 0.2;
pub const COMBAT_INTENT_THRESHOLD: f32 = 0.2;
pub const INTENT_SWITCH_COOLDOWN_SECS: f32 = 3.0;
/// Базовая скорость EMA для utility-scorers (`~1/UTILITY_SCORE_SMOOTHING_HZ` сек до существенного отклика).
pub const UTILITY_SCORE_SMOOTHING_HZ: f32 = 5.5;

pub const NPC_INTENT_COOLDOWN_SCALE_MIN: f32 = 0.82;
pub const NPC_INTENT_COOLDOWN_SCALE_MAX: f32 = 1.18;
pub const NPC_UTILITY_SMOOTHING_SCALE_MIN: f32 = 0.72;
pub const NPC_UTILITY_SMOOTHING_SCALE_MAX: f32 = 1.28;

pub const REST_LOW_THRESHOLD: f32 = 38.0;
pub const REST_CRITICAL_THRESHOLD: f32 = 18.0;
pub const MOOD_BREAK_THRESHOLD: f32 = -12.0;
pub const MOOD_SOCIAL_THRESHOLD: f32 = -8.0;
pub const HUNGER_SEEK_THRESHOLD: f32 = 62.0;
pub const HUNGER_STARVING_THRESHOLD: f32 = 15.0;

pub const FOOD_WAIT_TIMEOUT_SECS: f32 = 8.0;
pub const FARM_WAIT_TIMEOUT_SECS: f32 = 10.0;
pub const ECONOMY_WAIT_TIMEOUT_SECS: f32 = 10.0;
pub const COMBAT_WAIT_TIMEOUT_SECS: f32 = 6.0;

pub const NPC_NEED_THRESHOLD_SCALE_MIN: f32 = 0.92;
pub const NPC_NEED_THRESHOLD_SCALE_MAX: f32 = 1.08;

#[inline]
pub const fn scaled_threshold(base: f32, scale: f32) -> f32 {
    base * scale
}
