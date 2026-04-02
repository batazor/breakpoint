//! Мировые события, ломающие ценовое равновесие (засуха, война, караван и т.д.).
//!
//! Каждое активное событие задаёт множители по [`GoodsCategory`]; итог по категории —
//! произведение множителей всех активных событий.

use bevy::prelude::*;

use super::goods_category::GoodsCategory;

/// Преднастроенные сценарии (можно вызывать из геймдизайна, квестов, симуляции).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MarketEventPreset {
    /// Засуха: еда дорожает (~+60% к базовой потребности).
    Drought,
    /// Эпидемия: лекарства/потребность (+120% к базовой категории, пока нет отдельного ItemKind «лекарства»).
    Epidemic,
    /// Война: оружие и боеприпасы дороже, люкс проседает.
    War,
    /// Караван разграблен: дефицит «импорта» — люкс, инструменты, частично сырьё.
    CaravanRaided,
    /// Хороший урожай: еда дешевле (~−25%).
    GoodHarvest,
}

impl MarketEventPreset {
    pub const fn label(self) -> &'static str {
        match self {
            MarketEventPreset::Drought => "Drought",
            MarketEventPreset::Epidemic => "Epidemic",
            MarketEventPreset::War => "War",
            MarketEventPreset::CaravanRaided => "Caravan raided",
            MarketEventPreset::GoodHarvest => "Good harvest",
        }
    }

    /// Множители к базовой «справедливой» цене по категориям (1.0 = без эффекта).
    pub fn category_multipliers(self) -> [f32; 6] {
        let mut m = [1.0_f32; 6];
        match self {
            MarketEventPreset::Drought => {
                m[GoodsCategory::BasicConsumption.index()] = 1.6;
            }
            MarketEventPreset::Epidemic => {
                m[GoodsCategory::BasicConsumption.index()] = 2.2;
            }
            MarketEventPreset::War => {
                m[GoodsCategory::Military.index()] = 1.8;
                m[GoodsCategory::Luxury.index()] = 0.7;
            }
            MarketEventPreset::CaravanRaided => {
                m[GoodsCategory::Luxury.index()] = 1.5;
                m[GoodsCategory::ProductionGoods.index()] = 1.2;
                m[GoodsCategory::RawMaterials.index()] = 1.1;
            }
            MarketEventPreset::GoodHarvest => {
                m[GoodsCategory::BasicConsumption.index()] = 0.75;
            }
        }
        m
    }
}

/// Одно активное событие на рынке.
#[derive(Clone, Debug)]
pub struct ActiveMarketEvent {
    pub id: u64,
    pub label: &'static str,
    pub multipliers: [f32; 6],
    /// `None` — пока не снимут вручную; `Some` — тикает и удаляется по нулю.
    pub expires_in_secs: Option<f32>,
}

/// Все текущие рыночные потрясения (ресурс ECS).
#[derive(Debug, Resource)]
pub struct ActiveMarketConditions {
    next_id: u64,
    pub events: Vec<ActiveMarketEvent>,
}

impl Default for ActiveMarketConditions {
    fn default() -> Self {
        Self {
            next_id: 1,
            events: Vec::new(),
        }
    }
}

impl ActiveMarketConditions {
    /// Итоговый множитель цены для категории (произведение по активным событиям).
    pub fn combined_multiplier(&self, category: GoodsCategory) -> f32 {
        let i = category.index();
        self.events
            .iter()
            .map(|e| e.multipliers[i])
            .product::<f32>()
    }

    /// Добавить преднастроенное событие. Возвращает id для последующего `remove_event`.
    pub fn add_preset(
        &mut self,
        preset: MarketEventPreset,
        expires_in_secs: Option<f32>,
    ) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        self.events.push(ActiveMarketEvent {
            id,
            label: preset.label(),
            multipliers: preset.category_multipliers(),
            expires_in_secs,
        });
        id
    }

    /// Своё событие с явными множителями (моддинг, скрипты).
    pub fn add_custom(
        &mut self,
        label: &'static str,
        multipliers: [f32; 6],
        expires_in_secs: Option<f32>,
    ) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        self.events.push(ActiveMarketEvent {
            id,
            label,
            multipliers,
            expires_in_secs,
        });
        id
    }

    pub fn remove_event(&mut self, id: u64) -> bool {
        let n = self.events.len();
        self.events.retain(|e| e.id != id);
        self.events.len() < n
    }

    pub fn clear(&mut self) {
        self.events.clear();
    }

    pub(crate) fn tick(&mut self, dt: f32) {
        for e in &mut self.events {
            if let Some(t) = e.expires_in_secs.as_mut() {
                *t -= dt;
            }
        }
        self.events
            .retain(|e| e.expires_in_secs.map_or(true, |t| t > 0.0));
    }
}

pub fn tick_active_market_conditions(
    time: Res<Time>,
    mut conditions: ResMut<ActiveMarketConditions>,
) {
    conditions.tick(time.delta_secs());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drought_then_harvest_net_on_food() {
        let mut c = ActiveMarketConditions::default();
        c.add_preset(MarketEventPreset::Drought, None);
        c.add_preset(MarketEventPreset::GoodHarvest, None);
        let m = c.combined_multiplier(GoodsCategory::BasicConsumption);
        assert!((m - 1.6 * 0.75).abs() < 0.001);
    }

    #[test]
    fn empty_is_neutral() {
        let c = ActiveMarketConditions::default();
        assert!((c.combined_multiplier(GoodsCategory::Military) - 1.0).abs() < 0.001);
    }
}
