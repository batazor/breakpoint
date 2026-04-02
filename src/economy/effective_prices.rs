//! Эффективные цены с учётом [`super::market_events::ActiveMarketConditions`] и [`super::merchant_spread::MerchantTradeSpread`].

use crate::inventory::ItemStack;

use super::market_events::ActiveMarketConditions;
use super::merchant_spread::MerchantTradeSpread;

/// Базовая стоимость стака с учётом мировых множителей (ещё без спреда торговца).
#[inline]
pub fn stack_effective_base_value(stack: ItemStack, conditions: &ActiveMarketConditions) -> f32 {
    let m = conditions.combined_multiplier(stack.kind.goods_category());
    stack.kind.trade_value() as f32 * stack.amount as f32 * m
}

#[inline]
pub fn stack_player_purchase_total(
    stack: ItemStack,
    spread: &MerchantTradeSpread,
    conditions: &ActiveMarketConditions,
) -> f32 {
    stack_effective_base_value(stack, conditions) * spread.buy_markup
}

#[inline]
pub fn stack_player_sale_total(
    stack: ItemStack,
    spread: &MerchantTradeSpread,
    conditions: &ActiveMarketConditions,
) -> f32 {
    stack_effective_base_value(stack, conditions) * spread.sell_discount
}
