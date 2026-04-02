//! Спрос фракций по категориям товаров (множители к базовому спросу).

use bevy::prelude::*;

use crate::factions::FactionKind;

use super::goods_category::GoodsCategory;

/// Множитель спроса: 1.0 = нейтрально, &lt;1 — ниже, &gt;1 — выше.
pub type DemandMultiplier = f32;

/// Таблица спроса: для каждой фракции и категории — множитель.
#[derive(Clone, Debug, Resource)]
pub struct FactionCategoryDemandMatrix {
    /// Индекс: `FactionKind` как usize (0 = Human, 1 = Orc, …).
    rows: Vec<[DemandMultiplier; 6]>,
}

impl Default for FactionCategoryDemandMatrix {
    fn default() -> Self {
        Self::balanced()
    }
}

impl FactionCategoryDemandMatrix {
    /// Нейтральные значения 1.0 для всех пар.
    pub fn neutral() -> Self {
        let row = [1.0; 6];
        Self {
            rows: vec![row; faction_kind_count()],
        }
    }

    /// Стартовый баланс: орки чуть чаще тянут в military/raw, люди — в luxury/basic.
    pub fn balanced() -> Self {
        let human = [
            1.0, // RawMaterials
            1.05, // BasicConsumption
            1.05, // ProductionGoods
            1.1,  // Luxury
            0.95, // Military
            1.0,  // Rarities
        ];
        let orc = [
            1.1,  // RawMaterials
            0.95, // BasicConsumption
            1.0,  // ProductionGoods
            0.85, // Luxury
            1.15, // Military
            0.95, // Rarities
        ];
        Self {
            rows: vec![human, orc],
        }
    }

    pub fn demand(&self, faction: FactionKind, category: GoodsCategory) -> DemandMultiplier {
        let idx = faction_kind_index(faction);
        let row = self.rows.get(idx).copied().unwrap_or([1.0; 6]);
        row[category.index()]
    }

    pub fn set(
        &mut self,
        faction: FactionKind,
        category: GoodsCategory,
        value: DemandMultiplier,
    ) {
        let idx = faction_kind_index(faction);
        if let Some(row) = self.rows.get_mut(idx) {
            row[category.index()] = value;
        }
    }
}

fn faction_kind_count() -> usize {
    2
}

fn faction_kind_index(kind: FactionKind) -> usize {
    match kind {
        FactionKind::Human => 0,
        FactionKind::Orc => 1,
    }
}

