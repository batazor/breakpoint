from __future__ import annotations

import pytest
from fastapi.testclient import TestClient
from pytest_bdd import given, parsers, then, when

from faction_ai.description_generator import (
    DescriptionModelUnavailable,
    get_description_generator,
)
from faction_ai.main import app
from faction_ai.models import DescriptionResponse


@pytest.fixture
def client() -> TestClient:
    return TestClient(app)


@pytest.fixture(autouse=True)
def clear_dependency_overrides() -> None:
    app.dependency_overrides.clear()
    yield
    app.dependency_overrides.clear()


@given("базовый снимок человеческой фракции", target_fixture="snapshot")
def baseline_human_faction_snapshot() -> dict:
    return {
        "faction_id": 0,
        "faction_kind": "human",
        "tick": 1820,
        "resources": {
            "food": 120,
            "wood": 210,
            "stone": 150,
            "gold": 48,
        },
        "buildings": [
            {"kind": "castle", "level": 1, "hp_ratio": 1.0, "active": True},
            {"kind": "house", "level": 1, "hp_ratio": 1.0, "active": True},
        ],
        "units": [
            {"npc_id": 100, "kind": "pawn", "hp_ratio": 1.0, "sleeping": False, "stationed": False, "rest": 90},
            {"npc_id": 101, "kind": "pawn", "hp_ratio": 1.0, "sleeping": False, "stationed": False, "rest": 88},
            {"npc_id": 102, "kind": "lancer", "hp_ratio": 0.94, "sleeping": False, "stationed": False, "rest": 76},
        ],
        "threat": {
            "hostile_power_nearby": 20,
            "buildings_under_attack": 0,
            "wounded_allies": 0,
        },
        "capacities": {
            "sleep_beds": 5,
            "ranged_training_slots": 0,
            "melee_training_slots": 0,
            "support_training_slots": 0,
        },
        "target_build_slots": 1,
        "idle_builder_slots": 1,
    }


@given("стартовая человеческая фракция с одним castle и одним pawn", target_fixture="snapshot")
def starting_human_faction_with_one_castle_and_one_pawn() -> dict:
    return {
        "faction_id": 0,
        "faction_kind": "human",
        "tick": 32,
        "resources": {
            "food": 0,
            "wood": 0,
            "stone": 0,
            "gold": 0,
        },
        "buildings": [
            {"kind": "castle", "level": 1, "hp_ratio": 1.0, "active": True},
        ],
        "units": [
            {"npc_id": 100, "kind": "pawn", "hp_ratio": 1.0, "sleeping": False, "stationed": False, "rest": 92},
        ],
        "threat": {
            "hostile_power_nearby": 0,
            "buildings_under_attack": 0,
            "wounded_allies": 0,
        },
        "capacities": {
            "sleep_beds": 1,
            "ranged_training_slots": 0,
            "melee_training_slots": 0,
            "support_training_slots": 0,
        },
        "target_build_slots": 1,
        "idle_builder_slots": 1,
    }


@given("запас еды критически низкий")
def food_reserves_are_critically_low(snapshot: dict) -> None:
    snapshot["resources"]["food"] = 12
    snapshot["resources"]["wood"] = 160
    snapshot["resources"]["stone"] = 70
    snapshot["resources"]["gold"] = 18


@given("рядом нет вражеского давления")
def there_is_no_nearby_hostile_pressure(snapshot: dict) -> None:
    snapshot["threat"]["hostile_power_nearby"] = 0


@given("у фракции хватает ресурсов на barracks")
def faction_has_resources_for_barracks_construction(snapshot: dict) -> None:
    snapshot["resources"]["food"] = 90
    snapshot["resources"]["wood"] = 260
    snapshot["resources"]["stone"] = 180
    snapshot["resources"]["gold"] = 80


@given("давление на фронте умеренное")
def frontline_pressure_is_moderate(snapshot: dict) -> None:
    snapshot["threat"]["hostile_power_nearby"] = 55


@given("слоты мили-обучения недоступны")
def melee_training_capacity_is_unavailable(snapshot: dict) -> None:
    snapshot["capacities"]["melee_training_slots"] = 0


@given("у фракции уже есть monastery")
def faction_already_has_a_monastery(snapshot: dict) -> None:
    snapshot["buildings"].append({"kind": "monastery", "level": 1, "hp_ratio": 1.0, "active": True})
    snapshot["resources"]["gold"] = 90


@given("доступны слоты обучения поддержки")
def support_training_capacity_is_available(snapshot: dict) -> None:
    snapshot["capacities"]["support_training_slots"] = 1


@given("несколько союзников ранены")
def several_allies_are_wounded(snapshot: dict) -> None:
    snapshot["threat"]["wounded_allies"] = 3


@given("есть лишний pawn для перевода в поддержку")
def extra_pawn_available_for_support_conversion(snapshot: dict) -> None:
    snapshot["units"].append(
        {"npc_id": 103, "kind": "pawn", "hp_ratio": 0.72, "sleeping": False, "stationed": False, "rest": 64}
    )


@given("локальное вражеское давление экстремальное")
def local_hostile_pressure_is_extreme(snapshot: dict) -> None:
    snapshot["resources"]["food"] = 80
    snapshot["threat"]["hostile_power_nearby"] = 120
    snapshot["threat"]["buildings_under_attack"] = 1


@given("у фракции уже есть tower")
def faction_already_has_a_tower(snapshot: dict) -> None:
    snapshot["buildings"].append({"kind": "tower", "level": 1, "hp_ratio": 1.0, "active": True})


@given("у фракции уже есть garden")
def faction_already_has_a_garden(snapshot: dict) -> None:
    snapshot["buildings"].append({"kind": "garden", "level": 1, "hp_ratio": 1.0, "active": True})


@given("запас еды стабильный")
def food_reserves_are_stable(snapshot: dict) -> None:
    snapshot["resources"]["food"] = 95


@given("есть лишний pawn для расширения")
def extra_pawn_available_for_expansion(snapshot: dict) -> None:
    snapshot["units"].append(
        {"npc_id": 103, "kind": "pawn", "hp_ratio": 1.0, "sleeping": False, "stationed": False, "rest": 84}
    )


@given(parsers.parse("еды у фракции {amount:d}"), target_fixture="snapshot")
def faction_food_amount(snapshot: dict, amount: int) -> dict:
    snapshot["resources"]["food"] = amount
    return snapshot


@given(parsers.parse("дерева у фракции {amount:d}"), target_fixture="snapshot")
def faction_wood_amount(snapshot: dict, amount: int) -> dict:
    snapshot["resources"]["wood"] = amount
    return snapshot


@given(parsers.parse("камня у фракции {amount:d}"), target_fixture="snapshot")
def faction_stone_amount(snapshot: dict, amount: int) -> dict:
    snapshot["resources"]["stone"] = amount
    return snapshot


@given(parsers.parse("золота у фракции {amount:d}"), target_fixture="snapshot")
def faction_gold_amount(snapshot: dict, amount: int) -> dict:
    snapshot["resources"]["gold"] = amount
    return snapshot


@given(parsers.parse("у npc {npc_id:d} отдых ниже {rest:d}"), target_fixture="snapshot")
def npc_rest_is_below(snapshot: dict, npc_id: int, rest: int) -> dict:
    for unit in snapshot["units"]:
        if unit.get("npc_id") == npc_id:
            unit["rest"] = rest - 1
            return snapshot
    raise AssertionError(f"npc {npc_id} not found")


@given(parsers.parse("у npc {npc_id:d} отдых равен {rest:d}"), target_fixture="snapshot")
def npc_rest_equals(snapshot: dict, npc_id: int, rest: int) -> dict:
    for unit in snapshot["units"]:
        if unit.get("npc_id") == npc_id:
            unit["rest"] = rest
            return snapshot
    raise AssertionError(f"npc {npc_id} not found")


@given(parsers.parse("npc {npc_id:d} имеет тип {unit_kind}"), target_fixture="snapshot")
def npc_has_unit_kind(snapshot: dict, npc_id: int, unit_kind: str) -> dict:
    for unit in snapshot["units"]:
        if unit.get("npc_id") == npc_id:
            unit["kind"] = unit_kind
            return snapshot
    raise AssertionError(f"npc {npc_id} not found")


@given(parsers.parse("у фракции есть support training capacity {capacity:d}"), target_fixture="snapshot")
def faction_support_capacity(snapshot: dict, capacity: int) -> dict:
    snapshot["capacities"]["support_training_slots"] = capacity
    return snapshot


@given(parsers.parse("у фракции есть melee training capacity {capacity:d}"), target_fixture="snapshot")
def faction_melee_capacity(snapshot: dict, capacity: int) -> dict:
    snapshot["capacities"]["melee_training_slots"] = capacity
    return snapshot


@when("планировщик строит стратегический план", target_fixture="plan")
def planner_builds_a_strategic_plan(client: TestClient, snapshot: dict) -> dict:
    response = client.post("/plan", json=snapshot)
    assert response.status_code == 200, response.text
    return response.json()


@when("планировщик создаёт командный план", target_fixture="plan")
def planner_creates_a_command_plan(client: TestClient, snapshot: dict) -> dict:
    response = client.post("/plan", json=snapshot)
    assert response.status_code == 200, response.text
    return response.json()


@when("планировщик строит план расписания", target_fixture="schedule_plan")
def planner_builds_a_schedule_plan(client: TestClient, snapshot: dict) -> dict:
    response = client.post("/schedule_plan", json=snapshot)
    assert response.status_code == 200, response.text
    return response.json()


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


class UnavailableDescriptionGenerator:
    def is_loaded(self) -> bool:
        return False

    def describe(self, payload) -> DescriptionResponse:
        raise DescriptionModelUnavailable("stub backend is unavailable")

    def stream_describe(self, payload):
        raise DescriptionModelUnavailable("stub backend is unavailable")


@given("генератор описаний отвечает стабом")
def description_generator_returns_stubbed_text() -> None:
    app.dependency_overrides[get_description_generator] = lambda: StubDescriptionGenerator()


@given("генератор описаний недоступен")
def description_generator_is_unavailable() -> None:
    app.dependency_overrides[get_description_generator] = lambda: UnavailableDescriptionGenerator()


@given("запрос описания для NPC Ivar", target_fixture="description_payload")
def description_request_for_npc_ivar() -> dict:
    return {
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
        "writing_style": "brief",
        "max_new_tokens": 96,
    }


@when("клиент вызывает endpoint describe", target_fixture="describe_response")
def client_calls_describe_endpoint(client: TestClient, description_payload: dict):
    return client.post("/describe", json=description_payload)


def _npc_schedule(schedule_plan: dict, npc_id: int) -> dict:
    for npc_schedule in schedule_plan["npc_schedules"]:
        if npc_schedule["npc_id"] == npc_id:
            return npc_schedule
    raise AssertionError(f"schedule for npc {npc_id} not found")


@then(parsers.parse("верхний приоритет строительства должен быть у {building_kind}"))
def top_build_action_should_be(plan: dict, building_kind: str) -> None:
    assert plan["build_actions"], "expected at least one build action"
    top_action = max(plan["build_actions"], key=lambda action: action["priority"])
    assert top_action["building_kind"] == building_kind


@then("верхний приоритет строительства не должен быть у garden")
def top_build_action_should_not_be_garden(plan: dict) -> None:
    assert plan["build_actions"], "expected at least one build action"
    top_action = max(plan["build_actions"], key=lambda action: action["priority"])
    assert top_action["building_kind"] != "garden"


@then("обоснование строительства должно говорить о стабилизации еды")
def build_rationale_should_mention_food_stabilization(plan: dict) -> None:
    assert any(
        "food" in action["rationale"].lower() or "starvation" in action["rationale"].lower()
        for action in plan["build_actions"]
    )


@then("в плане строительства должны быть barracks")
def build_plan_should_include_barracks(plan: dict) -> None:
    assert "barracks" in {action["building_kind"] for action in plan["build_actions"]}


@then("в плане тренировки не должно быть lancer или warrior")
def train_plan_should_not_request_lancer_or_warrior_units(plan: dict) -> None:
    trained = {action["unit_kind"]: action["count"] for action in plan["train_actions"]}
    assert trained.get("lancer", 0) == 0
    assert trained.get("warrior", 0) == 0


@then("в плане тренировки должен быть хотя бы один monk")
def train_plan_should_request_at_least_one_monk(plan: dict) -> None:
    trained = {action["unit_kind"]: action["count"] for action in plan["train_actions"]}
    assert trained.get("monk", 0) >= 1


@then("первой командой должен быть defend")
def primary_command_should_be_defend(plan: dict) -> None:
    assert plan["command_actions"], "expected at least one command action"
    assert plan["command_actions"][0]["command"] == "defend"


@then("в командном плане должен быть garrison_towers")
def command_plan_should_include_garrison_towers(plan: dict) -> None:
    assert "garrison_towers" in [action["command"] for action in plan["command_actions"]]


@then(parsers.parse("в командном плане должен быть {command_name}"))
def command_plan_should_include_command(plan: dict, command_name: str) -> None:
    assert command_name in [action["command"] for action in plan["command_actions"]]


@then(parsers.parse("в плане строительства не должно быть {building_kind}"))
def build_plan_should_not_include_kind(plan: dict, building_kind: str) -> None:
    assert building_kind not in {action["building_kind"] for action in plan["build_actions"]}


@then("endpoint describe должен вернуть 200")
def describe_endpoint_returns_ok(describe_response) -> None:
    assert describe_response.status_code == 200, describe_response.text


@then("endpoint describe должен вернуть 503")
def describe_endpoint_returns_service_unavailable(describe_response) -> None:
    assert describe_response.status_code == 503, describe_response.text


@then(parsers.parse("описание должно содержать имя {subject_name}"))
def description_should_contain_subject_name(describe_response, subject_name: str) -> None:
    assert subject_name in describe_response.json()["description"]


@then(parsers.parse("модель ответа должна быть {model_name}"))
def description_response_model_should_match(describe_response, model_name: str) -> None:
    assert describe_response.json()["model"] == model_name


@then("ошибка должна говорить что backend недоступен")
def description_error_should_report_unavailable_backend(describe_response) -> None:
    assert "unavailable" in describe_response.json()["detail"].lower()


@then(parsers.parse("у npc {npc_id:d} должно быть не меньше {hours:d} часов сна"))
def npc_should_have_at_least_sleep_hours(schedule_plan: dict, npc_id: int, hours: int) -> None:
    npc_schedule = _npc_schedule(schedule_plan, npc_id)
    assert npc_schedule["hours"].count("sleep") >= hours


@then(parsers.parse("у npc {npc_id:d} должно быть не меньше {hours:d} часов свободного времени"))
def npc_should_have_at_least_free_hours(schedule_plan: dict, npc_id: int, hours: int) -> None:
    npc_schedule = _npc_schedule(schedule_plan, npc_id)
    assert npc_schedule["hours"].count("free") >= hours


@then(parsers.parse("у npc {npc_id:d} должно быть не меньше {hours:d} рабочих часов в диапазоне {start:d}-{end_inclusive:d}"))
def npc_should_have_at_least_work_hours_in_range(
    schedule_plan: dict,
    npc_id: int,
    hours: int,
    start: int,
    end_inclusive: int,
) -> None:
    npc_schedule = _npc_schedule(schedule_plan, npc_id)
    worked = sum(1 for hour in range(start, end_inclusive + 1) if npc_schedule["hours"][hour] == "work")
    assert worked >= hours


@then(parsers.parse("обоснование расписания npc {npc_id:d} должно содержать {text}"))
def npc_schedule_rationale_should_contain(schedule_plan: dict, npc_id: int, text: str) -> None:
    npc_schedule = _npc_schedule(schedule_plan, npc_id)
    assert text.lower() in npc_schedule["rationale"].lower()
