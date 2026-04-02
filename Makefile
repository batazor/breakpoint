.PHONY: planner planner-sync

planner-sync:
	cd services/faction_ai && uv sync --extra llm --group dev

planner:
	cd services/faction_ai && uv sync --extra llm --group dev && uv run uvicorn faction_ai.main:app --reload --port 8091
