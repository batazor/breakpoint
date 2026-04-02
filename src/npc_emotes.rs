use std::collections::HashMap;
use std::f32::consts::PI;

use bevy::prelude::*;

use crate::{
    inventory::{Inventory, ItemKind},
    map::CELL_SIZE,
    npcs::{
        Hunger, Npc, NpcCombatAlert, NpcMemoryKind, NpcMemoryLog, NpcRole, NpcSocialState,
        NpcWorkFx, Sleep,
    },
};

const NPC_EMOTE_SIZE: f32 = 20.0;
const NPC_EMOTE_Y_OFFSET: f32 = CELL_SIZE.y * 0.88;
const NPC_EMOTE_FADE_SPEED: f32 = 7.5;
const NPC_EMOTE_BOB_SPEED: f32 = 3.6;
const NPC_EMOTE_BOB_HEIGHT: f32 = 1.8;
const NPC_EMOTE_POP_DURATION: f32 = 0.24;
const NPC_EMOTE_HIDE_ALPHA: f32 = 0.03;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NpcEmoteKind {
    Blank,
    Alert,
    Anger,
    Bars,
    Cash,
    Circle,
    Cloud,
    Cross,
    Dots1,
    Dots2,
    Dots3,
    Drop,
    Drops,
    Exclamation,
    Exclamations,
    FaceAngry,
    FaceHappy,
    FaceSad,
    Heart,
    HeartBroken,
    Hearts,
    Idea,
    Laugh,
    Music,
    Question,
    Sleep,
    Sleeps,
    Star,
    Stars,
    Swirl,
}

impl NpcEmoteKind {
    fn asset_path(self) -> &'static str {
        match self {
            Self::Blank => "emotes/style2/emote__.png",
            Self::Alert => "emotes/style2/emote_alert.png",
            Self::Anger => "emotes/style2/emote_anger.png",
            Self::Bars => "emotes/style2/emote_bars.png",
            Self::Cash => "emotes/style2/emote_cash.png",
            Self::Circle => "emotes/style2/emote_circle.png",
            Self::Cloud => "emotes/style2/emote_cloud.png",
            Self::Cross => "emotes/style2/emote_cross.png",
            Self::Dots1 => "emotes/style2/emote_dots1.png",
            Self::Dots2 => "emotes/style2/emote_dots2.png",
            Self::Dots3 => "emotes/style2/emote_dots3.png",
            Self::Drop => "emotes/style2/emote_drop.png",
            Self::Drops => "emotes/style2/emote_drops.png",
            Self::Exclamation => "emotes/style2/emote_exclamation.png",
            Self::Exclamations => "emotes/style2/emote_exclamations.png",
            Self::FaceAngry => "emotes/style2/emote_faceAngry.png",
            Self::FaceHappy => "emotes/style2/emote_faceHappy.png",
            Self::FaceSad => "emotes/style2/emote_faceSad.png",
            Self::Heart => "emotes/style2/emote_heart.png",
            Self::HeartBroken => "emotes/style2/emote_heartBroken.png",
            Self::Hearts => "emotes/style2/emote_hearts.png",
            Self::Idea => "emotes/style2/emote_idea.png",
            Self::Laugh => "emotes/style2/emote_laugh.png",
            Self::Music => "emotes/style2/emote_music.png",
            Self::Question => "emotes/style2/emote_question.png",
            Self::Sleep => "emotes/style2/emote_sleep.png",
            Self::Sleeps => "emotes/style2/emote_sleeps.png",
            Self::Star => "emotes/style2/emote_star.png",
            Self::Stars => "emotes/style2/emote_stars.png",
            Self::Swirl => "emotes/style2/emote_swirl.png",
        }
    }

    fn all() -> [Self; 30] {
        [
            Self::Blank,
            Self::Alert,
            Self::Anger,
            Self::Bars,
            Self::Cash,
            Self::Circle,
            Self::Cloud,
            Self::Cross,
            Self::Dots1,
            Self::Dots2,
            Self::Dots3,
            Self::Drop,
            Self::Drops,
            Self::Exclamation,
            Self::Exclamations,
            Self::FaceAngry,
            Self::FaceHappy,
            Self::FaceSad,
            Self::Heart,
            Self::HeartBroken,
            Self::Hearts,
            Self::Idea,
            Self::Laugh,
            Self::Music,
            Self::Question,
            Self::Sleep,
            Self::Sleeps,
            Self::Star,
            Self::Stars,
            Self::Swirl,
        ]
    }
}

#[derive(Resource, Default)]
pub struct NpcEmoteAssets {
    handles: HashMap<NpcEmoteKind, Handle<Image>>,
}

impl NpcEmoteAssets {
    fn get(&self, kind: NpcEmoteKind) -> Option<Handle<Image>> {
        self.handles.get(&kind).cloned()
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct NpcEmoteBubble {
    pub owner: Entity,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct NpcEmoteAnim {
    pub displayed: Option<NpcEmoteKind>,
    pub alpha: f32,
    pub bob_phase: f32,
    pub pop_secs: f32,
}

pub fn setup_npc_emote_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    let handles = NpcEmoteKind::all()
        .into_iter()
        .map(|kind| (kind, asset_server.load(kind.asset_path())))
        .collect();
    commands.insert_resource(NpcEmoteAssets { handles });
}

pub fn spawn_npc_emote_bubbles(mut commands: Commands, npcs: Query<Entity, Added<Npc>>) {
    for entity in &npcs {
        let bob_phase = (entity.to_bits() as f32 * 0.173).rem_euclid(PI * 2.0);
        let bubble = commands
            .spawn((
                Name::new("NpcEmoteBubble"),
                NpcEmoteBubble { owner: entity },
                NpcEmoteAnim {
                    displayed: None,
                    alpha: 0.0,
                    bob_phase,
                    pop_secs: NPC_EMOTE_POP_DURATION,
                },
                Sprite {
                    color: Color::srgba(1.0, 1.0, 1.0, 0.0),
                    custom_size: Some(Vec2::splat(NPC_EMOTE_SIZE)),
                    ..default()
                },
                Transform::from_translation(Vec3::new(0.0, NPC_EMOTE_Y_OFFSET, 0.25)),
                Visibility::Hidden,
            ))
            .id();
        commands.entity(entity).add_child(bubble);
    }
}

pub fn sync_npc_emote_bubbles(
    assets: Res<NpcEmoteAssets>,
    time: Res<Time>,
    npcs: Query<
        (
            Entity,
            &crate::npcs::NpcMood,
            &Hunger,
            &Sleep,
            Option<&NpcCombatAlert>,
            Option<&NpcWorkFx>,
            Option<&NpcSocialState>,
            Option<&NpcMemoryLog>,
            Option<&Inventory>,
            Option<&NpcRole>,
        ),
        With<Npc>,
    >,
    mut bubbles: Query<(
        &NpcEmoteBubble,
        &mut NpcEmoteAnim,
        &mut Sprite,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();

    for (bubble, mut anim, mut sprite, mut transform, mut visibility) in &mut bubbles {
        let Ok((entity, mood, hunger, sleep, alert, work_fx, social, memory_log, inventory, role)) =
            npcs.get(bubble.owner)
        else {
            anim.alpha = 0.0;
            anim.displayed = None;
            sprite.color = Color::srgba(1.0, 1.0, 1.0, 0.0);
            *visibility = Visibility::Hidden;
            continue;
        };

        let target = pick_emote(
            entity,
            mood.current,
            hunger.food,
            sleep.sleeping,
            alert.is_some(),
            work_fx.is_some(),
            social,
            memory_log,
            inventory,
            role.copied(),
        );

        if target != anim.displayed {
            if let Some(kind) = target {
                anim.displayed = Some(kind);
                anim.pop_secs = 0.0;
            }
        }

        let target_alpha = if target.is_some() { 1.0 } else { 0.0 };
        anim.alpha =
            anim.alpha + (target_alpha - anim.alpha) * (NPC_EMOTE_FADE_SPEED * dt).min(1.0);
        anim.pop_secs = (anim.pop_secs + dt).min(NPC_EMOTE_POP_DURATION);

        if anim.alpha <= NPC_EMOTE_HIDE_ALPHA && target.is_none() {
            anim.displayed = None;
            sprite.color = Color::srgba(1.0, 1.0, 1.0, 0.0);
            transform.translation = Vec3::new(0.0, NPC_EMOTE_Y_OFFSET - 1.5, 0.25);
            transform.scale = Vec3::splat(0.82);
            *visibility = Visibility::Hidden;
            continue;
        }

        let Some(kind) = anim.displayed else {
            *visibility = Visibility::Hidden;
            continue;
        };
        let Some(image) = assets.get(kind) else {
            *visibility = Visibility::Hidden;
            continue;
        };

        let pop = if anim.pop_secs < NPC_EMOTE_POP_DURATION {
            let t = anim.pop_secs / NPC_EMOTE_POP_DURATION;
            (1.0 - t) * (PI * t).sin().max(0.0) * 0.24
        } else {
            0.0
        };
        let bob = (elapsed * NPC_EMOTE_BOB_SPEED + anim.bob_phase).sin()
            * NPC_EMOTE_BOB_HEIGHT
            * anim.alpha;
        let lift = (1.0 - anim.alpha) * -2.0;
        let scale = (0.84 + 0.16 * anim.alpha) * (1.0 + pop);

        sprite.image = image;
        sprite.color = Color::srgba(1.0, 1.0, 1.0, anim.alpha.clamp(0.0, 1.0));
        transform.translation = Vec3::new(0.0, NPC_EMOTE_Y_OFFSET + bob + lift, 0.25);
        transform.scale = Vec3::splat(scale);
        *visibility = Visibility::Inherited;
    }
}

fn pick_emote(
    entity: Entity,
    mood: f32,
    hunger: f32,
    sleeping: bool,
    combat_alert: bool,
    work_fx: bool,
    social: Option<&NpcSocialState>,
    memory_log: Option<&NpcMemoryLog>,
    inventory: Option<&Inventory>,
    role: Option<NpcRole>,
) -> Option<NpcEmoteKind> {
    let seed = entity.to_bits() as usize;

    if sleeping {
        return Some(pick_from(
            seed,
            &[NpcEmoteKind::Sleep, NpcEmoteKind::Sleeps],
        ));
    }
    if social.is_some_and(|social| social.talk_partner.is_some() && social.talk_progress_secs > 0.2)
    {
        return Some(pick_from(
            seed,
            &[
                NpcEmoteKind::Hearts,
                NpcEmoteKind::Heart,
                NpcEmoteKind::FaceHappy,
                NpcEmoteKind::Laugh,
                NpcEmoteKind::Music,
            ],
        ));
    }
    if has_recent_memory(memory_log, NpcMemoryKind::TalkedToNpc, 2.0) {
        return Some(pick_from(
            seed,
            &[
                NpcEmoteKind::FaceHappy,
                NpcEmoteKind::Laugh,
                NpcEmoteKind::Heart,
                NpcEmoteKind::Star,
                NpcEmoteKind::Stars,
            ],
        ));
    }
    if combat_alert || has_recent_memory(memory_log, NpcMemoryKind::WasAttacked, 3.0) {
        return Some(pick_from(
            seed,
            &[
                NpcEmoteKind::Alert,
                NpcEmoteKind::Anger,
                NpcEmoteKind::Exclamation,
                NpcEmoteKind::Exclamations,
                NpcEmoteKind::FaceAngry,
                NpcEmoteKind::Cross,
            ],
        ));
    }
    if hunger <= 15.0 {
        return Some(pick_from(
            seed,
            &[
                NpcEmoteKind::Drops,
                NpcEmoteKind::Drop,
                NpcEmoteKind::FaceSad,
                NpcEmoteKind::Bars,
            ],
        ));
    }
    if has_recent_memory(memory_log, NpcMemoryKind::SleptWell, 3.0) {
        return Some(pick_from(seed, &[NpcEmoteKind::Star, NpcEmoteKind::Stars]));
    }
    if hunger <= 40.0 || has_recent_memory(memory_log, NpcMemoryKind::WasHungry, 4.0) {
        return Some(pick_from(
            seed,
            &[
                NpcEmoteKind::Drop,
                NpcEmoteKind::Cloud,
                NpcEmoteKind::FaceSad,
                NpcEmoteKind::Dots1,
            ],
        ));
    }
    if has_recent_memory(memory_log, NpcMemoryKind::SleptPoorly, 4.0) {
        return Some(pick_from(
            seed,
            &[
                NpcEmoteKind::Cloud,
                NpcEmoteKind::Swirl,
                NpcEmoteKind::HeartBroken,
                NpcEmoteKind::Sleep,
            ],
        ));
    }
    if work_fx {
        if inventory.is_some_and(|inventory| inventory.count(ItemKind::Gold) > 0) {
            return Some(NpcEmoteKind::Cash);
        }
        return Some(match role {
            Some(NpcRole::Builder | NpcRole::Monk | NpcRole::Noble) => NpcEmoteKind::Idea,
            _ => pick_from(seed, &[NpcEmoteKind::Bars, NpcEmoteKind::Idea]),
        });
    }
    if mood <= -18.0 {
        return Some(pick_from(
            seed,
            &[
                NpcEmoteKind::FaceSad,
                NpcEmoteKind::HeartBroken,
                NpcEmoteKind::Swirl,
                NpcEmoteKind::Cloud,
                NpcEmoteKind::Circle,
            ],
        ));
    }
    if mood <= -8.0 {
        return Some(pick_from(
            seed,
            &[
                NpcEmoteKind::Question,
                NpcEmoteKind::Dots1,
                NpcEmoteKind::Dots2,
                NpcEmoteKind::Dots3,
                NpcEmoteKind::Circle,
            ],
        ));
    }
    if inventory.is_some_and(|inventory| inventory.count(ItemKind::Gold) > 0) {
        return Some(NpcEmoteKind::Cash);
    }
    if has_recent_memory(memory_log, NpcMemoryKind::AteFood, 2.0) {
        return Some(pick_from(
            seed,
            &[
                NpcEmoteKind::Heart,
                NpcEmoteKind::FaceHappy,
                NpcEmoteKind::Laugh,
            ],
        ));
    }
    if mood >= 8.0 {
        return Some(pick_from(
            seed,
            &[
                NpcEmoteKind::FaceHappy,
                NpcEmoteKind::Heart,
                NpcEmoteKind::Music,
                NpcEmoteKind::Star,
            ],
        ));
    }
    if seed % 23 == 0 {
        return Some(NpcEmoteKind::Blank);
    }
    None
}

fn pick_from(seed: usize, variants: &[NpcEmoteKind]) -> NpcEmoteKind {
    variants[seed % variants.len()]
}

fn has_recent_memory(log: Option<&NpcMemoryLog>, kind: NpcMemoryKind, max_age_hours: f32) -> bool {
    log.into_iter()
        .flat_map(|log| log.entries.iter())
        .any(|entry| entry.kind == kind && entry.age_hours <= max_age_hours)
}
