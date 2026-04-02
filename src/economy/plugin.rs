//! Регистрация ресурсов экономики в приложении.

use bevy::prelude::*;

use super::faction_demand::FactionCategoryDemandMatrix;
use super::market_events::{ActiveMarketConditions, tick_active_market_conditions};
use super::market_profile::GoodsCategoryMarketTable;
use super::merchant_spread::MerchantTradeSpread;

pub struct EconomyPlugin;

impl Plugin for EconomyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GoodsCategoryMarketTable>()
            .init_resource::<FactionCategoryDemandMatrix>()
            .init_resource::<MerchantTradeSpread>()
            .init_resource::<ActiveMarketConditions>()
            .add_systems(Update, tick_active_market_conditions);
    }
}
