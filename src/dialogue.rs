use bevy::prelude::*;
use bevy_yarnspinner::prelude::*;
use bevy_yarnspinner_example_dialogue_view::UiRootNode;
use bevy_yarnspinner_example_dialogue_view::prelude::*;

use crate::{
    hud::SelectedActor,
    npcs::{Npc, NpcAge, NpcKind, NpcMemoryEvent, NpcMemoryKind, NpcMemorySource, NpcRole},
    quests::{QuestId, QuestOfferRequested},
    resources::{Faction, Player, PlayerId},
};

pub struct BreakpointDialoguePlugin;
const DIALOGUE_VIEW_Z_INDEX: i32 = 10_000;

#[derive(Resource, Default, Clone, Copy)]
pub struct NpcDialogueRunner(pub Option<Entity>);

impl Plugin for BreakpointDialoguePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<NpcDialogueRunner>()
            .add_plugins((
                YarnSpinnerPlugin::new(),
                ExampleYarnSpinnerDialogueViewPlugin::new(),
            ))
            .add_systems(
                Update,
                spawn_dialogue_runner.run_if(resource_added::<YarnProject>),
            )
            .add_systems(Update, raise_dialogue_view_above_hud)
            .add_systems(Update, handle_actor_dialogue_button);
    }
}

fn raise_dialogue_view_above_hud(
    mut q: Query<(&mut GlobalZIndex, Option<&mut ZIndex>), With<UiRootNode>>,
) {
    for (mut global_z, z_index) in &mut q {
        if global_z.0 != DIALOGUE_VIEW_Z_INDEX {
            global_z.0 = DIALOGUE_VIEW_Z_INDEX;
        }
        if let Some(mut z_index) = z_index {
            *z_index = ZIndex(DIALOGUE_VIEW_Z_INDEX);
        }
    }
}

fn spawn_dialogue_runner(
    mut commands: Commands,
    project: Res<YarnProject>,
    mut runner_res: ResMut<NpcDialogueRunner>,
) {
    let offer_first_upgrade_quest = commands.register_system(
        |_: In<()>,
         selected: Res<SelectedActor>,
         npc_q: Query<&PlayerId, With<Npc>>,
         mut requests: MessageWriter<QuestOfferRequested>| {
            let Some(actor) = selected.0 else {
                return;
            };
            let Ok(owner) = npc_q.get(actor) else {
                return;
            };
            requests.write(QuestOfferRequested {
                owner: *owner,
                quest_id: QuestId::FirstUpgrade,
            });
        },
    );
    let mut runner = project.build_dialogue_runner(&mut commands).build();
    runner
        .commands_mut()
        .add_command("offer_first_upgrade_quest", offer_first_upgrade_quest);
    let entity = commands
        .spawn((Name::new("NpcDialogueRunner"), runner))
        .id();
    runner_res.0 = Some(entity);
}

fn node_for_kind(kind: NpcKind) -> &'static str {
    match kind {
        NpcKind::Settler => "NpcPawnIntro",
        NpcKind::Archer => "NpcArcherIntro",
        NpcKind::Lancer => "NpcLancerIntro",
        NpcKind::Monk => "NpcMonkIntro",
        NpcKind::Pawn => "NpcPawnIntro",
        NpcKind::Goblin => "NpcPawnIntro",
        NpcKind::Warrior => "NpcWarriorIntro",
        NpcKind::Barrel => "NpcBarrelIntro",
        NpcKind::Tnt => "NpcTntIntro",
        NpcKind::Torch => "NpcTorchIntro",
    }
}

fn specific_node_name(name: &str) -> String {
    let mut sanitized = String::with_capacity(name.len());
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            sanitized.push(ch);
        }
    }
    format!("NpcSpecific{sanitized}")
}

fn handle_actor_dialogue_button(
    selected: Res<SelectedActor>,
    runner_res: Res<NpcDialogueRunner>,
    q: Query<&Interaction, (With<crate::hud::ActorDialogueButton>, Changed<Interaction>)>,
    npc_q: Query<(&Name, &NpcKind, &NpcAge, &NpcRole, &PlayerId), With<Npc>>,
    players: Query<(&PlayerId, &Faction), With<Player>>,
    mut memories: MessageWriter<NpcMemoryEvent>,
    mut runners: Query<&mut DialogueRunner>,
) {
    let Some(actor) = selected.0 else {
        return;
    };
    let Ok((name, kind, age, role, owner)) = npc_q.get(actor) else {
        return;
    };
    let Some(runner_entity) = runner_res.0 else {
        return;
    };
    let Ok(mut runner) = runners.get_mut(runner_entity) else {
        return;
    };

    for interaction in &q {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let faction_label = players
            .iter()
            .find(|(id, _)| **id == *owner)
            .map(|(_, faction)| faction.kind.label())
            .unwrap_or(kind.faction_kind().label());
        let character_name = name.as_str().to_string();
        let specific_node = specific_node_name(&character_name);

        let storage = runner.variable_storage_mut();
        let _ = storage.set("$npc_name".to_string(), character_name.clone().into());
        let _ = storage.set("$npc_age".to_string(), age.0.to_string().into());
        let _ = storage.set("$npc_role".to_string(), role.label().to_string().into());
        let _ = storage.set("$npc_faction".to_string(), faction_label.to_string().into());
        memories.write(NpcMemoryEvent {
            target: actor,
            kind: NpcMemoryKind::TalkedToNpc,
            subject: None,
            intensity: 1.0,
            duration_hours: 6.0,
            source: NpcMemorySource::Social,
        });

        if runner.is_running() {
            runner.stop();
        }
        if runner.node_exists(&specific_node) {
            runner.start_node(specific_node);
        } else {
            runner.start_node(node_for_kind(*kind));
        }
    }
}
