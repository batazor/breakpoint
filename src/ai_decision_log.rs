//! Запись решений фракционного планировщика и смен намерений NPC в NDJSON-файл для отладки.

use std::{
    fs::{self, OpenOptions},
    io::{BufWriter, Write},
    path::PathBuf,
    sync::Mutex,
};

use bevy::prelude::*;
use serde::Serialize;

use crate::resources::PlayerId;
use crate::time_of_day::GameClock;

/// Включение и путь к логу (NDJSON: одна JSON-строка на событие).
#[derive(Resource, Clone)]
pub struct AiDecisionLogConfig {
    pub enabled: bool,
    pub path: PathBuf,
    /// Смена utility-намерения NPC (`NpcUtilityIntent`).
    pub log_npc_intents: bool,
    /// Успешные ответы `/plan` + `/schedule_plan` после `collect_faction_ai_responses`.
    pub log_faction_plans: bool,
    /// Тело снимка фракции перед HTTP-запросом (может быть объёмным).
    pub log_faction_request_snapshot: bool,
    /// Ошибки HTTP/декодирования планировщика.
    pub log_faction_errors: bool,
}

impl Default for AiDecisionLogConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            path: PathBuf::from("logs/ai_decisions.log"),
            log_npc_intents: true,
            log_faction_plans: true,
            log_faction_request_snapshot: false,
            log_faction_errors: true,
        }
    }
}

#[derive(Resource, Default)]
pub struct AiDecisionLog {
    writer: Mutex<Option<BufWriter<std::fs::File>>>,
}

impl AiDecisionLog {
    fn ensure_open(&self, path: &std::path::Path) -> std::io::Result<()> {
        let mut guard = self.writer.lock().unwrap_or_else(|poisoned| {
            warn!("ai decision log mutex was poisoned, recovering");
            poisoned.into_inner()
        });
        if guard.is_some() {
            return Ok(());
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let file = OpenOptions::new().create(true).append(true).open(path)?;
        *guard = Some(BufWriter::new(file));
        Ok(())
    }

    pub fn append_json_value(&self, config: &AiDecisionLogConfig, value: &serde_json::Value) {
        if !config.enabled {
            return;
        }
        let line = match serde_json::to_string(value) {
            Ok(s) => s,
            Err(err) => {
                bevy::log::warn!("ai_decision_log: serialize failed: {err}");
                return;
            }
        };
        self.append_line(config, &line);
    }

    pub fn append_line(&self, config: &AiDecisionLogConfig, line: &str) {
        if !config.enabled {
            return;
        }
        if self.ensure_open(&config.path).is_err() {
            bevy::log::warn!("ai_decision_log: could not open {}", config.path.display());
            return;
        }
        let mut guard = self.writer.lock().unwrap_or_else(|poisoned| {
            warn!("ai decision log mutex was poisoned, recovering");
            poisoned.into_inner()
        });
        let Some(writer) = guard.as_mut() else {
            return;
        };
        if writeln!(writer, "{line}").is_err() {
            bevy::log::warn!("ai_decision_log: write failed");
            return;
        }
        let _ = writer.flush();
    }
}

/// Вызывать из главного потока перед `thread::spawn` в `dispatch_faction_ai_requests`.
pub fn log_faction_request_snapshot<T: Serialize>(
    log_cfg: &AiDecisionLogConfig,
    log: &AiDecisionLog,
    faction_id: PlayerId,
    snapshot: &T,
) {
    if !log_cfg.enabled || !log_cfg.log_faction_request_snapshot {
        return;
    }
    match serde_json::to_value(snapshot) {
        Ok(mut v) => {
            if let Some(obj) = v.as_object_mut() {
                obj.insert(
                    "type".to_string(),
                    serde_json::Value::String("faction_request".to_string()),
                );
                obj.insert("faction_id".to_string(), serde_json::json!(faction_id.0));
            }
            log.append_json_value(log_cfg, &v);
        }
        Err(err) => bevy::log::warn!("ai_decision_log: snapshot serialize failed: {err}"),
    }
}

pub fn log_faction_ai_error(
    log_cfg: &AiDecisionLogConfig,
    log: &AiDecisionLog,
    faction_id: PlayerId,
    err: &str,
) {
    if !log_cfg.enabled || !log_cfg.log_faction_errors {
        return;
    }
    log.append_json_value(
        log_cfg,
        &serde_json::json!({
            "type": "faction_ai_error",
            "faction_id": faction_id.0,
            "error": err,
        }),
    );
}

pub fn log_npc_intent_change(
    log_cfg: &AiDecisionLogConfig,
    log: &AiDecisionLog,
    app_time: &Time<Real>,
    clock: &GameClock,
    entity_bits: u64,
    owner_id: u32,
    npc_kind: &str,
    intent: &str,
) {
    if !log_cfg.enabled || !log_cfg.log_npc_intents {
        return;
    }
    log.append_json_value(
        log_cfg,
        &serde_json::json!({
            "type": "npc_intent",
            "app_time_secs": app_time.elapsed_secs_f64(),
            "game_day": clock.day,
            "game_hour": clock.time_of_day_hours,
            "entity_bits": entity_bits,
            "owner_id": owner_id,
            "npc_kind": npc_kind,
            "intent": intent,
        }),
    );
}
