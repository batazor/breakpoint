.PHONY: planner planner-sync dev profile-chrome profile-tracy profile-all

# Bevy system hotpatching: https://github.com/bevyengine/bevy/blob/v0.18.1/examples/ecs/hotpatching_systems.rs
# Требуется: cargo install dioxus-cli
# Экспериментально; в workspace возможны ограничения (см. bevy#22334).
dev:
	@command -v dx >/dev/null 2>&1 || { echo >&2 "Установите dx: cargo install dioxus-cli"; exit 1; }
	dx serve --hot-patch --renderer native -p breakpoint_2d --features hotpatch

planner-sync:
	cd services/faction_ai && uv sync --extra llm --group dev

planner:
	cd services/faction_ai && uv sync --extra llm --group dev && uv run uvicorn faction_ai.main:app --reload --port 8091

# Профилирование CPU (Bevy tracing): https://bevy.org/learn/book/releasing-projects/profiling/
# Chrome JSON — удобно для Perfetto и для сжатого отчёта LLM: `python3 scripts/chrome_trace_top.py target/breakpoint_chrome_trace.json`
# Tracy — подключить клиент той же версии, что и tracing-tracy в дереве зависимостей (см. Cargo.lock).
profile-chrome:
	TRACE_CHROME=$(CURDIR)/target/breakpoint_chrome_trace.json \
	RUST_LOG=info \
	cargo run --features profiling-chrome --release

profile-tracy:
	RUST_LOG=info \
	cargo run --features profiling-tracy --release

profile-all:
	TRACE_CHROME=$(CURDIR)/target/breakpoint_chrome_trace.json \
	RUST_LOG=info \
	cargo run --features profiling --release
