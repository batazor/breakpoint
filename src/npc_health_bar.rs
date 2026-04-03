//! World-space HP strip above damaged NPCs (current vs max).

use bevy::prelude::*;
use game_types::Hp;

use crate::asset_loading::in_playing_state;
use crate::npcs::Npc;

const BAR_W: f32 = 28.0;
const BAR_H: f32 = 5.0;
const BAR_OFFSET_Y: f32 = 22.0;

#[derive(Component)]
struct NpcHealthBarLink(Entity);

#[derive(Component)]
struct NpcHealthBarFill;

#[derive(Component)]
struct NpcHealthBarOwner(Entity);

fn sync_npc_health_bars(
    mut commands: Commands,
    npcs: Query<(Entity, &Hp, Option<&NpcHealthBarLink>), With<Npc>>,
    mut fills: Query<(&mut Sprite, &NpcHealthBarOwner, &mut Transform), With<NpcHealthBarFill>>,
    hp_q: Query<&Hp>,
) {
    for (npc_entity, hp, link) in &npcs {
        let damaged = hp.max > 0 && hp.current < hp.max;
        if !damaged {
            if let Some(NpcHealthBarLink(anchor)) = link {
                commands.entity(*anchor).despawn();
                commands.entity(npc_entity).remove::<NpcHealthBarLink>();
            }
            continue;
        }

        if link.is_none() {
            let owner = npc_entity;
            let max = hp.max.max(1);
            let ratio = (hp.current as f32 / max as f32).clamp(0.0, 1.0);
            let w = BAR_W * ratio;
            let anchor = commands
                .spawn((
                    Name::new("NpcHealthBar"),
                    Transform::from_translation(Vec3::new(0.0, BAR_OFFSET_Y, 0.06)),
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Sprite::from_color(
                            Color::srgba(0.18, 0.06, 0.06, 0.92),
                            Vec2::new(BAR_W + 2.0, BAR_H + 2.0),
                        ),
                        Transform::from_xyz(0.0, 0.0, -0.02),
                    ));
                    parent.spawn((
                        NpcHealthBarFill,
                        NpcHealthBarOwner(owner),
                        Sprite::from_color(
                            Color::srgba(0.28, 0.82, 0.42, 1.0),
                            Vec2::new(w, BAR_H),
                        ),
                        Transform::from_xyz((w - BAR_W) * 0.5, 0.0, 0.0),
                    ));
                })
                .id();
            commands.entity(npc_entity).add_child(anchor);
            commands
                .entity(npc_entity)
                .insert(NpcHealthBarLink(anchor));
        }
    }

    for (mut sprite, owner, mut tf) in &mut fills {
        let Ok(hp) = hp_q.get(owner.0) else {
            continue;
        };
        let max = hp.max.max(1);
        let ratio = (hp.current as f32 / max as f32).clamp(0.0, 1.0);
        let w = BAR_W * ratio;
        sprite.custom_size = Some(Vec2::new(w, BAR_H));
        tf.translation.x = (w - BAR_W) * 0.5;
    }
}

pub struct NpcHealthBarPlugin;

impl Plugin for NpcHealthBarPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, sync_npc_health_bars.run_if(in_playing_state));
    }
}
