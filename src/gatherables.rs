//! Общие ресурсные компоненты для объектов сбора.

use bevy::prelude::*;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum WoodSourceKind {
    Tree,
    Bush,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct WoodSource {
    #[allow(dead_code)]
    pub kind: WoodSourceKind,
    pub wood_left: u32,
}

impl WoodSource {
    pub fn new(kind: WoodSourceKind, wood_left: u32) -> Self {
        Self { kind, wood_left }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoneSourceKind {
    Rock,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct StoneSource {
    #[allow(dead_code)]
    pub kind: StoneSourceKind,
    #[allow(dead_code)]
    pub stone_left: u32,
}

impl StoneSource {
    pub fn new(kind: StoneSourceKind, stone_left: u32) -> Self {
        Self { kind, stone_left }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoldSourceKind {
    GoldStone,
    GoldMine,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct GoldSource {
    #[allow(dead_code)]
    pub kind: GoldSourceKind,
    #[allow(dead_code)]
    pub gold_left: u32,
}

impl GoldSource {
    pub fn new(kind: GoldSourceKind, gold_left: u32) -> Self {
        Self { kind, gold_left }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum FoodSourceKind {
    Duck,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct FoodSource {
    #[allow(dead_code)]
    pub kind: FoodSourceKind,
    #[allow(dead_code)]
    pub food_left: u32,
}

impl FoodSource {
    pub fn new(kind: FoodSourceKind, food_left: u32) -> Self {
        Self { kind, food_left }
    }
}
