//! Асимметричный спред: цена покупки у NPC и цена продажи NPC различаются — без арбитража.
//!
//! Обозначения:
//! - **рыночная / справедливая** цена единицы — база (в игре: [`crate::inventory::ItemKind::trade_value`]);
//! - **игрок покупает у торговца** — платит `market_price * buy_markup`;
//! - **игрок продаёт торговцу** — получает `market_price * sell_discount`.
//!
//! Пример при базе 4, `buy_markup = 1.25`, `sell_discount = 0.70`:
//! покупка 5.0, продажа 2.8 за единицу.

use bevy::prelude::*;

use crate::inventory::{ItemKind, ItemStack};

/// Глобальные коэффициенты торговца (можно позже заменить на per-NPC / per-фракцию).
#[derive(Clone, Copy, Debug, Resource)]
pub struct MerchantTradeSpread {
    /// Множитель к базовой цене, когда **игрок покупает** товар у торговца (> 1).
    pub buy_markup: f32,
    /// Множитель к базовой цене, когда **игрок продаёт** товар торговцу (< 1).
    pub sell_discount: f32,
}

impl Default for MerchantTradeSpread {
    fn default() -> Self {
        Self {
            buy_markup: 1.25,
            sell_discount: 0.70,
        }
    }
}

impl MerchantTradeSpread {
    /// Сколько игрок **заплатит** за одну единицу при покупке у торговца.
    #[inline]
    pub fn player_purchase_unit_price(&self, market_price: f32) -> f32 {
        market_price * self.buy_markup
    }

    /// Сколько игрок **получит** за одну единицу при продаже торговцу.
    #[inline]
    pub fn player_sale_unit_price(&self, market_price: f32) -> f32 {
        market_price * self.sell_discount
    }

    /// Полная стоимость покупки стака (игрок платит торговцу).
    pub fn player_purchase_total(&self, stack: ItemStack) -> f32 {
        let unit = stack.kind.trade_value() as f32;
        unit * stack.amount as f32 * self.buy_markup
    }

    /// Полная выручка от продажи стака (игрок получает от торговца).
    pub fn player_sale_total(&self, stack: ItemStack) -> f32 {
        let unit = stack.kind.trade_value() as f32;
        unit * stack.amount as f32 * self.sell_discount
    }
}

/// Удобные функции для вызова без ресурса (тесты, утилиты).
#[inline]
pub fn player_purchase_unit_price(market_price: f32, spread: &MerchantTradeSpread) -> f32 {
    spread.player_purchase_unit_price(market_price)
}

#[inline]
pub fn player_sale_unit_price(market_price: f32, spread: &MerchantTradeSpread) -> f32 {
    spread.player_sale_unit_price(market_price)
}

/// Базовая цена единицы предмета как `f32` (из целочисленного `trade_value`).
#[inline]
pub const fn market_unit_price(kind: ItemKind) -> f32 {
    kind.trade_value() as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_wood_like_base_price_matches_documented_spread() {
        let spread = MerchantTradeSpread::default();
        let market = 4.0_f32;
        assert!((spread.player_purchase_unit_price(market) - 5.0).abs() < 0.001);
        assert!((spread.player_sale_unit_price(market) - 2.8).abs() < 0.001);
    }

    #[test]
    fn buy_high_sell_low_no_unit_arbitrage() {
        let spread = MerchantTradeSpread::default();
        let m = 10.0_f32;
        let pay = spread.player_purchase_unit_price(m);
        let get = spread.player_sale_unit_price(m);
        assert!(pay > m && get < m);
        assert!(get < pay);
    }
}
