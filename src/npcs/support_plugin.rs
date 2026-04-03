use avian2d::prelude::SpatialQuery;
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    UpdatePhase,
    asset_loading::in_playing_state,
    combat::{apply_damage, npc_ranged_attack_targets},
    fx::SpriteFx,
    game_audio::GameplayAudioEvent,
    map::MapRootEntity,
    navigation::follow_npc_waypoint_paths,
    npc_ai::{NpcHealTargetPlan, NpcUtilityIntent, NpcUtilityIntentKind},
    vision::can_see_target,
};

use super::*;

pub struct NpcSupportPlugin;

type MonkQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static NpcKind,
        &'static NpcSkills,
        &'static mut NpcHealAbility,
        Option<&'static NpcUtilityIntent>,
        Option<&'static NpcHealTargetPlan>,
    ),
    (With<Npc>, With<NpcHealAbility>),
>;

type AllyHealTargets<'w, 's> = ParamSet<
    'w,
    's,
    (
        Query<
            'w,
            's,
            (
                Entity,
                &'static Transform,
                &'static Hp,
                &'static PlayerId,
                &'static Sleep,
            ),
            With<Npc>,
        >,
        Query<'w, 's, &'static mut Hp, With<Npc>>,
    ),
>;

type AnimalHealTargets<'w, 's> = ParamSet<
    'w,
    's,
    (
        Query<
            'w,
            's,
            (
                Entity,
                &'static AnimalKind,
                &'static Transform,
                &'static Hp,
                &'static Relations,
                Option<&'static TamedBy>,
            ),
            (With<Animal>, Without<Npc>),
        >,
        Query<
            'w,
            's,
            (
                &'static AnimalKind,
                &'static mut Hp,
                &'static mut Relations,
                Option<&'static TamedBy>,
            ),
            (With<Animal>, Without<Npc>),
        >,
    ),
>;

#[derive(SystemParam)]
pub(crate) struct MonkHealWorld<'w, 's> {
    time: Res<'w, Time>,
    assets: Res<'w, NpcAssets>,
    monks: MonkQuery<'w, 's>,
    ally_targets: AllyHealTargets<'w, 's>,
    animals: AnimalHealTargets<'w, 's>,
}

impl Plugin for NpcSupportPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            npc_care_for_animals
                .after(follow_npc_waypoint_paths)
                .in_set(UpdatePhase::Build)
                .run_if(in_playing_state),
        )
        .add_systems(
            Update,
            (monks_heal_allies, npc_gather_resources)
                .chain()
                .after(npc_ranged_attack_targets)
                .before(apply_damage)
                .in_set(UpdatePhase::Combat)
                .run_if(in_playing_state),
        );
    }
}

pub fn monks_heal_allies(mut commands: Commands, mut world: MonkHealWorld) {
    for (monk_entity, kind, skills, mut heal, utility_intent, heal_plan) in &mut world.monks {
        heal.cooldown.tick(world.time.delta());
        if !matches!(kind, NpcKind::Monk)
            || !utility_intent.is_some_and(|intent| intent.kind == NpcUtilityIntentKind::Support)
        {
            continue;
        }
        if !heal.cooldown.just_finished() {
            continue;
        }

        let Some(heal_plan) = heal_plan else {
            continue;
        };
        let target_entity = heal_plan.target;

        if heal_plan.is_animal {
            let target_snapshot = {
                let animals_read = world.animals.p0();
                let Ok((_, animal_kind, tf, hp, _, _)) = animals_read.get(target_entity) else {
                    continue;
                };
                (*animal_kind, tf.translation, hp.current, hp.max)
            };
            let (animal_kind, target_translation, target_current, target_max) = target_snapshot;
            {
                let mut animals_write = world.animals.p1();
                let Ok((_, mut hp, mut relations, _)) = animals_write.get_mut(target_entity) else {
                    continue;
                };
                let heal_amount =
                    (heal.base_amount + skills.social as u32 / 2 + skills.intellect as u32 / 3)
                        .min(target_max.saturating_sub(target_current));
                if heal_amount == 0 {
                    continue;
                }
                hp.current = (hp.current + heal_amount).min(hp.max);
                relations.add_score_to_entity(
                    monk_entity,
                    match animal_kind {
                        AnimalKind::Duck => DUCK_MONK_HEAL_RELATION_DELTA,
                        AnimalKind::Sheep => SHEEP_MONK_HEAL_RELATION_DELTA,
                        AnimalKind::Cat => CAT_MONK_HEAL_RELATION_DELTA,
                        AnimalKind::Rat => 2,
                        AnimalKind::Mouse => 2,
                        AnimalKind::Bird => 2,
                    },
                    RelationClass::Npc,
                );
            }
            commands.entity(monk_entity).insert(NpcHealFx::new_monk());
            commands.spawn((
                Name::new("MonkHealEffect"),
                SpriteFx::monk_heal(),
                Sprite {
                    image: world.assets.monk.heal_effect_image.clone(),
                    texture_atlas: Some(TextureAtlas {
                        layout: world.assets.monk.heal_effect_layout.clone(),
                        index: 0,
                    }),
                    custom_size: Some(Vec2::splat(monk::effect_world_size())),
                    ..default()
                },
                YSort { base_z: 1.88 },
                Transform::from_translation(
                    target_translation + Vec3::new(0.0, CELL_SIZE.y * 0.2, 0.03),
                ),
            ));
        } else {
            let (target_translation, target_current, target_max) = {
                let ally_read = world.ally_targets.p0();
                let Ok((_, target_tf, target_hp, _, _)) = ally_read.get(target_entity) else {
                    continue;
                };
                (target_tf.translation, target_hp.current, target_hp.max)
            };
            let heal_amount =
                (heal.base_amount + skills.social as u32 / 2 + skills.intellect as u32 / 3)
                    .min(target_max.saturating_sub(target_current));
            if heal_amount == 0 {
                continue;
            }
            if let Ok(mut hp) = world.ally_targets.p1().get_mut(target_entity) {
                hp.current = (hp.current + heal_amount).min(hp.max);
            } else {
                continue;
            }
            commands.entity(monk_entity).insert(NpcHealFx::new_monk());
            commands.spawn((
                Name::new("MonkHealEffect"),
                SpriteFx::monk_heal(),
                Sprite {
                    image: world.assets.monk.heal_effect_image.clone(),
                    texture_atlas: Some(TextureAtlas {
                        layout: world.assets.monk.heal_effect_layout.clone(),
                        index: 0,
                    }),
                    custom_size: Some(Vec2::splat(monk::effect_world_size())),
                    ..default()
                },
                YSort { base_z: 1.88 },
                Transform::from_translation(
                    target_translation + Vec3::new(0.0, CELL_SIZE.y * 0.2, 0.03),
                ),
            ));
        }
    }
}

type GatherNpcQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static NpcKind,
        &'static Transform,
        &'static NpcSkills,
        &'static crate::npcs::NpcMood,
        &'static Sleep,
        &'static WorkSchedule,
        Option<&'static NpcMotion>,
        &'static mut NpcGathering,
        Option<&'static EquippedTool>,
        Option<&'static NpcUtilityIntent>,
    ),
    With<Npc>,
>;

type GoldGatherParam<'w, 's> = ParamSet<
    'w,
    's,
    (
        Query<
            'w,
            's,
            (
                Entity,
                &'static Transform,
                &'static GoldSource,
                Option<&'static crate::gold::GoldMine>,
            ),
        >,
        Query<
            'w,
            's,
            (
                Entity,
                &'static Transform,
                &'static mut GoldSource,
                Option<&'static mut crate::gold::GoldMine>,
            ),
        >,
    ),
>;

#[derive(SystemParam)]
struct GatherWorld<'w, 's> {
    time: Res<'w, Time>,
    clock: Res<'w, GameClock>,
    map_root: Res<'w, MapRootEntity>,
    npcs: GatherNpcQuery<'w, 's>,
    wood_q: Query<'w, 's, (&'static Transform, &'static mut WoodSource)>,
    stone_q: Query<'w, 's, (Entity, &'static Transform, &'static mut StoneSource)>,
    gold_q: GoldGatherParam<'w, 's>,
    audio_events: MessageWriter<'w, GameplayAudioEvent>,
}

fn npc_care_for_animals(
    time: Res<Time>,
    clock: Res<GameClock>,
    spatial: SpatialQuery,
    mut npcs: Query<
        (
            Entity,
            &Transform,
            &Vision,
            &LookDirection,
            &NpcRole,
            &PlayerId,
            &Sleep,
            &WorkSchedule,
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
            (
                Entity,
                &AnimalKind,
                &Transform,
                &Relations,
                Option<&TamedBy>,
            ),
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
        schedule,
        motion,
        mut care,
        mut npc_relations,
    ) in &mut npcs
    {
        if sleep.sleeping {
            continue;
        }
        if matches!(
            schedule.activity_at(clock.current_hour_slot()),
            ScheduleActivity::Free
        ) {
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
            for (animal_entity, animal_kind, animal_tf, animal_relations, _) in animals.p0().iter()
            {
                if !matches!(animal_kind, AnimalKind::Duck) {
                    continue;
                }
                let tier = animal_relations.tier_to_entity(npc_entity, RelationClass::Npc);
                if tier.is_hostile() {
                    continue;
                }
                let animal_pos = animal_tf.translation.truncate();
                if !can_see_target(
                    &spatial,
                    npc_pos,
                    &effective_vision,
                    npc_look,
                    animal_pos,
                    npc_entity,
                    animal_entity,
                ) {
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
            for (animal_entity, animal_kind, animal_tf, animal_relations, tamed_by) in
                animals.p0().iter()
            {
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
                if !can_see_target(
                    &spatial,
                    npc_pos,
                    &effective_vision,
                    npc_look,
                    animal_pos,
                    npc_entity,
                    animal_entity,
                ) {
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

fn npc_gather_resources(mut commands: Commands, mut world: GatherWorld) {
    let current_hour = world.clock.current_hour_slot();
    for (
        npc_entity,
        npc_kind,
        npc_tf,
        skills,
        mood,
        sleep,
        schedule,
        motion,
        mut gathering,
        equipped,
        utility_intent,
    ) in &mut world.npcs
    {
        if sleep.sleeping {
            continue;
        }
        if !matches!(schedule.activity_at(current_hour), ScheduleActivity::Work) {
            continue;
        }
        if motion.is_some_and(|motion| motion.goal == NpcMotionGoal::Raid) {
            continue;
        }
        if matches!(npc_kind, NpcKind::Goblin)
            && !utility_intent
                .is_some_and(|intent| intent.kind == NpcUtilityIntentKind::WorkEconomy)
        {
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

        let mood_multiplier = if mood.current >= 0.0 {
            1.0
        } else {
            (1.0 + mood.current / 70.0).clamp(0.75, 1.0)
        };
        let mining_multiplier =
            skills.mining_speed_multiplier() * world.clock.work_multiplier() * mood_multiplier;
        let cooldown_secs = (tool_spec.cooldown_secs / mining_multiplier).max(0.1);
        if (gathering.cooldown.duration().as_secs_f32() - cooldown_secs).abs() > 0.001 {
            gathering.cooldown = Timer::from_seconds(cooldown_secs, TimerMode::Repeating);
        }

        gathering.cooldown.tick(world.time.delta());
        if !gathering.cooldown.just_finished() {
            continue;
        }

        let npc_pos = npc_tf.translation.truncate();
        let gather_amount = gathering.base_amount
            + tool_spec.combat_damage / 2
            + ((skills.mining_yield_bonus() as f32) * world.clock.work_multiplier()).round() as u32;

        if can_gather_mountains {
            let mut best_gold = None;
            let mut best_gold_dist_sq = gathering.range * gathering.range;
            for (entity, tf, source, mine) in &world.gold_q.p0() {
                if source.gold_left == 0
                    || mine.is_some_and(|mine| {
                        matches!(mine.state, crate::gold::GoldMineState::Destroyed)
                    })
                {
                    continue;
                }
                let dist_sq = npc_pos.distance_squared(tf.translation.truncate());
                if dist_sq <= best_gold_dist_sq {
                    best_gold_dist_sq = dist_sq;
                    best_gold = Some(entity);
                }
            }

            if let Some(entity) = best_gold {
                let mut gold_targets = world.gold_q.p1();
                let Ok((entity, tf, mut source, mine)) = gold_targets.get_mut(entity) else {
                    continue;
                };
                let mined = source.gold_left.min(gather_amount);
                source.gold_left -= mined;
                if mined > 0 {
                    world.audio_events.write(GameplayAudioEvent::ResourceMine);
                    if matches!(npc_kind, NpcKind::Settler | NpcKind::Goblin) {
                        commands.entity(npc_entity).insert(match npc_kind {
                            NpcKind::Goblin => NpcWorkFx::new_goblin_mine(),
                            _ => NpcWorkFx::new_settler(),
                        });
                    }
                    spawn_world_item(
                        &mut commands,
                        world.map_root.0,
                        ItemKind::Gold,
                        mined,
                        tf.translation,
                    );
                }
                if source.gold_left == 0 {
                    if let Some(mut mine) = mine {
                        mine.state = crate::gold::GoldMineState::Inactive;
                    } else {
                        commands.entity(entity).despawn();
                    }
                }
                continue;
            }

            let mut best_stone = None;
            let mut best_stone_dist_sq = gathering.range * gathering.range;
            for (entity, tf, source) in &world.stone_q {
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
                let Ok((entity, tf, mut source)) = world.stone_q.get_mut(entity) else {
                    continue;
                };
                let mined = source.stone_left.min(gather_amount);
                source.stone_left -= mined;
                if mined > 0 {
                    world.audio_events.write(GameplayAudioEvent::ResourceMine);
                    if matches!(npc_kind, NpcKind::Settler | NpcKind::Goblin) {
                        commands.entity(npc_entity).insert(match npc_kind {
                            NpcKind::Goblin => NpcWorkFx::new_goblin_mine(),
                            _ => NpcWorkFx::new_settler(),
                        });
                    }
                    spawn_world_item(
                        &mut commands,
                        world.map_root.0,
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
            for (tf, source) in &world.wood_q {
                if source.wood_left == 0 {
                    continue;
                }
                let dist_sq = npc_pos.distance_squared(tf.translation.truncate());
                if dist_sq <= best_tree_dist_sq {
                    best_tree_dist_sq = dist_sq;
                    best_tree = Some(tf.translation);
                }
            }

            if let Some(translation) = best_tree
                && let Some((_, mut source)) = world
                    .wood_q
                    .iter_mut()
                    .find(|(tf, source)| tf.translation == translation && source.wood_left > 0)
            {
                let chopped = source.wood_left.min(gather_amount);
                source.wood_left -= chopped;
                if chopped > 0 {
                    world.audio_events.write(GameplayAudioEvent::ResourceChop);
                    if matches!(npc_kind, NpcKind::Settler | NpcKind::Goblin) {
                        commands.entity(npc_entity).insert(match npc_kind {
                            NpcKind::Goblin => NpcWorkFx::new_goblin_mine(),
                            _ => NpcWorkFx::new_settler(),
                        });
                    }
                    spawn_world_item(
                        &mut commands,
                        world.map_root.0,
                        ItemKind::Wood,
                        chopped,
                        translation,
                    );
                }
            }
        }
    }
}
