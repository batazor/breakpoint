//! Текст часов и ресурсов в топбаре.

use bevy::prelude::*;

use crate::buildings::{
    Building, BuildingLevel, castle_storage_capacity, highest_castle_level_for_owner,
};
use crate::hud::LocalPlayerId;
use crate::resources::{Player, PlayerId, Stockpile};
use crate::time_of_day::GameClock;

use super::components::{
    TopbarFoodValue, TopbarGoldValue, TopbarStoneValue, TopbarTimeText, TopbarWoodValue,
};

pub fn sync_topbar_texts(
    local: Res<LocalPlayerId>,
    clock: Res<GameClock>,
    players: Query<(&PlayerId, &Stockpile), With<Player>>,
    castles: Query<(&PlayerId, &Building, &BuildingLevel), With<Building>>,
    mut topbar_texts: ParamSet<(
        Query<&mut Text, With<TopbarTimeText>>,
        Query<&mut Text, With<TopbarFoodValue>>,
        Query<&mut Text, With<TopbarWoodValue>>,
        Query<&mut Text, With<TopbarStoneValue>>,
        Query<&mut Text, With<TopbarGoldValue>>,
    )>,
) {
    if let Ok(mut time) = topbar_texts.p0().single_mut() {
        **time = clock.format_label();
    }

    let Some((_, sp)) = players.iter().find(|(id, _)| id.0 == local.0) else {
        return;
    };
    let owner = PlayerId(local.0);
    let castle_level = highest_castle_level_for_owner(owner, &castles);
    let cap = if castle_level == 0 {
        None
    } else {
        Some(castle_storage_capacity(castle_level))
    };
    let food_value = cap.map_or_else(
        || format!("{}", sp.food),
        |cap| format!("{} / {}", sp.food, cap),
    );
    let wood_value = cap.map_or_else(
        || format!("{}", sp.wood),
        |cap| format!("{} / {}", sp.wood, cap),
    );
    let stone_value = cap.map_or_else(
        || format!("{}", sp.stone),
        |cap| format!("{} / {}", sp.stone, cap),
    );
    let gold_value = format!("{}", sp.gold);

    if let Ok(mut t) = topbar_texts.p1().single_mut() {
        **t = food_value;
    }
    if let Ok(mut t) = topbar_texts.p2().single_mut() {
        **t = wood_value;
    }
    if let Ok(mut t) = topbar_texts.p3().single_mut() {
        **t = stone_value;
    }
    if let Ok(mut t) = topbar_texts.p4().single_mut() {
        **t = gold_value;
    }
}
