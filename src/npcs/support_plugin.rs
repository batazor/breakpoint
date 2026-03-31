use bevy::prelude::*;

use crate::{
    UpdatePhase,
    combat::{apply_damage, npc_ranged_attack_targets},
    navigation::apply_npc_next_pos,
};

use super::*;

pub struct NpcSupportPlugin;

impl Plugin for NpcSupportPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            npc_care_for_animals
                .after(apply_npc_next_pos)
                .in_set(UpdatePhase::Build),
        )
        .add_systems(
            Update,
            (monks_heal_allies, npc_gather_resources)
                .chain()
                .after(npc_ranged_attack_targets)
                .before(apply_damage)
                .in_set(UpdatePhase::Combat),
        );
    }
}

fn monks_heal_allies(
    mut commands: Commands,
    time: Res<Time>,
    clock: Res<GameClock>,
    assets: Res<NpcAssets>,
    mut monks: Query<
        (
            Entity,
            &Transform,
            &Vision,
            &LookDirection,
            &PlayerId,
            &Sleep,
            Option<&NpcMotion>,
            &NpcSkills,
            &mut NpcHealAbility,
        ),
        (With<Npc>, With<NpcHealAbility>),
    >,
    mut ally_targets: ParamSet<(
        Query<(Entity, &Transform, &Hp, &PlayerId, &Sleep), With<Npc>>,
        Query<&mut Hp, With<Npc>>,
    )>,
    mut animals: ParamSet<(
        Query<
            (Entity, &AnimalKind, &Transform, &Hp, &Relations, Option<&TamedBy>),
            (With<Animal>, Without<Npc>),
        >,
        Query<
            (&AnimalKind, &mut Hp, &mut Relations, Option<&TamedBy>),
            (With<Animal>, Without<Npc>),
        >,
    )>,
) {
    for (monk_entity, monk_tf, vision, look, owner, sleep, motion, skills, mut heal) in &mut monks {
        if sleep.sleeping {
            continue;
        }
        if motion.is_some_and(|motion| motion.goal == NpcMotionGoal::Raid) {
            continue;
        }

        heal.cooldown.tick(time.delta());
        if !heal.cooldown.just_finished() {
            continue;
        }

        let monk_pos = monk_tf.translation.truncate();
        let effective_vision = Vision::new(vision.radius * clock.vision_multiplier(), vision.fov_deg);
        let mut best_target: Option<(Entity, Vec3, u32, u32, bool)> = None;
        let mut best_score = f32::MIN;

        for (ally_entity, ally_tf, ally_hp, ally_owner, ally_sleep) in &ally_targets.p0() {
            if ally_entity == monk_entity || *ally_owner != *owner || ally_sleep.sleeping {
                continue;
            }
            if ally_hp.current >= ally_hp.max {
                continue;
            }

            let ally_pos = ally_tf.translation.truncate();
            let distance = monk_pos.distance(ally_pos);
            if distance > heal.range {
                continue;
            }
            if !crate::vision::can_see_point(monk_pos, &effective_vision, look, ally_pos) {
                continue;
            }

            let missing = (ally_hp.max - ally_hp.current) as f32;
            let score = missing * 3.0 - distance;
            if score > best_score {
                best_score = score;
                best_target = Some((ally_entity, ally_tf.translation, ally_hp.current, ally_hp.max, false));
            }
        }

        for (animal_entity, animal_kind, animal_tf, animal_hp, animal_relations, tamed_by) in
            &animals.p0()
        {
            if animal_hp.current >= animal_hp.max {
                continue;
            }
            if matches!(animal_kind, AnimalKind::Sheep)
                && tamed_by.is_some_and(|tamed| tamed.0 != monk_entity)
            {
                continue;
            }
            let animal_pos = animal_tf.translation.truncate();
            let distance = monk_pos.distance(animal_pos);
            if distance > heal.range {
                continue;
            }
            if !crate::vision::can_see_point(monk_pos, &effective_vision, look, animal_pos) {
                continue;
            }
            if animal_relations
                .tier_to_entity(monk_entity, RelationClass::Npc)
                .is_hostile()
            {
                continue;
            }
            let missing = (animal_hp.max - animal_hp.current) as f32;
            let score = missing
                * match animal_kind {
                    AnimalKind::Duck => 2.4,
                    AnimalKind::Sheep => 2.6,
                }
                - distance;
            if score > best_score {
                best_score = score;
                best_target = Some((
                    animal_entity,
                    animal_tf.translation,
                    animal_hp.current,
                    animal_hp.max,
                    true,
                ));
            }
        }

        let Some((target_entity, target_translation, target_current, target_max, is_animal)) = best_target else {
            continue;
        };

        let heal_amount = (heal.base_amount + skills.social as u32 / 2 + skills.intellect as u32 / 3)
            .min(target_max.saturating_sub(target_current));
        if heal_amount == 0 {
            continue;
        }

        if is_animal {
            if let Ok((animal_kind, mut hp, mut relations, _)) = animals.p1().get_mut(target_entity) {
                hp.current = (hp.current + heal_amount).min(hp.max);
                relations.add_score_to_entity(
                    monk_entity,
                    match animal_kind {
                        AnimalKind::Duck => DUCK_MONK_HEAL_RELATION_DELTA,
                        AnimalKind::Sheep => SHEEP_MONK_HEAL_RELATION_DELTA,
                    },
                    RelationClass::Npc,
                );
            }
        } else if let Ok(mut hp) = ally_targets.p1().get_mut(target_entity) {
            hp.current = (hp.current + heal_amount).min(hp.max);
        }
        commands.entity(monk_entity).insert(NpcHealFx::new_monk());
        commands.spawn((
            Name::new("MonkHealEffect"),
            MonkHealEffectFx {
                timer: Timer::from_seconds(monk::effect_duration_secs(), TimerMode::Once),
            },
            Sprite {
                image: assets.monk.heal_effect_image.clone(),
                texture_atlas: Some(TextureAtlas {
                    layout: assets.monk.heal_effect_layout.clone(),
                    index: 0,
                }),
                custom_size: Some(Vec2::splat(monk::effect_world_size())),
                ..default()
            },
            YSort { base_z: 1.88 },
            Transform::from_translation(target_translation + Vec3::new(0.0, CELL_SIZE.y * 0.2, 0.03)),
        ));
    }
}

fn npc_care_for_animals(
    time: Res<Time>,
    clock: Res<GameClock>,
    mut npcs: Query<
        (
            Entity,
            &Transform,
            &Vision,
            &LookDirection,
            &NpcRole,
            &PlayerId,
            &Sleep,
            Option<&NpcMotion>,
            &mut NpcAnimalCare,
            &mut Relations,
        ),
        With<Npc>,
    >,
    mut stockpiles: Query<
        (&PlayerId, &mut crate::resources::Stockpile),
        With<crate::resources::Player>,
    >,
    mut animals: ParamSet<(
        Query<
            (Entity, &AnimalKind, &Transform, &Relations, Option<&TamedBy>),
            (With<Animal>, Without<Npc>),
        >,
        Query<
            (&AnimalKind, &mut Relations, &mut Hp, Option<&TamedBy>),
            (With<Animal>, Without<Npc>),
        >,
    )>,
    mut commands: Commands,
) {
    for (
        npc_entity,
        npc_tf,
        npc_vision,
        npc_look,
        role,
        owner,
        sleep,
        motion,
        mut care,
        mut npc_relations,
    ) in &mut npcs
    {
        if sleep.sleeping {
            continue;
        }
        if motion.is_some_and(|motion| motion.goal == NpcMotionGoal::Raid) {
            continue;
        }
        care.feed_cooldown.tick(time.delta());
        care.tame_cooldown.tick(time.delta());

        let Some((_, mut stockpile)) = stockpiles.iter_mut().find(|(id, _)| **id == *owner) else {
            continue;
        };
        if stockpile.food < NPC_FEED_FOOD_COST {
            continue;
        }

        let npc_pos = npc_tf.translation.truncate();
        let effective_vision = Vision::new(
            npc_vision.radius * clock.vision_multiplier(),
            npc_vision.fov_deg,
        );

        if matches!(*role, NpcRole::Farmer) && care.feed_cooldown.just_finished() {
            let mut best = None;
            let mut best_dist_sq = care.range * care.range;
            for (animal_entity, animal_kind, animal_tf, animal_relations, _) in animals.p0().iter() {
                if !matches!(animal_kind, AnimalKind::Duck) {
                    continue;
                }
                let tier = animal_relations.tier_to_entity(npc_entity, RelationClass::Npc);
                if tier.is_hostile() {
                    continue;
                }
                let animal_pos = animal_tf.translation.truncate();
                if !crate::vision::can_see_point(npc_pos, &effective_vision, npc_look, animal_pos) {
                    continue;
                }
                let dist_sq = npc_pos.distance_squared(animal_pos);
                if dist_sq <= best_dist_sq {
                    best_dist_sq = dist_sq;
                    best = Some(animal_entity);
                }
            }
            if let Some(animal_entity) = best {
                if let Ok((_, mut animal_relations, mut animal_hp, _)) =
                    animals.p1().get_mut(animal_entity)
                {
                    stockpile.food = stockpile.food.saturating_sub(NPC_FEED_FOOD_COST);
                    animal_hp.current = (animal_hp.current + NPC_FEED_HEAL).min(animal_hp.max);
                    npc_relations.add_score_to_entity(
                        animal_entity,
                        DUCK_FEED_RELATION_DELTA,
                        RelationClass::Animal,
                    );
                    animal_relations.add_score_to_entity(
                        npc_entity,
                        DUCK_FEED_RELATION_DELTA,
                        RelationClass::Npc,
                    );
                }
            }
        }

        if matches!(*role, NpcRole::AnimalKeeper) {
            let mut best = None;
            let mut best_dist_sq = care.range * care.range;
            for (animal_entity, animal_kind, animal_tf, animal_relations, tamed_by) in animals.p0().iter() {
                if !matches!(animal_kind, AnimalKind::Sheep) {
                    continue;
                }
                if tamed_by.is_some() {
                    continue;
                }
                let tier = animal_relations.tier_to_entity(npc_entity, RelationClass::Npc);
                if tier.is_hostile() {
                    continue;
                }
                let animal_pos = animal_tf.translation.truncate();
                if !crate::vision::can_see_point(npc_pos, &effective_vision, npc_look, animal_pos) {
                    continue;
                }
                let dist_sq = npc_pos.distance_squared(animal_pos);
                if dist_sq <= best_dist_sq {
                    best_dist_sq = dist_sq;
                    best = Some(animal_entity);
                }
            }

            if let Some(animal_entity) = best {
                if care.feed_cooldown.just_finished() {
                    if let Ok((_, mut animal_relations, mut animal_hp, _)) =
                        animals.p1().get_mut(animal_entity)
                    {
                        stockpile.food = stockpile.food.saturating_sub(NPC_FEED_FOOD_COST);
                        animal_hp.current = (animal_hp.current + NPC_FEED_HEAL).min(animal_hp.max);
                        npc_relations.add_score_to_entity(
                            animal_entity,
                            SHEEP_FEED_RELATION_DELTA,
                            RelationClass::Animal,
                        );
                        animal_relations.add_score_to_entity(
                            npc_entity,
                            SHEEP_FEED_RELATION_DELTA,
                            RelationClass::Npc,
                        );
                    }
                }

                if care.tame_cooldown.just_finished() {
                    let npc_score =
                        npc_relations.resolved_score(animal_entity, RelationClass::Animal);
                    if npc_score >= SHEEP_TAME_THRESHOLD {
                        if let Ok((_, mut animal_relations, _, tamed_by)) =
                            animals.p1().get_mut(animal_entity)
                        {
                            if tamed_by.is_none() {
                                npc_relations.set(animal_entity, 90);
                                animal_relations.set(npc_entity, 95);
                                animal_relations.npc_default = animal_relations.npc_default.max(30);
                                commands.entity(animal_entity).insert(TamedBy(npc_entity));
                            }
                        }
                    }
                }
            }
        }
    }
}

fn npc_gather_resources(
    mut commands: Commands,
    time: Res<Time>,
    clock: Res<GameClock>,
    map_root: Res<MapRootEntity>,
    mut npcs: Query<
        (
            Entity,
            &NpcKind,
            &Transform,
            &NpcSkills,
            &Sleep,
            Option<&NpcMotion>,
            &mut NpcGathering,
            Option<&EquippedTool>,
        ),
        With<Npc>,
    >,
    mut wood_q: Query<(&Transform, &mut WoodSource)>,
    mut stone_q: Query<(Entity, &Transform, &mut StoneSource)>,
    mut gold_q: Query<(Entity, &Transform, &mut GoldSource)>,
) {
    for (npc_entity, npc_kind, npc_tf, skills, sleep, motion, mut gathering, equipped) in &mut npcs {
        if sleep.sleeping {
            continue;
        }
        if motion.is_some_and(|motion| motion.goal == NpcMotionGoal::Raid) {
            continue;
        }
        let Some(tool_kind) = equipped.map(|tool| tool.kind) else {
            continue;
        };
        let Some(tool_spec) = tool_kind.tool_spec() else {
            continue;
        };

        let can_gather_wood = matches!(tool_kind, ItemKind::Axe);
        let can_gather_mountains = tool_spec.can_mine_mountains;
        if !can_gather_wood && !can_gather_mountains {
            continue;
        }

        let mining_multiplier = skills.mining_speed_multiplier() * clock.work_multiplier();
        let cooldown_secs = (tool_spec.cooldown_secs / mining_multiplier).max(0.1);
        if (gathering.cooldown.duration().as_secs_f32() - cooldown_secs).abs() > 0.001 {
            gathering.cooldown = Timer::from_seconds(cooldown_secs, TimerMode::Repeating);
        }

        gathering.cooldown.tick(time.delta());
        if !gathering.cooldown.just_finished() {
            continue;
        }

        let npc_pos = npc_tf.translation.truncate();
        let gather_amount = gathering.base_amount
            + tool_spec.combat_damage / 2
            + ((skills.mining_yield_bonus() as f32) * clock.work_multiplier()).round() as u32;

        if can_gather_mountains {
            let mut best_gold = None;
            let mut best_gold_dist_sq = gathering.range * gathering.range;
            for (entity, tf, source) in &gold_q {
                if source.gold_left == 0 {
                    continue;
                }
                let dist_sq = npc_pos.distance_squared(tf.translation.truncate());
                if dist_sq <= best_gold_dist_sq {
                    best_gold_dist_sq = dist_sq;
                    best_gold = Some(entity);
                }
            }

            if let Some(entity) = best_gold {
                let Ok((entity, tf, mut source)) = gold_q.get_mut(entity) else {
                    continue;
                };
                let mined = source.gold_left.min(gather_amount);
                source.gold_left -= mined;
                if mined > 0 {
                    if matches!(npc_kind, NpcKind::Pawn) {
                        commands.entity(npc_entity).insert(NpcWorkFx::new_pawn());
                    }
                    spawn_world_item(
                        &mut commands,
                        map_root.0,
                        ItemKind::Gold,
                        mined,
                        tf.translation,
                    );
                }
                if source.gold_left == 0 {
                    commands.entity(entity).despawn();
                }
                continue;
            }

            let mut best_stone = None;
            let mut best_stone_dist_sq = gathering.range * gathering.range;
            for (entity, tf, source) in &stone_q {
                if source.stone_left == 0 {
                    continue;
                }
                let dist_sq = npc_pos.distance_squared(tf.translation.truncate());
                if dist_sq <= best_stone_dist_sq {
                    best_stone_dist_sq = dist_sq;
                    best_stone = Some(entity);
                }
            }

            if let Some(entity) = best_stone {
                let Ok((entity, tf, mut source)) = stone_q.get_mut(entity) else {
                    continue;
                };
                let mined = source.stone_left.min(gather_amount);
                source.stone_left -= mined;
                if mined > 0 {
                    if matches!(npc_kind, NpcKind::Pawn) {
                        commands.entity(npc_entity).insert(NpcWorkFx::new_pawn());
                    }
                    spawn_world_item(
                        &mut commands,
                        map_root.0,
                        ItemKind::Stone,
                        mined,
                        tf.translation,
                    );
                }
                if source.stone_left == 0 {
                    commands.entity(entity).despawn();
                }
                continue;
            }
        }

        if can_gather_wood {
            let mut best_tree = None;
            let mut best_tree_dist_sq = gathering.range * gathering.range;
            for (tf, source) in &wood_q {
                if source.wood_left == 0 {
                    continue;
                }
                let dist_sq = npc_pos.distance_squared(tf.translation.truncate());
                if dist_sq <= best_tree_dist_sq {
                    best_tree_dist_sq = dist_sq;
                    best_tree = Some(tf.translation);
                }
            }

            if let Some(translation) = best_tree {
                if let Some((_, mut source)) = wood_q
                    .iter_mut()
                    .find(|(tf, source)| tf.translation == translation && source.wood_left > 0)
                {
                    let chopped = source.wood_left.min(gather_amount);
                    source.wood_left -= chopped;
                    if chopped > 0 {
                        if matches!(npc_kind, NpcKind::Pawn) {
                            commands.entity(npc_entity).insert(NpcWorkFx::new_pawn());
                        }
                        spawn_world_item(
                            &mut commands,
                            map_root.0,
                            ItemKind::Wood,
                            chopped,
                            translation,
                        );
                    }
                }
            }
        }
    }
}
