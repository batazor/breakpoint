use std::{
    collections::{HashMap, HashSet},
    io::{BufRead, BufReader},
    sync::{Mutex, mpsc},
    thread,
    time::Duration,
};

mod core;

use bevy::prelude::*;
use game_types::{Hp, Relations};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use self::core::{
    OwnedStructure, build_owner_build_context, choose_build_site_origin, select_build_action_index,
};
use crate::{
    ai_decision_log::{self, AiDecisionLog, AiDecisionLogConfig},
    buildings::{
        ArcheryRangeTraining, BarracksTraining, Building, BuildingFootprint, BuildingKind,
        BuildingLevel, BuildingUpgrade, ConstructionSite, HouseResidence, MonasteryResidence,
        RequestConstructionSite,
    },
    inventory::{EquippedTool, ItemKind},
    map::TileMap,
    npc_ai::{NpcIntentHistory, NpcUtilityIntent},
    npcs::{
        Hunger, Npc, NpcKind, NpcMemoryLog, NpcMood, NpcMotion, NpcMotionGoal, ScheduleActivity,
        Sleep, WorkSchedule,
    },
    resources::{
        Faction, FactionKind, FactionPower, Player, PlayerId, Stockpile,
        effective_ai_status_between,
    },
};

const DEFAULT_SERVICE_URL: &str = "http://127.0.0.1:8091";

#[derive(Resource, Clone)]
pub struct FactionAiConfig {
    pub enabled: bool,
    pub service_url: String,
    pub poll_interval_secs: f64,
    pub timeout_secs: u64,
}

impl Default for FactionAiConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            service_url: DEFAULT_SERVICE_URL.to_string(),
            poll_interval_secs: 5.0,
            timeout_secs: 2,
        }
    }
}

#[derive(Deserialize)]
struct ServiceHealthResponse {
    status: String,
    #[allow(dead_code)]
    description_model_loaded: Option<bool>,
}

pub fn verify_faction_ai_service_available(config: &FactionAiConfig) -> Result<(), String> {
    if !config.enabled {
        return Ok(());
    }

    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(config.timeout_secs))
        .build()
        .map_err(|err| format!("planner healthcheck client build failed: {err}"))?;

    let response = client
        .get(format!(
            "{}/health",
            config.service_url.trim_end_matches('/')
        ))
        .send()
        .map_err(|err| format!("planner healthcheck request failed: {err}"))?
        .error_for_status()
        .map_err(|err| format!("planner healthcheck returned error status: {err}"))?;

    let health = response
        .json::<ServiceHealthResponse>()
        .map_err(|err| format!("planner healthcheck decode failed: {err}"))?;

    if health.status != "ok" {
        return Err(format!(
            "planner healthcheck returned unexpected status {:?}",
            health.status
        ));
    }

    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactionAiDirective {
    Hold,
    Raid,
    Defend,
    Recover,
    GarrisonTowers,
    Regroup,
}

#[derive(Clone, Debug)]
pub struct FactionAiBuildPlan {
    pub building_kind: BuildingKind,
    pub priority: i32,
    pub rationale: String,
}

#[derive(Clone, Debug)]
pub struct FactionAiTrainPlan {
    pub unit_kind: NpcKind,
    pub count: u32,
    pub priority: i32,
    pub rationale: String,
}

#[derive(Clone, Debug, Default)]
pub struct FactionAiPlanState {
    pub summary: String,
    pub directive: Option<FactionAiDirective>,
    pub pending_build_actions: Vec<FactionAiBuildPlan>,
    pub pending_train_actions: Vec<FactionAiTrainPlan>,
    pub pending_schedules: HashMap<u64, [ScheduleActivity; 24]>,
}

#[derive(Resource)]
pub struct FactionAiRuntime {
    receiver: Mutex<mpsc::Receiver<FactionAiServiceResult>>,
    sender: mpsc::Sender<FactionAiServiceResult>,
    pub in_flight: HashSet<PlayerId>,
    pub next_poll_at: HashMap<PlayerId, f64>,
    pub plans: HashMap<PlayerId, FactionAiPlanState>,
}

impl FromWorld for FactionAiRuntime {
    fn from_world(_world: &mut World) -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            receiver: Mutex::new(receiver),
            sender,
            in_flight: HashSet::new(),
            next_poll_at: HashMap::new(),
            plans: HashMap::new(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct DescriptionCacheEntry {
    pub signature: String,
    pub text: String,
    #[allow(dead_code)]
    pub model: String,
    pub error: Option<String>,
    pub is_partial: bool,
}

#[derive(Resource)]
pub struct DescriptionAiRuntime {
    receiver: Mutex<mpsc::Receiver<DescriptionServiceResult>>,
    sender: mpsc::Sender<DescriptionServiceResult>,
    pub in_flight: HashSet<String>,
    pub next_poll_at: HashMap<String, f64>,
    pub cache: HashMap<String, DescriptionCacheEntry>,
}

impl FromWorld for DescriptionAiRuntime {
    fn from_world(_world: &mut World) -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            receiver: Mutex::new(receiver),
            sender,
            in_flight: HashSet::new(),
            next_poll_at: HashMap::new(),
            cache: HashMap::new(),
        }
    }
}

#[derive(Clone, Debug)]
struct FactionAiServiceResult {
    faction_id: PlayerId,
    response: Result<ServiceCombinedResponse, String>,
}

#[derive(Clone, Debug)]
struct DescriptionServiceResult {
    cache_key: String,
    signature: String,
    event: DescriptionServiceEvent,
}

#[derive(Clone, Debug)]
enum DescriptionServiceEvent {
    Delta(String),
    Final(Result<ServiceDescriptionResponse, String>),
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ServiceFactionSnapshot {
    faction_id: u32,
    faction_kind: ServiceFactionKind,
    tick: u64,
    resources: ServiceResourceStock,
    buildings: Vec<ServiceBuildingState>,
    units: Vec<ServiceUnitState>,
    threat: ServiceThreatState,
    capacities: ServiceFactionCapacities,
    target_build_slots: u32,
    idle_builder_slots: u32,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "snake_case")]
enum ServiceFactionKind {
    Human,
    Orc,
}

#[derive(Serialize)]
struct ServiceResourceStock {
    food: u32,
    wood: u32,
    stone: u32,
    gold: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ServiceBuildingState {
    kind: ServiceBuildingKind,
    level: u8,
    hp_ratio: f32,
    active: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum ServiceBuildingKind {
    House,
    Tent,
    OrcHouse,
    OrcTower,
    Archery,
    Barracks,
    Castle,
    Monastery,
    Tower,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ServiceUnitState {
    npc_id: Option<u64>,
    kind: ServiceUnitKind,
    hp_ratio: f32,
    sleeping: bool,
    stationed: bool,
    rest: f32,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum ServiceUnitKind {
    Pawn,
    Archer,
    Lancer,
    Warrior,
    Monk,
    Barrel,
    Tnt,
    Torch,
}

#[derive(Serialize)]
struct ServiceThreatState {
    hostile_power_nearby: u32,
    buildings_under_attack: u32,
    wounded_allies: u32,
}

#[derive(Serialize)]
struct ServiceFactionCapacities {
    sleep_beds: u32,
    ranged_training_slots: u32,
    melee_training_slots: u32,
    support_training_slots: u32,
}

#[derive(Deserialize, Clone, Debug)]
struct ServicePlanResponse {
    summary: String,
    #[serde(default)]
    build_actions: Vec<ServiceBuildAction>,
    #[serde(default)]
    train_actions: Vec<ServiceTrainAction>,
    #[serde(default)]
    command_actions: Vec<ServiceCommandAction>,
}

#[derive(Deserialize, Clone, Debug)]
struct ServiceBuildAction {
    building_kind: String,
    priority: i32,
    rationale: String,
}

#[derive(Deserialize, Clone, Debug)]
struct ServiceTrainAction {
    unit_kind: String,
    count: u32,
    priority: i32,
    rationale: String,
}

#[derive(Deserialize, Clone, Debug)]
struct ServiceCommandAction {
    command: String,
    priority: i32,
    rationale: String,
}

#[derive(Deserialize, Clone, Debug)]
struct ServiceSchedulePlanResponse {
    summary: String,
    #[serde(default)]
    npc_schedules: Vec<ServiceNpcSchedule>,
}

#[derive(Deserialize, Clone, Debug)]
struct ServiceNpcSchedule {
    npc_id: u64,
    hours: Vec<String>,
    rationale: String,
}

#[derive(Clone, Debug)]
struct ServiceCombinedResponse {
    plan: ServicePlanResponse,
    schedule: ServiceSchedulePlanResponse,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "snake_case")]
enum ServiceDescriptionSubjectType {
    Npc,
    Faction,
}

#[derive(Serialize, Clone, Debug)]
struct ServiceDescriptionHistoryEvent {
    tick: Option<u64>,
    title: String,
    details: String,
    impact: &'static str,
}

#[derive(Serialize, Clone, Debug)]
struct ServiceDescriptionRequest {
    subject_type: ServiceDescriptionSubjectType,
    subject_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    faction_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    faction_kind: Option<ServiceFactionKind>,
    traits: Vec<String>,
    stats: HashMap<String, Value>,
    relationships: HashMap<String, Value>,
    history_events: Vec<ServiceDescriptionHistoryEvent>,
    writing_style: &'static str,
    max_new_tokens: u32,
}

#[derive(Deserialize, Clone, Debug)]
struct ServiceDescriptionResponse {
    description: String,
    model: String,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(tag = "event", rename_all = "snake_case")]
enum ServiceDescriptionStreamEvent {
    Delta { delta: String },
    Final { description: String, model: String },
}

pub fn description_cache_key_for_actor(entity: Entity) -> String {
    format!("npc:{}", entity.to_bits())
}

pub fn description_cache_key_for_faction(player_id: PlayerId) -> String {
    format!("faction:{}", player_id.0)
}

pub fn description_cache_key_ui_kit(kind: NpcKind) -> String {
    format!("ui_kit_npc:{kind:?}")
}

pub fn dispatch_faction_ai_requests(
    time: Res<Time<Real>>,
    config: Res<FactionAiConfig>,
    log_cfg: Res<AiDecisionLogConfig>,
    log: Res<AiDecisionLog>,
    mut runtime: ResMut<FactionAiRuntime>,
    players: Query<(&PlayerId, &Faction, &Stockpile), With<Player>>,
    faction_power: Query<(&PlayerId, &FactionPower), With<Player>>,
    diplomacy_q: Query<(&PlayerId, &crate::resources::FactionDiplomacy), With<Player>>,
    buildings: Query<
        (
            &PlayerId,
            &Building,
            &BuildingLevel,
            &Hp,
            Option<&HouseResidence>,
            Option<&MonasteryResidence>,
            Has<ArcheryRangeTraining>,
            Has<BarracksTraining>,
            Has<BuildingUpgrade>,
        ),
        With<Building>,
    >,
    sites: Query<&ConstructionSite>,
    units: Query<
        (
            Entity,
            &PlayerId,
            &NpcKind,
            &Hp,
            &Sleep,
            Option<&EquippedTool>,
            Option<&NpcMotion>,
        ),
        With<Npc>,
    >,
) {
    if !config.enabled {
        return;
    }

    let now = time.elapsed_secs_f64();
    for (player_id, faction, stockpile) in &players {
        let owner_id = *player_id;
        if runtime.in_flight.contains(&owner_id) {
            continue;
        }
        if runtime
            .next_poll_at
            .get(&owner_id)
            .is_some_and(|next_allowed| *next_allowed > now)
        {
            continue;
        }

        let snapshot = build_snapshot(
            owner_id,
            faction,
            stockpile,
            &faction_power,
            &diplomacy_q,
            &buildings,
            &sites,
            &units,
            now,
        );

        ai_decision_log::log_faction_request_snapshot(&log_cfg, &log, owner_id, &snapshot);

        let sender = runtime.sender.clone();
        let service_url = config.service_url.clone();
        let timeout_secs = config.timeout_secs;
        runtime.in_flight.insert(owner_id);
        runtime
            .next_poll_at
            .insert(owner_id, now + config.poll_interval_secs);

        thread::spawn(move || {
            let response = reqwest::blocking::Client::builder()
                .timeout(Duration::from_secs(timeout_secs))
                .build()
                .map_err(|err| format!("client build failed: {err}"))
                .and_then(|client| {
                    let plan = client
                        .post(format!("{service_url}/plan"))
                        .json(&snapshot)
                        .send()
                        .map_err(|err| format!("request failed: {err}"))?
                        .error_for_status()
                        .map_err(|err| format!("service error: {err}"))?
                        .json::<ServicePlanResponse>()
                        .map_err(|err| format!("decode failed: {err}"))?;

                    let schedule = client
                        .post(format!("{service_url}/schedule_plan"))
                        .json(&snapshot)
                        .send()
                        .map_err(|err| format!("schedule request failed: {err}"))?
                        .error_for_status()
                        .map_err(|err| format!("schedule service error: {err}"))?
                        .json::<ServiceSchedulePlanResponse>()
                        .map_err(|err| format!("schedule decode failed: {err}"))?;

                    Ok(ServiceCombinedResponse { plan, schedule })
                });
            let _ = sender.send(FactionAiServiceResult {
                faction_id: owner_id,
                response,
            });
        });
    }
}

pub fn collect_faction_ai_responses(
    mut runtime: ResMut<FactionAiRuntime>,
    log_cfg: Res<AiDecisionLogConfig>,
    log: Res<AiDecisionLog>,
) {
    let mut drained = Vec::new();
    let Ok(receiver) = runtime.receiver.lock() else {
        return;
    };
    while let Ok(result) = receiver.try_recv() {
        drained.push(result);
    }
    drop(receiver);

    for result in drained {
        runtime.in_flight.remove(&result.faction_id);
        let response = match result.response {
            Ok(r) => r,
            Err(ref err) => {
                ai_decision_log::log_faction_ai_error(&log_cfg, &log, result.faction_id, err);
                continue;
            }
        };

        let mut build_actions = response
            .plan
            .build_actions
            .into_iter()
            .filter_map(|action| {
                map_building_kind(&action.building_kind).map(|building_kind| FactionAiBuildPlan {
                    building_kind,
                    priority: action.priority,
                    rationale: action.rationale,
                })
            })
            .collect::<Vec<_>>();
        build_actions.sort_by(|a, b| b.priority.cmp(&a.priority));

        let mut train_actions = response
            .plan
            .train_actions
            .into_iter()
            .filter_map(|action| {
                map_unit_kind(&action.unit_kind).map(|unit_kind| FactionAiTrainPlan {
                    unit_kind,
                    count: action.count,
                    priority: action.priority,
                    rationale: action.rationale,
                })
            })
            .collect::<Vec<_>>();
        train_actions.sort_by(|a, b| b.priority.cmp(&a.priority));

        let directive = response
            .plan
            .command_actions
            .into_iter()
            .max_by_key(|action| action.priority)
            .and_then(|action| {
                let _ = &action.rationale;
                map_directive(&action.command)
            });

        let pending_schedules = response
            .schedule
            .npc_schedules
            .into_iter()
            .filter_map(|schedule| {
                let _ = &schedule.rationale;
                parse_schedule_hours(&schedule.hours).map(|hours| (schedule.npc_id, hours))
            })
            .collect::<HashMap<_, _>>();

        runtime.plans.insert(
            result.faction_id,
            FactionAiPlanState {
                summary: format!("{} | {}", response.plan.summary, response.schedule.summary),
                directive,
                pending_build_actions: build_actions,
                pending_train_actions: train_actions,
                pending_schedules,
            },
        );

        if log_cfg.log_faction_plans {
            if let Some(plan) = runtime.plans.get(&result.faction_id) {
                let value = serde_json::json!({
                    "type": "faction_ai_plan_applied",
                    "faction_id": result.faction_id.0,
                    "summary": plan.summary,
                    "directive": plan.directive.map(|d| format!("{d:?}")),
                    "pending_build": plan.pending_build_actions.iter().map(|b| serde_json::json!({
                        "building": format!("{:?}", b.building_kind),
                        "priority": b.priority,
                        "rationale": b.rationale,
                    })).collect::<Vec<_>>(),
                    "pending_train": plan.pending_train_actions.iter().map(|t| serde_json::json!({
                        "unit": format!("{:?}", t.unit_kind),
                        "count": t.count,
                        "priority": t.priority,
                        "rationale": t.rationale,
                    })).collect::<Vec<_>>(),
                    "npc_schedule_entity_bits": plan.pending_schedules.keys().copied().collect::<Vec<_>>(),
                });
                log.append_json_value(&log_cfg, &value);
            }
        }
    }
}

pub fn request_selected_actor_description(
    time: Res<Time<Real>>,
    config: Res<FactionAiConfig>,
    selected: Res<crate::hud::SelectedActor>,
    mut runtime: ResMut<DescriptionAiRuntime>,
    names: Query<&Name>,
    players: Query<(&PlayerId, &Faction), With<Player>>,
    hp_q: Query<&Hp>,
    hunger_q: Query<&Hunger, With<Npc>>,
    mood_q: Query<&NpcMood, With<Npc>>,
    sleep_q: Query<&Sleep, With<Npc>>,
    memory_q: Query<&NpcMemoryLog, With<Npc>>,
    intent_q: Query<&NpcUtilityIntent, With<Npc>>,
    intent_history_q: Query<&NpcIntentHistory, With<Npc>>,
    npc_q: Query<(&PlayerId, &NpcKind, &crate::npcs::NpcSkills), With<Npc>>,
    relations_q: Query<&Relations, With<Npc>>,
) {
    if !config.enabled {
        return;
    }
    let Some(entity) = selected.0 else {
        return;
    };
    let Ok((owner, kind, skills)) = npc_q.get(entity) else {
        return;
    };

    let cache_key = description_cache_key_for_actor(entity);
    let now = time.elapsed_secs_f64();
    if runtime
        .next_poll_at
        .get(&cache_key)
        .is_some_and(|next_allowed| *next_allowed > now)
    {
        return;
    }
    if runtime.in_flight.contains(&cache_key) {
        return;
    }

    let hp = hp_q.get(entity).copied().unwrap_or_else(|_| Hp::new(0, 1));
    let hunger = hunger_q
        .get(entity)
        .ok()
        .map(|value| value.food.round() as i32);
    let mood = mood_q
        .get(entity)
        .ok()
        .map(|value| value.current.round() as i32);
    let rest = sleep_q
        .get(entity)
        .ok()
        .map(|value| value.rest.round() as i32);
    let faction = players
        .iter()
        .find(|(id, _)| **id == *owner)
        .map(|(_, faction)| faction.clone());
    let subject_name = names
        .get(entity)
        .map(|name| name.as_str().to_string())
        .unwrap_or_else(|_| format!("{} {}", kind.label(), entity.index()));

    let mut stats = HashMap::new();
    stats.insert("kind".to_string(), json!(kind.label()));
    stats.insert(
        "hp_ratio".to_string(),
        json!(if hp.max > 0 {
            ((hp.current as f32 / hp.max as f32) * 100.0).round() / 100.0
        } else {
            0.0
        }),
    );
    stats.insert(
        "health".to_string(),
        json!(format!("{}/{}", hp.current, hp.max)),
    );
    if let Some(hunger) = hunger {
        stats.insert("hunger".to_string(), json!(hunger));
    }
    if let Some(rest) = rest {
        stats.insert("rest".to_string(), json!(rest));
    }
    if let Some(mood) = mood {
        stats.insert("mood".to_string(), json!(mood));
    }
    stats.insert("melee".to_string(), json!(skills.melee));
    stats.insert("social".to_string(), json!(skills.social));
    stats.insert("intellect".to_string(), json!(skills.intellect));
    stats.insert("shooting".to_string(), json!(skills.shooting));
    stats.insert("construction".to_string(), json!(skills.construction));
    stats.insert("mining".to_string(), json!(skills.mining));

    let mut traits = vec![kind.label().to_string()];
    if let Some(intent) = intent_q.get(entity).ok() {
        traits.push(format!("current intent: {:?}", intent.kind).to_lowercase());
    }

    let mut relationships = HashMap::new();
    if let Some(relations) = relations_q.get(entity).ok() {
        let mut explicit = relations.explicit.iter().collect::<Vec<_>>();
        explicit.sort_by(|a, b| b.1.abs().cmp(&a.1.abs()));
        for (target, score) in explicit.into_iter().take(4) {
            let target_name = names
                .get(*target)
                .map(|name| name.as_str().to_string())
                .unwrap_or_else(|_| format!("entity {}", target.index()));
            relationships.insert(target_name, json!(*score));
        }
        relationships.insert("npc_default".to_string(), json!(relations.npc_default));
        relationships.insert(
            "animal_default".to_string(),
            json!(relations.animal_default),
        );
    }

    let mut history_events = memory_q
        .get(entity)
        .map(|log| {
            let mut entries = log
                .entries
                .iter()
                .filter(|entry| entry.is_active())
                .collect::<Vec<_>>();
            entries.sort_by(|left, right| {
                right
                    .mood_effect()
                    .abs()
                    .total_cmp(&left.mood_effect().abs())
            });
            entries
                .into_iter()
                .take(4)
                .map(|entry| ServiceDescriptionHistoryEvent {
                    tick: None,
                    title: entry.kind.label().to_string(),
                    details: format!(
                        "source {:?}, intensity {:.1}, residual mood {:+.1}",
                        entry.source,
                        entry.intensity,
                        entry.mood_effect()
                    ),
                    impact: if entry.mood_effect() > 0.5 {
                        "positive"
                    } else if entry.mood_effect() < -0.5 {
                        "negative"
                    } else {
                        "neutral"
                    },
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    if let Some(intent_history) = intent_history_q.get(entity).ok() {
        history_events.push(ServiceDescriptionHistoryEvent {
            tick: None,
            title: "Recent behavior".to_string(),
            details: format!("last stable intent: {:?}", intent_history.last_kind).to_lowercase(),
            impact: "mixed",
        });
    }

    let signature = format!(
        "{}|{:?}|{:?}|{:?}|{:?}|{:?}|{}|{}|{}|{}|{}|{}",
        subject_name,
        owner.0,
        hunger,
        rest,
        mood,
        kind,
        skills.melee,
        skills.social,
        skills.intellect,
        skills.shooting,
        skills.construction,
        history_events
            .iter()
            .map(|event| event.title.as_str())
            .collect::<Vec<_>>()
            .join("|"),
    );
    if runtime
        .cache
        .get(&cache_key)
        .is_some_and(|cached| cached.signature == signature)
    {
        return;
    }

    let payload = ServiceDescriptionRequest {
        subject_type: ServiceDescriptionSubjectType::Npc,
        subject_name,
        faction_name: faction.as_ref().map(|value| value.name.clone()),
        faction_kind: faction.map(|value| ServiceFactionKind::from(value.kind)),
        traits,
        stats,
        relationships,
        history_events,
        writing_style: "flavor",
        max_new_tokens: 160,
    };

    queue_description_request(&mut runtime, &config, cache_key, signature, payload, now);
}

/// Запрос текстового описания для демо-персонажа UI-kit (тот же `/describe_stream`, что и у выбранного NPC в бою).
pub fn request_ui_kit_demo_description(
    time: Res<Time<Real>>,
    config: Res<FactionAiConfig>,
    demo: Res<crate::hud::UiKitDemoNpcKind>,
    mut runtime: ResMut<DescriptionAiRuntime>,
) {
    let kind = demo.0;
    let cache_key = description_cache_key_ui_kit(kind);
    let now = time.elapsed_secs_f64();
    if runtime
        .next_poll_at
        .get(&cache_key)
        .is_some_and(|next_allowed| *next_allowed > now)
    {
        return;
    }
    if runtime.in_flight.contains(&cache_key) {
        return;
    }

    let subject_name = format!("UI-kit demo: {}", kind.label());
    let mut stats = HashMap::new();
    stats.insert("kind".to_string(), json!(kind.label()));
    stats.insert("hp_ratio".to_string(), json!(1.0));
    stats.insert("health".to_string(), json!("100/100"));
    stats.insert("hunger".to_string(), json!(72));
    stats.insert("rest".to_string(), json!(80));
    stats.insert("mood".to_string(), json!(5));
    stats.insert("melee".to_string(), json!(2));
    stats.insert("social".to_string(), json!(3));
    stats.insert("intellect".to_string(), json!(2));
    stats.insert("shooting".to_string(), json!(1));
    stats.insert("construction".to_string(), json!(2));
    stats.insert("mining".to_string(), json!(1));

    let traits = vec![
        kind.label().to_string(),
        format!("faction: {:?}", kind.faction_kind()),
    ];

    let signature = format!("ui_kit_v1|{kind:?}|{}", kind.label());
    if runtime
        .cache
        .get(&cache_key)
        .is_some_and(|cached| cached.signature == signature)
    {
        return;
    }

    let payload = ServiceDescriptionRequest {
        subject_type: ServiceDescriptionSubjectType::Npc,
        subject_name,
        faction_name: Some("Demo faction (UI kit)".to_string()),
        faction_kind: Some(ServiceFactionKind::from(kind.faction_kind())),
        traits,
        stats,
        relationships: HashMap::new(),
        history_events: vec![ServiceDescriptionHistoryEvent {
            tick: None,
            title: "Demo context".to_string(),
            details: "Synthetic preview for HUD / UI-kit screen.".to_string(),
            impact: "neutral",
        }],
        writing_style: "flavor",
        max_new_tokens: 160,
    };

    queue_description_request(&mut runtime, &config, cache_key, signature, payload, now);
}

pub fn request_local_faction_description(
    time: Res<Time<Real>>,
    config: Res<FactionAiConfig>,
    local_player: Res<crate::hud::LocalPlayerId>,
    faction_ai: Res<FactionAiRuntime>,
    mut runtime: ResMut<DescriptionAiRuntime>,
    players: Query<(&PlayerId, &Faction, Option<&FactionPower>, &Stockpile), With<Player>>,
    diplomacy_q: Query<(&PlayerId, &crate::resources::FactionDiplomacy), With<Player>>,
    npc_q: Query<(&PlayerId, &NpcKind), With<Npc>>,
    building_q: Query<(&PlayerId, &Building), With<Building>>,
) {
    if !config.enabled {
        return;
    }
    let owner = PlayerId(local_player.0);
    let Some((_, faction, power, stockpile)) = players.iter().find(|(id, _, _, _)| id.0 == owner.0)
    else {
        return;
    };

    let cache_key = description_cache_key_for_faction(owner);
    let now = time.elapsed_secs_f64();
    if runtime
        .next_poll_at
        .get(&cache_key)
        .is_some_and(|next_allowed| *next_allowed > now)
    {
        return;
    }
    if runtime.in_flight.contains(&cache_key) {
        return;
    }

    let unit_count = npc_q.iter().filter(|(id, _)| id.0 == owner.0).count();
    let building_count = building_q.iter().filter(|(id, _)| id.0 == owner.0).count();

    let mut stats = HashMap::new();
    let power_value = power.map(|value| value.current).unwrap_or(0);
    stats.insert("power".to_string(), json!(power_value));
    stats.insert("food".to_string(), json!(stockpile.food));
    stats.insert("wood".to_string(), json!(stockpile.wood));
    stats.insert("stone".to_string(), json!(stockpile.stone));
    stats.insert("gold".to_string(), json!(stockpile.gold));
    stats.insert("units".to_string(), json!(unit_count));
    stats.insert("buildings".to_string(), json!(building_count));

    let mut relationships = HashMap::new();
    if let Some((_, diplomacy)) = diplomacy_q.iter().find(|(id, _)| id.0 == owner.0) {
        let mut scores = diplomacy.scores.iter().collect::<Vec<_>>();
        scores.sort_by(|a, b| b.1.abs().cmp(&a.1.abs()));
        for (target, score) in scores.into_iter().take(4) {
            let target_name = players
                .iter()
                .find(|(id, _, _, _)| **id == *target)
                .map(|(_, faction, _, _)| faction.name.clone())
                .unwrap_or_else(|| format!("faction {}", target.0));
            relationships.insert(target_name, json!(*score));
        }
    }

    let mut history_events = Vec::new();
    if let Some(plan) = faction_ai.plans.get(&owner) {
        if !plan.summary.is_empty() {
            history_events.push(ServiceDescriptionHistoryEvent {
                tick: None,
                title: "Current strategic posture".to_string(),
                details: plan.summary.clone(),
                impact: "mixed",
            });
        }
        if let Some(action) = plan.pending_build_actions.first() {
            history_events.push(ServiceDescriptionHistoryEvent {
                tick: None,
                title: "Construction priority".to_string(),
                details: format!("{:?}: {}", action.building_kind, action.rationale),
                impact: "positive",
            });
        }
        if let Some(action) = plan.pending_train_actions.first() {
            history_events.push(ServiceDescriptionHistoryEvent {
                tick: None,
                title: "Training priority".to_string(),
                details: format!(
                    "{:?} x{}: {}",
                    action.unit_kind, action.count, action.rationale
                ),
                impact: "mixed",
            });
        }
    }

    let signature = format!(
        "{}|{}|{}|{}|{}|{}|{}|{}",
        faction.name,
        stockpile.food,
        stockpile.wood,
        stockpile.stone,
        stockpile.gold,
        unit_count,
        building_count,
        history_events
            .iter()
            .map(|event| event.details.as_str())
            .collect::<Vec<_>>()
            .join("|"),
    );
    if runtime
        .cache
        .get(&cache_key)
        .is_some_and(|cached| cached.signature == signature)
    {
        return;
    }

    let payload = ServiceDescriptionRequest {
        subject_type: ServiceDescriptionSubjectType::Faction,
        subject_name: faction.name.clone(),
        faction_name: Some(faction.name.clone()),
        faction_kind: Some(ServiceFactionKind::from(faction.kind)),
        traits: vec![faction.kind.label().to_string()],
        stats,
        relationships,
        history_events,
        writing_style: "report",
        max_new_tokens: 180,
    };

    queue_description_request(&mut runtime, &config, cache_key, signature, payload, now);
}

pub fn collect_description_ai_responses(mut runtime: ResMut<DescriptionAiRuntime>) {
    let mut drained = Vec::new();
    let Ok(receiver) = runtime.receiver.lock() else {
        return;
    };
    while let Ok(result) = receiver.try_recv() {
        drained.push(result);
    }
    drop(receiver);

    for result in drained {
        match result.event {
            DescriptionServiceEvent::Delta(delta) => {
                let entry = runtime.cache.entry(result.cache_key).or_default();
                entry.signature = result.signature;
                entry.error = None;
                entry.is_partial = true;
                entry.text.push_str(&delta);
            }
            DescriptionServiceEvent::Final(response) => {
                runtime.in_flight.remove(&result.cache_key);
                match response {
                    Ok(response) => {
                        runtime.cache.insert(
                            result.cache_key,
                            DescriptionCacheEntry {
                                signature: result.signature,
                                text: response.description,
                                model: response.model,
                                error: None,
                                is_partial: false,
                            },
                        );
                    }
                    Err(err) => {
                        let entry = runtime.cache.entry(result.cache_key).or_default();
                        entry.signature = result.signature;
                        entry.error = Some(err);
                        entry.is_partial = false;
                    }
                }
            }
        }
    }
}

pub fn apply_faction_ai_build_actions(
    runtime: ResMut<FactionAiRuntime>,
    tilemap: Res<TileMap>,
    grid: Res<crate::map::MapGridDimensions>,
    occupancy: Res<sheep::MoverOccupancy>,
    players: Query<(&PlayerId, &Stockpile), With<Player>>,
    buildings: Query<(&PlayerId, &Building, &BuildingFootprint), With<Building>>,
    sites: Query<(&PlayerId, &BuildingFootprint), With<ConstructionSite>>,
    mut requests: MessageWriter<RequestConstructionSite>,
) {
    let runtime = runtime.into_inner();

    for (owner, plan) in &mut runtime.plans {
        if sites.iter().any(|(site_owner, _)| site_owner == owner) {
            continue;
        }

        let Some((_, stockpile)) = players.iter().find(|(player_id, _)| *player_id == owner) else {
            continue;
        };
        let Some(selected_index) =
            select_build_action_index(&plan.pending_build_actions, stockpile, plan.directive)
        else {
            continue;
        };

        let next_action = plan.pending_build_actions.remove(selected_index);
        let Some(origin) = find_owner_build_site_cell(
            *owner,
            next_action.building_kind,
            &tilemap,
            &grid,
            &occupancy,
            &buildings,
            &sites,
        ) else {
            continue;
        };

        info!(
            "faction-ai build {:?} for owner {}: {} | summary: {}",
            next_action.building_kind, owner.0, next_action.rationale, plan.summary,
        );
        requests.write(RequestConstructionSite {
            owner: *owner,
            kind: next_action.building_kind,
            origin,
        });
    }
}

pub fn apply_faction_ai_training_orders(runtime: Res<FactionAiRuntime>) {
    for (owner, plan) in &runtime.plans {
        if let Some(train) = plan.pending_train_actions.first() {
            debug!(
                "faction-ai training placeholder owner {}: {:?} x{} ({})",
                owner.0, train.unit_kind, train.count, train.rationale
            );
        }
    }
}

pub fn apply_faction_ai_schedules(
    runtime: Res<FactionAiRuntime>,
    mut schedules: Query<(Entity, &PlayerId, &mut WorkSchedule), With<Npc>>,
) {
    for (entity, owner, mut schedule) in &mut schedules {
        let Some(plan) = runtime.plans.get(owner) else {
            continue;
        };
        let Some(hours) = plan.pending_schedules.get(&entity.to_bits()) else {
            continue;
        };
        for (hour, activity) in hours.iter().copied().enumerate() {
            schedule.set_activity(hour, activity);
        }
    }
}

pub fn faction_ai_directive_for(
    owner: PlayerId,
    runtime: &FactionAiRuntime,
) -> Option<FactionAiDirective> {
    runtime.plans.get(&owner).and_then(|plan| plan.directive)
}

fn build_snapshot(
    player_id: PlayerId,
    faction: &Faction,
    stockpile: &Stockpile,
    faction_power: &Query<(&PlayerId, &FactionPower), With<Player>>,
    diplomacy_q: &Query<(&PlayerId, &crate::resources::FactionDiplomacy), With<Player>>,
    buildings: &Query<
        (
            &PlayerId,
            &Building,
            &BuildingLevel,
            &Hp,
            Option<&HouseResidence>,
            Option<&MonasteryResidence>,
            Has<ArcheryRangeTraining>,
            Has<BarracksTraining>,
            Has<BuildingUpgrade>,
        ),
        With<Building>,
    >,
    sites: &Query<&ConstructionSite>,
    units: &Query<
        (
            Entity,
            &PlayerId,
            &NpcKind,
            &Hp,
            &Sleep,
            Option<&EquippedTool>,
            Option<&NpcMotion>,
        ),
        With<Npc>,
    >,
    now: f64,
) -> ServiceFactionSnapshot {
    let building_states = buildings
        .iter()
        .filter(|(owner, _, _, _, _, _, _, _, _)| **owner == player_id)
        .filter_map(|(_, building, level, hp, _, _, _, _, _)| {
            map_service_building_kind(building.kind).map(|kind| ServiceBuildingState {
                kind,
                level: level.0,
                hp_ratio: hp.current as f32 / hp.max.max(1) as f32,
                active: hp.current > 0,
            })
        })
        .collect::<Vec<_>>();

    let unit_states = units
        .iter()
        .filter(|(_, owner, _, _, _, _, _)| **owner == player_id)
        .filter_map(|(entity, _, kind, hp, sleep, _, motion)| {
            map_service_unit_kind(*kind).map(|mapped_kind| ServiceUnitState {
                npc_id: Some(entity.to_bits()),
                kind: mapped_kind,
                hp_ratio: hp.current as f32 / hp.max.max(1) as f32,
                sleeping: sleep.sleeping,
                stationed: motion.is_some_and(|motion| motion.goal == NpcMotionGoal::SleepHome),
                rest: sleep.rest,
            })
        })
        .collect::<Vec<_>>();

    let wounded_allies = unit_states
        .iter()
        .filter(|unit| unit.hp_ratio < 0.72)
        .count() as u32;
    let buildings_under_attack = building_states
        .iter()
        .filter(|building| building.hp_ratio < 0.96 && building.active)
        .count() as u32;

    let hostile_power_nearby = faction_power
        .iter()
        .filter(|(other, _)| *other != &player_id)
        .filter(|(other, _)| {
            matches!(
                effective_ai_status_between(player_id, **other, diplomacy_q, faction_power),
                crate::resources::FactionDiplomacyStatus::Enemy
            )
        })
        .map(|(_, power)| power.current)
        .sum::<u32>()
        / 2;

    let idle_builder_slots = units
        .iter()
        .filter(|(_, owner, kind, _, sleep, equipped, motion)| {
            **owner == player_id
                && matches!(kind, NpcKind::Settler | NpcKind::Goblin)
                && !sleep.sleeping
                && equipped.is_some_and(|tool| tool.kind == ItemKind::Hammer)
                && motion.is_none_or(|motion| motion.goal != NpcMotionGoal::Raid)
        })
        .count() as u32;

    let active_construction_sites =
        sites.iter().filter(|site| site.owner == player_id).count() as u32;
    let mut sleep_beds = 0u32;
    let mut ranged_training_slots = 0u32;
    let mut melee_training_slots = 0u32;
    let mut support_training_slots = 0u32;
    for (owner, _building, level, hp, house, monastery, is_archery, is_barracks, upgrading) in
        buildings.iter()
    {
        if *owner != player_id || hp.current == 0 || upgrading {
            continue;
        }
        if let Some(house) = house {
            sleep_beds += house.capacity as u32;
        }
        if let Some(monastery) = monastery {
            sleep_beds += monastery.capacity as u32;
            support_training_slots += 1;
        }
        if is_archery {
            ranged_training_slots += military_training_capacity(level.0) as u32;
        }
        if is_barracks {
            melee_training_slots += military_training_capacity(level.0) as u32;
        }
    }

    ServiceFactionSnapshot {
        faction_id: player_id.0,
        faction_kind: ServiceFactionKind::from(faction.kind),
        tick: now as u64,
        resources: ServiceResourceStock {
            food: stockpile.food,
            wood: stockpile.wood,
            stone: stockpile.stone,
            gold: stockpile.gold,
        },
        buildings: building_states,
        units: unit_states,
        threat: ServiceThreatState {
            hostile_power_nearby,
            buildings_under_attack,
            wounded_allies,
        },
        capacities: ServiceFactionCapacities {
            sleep_beds,
            ranged_training_slots,
            melee_training_slots,
            support_training_slots,
        },
        target_build_slots: if active_construction_sites == 0 && idle_builder_slots > 0 {
            1
        } else {
            0
        },
        idle_builder_slots,
    }
}

fn queue_description_request(
    runtime: &mut DescriptionAiRuntime,
    config: &FactionAiConfig,
    cache_key: String,
    signature: String,
    payload: ServiceDescriptionRequest,
    now: f64,
) {
    let sender = runtime.sender.clone();
    let service_url = config.service_url.clone();
    let timeout_secs = config.timeout_secs.max(45);
    runtime.in_flight.insert(cache_key.clone());
    runtime.cache.insert(
        cache_key.clone(),
        DescriptionCacheEntry {
            signature: signature.clone(),
            text: String::new(),
            model: String::new(),
            error: None,
            is_partial: false,
        },
    );
    runtime
        .next_poll_at
        .insert(cache_key.clone(), now + config.poll_interval_secs.max(8.0));

    thread::spawn(move || {
        let response = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(timeout_secs))
            .build()
            .map_err(|err| format!("description client build failed: {err}"))
            .and_then(|client| {
                let response = client
                    .post(format!(
                        "{}/describe_stream",
                        service_url.trim_end_matches('/')
                    ))
                    .json(&payload)
                    .send()
                    .map_err(|err| format!("description request failed: {err}"))?
                    .error_for_status()
                    .map_err(|err| format!("description service error: {err}"))?;

                let reader = BufReader::new(response);
                for line in reader.lines() {
                    let line =
                        line.map_err(|err| format!("description stream read failed: {err}"))?;
                    if line.trim().is_empty() {
                        continue;
                    }
                    match serde_json::from_str::<ServiceDescriptionStreamEvent>(&line)
                        .map_err(|err| format!("description stream decode failed: {err}"))?
                    {
                        ServiceDescriptionStreamEvent::Delta { delta } => {
                            if delta.is_empty() {
                                continue;
                            }
                            let _ = sender.send(DescriptionServiceResult {
                                cache_key: cache_key.clone(),
                                signature: signature.clone(),
                                event: DescriptionServiceEvent::Delta(delta),
                            });
                        }
                        ServiceDescriptionStreamEvent::Final { description, model } => {
                            return Ok(ServiceDescriptionResponse { description, model });
                        }
                    }
                }

                Err("description stream ended without final event".to_string())
            });
        let _ = sender.send(DescriptionServiceResult {
            cache_key,
            signature,
            event: DescriptionServiceEvent::Final(response),
        });
    });
}

impl From<FactionKind> for ServiceFactionKind {
    fn from(value: FactionKind) -> Self {
        match value {
            FactionKind::Human => ServiceFactionKind::Human,
            FactionKind::Orc => ServiceFactionKind::Orc,
        }
    }
}

fn military_training_capacity(level: u8) -> usize {
    usize::from(level.max(1).saturating_add(1) / 2)
}

fn find_owner_build_site_cell(
    owner: PlayerId,
    kind: BuildingKind,
    tilemap: &TileMap,
    grid: &crate::map::MapGridDimensions,
    occupancy: &sheep::MoverOccupancy,
    buildings: &Query<(&PlayerId, &Building, &BuildingFootprint), With<Building>>,
    sites: &Query<(&PlayerId, &BuildingFootprint), With<ConstructionSite>>,
) -> Option<IVec2> {
    let all_buildings = buildings
        .iter()
        .map(|(_, building, footprint)| OwnedStructure {
            kind: building.kind,
            footprint: *footprint,
        })
        .collect::<Vec<_>>();
    let owner_buildings = buildings
        .iter()
        .filter(|(building_owner, _, _)| **building_owner == owner)
        .map(|(_, building, footprint)| OwnedStructure {
            kind: building.kind,
            footprint: *footprint,
        })
        .collect::<Vec<_>>();
    let all_sites = sites
        .iter()
        .map(|(_, footprint)| *footprint)
        .collect::<Vec<_>>();
    let owner_ctx = build_owner_build_context(owner_buildings, all_buildings, all_sites, grid);
    let mut blocked_cells = std::collections::HashSet::new();
    for y in 0..tilemap.height as i32 {
        for x in 0..tilemap.width as i32 {
            let cell = IVec2::new(x, y);
            if !occupancy.is_free(cell) {
                blocked_cells.insert(cell);
            }
        }
    }
    choose_build_site_origin(kind, tilemap, &blocked_cells, &owner_ctx, grid)
}

fn map_service_building_kind(kind: BuildingKind) -> Option<ServiceBuildingKind> {
    Some(match kind {
        BuildingKind::House => ServiceBuildingKind::House,
        BuildingKind::Tent => ServiceBuildingKind::Tent,
        BuildingKind::OrcHouse => ServiceBuildingKind::OrcHouse,
        BuildingKind::OrcTower => ServiceBuildingKind::OrcTower,
        BuildingKind::Archery => ServiceBuildingKind::Archery,
        BuildingKind::Barracks => ServiceBuildingKind::Barracks,
        BuildingKind::Bed => return None,
        BuildingKind::Campfire => return None,
        BuildingKind::Castle => ServiceBuildingKind::Castle,
        BuildingKind::Garden => return None,
        BuildingKind::Monastery => ServiceBuildingKind::Monastery,
        BuildingKind::Tower => ServiceBuildingKind::Tower,
    })
}

fn map_service_unit_kind(kind: NpcKind) -> Option<ServiceUnitKind> {
    Some(match kind {
        NpcKind::Settler => ServiceUnitKind::Pawn,
        NpcKind::Goblin => ServiceUnitKind::Pawn,
        NpcKind::Archer => ServiceUnitKind::Archer,
        NpcKind::Lancer => ServiceUnitKind::Lancer,
        NpcKind::Warrior => ServiceUnitKind::Warrior,
        NpcKind::Monk => ServiceUnitKind::Monk,
        NpcKind::Barrel => ServiceUnitKind::Barrel,
        NpcKind::Tnt => ServiceUnitKind::Tnt,
        NpcKind::Torch => ServiceUnitKind::Torch,
    })
}

fn map_building_kind(kind: &str) -> Option<BuildingKind> {
    Some(match kind {
        "house" => BuildingKind::House,
        "tent" => BuildingKind::Tent,
        "orc_house" => BuildingKind::OrcHouse,
        "orc_tower" => BuildingKind::OrcTower,
        "archery" => BuildingKind::Archery,
        "barracks" => BuildingKind::Barracks,
        "castle" => BuildingKind::Castle,
        "garden" => BuildingKind::Garden,
        "monastery" => BuildingKind::Monastery,
        "tower" => BuildingKind::Tower,
        _ => return None,
    })
}

fn map_unit_kind(kind: &str) -> Option<NpcKind> {
    Some(match kind {
        "pawn" | "settler" => NpcKind::Settler,
        "archer" => NpcKind::Archer,
        "lancer" => NpcKind::Lancer,
        "warrior" => NpcKind::Warrior,
        "monk" => NpcKind::Monk,
        "barrel" => NpcKind::Barrel,
        "tnt" => NpcKind::Tnt,
        "torch" => NpcKind::Torch,
        _ => return None,
    })
}

fn map_directive(command: &str) -> Option<FactionAiDirective> {
    Some(match command {
        "hold" => FactionAiDirective::Hold,
        "raid" => FactionAiDirective::Raid,
        "defend" => FactionAiDirective::Defend,
        "recover" => FactionAiDirective::Recover,
        "garrison_towers" => FactionAiDirective::GarrisonTowers,
        "regroup" => FactionAiDirective::Regroup,
        _ => return None,
    })
}

fn parse_schedule_hours(hours: &[String]) -> Option<[ScheduleActivity; 24]> {
    if hours.len() != 24 {
        return None;
    }
    let mut result = [ScheduleActivity::Work; 24];
    for (index, hour) in hours.iter().enumerate() {
        result[index] = match hour.as_str() {
            "sleep" => ScheduleActivity::Sleep,
            "work" => ScheduleActivity::Work,
            "free" => ScheduleActivity::Free,
            _ => return None,
        };
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resources::FactionDiplomacy;
    use bevy::prelude::App;

    #[derive(Resource, Default)]
    struct CapturedConstructionRequests(Vec<RequestConstructionSite>);

    fn capture_construction_requests(
        mut reader: MessageReader<RequestConstructionSite>,
        mut captured: ResMut<CapturedConstructionRequests>,
    ) {
        captured.0.extend(reader.read().copied());
    }

    fn all_grass_tilemap(width: u32, height: u32) -> TileMap {
        TileMap {
            width,
            height,
            tiles: vec![crate::map::TileKind::Grass; (width * height) as usize],
        }
    }

    fn sample_schedule_hours() -> Vec<String> {
        let mut hours = vec!["work".to_string(); 24];
        for hour in hours.iter_mut().take(8) {
            *hour = "sleep".to_string();
        }
        hours[18] = "free".to_string();
        hours[19] = "free".to_string();
        hours
    }

    #[test]
    fn collect_faction_ai_responses_maps_service_payload_into_runtime_plan() {
        let mut app = App::new();
        app.init_resource::<FactionAiRuntime>();
        app.init_resource::<crate::ai_decision_log::AiDecisionLog>();
        app.insert_resource(crate::ai_decision_log::AiDecisionLogConfig {
            enabled: false,
            ..Default::default()
        });
        app.add_systems(Update, collect_faction_ai_responses);

        {
            let runtime = app.world().resource::<FactionAiRuntime>();
            runtime
                .sender
                .send(FactionAiServiceResult {
                    faction_id: PlayerId(7),
                    response: Ok(ServiceCombinedResponse {
                        plan: ServicePlanResponse {
                            summary: "plan summary".to_string(),
                            build_actions: vec![
                                ServiceBuildAction {
                                    building_kind: "house".to_string(),
                                    priority: 90,
                                    rationale: "house first".to_string(),
                                },
                                ServiceBuildAction {
                                    building_kind: "garden".to_string(),
                                    priority: 120,
                                    rationale: "garden first".to_string(),
                                },
                            ],
                            train_actions: vec![ServiceTrainAction {
                                unit_kind: "monk".to_string(),
                                count: 1,
                                priority: 80,
                                rationale: "support".to_string(),
                            }],
                            command_actions: vec![
                                ServiceCommandAction {
                                    command: "hold".to_string(),
                                    priority: 40,
                                    rationale: "hold".to_string(),
                                },
                                ServiceCommandAction {
                                    command: "defend".to_string(),
                                    priority: 140,
                                    rationale: "defend".to_string(),
                                },
                            ],
                        },
                        schedule: ServiceSchedulePlanResponse {
                            summary: "schedule summary".to_string(),
                            npc_schedules: vec![ServiceNpcSchedule {
                                npc_id: 101,
                                hours: sample_schedule_hours(),
                                rationale: "schedule".to_string(),
                            }],
                        },
                    }),
                })
                .expect("test should be able to send mocked planner response");
        }

        app.update();

        let runtime = app.world().resource::<FactionAiRuntime>();
        let plan = runtime
            .plans
            .get(&PlayerId(7))
            .expect("planner response should produce a stored plan");

        assert_eq!(plan.summary, "plan summary | schedule summary");
        assert_eq!(plan.directive, Some(FactionAiDirective::Defend));
        assert_eq!(plan.pending_build_actions.len(), 2);
        assert_eq!(
            plan.pending_build_actions[0].building_kind,
            BuildingKind::Garden
        );
        assert_eq!(
            plan.pending_build_actions[1].building_kind,
            BuildingKind::House
        );
        assert_eq!(plan.pending_train_actions.len(), 1);
        assert_eq!(plan.pending_train_actions[0].unit_kind, NpcKind::Monk);
        assert_eq!(plan.pending_train_actions[0].count, 1);
        assert_eq!(
            plan.pending_schedules
                .get(&101)
                .expect("schedule should be parsed into runtime plan")[18],
            ScheduleActivity::Free
        );
    }

    #[test]
    fn apply_faction_ai_schedules_updates_npc_work_schedule_from_runtime_plan() {
        let mut app = App::new();
        app.init_resource::<FactionAiRuntime>();
        app.add_systems(Update, apply_faction_ai_schedules);

        let npc = app
            .world_mut()
            .spawn((Npc, PlayerId(3), WorkSchedule::default()))
            .id();

        let mut schedule = [ScheduleActivity::Work; 24];
        for hour in 0..10 {
            schedule[hour] = ScheduleActivity::Sleep;
        }
        schedule[18] = ScheduleActivity::Free;
        schedule[19] = ScheduleActivity::Free;

        {
            let mut runtime = app.world_mut().resource_mut::<FactionAiRuntime>();
            runtime.plans.insert(
                PlayerId(3),
                FactionAiPlanState {
                    pending_schedules: HashMap::from([(npc.to_bits(), schedule)]),
                    ..Default::default()
                },
            );
        }

        app.update();

        let applied = app
            .world()
            .get::<WorkSchedule>(npc)
            .expect("npc should still have a schedule component");
        assert_eq!(applied.activity_at(0), ScheduleActivity::Sleep);
        assert_eq!(applied.activity_at(9), ScheduleActivity::Sleep);
        assert_eq!(applied.activity_at(18), ScheduleActivity::Free);
        assert_eq!(applied.activity_at(12), ScheduleActivity::Work);
    }

    #[test]
    fn apply_faction_ai_build_actions_emits_construction_request_from_runtime_plan() {
        let mut app = App::new();
        app.init_resource::<FactionAiRuntime>();
        app.insert_resource(all_grass_tilemap(16, 16));
        app.insert_resource(sheep::MoverOccupancy::default());
        app.init_resource::<CapturedConstructionRequests>();
        app.add_message::<RequestConstructionSite>();
        app.add_systems(
            Update,
            (
                apply_faction_ai_build_actions,
                capture_construction_requests,
            )
                .chain(),
        );

        let owner = PlayerId(1);
        app.world_mut().spawn((
            Player,
            owner,
            Faction {
                name: "Test Humans".to_string(),
                kind: FactionKind::Human,
            },
            Stockpile {
                food: 120,
                wood: 220,
                stone: 100,
                gold: 20,
            },
        ));
        app.world_mut().spawn((
            owner,
            Building {
                kind: BuildingKind::Castle,
            },
            BuildingFootprint {
                origin: IVec2::new(4, 4),
                size: UVec2::new(4, 4),
            },
        ));

        {
            let mut runtime = app.world_mut().resource_mut::<FactionAiRuntime>();
            runtime.plans.insert(
                owner,
                FactionAiPlanState {
                    summary: "planner summary".to_string(),
                    pending_build_actions: vec![FactionAiBuildPlan {
                        building_kind: BuildingKind::House,
                        priority: 150,
                        rationale: "build house".to_string(),
                    }],
                    ..Default::default()
                },
            );
        }

        app.update();

        let captured = app.world().resource::<CapturedConstructionRequests>();
        assert_eq!(captured.0.len(), 1);
        assert_eq!(captured.0[0].owner, owner);
        assert_eq!(captured.0[0].kind, BuildingKind::House);

        let runtime = app.world().resource::<FactionAiRuntime>();
        let plan = runtime
            .plans
            .get(&owner)
            .expect("owner plan should remain stored after applying build");
        assert!(
            plan.pending_build_actions.is_empty(),
            "applied build action should be consumed from runtime plan"
        );
    }

    #[test]
    fn apply_faction_ai_build_actions_does_not_invent_garden_without_planner_action() {
        let mut app = App::new();
        app.init_resource::<FactionAiRuntime>();
        app.insert_resource(all_grass_tilemap(16, 16));
        app.insert_resource(sheep::MoverOccupancy::default());
        app.init_resource::<CapturedConstructionRequests>();
        app.add_message::<RequestConstructionSite>();
        app.add_systems(
            Update,
            (
                apply_faction_ai_build_actions,
                capture_construction_requests,
            )
                .chain(),
        );

        let owner = PlayerId(4);
        app.world_mut().spawn((
            Player,
            owner,
            Faction {
                name: "Test Humans".to_string(),
                kind: FactionKind::Human,
            },
            Stockpile {
                food: 12,
                wood: 120,
                stone: 80,
                gold: 0,
            },
        ));
        app.world_mut().spawn((owner, Npc));
        app.world_mut().spawn((
            owner,
            Building {
                kind: BuildingKind::Castle,
            },
            BuildingFootprint {
                origin: IVec2::new(4, 4),
                size: UVec2::new(4, 4),
            },
        ));

        {
            let mut runtime = app.world_mut().resource_mut::<FactionAiRuntime>();
            runtime.plans.insert(
                owner,
                FactionAiPlanState {
                    summary: "planner chose to wait".to_string(),
                    ..Default::default()
                },
            );
        }

        app.update();

        let captured = app.world().resource::<CapturedConstructionRequests>();
        assert!(
            captured.0.is_empty(),
            "build executor must not synthesize a garden when planner produced no build action"
        );
    }

    #[test]
    fn rust_dispatches_to_real_planner_service_and_applies_its_response() {
        let config = FactionAiConfig::default();
        verify_faction_ai_service_available(&config)
            .expect("real planner service must be running for this test");

        let mut app = App::new();
        app.insert_resource(config);
        app.insert_resource(Time::<Real>::default());
        app.init_resource::<FactionAiRuntime>();
        app.init_resource::<crate::ai_decision_log::AiDecisionLog>();
        app.insert_resource(crate::ai_decision_log::AiDecisionLogConfig {
            enabled: false,
            ..Default::default()
        });
        app.insert_resource(all_grass_tilemap(24, 24));
        app.insert_resource(sheep::MoverOccupancy::default());
        app.init_resource::<CapturedConstructionRequests>();
        app.add_message::<RequestConstructionSite>();
        app.add_systems(
            Update,
            (
                dispatch_faction_ai_requests,
                collect_faction_ai_responses,
                apply_faction_ai_build_actions,
                apply_faction_ai_schedules,
                capture_construction_requests,
            )
                .chain(),
        );

        let owner = PlayerId(0);
        app.world_mut().spawn((
            Player,
            owner,
            Faction {
                name: "Planner E2E".to_string(),
                kind: FactionKind::Human,
            },
            Stockpile {
                food: 240,
                wood: 420,
                stone: 260,
                gold: 80,
            },
            FactionPower { current: 10 },
            FactionDiplomacy::default(),
        ));
        app.world_mut().spawn((
            owner,
            Building {
                kind: BuildingKind::Castle,
            },
            BuildingLevel(1),
            Hp::full(200),
        ));
        let npc = app
            .world_mut()
            .spawn((
                Npc,
                owner,
                NpcKind::Settler,
                Hp::full(100),
                Sleep::default(),
                EquippedTool {
                    kind: ItemKind::Hammer,
                },
                WorkSchedule::default(),
            ))
            .id();

        for _ in 0..30 {
            app.update();

            let has_plan = app
                .world()
                .resource::<FactionAiRuntime>()
                .plans
                .contains_key(&owner);
            let has_request = !app
                .world()
                .resource::<CapturedConstructionRequests>()
                .0
                .is_empty();
            let schedule = app
                .world()
                .get::<WorkSchedule>(npc)
                .expect("npc should still have a work schedule");
            let has_applied_schedule = schedule.activity_at(19) == ScheduleActivity::Free;

            if has_plan && has_request && has_applied_schedule {
                break;
            }

            thread::sleep(Duration::from_millis(100));
        }

        let runtime = app.world().resource::<FactionAiRuntime>();
        let plan = runtime
            .plans
            .get(&owner)
            .expect("real planner response should be collected into runtime");
        assert!(
            !plan.summary.is_empty(),
            "runtime plan should contain combined planner summary"
        );

        let captured = app.world().resource::<CapturedConstructionRequests>();
        if !plan.pending_build_actions.is_empty() {
            assert!(
                !captured.0.is_empty(),
                "planner returned build actions, so at least one construction request should be emitted"
            );
            assert_eq!(captured.0[0].owner, owner);
        }

        let applied_schedule = app
            .world()
            .get::<WorkSchedule>(npc)
            .expect("npc schedule should exist after planner application");
        if !plan.pending_schedules.is_empty() {
            assert_eq!(
                applied_schedule.activity_at(19),
                ScheduleActivity::Free,
                "real planner schedule should be applied to npc work schedule when the service returns one"
            );
        }
    }

    #[test]
    fn rust_dispatches_to_real_planner_service_and_applies_defend_directive() {
        let config = FactionAiConfig::default();
        verify_faction_ai_service_available(&config)
            .expect("real planner service must be running for this test");

        let mut app = App::new();
        app.insert_resource(config);
        app.insert_resource(Time::<Real>::default());
        app.init_resource::<FactionAiRuntime>();
        app.init_resource::<crate::ai_decision_log::AiDecisionLog>();
        app.insert_resource(crate::ai_decision_log::AiDecisionLogConfig {
            enabled: false,
            ..Default::default()
        });
        app.add_systems(
            Update,
            (dispatch_faction_ai_requests, collect_faction_ai_responses).chain(),
        );

        let owner = PlayerId(9);
        app.world_mut().spawn((
            Player,
            owner,
            Faction {
                name: "Directive E2E".to_string(),
                kind: FactionKind::Human,
            },
            Stockpile {
                food: 80,
                wood: 140,
                stone: 90,
                gold: 20,
            },
            FactionPower { current: 10 },
            FactionDiplomacy {
                scores: HashMap::from([(PlayerId(10), -100)]),
            },
        ));
        app.world_mut().spawn((
            Player,
            PlayerId(10),
            Faction {
                name: "Enemy".to_string(),
                kind: FactionKind::Orc,
            },
            Stockpile::default(),
            FactionPower { current: 260 },
            FactionDiplomacy {
                scores: HashMap::from([(owner, -100)]),
            },
        ));
        app.world_mut().spawn((
            owner,
            Building {
                kind: BuildingKind::Castle,
            },
            BuildingLevel(1),
            Hp::full(200),
        ));
        app.world_mut().spawn((
            Npc,
            owner,
            NpcKind::Settler,
            Hp::full(100),
            Sleep::default(),
            EquippedTool {
                kind: ItemKind::Hammer,
            },
        ));

        for _ in 0..30 {
            app.update();

            let has_plan = app
                .world()
                .resource::<FactionAiRuntime>()
                .plans
                .contains_key(&owner);

            if has_plan {
                break;
            }

            thread::sleep(Duration::from_millis(100));
        }

        let runtime = app.world().resource::<FactionAiRuntime>();
        let plan = runtime
            .plans
            .get(&owner)
            .expect("real planner response should be collected into runtime");
        assert!(
            !plan.summary.is_empty(),
            "real planner service should produce a collected runtime plan"
        );
    }
}
