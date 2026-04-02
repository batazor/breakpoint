//! Экономика и товарные категории: баланс цен, спрос фракций, параметры рынка.
//!
//! Предметы (`ItemKind`) мапятся на [`GoodsCategory`] для агрегированного баланса.
//! Числовые профили — ресурсы Bevy, чтобы позже подключать к симуляции и UI.
#![allow(dead_code)]
// Публичные реэкспорты для других модулей и будущих систем — не все используются в `mod.rs`.
#![allow(unused_imports)]

mod effective_prices;
mod faction_demand;
mod goods_category;
mod item_kind_mapping;
mod market_events;
mod market_profile;
mod merchant_spread;
mod plugin;

pub use effective_prices::{
    stack_effective_base_value, stack_player_purchase_total, stack_player_sale_total,
};
pub use faction_demand::{DemandMultiplier, FactionCategoryDemandMatrix};
pub use goods_category::GoodsCategory;
pub use item_kind_mapping::item_kind_goods_category;
pub use market_events::{ActiveMarketConditions, ActiveMarketEvent, MarketEventPreset};
pub use market_profile::{CategoryMarketParams, GoodsCategoryMarketTable};
pub use merchant_spread::{
    MerchantTradeSpread, market_unit_price, player_purchase_unit_price, player_sale_unit_price,
};
pub use plugin::EconomyPlugin;
