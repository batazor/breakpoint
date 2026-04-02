from __future__ import annotations

from fastapi.testclient import TestClient

from faction_ai.description_generator import (
    _postprocess_description,
    get_description_generator,
)
from faction_ai.main import app
from faction_ai.models import DescriptionResponse


class StubDescriptionGenerator:
    def is_loaded(self) -> bool:
        return True

    def describe(self, payload) -> DescriptionResponse:
        return DescriptionResponse(
            description=f"{payload.subject_name} не сбавляет шаг после схватки у Красного Брода.",
            model="stub-qwen",
        )

    def stream_describe(self, payload):
        yield '{"event":"delta","delta":"Ivar не сбавляет шаг"}\n'
        yield '{"event":"delta","delta":" после схватки у Красного Брода."}\n'
        yield (
            '{"event":"final","description":"Ivar не сбавляет шаг после схватки у Красного Брода.",'
            '"model":"stub-qwen"}\n'
        )


def test_describe_endpoint_returns_generated_description() -> None:
    app.dependency_overrides[get_description_generator] = lambda: StubDescriptionGenerator()
    try:
        client = TestClient(app)
        response = client.post(
            "/describe",
            json={
                "subject_type": "npc",
                "subject_name": "Ivar",
                "faction_name": "Northwatch",
                "faction_kind": "human",
                "traits": ["wary", "disciplined"],
                "stats": {"hp_ratio": 0.82, "rest": 61, "trades_completed": 4},
                "relationships": {"player": 18, "orcs": -42},
                "history_events": [
                    {
                        "tick": 1440,
                        "title": "Held the bridge",
                        "details": "Stopped an orc raid with two surviving pawns.",
                        "impact": "positive",
                    }
                ],
            },
        )
    finally:
        app.dependency_overrides.clear()

    assert response.status_code == 200
    assert response.json() == {
        "description": "Ivar не сбавляет шаг после схватки у Красного Брода.",
        "model": "stub-qwen",
    }


def test_postprocess_description_trims_dangling_conjunction_tail() -> None:
    text = (
        "Витар был непрост, но всё же выстоял. Искренне уважая союзников, "
        "он продолжал держать строй, как и"
    )

    assert _postprocess_description(text) == (
        "Витар был непрост, но всё же выстоял. Искренне уважая союзников, он продолжал держать строй."
    )


def test_describe_stream_endpoint_returns_incremental_chunks() -> None:
    app.dependency_overrides[get_description_generator] = lambda: StubDescriptionGenerator()
    try:
        client = TestClient(app)
        with client.stream(
            "POST",
            "/describe_stream",
            json={
                "subject_type": "npc",
                "subject_name": "Ivar",
            },
        ) as response:
            lines = [line for line in response.iter_lines() if line]
    finally:
        app.dependency_overrides.clear()

    assert response.status_code == 200
    assert lines == [
        '{"event":"delta","delta":"Ivar не сбавляет шаг"}',
        '{"event":"delta","delta":" после схватки у Красного Брода."}',
        (
            '{"event":"final","description":"Ivar не сбавляет шаг после схватки у Красного Брода.",'
            '"model":"stub-qwen"}'
        ),
    ]
