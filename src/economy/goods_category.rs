//! Высокоуровневые типы товаров для баланса цен и спроса.

use serde::{Deserialize, Serialize};
use strum::EnumMessage;
use strum_macros::{EnumIter, EnumMessage};

/// Категория товара: одна на `ItemKind` (для будущих предметов — выбирается при добавлении в enum).
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Hash,
    EnumIter,
    EnumMessage,
    Serialize,
    Deserialize,
)]
pub enum GoodsCategory {
    /// Сырьё: дерево, камень, руда, металл.
    #[strum(message = "Raw materials")]
    RawMaterials,
    /// Базовое потребление: еда, одежда, лекарства.
    #[strum(message = "Basic needs")]
    BasicConsumption,
    /// Производственные: инструменты, детали.
    #[strum(message = "Industrial")]
    ProductionGoods,
    /// Люкс: вино, украшения, специи (в игре пока мало предметов — резерв).
    #[strum(message = "Luxury")]
    Luxury,
    /// Военные: оружие, броня, боеприпасы.
    #[strum(message = "Military")]
    Military,
    /// Редкости: артефакты, реликвии.
    #[strum(message = "Rarities")]
    Rarities,
}

impl GoodsCategory {
    pub fn label(self) -> &'static str {
        self.get_message()
            .expect("GoodsCategory strum message")
    }

    /// Индекс 0..6 для массивов множителей и таблиц.
    pub const fn index(self) -> usize {
        match self {
            GoodsCategory::RawMaterials => 0,
            GoodsCategory::BasicConsumption => 1,
            GoodsCategory::ProductionGoods => 2,
            GoodsCategory::Luxury => 3,
            GoodsCategory::Military => 4,
            GoodsCategory::Rarities => 5,
        }
    }

    pub const ALL: [GoodsCategory; 6] = [
        GoodsCategory::RawMaterials,
        GoodsCategory::BasicConsumption,
        GoodsCategory::ProductionGoods,
        GoodsCategory::Luxury,
        GoodsCategory::Military,
        GoodsCategory::Rarities,
    ];
}
