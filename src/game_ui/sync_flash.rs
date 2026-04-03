//! Вспышка цвета при крупном изменении ресурса в топбаре.

use bevy::prelude::*;

use crate::hud::{HUD_TEXT_STONE_BUTTON, LocalPlayerId};
use crate::resources::{Player, PlayerId, Stockpile};

use super::components::{
    TopbarFoodValue, TopbarGoldValue, TopbarResourceFlash, TopbarResourcePrev, TopbarStoneValue,
    TopbarWoodValue,
};
use super::constants::TOPBAR_RES_SWING_THRESHOLD;

pub fn detect_topbar_resource_swings(
    local: Res<LocalPlayerId>,
    players: Query<(&PlayerId, &Stockpile), With<Player>>,
    mut prev: Local<TopbarResourcePrev>,
    mut commands: Commands,
    food_e: Query<Entity, With<TopbarFoodValue>>,
    wood_e: Query<Entity, With<TopbarWoodValue>>,
    stone_e: Query<Entity, With<TopbarStoneValue>>,
    gold_e: Query<Entity, With<TopbarGoldValue>>,
) {
    let Some((_, sp)) = players.iter().find(|(id, _)| id.0 == local.0) else {
        return;
    };

    if !prev.ready {
        prev.ready = true;
        prev.food = sp.food;
        prev.wood = sp.wood;
        prev.stone = sp.stone;
        prev.gold = sp.gold;
        return;
    }

    let mut bump = |entity: Result<Entity, _>, delta: u32| {
        let Ok(entity) = entity else {
            return;
        };
        if delta >= TOPBAR_RES_SWING_THRESHOLD {
            commands.entity(entity).insert(TopbarResourceFlash {
                remaining: 0.32,
                base: HUD_TEXT_STONE_BUTTON,
            });
        }
    };

    bump(food_e.single(), sp.food.abs_diff(prev.food));
    bump(wood_e.single(), sp.wood.abs_diff(prev.wood));
    bump(stone_e.single(), sp.stone.abs_diff(prev.stone));
    bump(gold_e.single(), sp.gold.abs_diff(prev.gold));

    prev.food = sp.food;
    prev.wood = sp.wood;
    prev.stone = sp.stone;
    prev.gold = sp.gold;
}

pub fn animate_topbar_resource_flash(
    time: Res<Time>,
    mut commands: Commands,
    mut q: Query<(Entity, &mut TopbarResourceFlash, &mut TextColor)>,
) {
    let dt = time.delta_secs();
    let accent = Color::srgb(1.0, 0.9, 0.48);
    for (entity, mut flash, mut color) in &mut q {
        if flash.remaining <= 0.0 {
            color.0 = flash.base;
            commands.entity(entity).remove::<TopbarResourceFlash>();
            continue;
        }
        flash.remaining -= dt;
        let t = (flash.remaining / 0.32).clamp(0.0, 1.0);
        color.0 = flash.base.mix(&accent, t * 0.65);
    }
}
