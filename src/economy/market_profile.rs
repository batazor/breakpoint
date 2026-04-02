//! Параметры рынка по категории: волатильность, спред, дефицит.

use bevy::prelude::*;

use super::goods_category::GoodsCategory;

/// Базовые коэффициенты рынка для одной категории товаров.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CategoryMarketParams {
    /// Волатильность цены (0 = стабильно, 1+ = сильные колебания относительно базы).
    pub price_volatility: f32,
    /// Типичный спред bid/ask как доля от «справедливой» цены (например 0.05 = 5%).
    pub typical_spread: f32,
    /// Базовая вероятность дефицита за тик/сезон (0..1), до модификаторов событий.
    pub shortage_chance: f32,
}

impl Default for CategoryMarketParams {
    fn default() -> Self {
        Self {
            price_volatility: 0.15,
            typical_spread: 0.06,
            shortage_chance: 0.02,
        }
    }
}

/// Таблица параметров по всем категориям (ресурс ECS).
#[derive(Clone, Debug, Resource)]
pub struct GoodsCategoryMarketTable {
    pub raw_materials: CategoryMarketParams,
    pub basic_consumption: CategoryMarketParams,
    pub production_goods: CategoryMarketParams,
    pub luxury: CategoryMarketParams,
    pub military: CategoryMarketParams,
    pub rarities: CategoryMarketParams,
}

impl Default for GoodsCategoryMarketTable {
    fn default() -> Self {
        Self {
            raw_materials: CategoryMarketParams {
                price_volatility: 0.12,
                typical_spread: 0.04,
                shortage_chance: 0.03,
            },
            basic_consumption: CategoryMarketParams {
                price_volatility: 0.18,
                typical_spread: 0.07,
                shortage_chance: 0.05,
            },
            production_goods: CategoryMarketParams {
                price_volatility: 0.14,
                typical_spread: 0.05,
                shortage_chance: 0.025,
            },
            luxury: CategoryMarketParams {
                price_volatility: 0.35,
                typical_spread: 0.12,
                shortage_chance: 0.08,
            },
            military: CategoryMarketParams {
                price_volatility: 0.22,
                typical_spread: 0.08,
                shortage_chance: 0.06,
            },
            rarities: CategoryMarketParams {
                price_volatility: 0.4,
                typical_spread: 0.15,
                shortage_chance: 0.1,
            },
        }
    }
}

impl GoodsCategoryMarketTable {
    pub fn params(&self, category: GoodsCategory) -> CategoryMarketParams {
        match category {
            GoodsCategory::RawMaterials => self.raw_materials,
            GoodsCategory::BasicConsumption => self.basic_consumption,
            GoodsCategory::ProductionGoods => self.production_goods,
            GoodsCategory::Luxury => self.luxury,
            GoodsCategory::Military => self.military,
            GoodsCategory::Rarities => self.rarities,
        }
    }
}
