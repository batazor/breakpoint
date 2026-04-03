# Faction AI Service

Отдельный Python HTTP API сервис для фракционного AI в `breakpoint-2d`.

Что делает первая итерация:
- принимает срез состояния одной фракции;
- через OR-Tools CP-SAT выбирает, какие здания строить и каких юнитов готовить;
- отдаёт набор high-level команд: `defend`, `hold`, `raid`, `recover`, `garrison_towers`, `regroup`.
- по отдельной ручке генерирует текстовое описание NPC или фракции по статам, связям и истории событий.

Пока это не интеграция в Rust runtime, а фиксированный контракт между игрой и внешним planner-сервисом.

## Почему так

Такой разнос по процессам даёт три вещи:
- planner можно развивать отдельно от игры;
- OR-Tools и Python-экосистема не тащатся напрямую в Rust runtime;
- вход/выход planner-а легко логировать, переигрывать и тестировать оффлайн.

За основу взят официальный стек Google OR-Tools:
- OR-Tools overview: https://developers.google.com/optimization
- CP-SAT solver: https://developers.google.com/optimization/cp/cp_solver

## Запуск

```bash
cd services/faction_ai
uv sync --group dev
uv run uvicorn faction_ai.main:app --reload --port 8091
```

По умолчанию `/describe` работает без LLM (программный бэкенд), без `huggingface_hub`.

Чтобы включить Qwen GGUF, поставь extra и переменную окружения:

```bash
cd services/faction_ai
uv sync --extra llm --group dev
FACTION_AI_DESCRIPTION_BACKEND=llm uv run uvicorn faction_ai.main:app --reload --port 8091
```

Или из корня репозитория:

```bash
make planner
```

## Эндпоинты

- `GET /health`
- `POST /plan`
- `POST /schedule_plan`
- `POST /describe`

`/describe` в режиме `FACTION_AI_DESCRIPTION_BACKEND=llm` лениво загружает `Qwen/Qwen2.5-0.5B-Instruct-GGUF` через `llama-cpp-python` (нужен `uv sync --extra llm`). Без `llm` и без `FACTION_AI_DESCRIPTION_BACKEND=llm` используется программная генерация (Tracery/шаблоны), planner-эндпоинты не зависят от этого.

Поддерживаются env-переменные:
- `FACTION_AI_DESCRIPTION_BACKEND` — `programmatic` (по умолчанию) или `llm`;
- `FACTION_AI_DESCRIPTION_MODEL_REPO` для переопределения Hugging Face repo;
- `FACTION_AI_DESCRIPTION_MODEL_FILE` для выбора конкретного GGUF-файла;
- `FACTION_AI_DESCRIPTION_MODEL_PATH` для использования уже скачанного локального GGUF;
- `FACTION_AI_DESCRIPTION_THREADS`, `FACTION_AI_DESCRIPTION_THREADS_BATCH`, `FACTION_AI_DESCRIPTION_N_CTX`, `FACTION_AI_DESCRIPTION_N_BATCH` для тюнинга `llama.cpp`.

## Пример запроса

```json
{
  "faction_id": 0,
  "faction_kind": "human",
  "tick": 1820,
  "resources": {
    "food": 120,
    "wood": 210,
    "stone": 150,
    "gold": 48
  },
  "buildings": [
    { "kind": "castle", "level": 1, "hp_ratio": 1.0, "active": true },
    { "kind": "house", "level": 1, "hp_ratio": 1.0, "active": true }
  ],
  "units": [
    { "kind": "pawn", "hp_ratio": 1.0, "sleeping": false, "stationed": false },
    { "kind": "pawn", "hp_ratio": 1.0, "sleeping": false, "stationed": false },
    { "kind": "lancer", "hp_ratio": 0.94, "sleeping": false, "stationed": false }
  ],
  "threat": {
    "hostile_power_nearby": 65,
    "buildings_under_attack": 0,
    "wounded_allies": 1
  },
  "target_build_slots": 1,
  "idle_builder_slots": 1
}
```

## Пример вызова

```bash
curl -X POST http://127.0.0.1:8091/plan \
  -H 'Content-Type: application/json' \
  -d @example_snapshot.json
```

Пример генерации описания:

```bash
curl -X POST http://127.0.0.1:8091/describe \
  -H 'Content-Type: application/json' \
  -d '{
    "subject_type": "npc",
    "subject_name": "Ivar",
    "faction_name": "Northwatch",
    "faction_kind": "human",
    "traits": ["wary", "disciplined"],
    "stats": {
      "hp_ratio": 0.82,
      "rest": 61,
      "trades_completed": 4
    },
    "relationships": {
      "player": 18,
      "orc_raiders": -42
    },
    "history_events": [
      {
        "tick": 1440,
        "title": "Held the bridge",
        "details": "Stopped an orc raid with two surviving pawns.",
        "impact": "positive"
      }
    ],
    "writing_style": "flavor"
  }'
```

Если `uv` ещё не установлен:

```bash
curl -LsSf https://astral.sh/uv/install.sh | sh
```

## Следующий шаг в проекте

Следующая нормальная интеграция в Rust:
- собрать `FactionSnapshot` из ECS;
- слать его в `/plan` раз в N игровых тиков;
- маппить `build_actions` в `RequestConstructionSite`;
- маппить `train_actions` в будущие очереди обучения;
- маппить `command_actions` в faction-level directives для NPC;
- маппить `schedule_plan` в `WorkSchedule` NPC.
