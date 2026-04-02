//! Сопоставление `ItemKind` → `GoodsCategory` (одна основная категория на предмет).

use crate::inventory::ItemKind;

use super::goods_category::GoodsCategory;

/// Основная товарная категория для баланса и спроса.
pub const fn item_kind_goods_category(kind: ItemKind) -> GoodsCategory {
    match kind {
        ItemKind::Wood | ItemKind::Stone | ItemKind::Gold => GoodsCategory::RawMaterials,
        ItemKind::Food
        | ItemKind::CarrotSapling
        | ItemKind::EggplantSapling
        | ItemKind::PumpkinSapling
        | ItemKind::TomatoSapling
        | ItemKind::PepperSapling
        | ItemKind::CabbageSapling
        | ItemKind::LettuceSapling => GoodsCategory::BasicConsumption,
        ItemKind::Hammer | ItemKind::Axe | ItemKind::Pickaxe => GoodsCategory::ProductionGoods,
        ItemKind::Arrow | ItemKind::Dynamite | ItemKind::Sword => GoodsCategory::Military,
        ItemKind::Skull => GoodsCategory::Rarities,
    }
}

impl ItemKind {
    pub const fn goods_category(self) -> GoodsCategory {
        item_kind_goods_category(self)
    }
}
