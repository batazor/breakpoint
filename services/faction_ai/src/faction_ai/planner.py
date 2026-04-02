from __future__ import annotations

from dataclasses import dataclass
from functools import lru_cache
from pathlib import Path
from typing import Any

from ortools.sat.python import cp_model
import yaml

from .models import (
    BuildAction,
    BuildingKind,
    CommandAction,
    FactionKind,
    FactionSnapshot,
    NpcSchedulePlan,
    PlanResponse,
    ScheduleActivity,
    SchedulePlanResponse,
    TrainAction,
    UnitKind,
)

SCORING_DIR = Path(__file__).with_name("scoring")
BUILD_SCORE_RULES_PATH = SCORING_DIR / "build_scores.yaml"
TRAIN_SCORE_RULES_PATH = SCORING_DIR / "train_scores.yaml"
BUILD_RATIONALES_PATH = SCORING_DIR / "build_rationales.yaml"
TRAIN_RATIONALES_PATH = SCORING_DIR / "train_rationales.yaml"
COMMAND_RULES_PATH = SCORING_DIR / "command_rules.yaml"
SCHEDULE_RULES_PATH = SCORING_DIR / "schedule_rules.yaml"
ECONOMY_RULES_PATH = SCORING_DIR / "economy_rules.yaml"


@dataclass(frozen=True)
class ResourceCost:
    food: int = 0
    wood: int = 0
    stone: int = 0
    gold: int = 0


BUILD_COSTS: dict[BuildingKind, ResourceCost] = {
    BuildingKind.HOUSE: ResourceCost(wood=60, stone=20),
    BuildingKind.GARDEN: ResourceCost(wood=36, stone=4),
    BuildingKind.ORC_HOUSE: ResourceCost(wood=70, stone=10),
    BuildingKind.ORC_TOWER: ResourceCost(wood=90, stone=60),
    BuildingKind.ARCHERY: ResourceCost(wood=120, stone=70, gold=15),
    BuildingKind.BARRACKS: ResourceCost(wood=140, stone=90, gold=20),
    BuildingKind.CASTLE: ResourceCost(wood=220, stone=240, gold=80),
    BuildingKind.MONASTERY: ResourceCost(wood=220, stone=180, gold=42),
    BuildingKind.TOWER: ResourceCost(wood=100, stone=80),
}

TRAIN_COSTS: dict[UnitKind, ResourceCost] = {
    UnitKind.ARCHER: ResourceCost(food=20, wood=15, gold=10),
    UnitKind.LANCER: ResourceCost(food=25, wood=10, gold=18),
    UnitKind.WARRIOR: ResourceCost(food=28, wood=8, gold=24),
    UnitKind.MONK: ResourceCost(food=18, gold=20),
    UnitKind.BARREL: ResourceCost(food=20, wood=18, gold=10),
    UnitKind.TNT: ResourceCost(food=18, wood=12, gold=22),
    UnitKind.TORCH: ResourceCost(food=16, wood=14, gold=12),
}

BUILD_OPTIONS: dict[FactionKind, tuple[BuildingKind, ...]] = {
    FactionKind.HUMAN: (
        BuildingKind.HOUSE,
        BuildingKind.GARDEN,
        BuildingKind.TOWER,
        BuildingKind.ARCHERY,
        BuildingKind.BARRACKS,
        BuildingKind.MONASTERY,
        BuildingKind.CASTLE,
    ),
    FactionKind.ORC: (
        BuildingKind.ORC_HOUSE,
        BuildingKind.ORC_TOWER,
    ),
}

TRAIN_OPTIONS: dict[FactionKind, tuple[UnitKind, ...]] = {
    FactionKind.HUMAN: (
        UnitKind.ARCHER,
        UnitKind.LANCER,
        UnitKind.WARRIOR,
        UnitKind.MONK,
    ),
    FactionKind.ORC: (
        UnitKind.BARREL,
        UnitKind.TNT,
        UnitKind.TORCH,
    ),
}


@lru_cache(maxsize=None)
def _load_yaml_rules(path: Path) -> dict[str, Any]:
    with path.open("r", encoding="utf-8") as handle:
        data = yaml.safe_load(handle) or {}
    return data if isinstance(data, dict) else {}


def _population_per_house(population: int, housing: int) -> float:
    if housing <= 0:
        return float(population)
    return population / housing


def _build_score_context(
    snapshot: FactionSnapshot,
    building_counts: dict[str, int],
) -> dict[str, float | int]:
    population = len(snapshot.units)
    housing = building_counts.get(BuildingKind.HOUSE.value, 0) + building_counts.get(BuildingKind.ORC_HOUSE.value, 0)
    return {
        "population": population,
        "housing": housing,
        "population_per_house": _population_per_house(population, housing),
        "garden_count": building_counts.get(BuildingKind.GARDEN.value, 0),
        "archery_count": building_counts.get(BuildingKind.ARCHERY.value, 0),
        "barracks_count": building_counts.get(BuildingKind.BARRACKS.value, 0),
        "castle_count": building_counts.get(BuildingKind.CASTLE.value, 0),
        "food": snapshot.resources.food,
        "threat": snapshot.threat.hostile_power_nearby + snapshot.threat.buildings_under_attack * 30,
        "wounded": snapshot.threat.wounded_allies,
    }


def _train_score_context(snapshot: FactionSnapshot) -> dict[str, float | int]:
    counts: dict[str, int] = {}
    for unit in snapshot.units:
        counts[unit.kind] = counts.get(unit.kind, 0) + 1

    return {
        "archer_count": counts.get(UnitKind.ARCHER.value, 0),
        "lancer_count": counts.get(UnitKind.LANCER.value, 0),
        "warrior_count": counts.get(UnitKind.WARRIOR.value, 0),
        "monk_count": counts.get(UnitKind.MONK.value, 0),
        "barrel_count": counts.get(UnitKind.BARREL.value, 0),
        "tnt_count": counts.get(UnitKind.TNT.value, 0),
        "torch_count": counts.get(UnitKind.TORCH.value, 0),
        "threat": snapshot.threat.hostile_power_nearby + snapshot.threat.buildings_under_attack * 30,
        "wounded": snapshot.threat.wounded_allies,
        "buildings_under_attack": snapshot.threat.buildings_under_attack,
    }


def _rule_matches(rule_when: dict[str, Any], context: dict[str, float | int]) -> bool:
    for key, expected in rule_when.items():
        metric_name, _, operator = key.rpartition("_")
        actual = context.get(metric_name)
        if actual is None:
            return False
        if operator == "lte" and not actual <= expected:
            return False
        if operator == "gte" and not actual >= expected:
            return False
        if operator == "lt" and not actual < expected:
            return False
        if operator == "gt" and not actual > expected:
            return False
        if operator == "eq" and not actual == expected:
            return False
    return True


def _score_from_formula(formula: dict[str, Any], context: dict[str, float | int]) -> int | None:
    formula_kind = formula.get("kind")
    metric_name = formula.get("metric")
    base = formula.get("base")
    if not isinstance(formula_kind, str) or not isinstance(metric_name, str) or not isinstance(base, int):
        return None

    metric_value = context.get(metric_name)
    if not isinstance(metric_value, (int, float)):
        return None

    if formula_kind == "base_plus_capped_metric":
        cap = formula.get("cap")
        if not isinstance(cap, int):
            return None
        return base + min(int(metric_value), cap)

    if formula_kind == "base_plus_div_capped_metric":
        divisor = formula.get("divisor")
        cap = formula.get("cap")
        if not isinstance(divisor, int) or divisor <= 0 or not isinstance(cap, int):
            return None
        return base + min(int(metric_value) // divisor, cap)

    return None


def _score_from_yaml(
    path: Path,
    rule_name: str,
    context: dict[str, float | int],
) -> int | None:
    rules = _load_yaml_rules(path).get(rule_name)
    if not isinstance(rules, dict):
        return None

    formula = rules.get("formula")
    if isinstance(formula, dict):
        formula_score = _score_from_formula(formula, context)
        if formula_score is not None:
            return formula_score

    for rule in rules.get("rules", []):
        if not isinstance(rule, dict):
            continue
        rule_when = rule.get("when", {})
        score = rule.get("score")
        if isinstance(rule_when, dict) and isinstance(score, int) and _rule_matches(rule_when, context):
            return score

    default_score = rules.get("default")
    return default_score if isinstance(default_score, int) else None


def _rationale_from_yaml(path: Path, rule_name: str) -> str | None:
    value = _load_yaml_rules(path).get(rule_name)
    return value if isinstance(value, str) else None


def _command_context(snapshot: FactionSnapshot) -> dict[str, float | int]:
    return {
        "threat": snapshot.threat.hostile_power_nearby + snapshot.threat.buildings_under_attack * 30,
        "wounded": snapshot.threat.wounded_allies,
        "combat_units": _combat_units(snapshot),
    }


def _command_actions_from_yaml(snapshot: FactionSnapshot) -> list[CommandAction]:
    context = _command_context(snapshot)
    rules = _load_yaml_rules(COMMAND_RULES_PATH)
    actions: list[CommandAction] = []

    for section_name in ("primary", "support", "secondary"):
        section_rules = rules.get(section_name, [])
        if not isinstance(section_rules, list):
            continue
        for rule in section_rules:
            if not isinstance(rule, dict):
                continue
            rule_when = rule.get("when", {})
            if rule_when and (not isinstance(rule_when, dict) or not _rule_matches(rule_when, context)):
                continue

            command = rule.get("command")
            priority = rule.get("priority")
            rationale = rule.get("rationale")
            if isinstance(command, str) and isinstance(priority, int) and isinstance(rationale, str):
                actions.append(
                    CommandAction(
                        command=command,
                        priority=priority,
                        rationale=rationale,
                    )
                )
                break

    return actions


def _desired_build_kind(snapshot: FactionSnapshot) -> BuildingKind | None:
    options = BUILD_OPTIONS.get(snapshot.faction_kind, ())
    if not options:
        return None
    scored = [(kind, _build_score(snapshot, kind)) for kind in options]
    scored.sort(key=lambda item: item[1], reverse=True)
    return scored[0][0] if scored else None


def _missing_build_resources(snapshot: FactionSnapshot, kind: BuildingKind) -> dict[str, int]:
    cost = BUILD_COSTS.get(kind)
    if cost is None:
        return {}
    return {
        "food": max(cost.food - snapshot.resources.food, 0),
        "wood": max(cost.wood - snapshot.resources.wood, 0),
        "stone": max(cost.stone - snapshot.resources.stone, 0),
        "gold": max(cost.gold - snapshot.resources.gold, 0),
    }


def _economy_command_action(snapshot: FactionSnapshot, build_actions: list[BuildAction]) -> CommandAction | None:
    rules = _load_yaml_rules(ECONOMY_RULES_PATH)
    survival_food = rules.get("survival_food", {})
    if isinstance(survival_food, dict):
        food_lte = survival_food.get("food_lte")
        command = survival_food.get("command")
        priority = survival_food.get("priority")
        rationale = survival_food.get("rationale")
        if (
            isinstance(food_lte, int)
            and snapshot.resources.food <= food_lte
            and isinstance(command, str)
            and isinstance(priority, int)
            and isinstance(rationale, str)
        ):
            return CommandAction(command=command, priority=priority, rationale=rationale)

    if build_actions:
        return None

    desired_kind = _desired_build_kind(snapshot)
    if desired_kind is None:
        return None

    missing = _missing_build_resources(snapshot, desired_kind)
    if missing.get("wood", 0) <= 0 and missing.get("stone", 0) <= 0:
        return None

    resource_name = "wood" if missing.get("wood", 0) >= missing.get("stone", 0) else "stone"
    resource_rules = rules.get("resource_commands", {}).get(resource_name, {})
    if not isinstance(resource_rules, dict):
        return None
    command = resource_rules.get("command")
    priority = resource_rules.get("priority")
    rationale = resource_rules.get("rationale")
    if isinstance(command, str) and isinstance(priority, int) and isinstance(rationale, str):
        return CommandAction(command=command, priority=priority, rationale=rationale)
    return None


def _schedule_rules() -> dict[str, Any]:
    return _load_yaml_rules(SCHEDULE_RULES_PATH)


def _unit_role_group(kind: UnitKind | str) -> str:
    if kind in (UnitKind.PAWN, UnitKind.MONK, UnitKind.ARCHER, UnitKind.LANCER, UnitKind.WARRIOR, UnitKind.BARREL, UnitKind.TNT, UnitKind.TORCH):
        kind_str = str(kind)
    else:
        kind_str = str(kind)
    if kind_str in (UnitKind.ARCHER.value, UnitKind.LANCER.value, UnitKind.WARRIOR.value):
        return "human_combat"
    if kind_str in (UnitKind.BARREL.value, UnitKind.TNT.value, UnitKind.TORCH.value):
        return "orc_combat"
    return kind_str


def _schedule_context(kind: UnitKind | str, threat: int) -> dict[str, float | int | str]:
    role_group = _unit_role_group(kind)
    return {
        "threat": threat,
        "role_group": "combat_any" if role_group in ("human_combat", "orc_combat") else role_group,
    }


def _range_hours(start: int, end_exclusive: int) -> range:
    return range(start, end_exclusive)


def _min_sleep_hours(rest: float) -> int:
    for band in _schedule_rules().get("rest_bands", []):
        if not isinstance(band, dict):
            continue
        rest_lt = band.get("rest_lt")
        min_sleep_hours = band.get("min_sleep_hours")
        if not isinstance(min_sleep_hours, int):
            continue
        if rest_lt is None:
            return min_sleep_hours
        if isinstance(rest_lt, (int, float)) and rest < rest_lt:
            return min_sleep_hours
    return 8


def _min_free_hours(kind: UnitKind) -> int:
    free_hours = _schedule_rules().get("free_hours", {})
    if not isinstance(free_hours, dict):
        return 1
    value = free_hours.get(kind.value, free_hours.get("default", 1))
    return value if isinstance(value, int) else 1


def _schedule_rationale(kind: UnitKind, threat: int) -> str:
    rationales = _schedule_rules().get("rationales", {})
    if not isinstance(rationales, dict):
        return "Balance sleep, useful work, and a limited amount of free time."
    if kind == UnitKind.PAWN:
        return str(rationales.get("pawn", "Balance sleep, useful work, and a limited amount of free time."))
    if kind == UnitKind.MONK:
        return str(rationales.get("monk", "Balance sleep, useful work, and a limited amount of free time."))
    if threat >= 80 and kind in (UnitKind.ARCHER, UnitKind.LANCER, UnitKind.WARRIOR):
        return str(rationales.get("elevated_threat_human_combat", rationales.get("default", "Balance sleep, useful work, and a limited amount of free time.")))
    return str(rationales.get("default", "Balance sleep, useful work, and a limited amount of free time."))


def _apply_role_work_requirements(
    model: cp_model.CpModel,
    work: dict[tuple[int, int], cp_model.IntVar],
    idx: int,
    unit_kind: UnitKind,
    threat: int,
) -> None:
    requirements = _schedule_rules().get("work_requirements", {})
    if not isinstance(requirements, dict):
        return
    role_group = _unit_role_group(unit_kind)
    role_rules = requirements.get(role_group, {})
    if not isinstance(role_rules, dict):
        return

    for work_range in role_rules.get("ranges", []):
        if not isinstance(work_range, dict):
            continue
        start = work_range.get("start")
        end_exclusive = work_range.get("end_exclusive")
        min_hours = work_range.get("min_hours")
        if isinstance(start, int) and isinstance(end_exclusive, int) and isinstance(min_hours, int):
            model.Add(sum(work[idx, hour] for hour in _range_hours(start, end_exclusive)) >= min_hours)

    context = _schedule_context(unit_kind, threat)
    for threat_rule in role_rules.get("threat_rules", []):
        if not isinstance(threat_rule, dict):
            continue
        rule_when = {k: v for k, v in threat_rule.items() if k != "range"}
        if not _rule_matches(rule_when, context):
            continue
        work_range = threat_rule.get("range", {})
        if not isinstance(work_range, dict):
            continue
        start = work_range.get("start")
        end_exclusive = work_range.get("end_exclusive")
        min_hours = work_range.get("min_hours")
        if isinstance(start, int) and isinstance(end_exclusive, int) and isinstance(min_hours, int):
            model.Add(sum(work[idx, hour] for hour in _range_hours(start, end_exclusive)) >= min_hours)


def _schedule_objective_terms(
    sleep: dict[tuple[int, int], cp_model.IntVar],
    work: dict[tuple[int, int], cp_model.IntVar],
    free: dict[tuple[int, int], cp_model.IntVar],
    units: list[Any],
    threat: int,
) -> list[cp_model.LinearExprT]:
    objective_terms: list[cp_model.LinearExprT] = []
    weights = _schedule_rules().get("objective_weights", {})
    if not isinstance(weights, dict):
        return objective_terms

    activity_map = {
        "sleep": sleep,
        "work": work,
        "free": free,
    }

    for idx, unit in enumerate(units):
        context = _schedule_context(unit.kind, threat)
        for rule in weights.values():
            if not isinstance(rule, dict):
                continue
            rule_when = rule.get("when", {})
            if rule_when and (not isinstance(rule_when, dict) or not _rule_matches(rule_when, context)):
                continue
            start = rule.get("start")
            end_inclusive = rule.get("end_inclusive")
            activity = rule.get("activity")
            weight = rule.get("weight")
            vars_for_activity = activity_map.get(activity)
            if not isinstance(start, int) or not isinstance(end_inclusive, int) or not isinstance(weight, int) or vars_for_activity is None:
                continue
            for hour in range(start, end_inclusive + 1):
                objective_terms.append(weight * vars_for_activity[idx, hour])
    return objective_terms


def build_plan(snapshot: FactionSnapshot) -> PlanResponse:
    model = cp_model.CpModel()

    build_vars = {
        kind: model.NewBoolVar(f"build_{kind.value}")
        for kind in BUILD_OPTIONS[snapshot.faction_kind]
    }
    train_vars = {
        kind: model.NewIntVar(0, 6, f"train_{kind.value}")
        for kind in TRAIN_OPTIONS[snapshot.faction_kind]
    }

    model.Add(sum(build_vars.values()) <= max(snapshot.target_build_slots, 0))

    available_pawns = sum(1 for unit in snapshot.units if unit.kind == UnitKind.PAWN.value)
    specialist_budget = max(available_pawns - 1, 0)
    if specialist_budget <= 0:
        for var in train_vars.values():
            model.Add(var == 0)
    else:
        model.Add(sum(train_vars.values()) <= specialist_budget)

    _add_resource_constraints(model, snapshot, build_vars, train_vars)
    _add_building_prerequisites(model, snapshot, build_vars, train_vars)

    objective_terms: list[cp_model.LinearExprT] = []
    for kind, var in build_vars.items():
        objective_terms.append(_build_score(snapshot, kind) * var)
    for kind, var in train_vars.items():
        objective_terms.append(_train_score(snapshot, kind) * var)

    model.Maximize(sum(objective_terms))

    solver = cp_model.CpSolver()
    solver.parameters.max_time_in_seconds = 0.08
    solver.parameters.num_search_workers = 8
    status = solver.Solve(model)

    if status not in (cp_model.OPTIMAL, cp_model.FEASIBLE):
        return _fallback_response(snapshot)

    build_actions = [
        BuildAction(
            building_kind=kind,
            priority=_build_score(snapshot, kind),
            rationale=_build_rationale(snapshot, kind),
        )
        for kind, var in build_vars.items()
        if solver.Value(var) > 0
    ]
    train_actions = [
        TrainAction(
            unit_kind=kind,
            count=solver.Value(var),
            priority=_train_score(snapshot, kind),
            rationale=_train_rationale(snapshot, kind),
        )
        for kind, var in train_vars.items()
        if solver.Value(var) > 0
    ]

    command_actions = _command_actions(snapshot, build_actions)
    summary = _build_summary(snapshot, build_actions, train_actions, command_actions)
    return PlanResponse(
        summary=summary,
        build_actions=build_actions,
        train_actions=train_actions,
        command_actions=command_actions,
    )


def build_schedule_plan(snapshot: FactionSnapshot) -> SchedulePlanResponse:
    threat = snapshot.threat.hostile_power_nearby + snapshot.threat.buildings_under_attack * 30
    units = [unit for unit in snapshot.units if unit.npc_id is not None]
    model = cp_model.CpModel()

    sleep: dict[tuple[int, int], cp_model.IntVar] = {}
    work: dict[tuple[int, int], cp_model.IntVar] = {}
    free: dict[tuple[int, int], cp_model.IntVar] = {}

    for idx, unit in enumerate(units):
        for hour in range(24):
            sleep[idx, hour] = model.NewBoolVar(f"sleep_{unit.npc_id}_{hour}")
            work[idx, hour] = model.NewBoolVar(f"work_{unit.npc_id}_{hour}")
            free[idx, hour] = model.NewBoolVar(f"free_{unit.npc_id}_{hour}")
            model.Add(sleep[idx, hour] + work[idx, hour] + free[idx, hour] == 1)

        model.Add(sum(sleep[idx, hour] for hour in range(24)) >= _min_sleep_hours(unit.rest))
        model.Add(sum(free[idx, hour] for hour in range(24)) >= _min_free_hours(unit.kind))

        for hour in range(0, 6):
            model.Add(sleep[idx, hour] == 1)
        for hour in range(22, 24):
            model.Add(sleep[idx, hour] == 1)

        _apply_role_work_requirements(model, work, idx, unit.kind, threat)

    bed_capacity = max(snapshot.capacities.sleep_beds, 1)
    for hour in range(24):
        model.Add(sum(sleep[idx, hour] for idx in range(len(units))) <= bed_capacity)

    ranged_capacity = max(snapshot.capacities.ranged_training_slots, 0)
    melee_capacity = max(snapshot.capacities.melee_training_slots, 0)
    support_capacity = max(snapshot.capacities.support_training_slots, 0)
    for hour in range(8, 18):
        if ranged_capacity >= 0:
            model.Add(
                sum(
                    work[idx, hour]
                    for idx, unit in enumerate(units)
                    if unit.kind == UnitKind.ARCHER
                )
                <= max(ranged_capacity, 0)
            )
        if melee_capacity >= 0:
            model.Add(
                sum(
                    work[idx, hour]
                    for idx, unit in enumerate(units)
                    if unit.kind in (UnitKind.LANCER, UnitKind.WARRIOR)
                )
                <= max(melee_capacity, 0)
            )
        if support_capacity >= 0:
            model.Add(
                sum(
                    work[idx, hour]
                    for idx, unit in enumerate(units)
                    if unit.kind == UnitKind.MONK
                )
                <= max(support_capacity, 0)
            )

    objective_terms = _schedule_objective_terms(sleep, work, free, units, threat)

    model.Maximize(sum(objective_terms))

    solver = cp_model.CpSolver()
    solver.parameters.max_time_in_seconds = 0.08
    solver.parameters.num_search_workers = 8
    status = solver.Solve(model)

    npc_schedules: list[NpcSchedulePlan] = []
    for idx, unit in enumerate(units):
        if status not in (cp_model.OPTIMAL, cp_model.FEASIBLE):
            hours = _fallback_schedule(unit.kind)
            rationale = "Fallback schedule used because the optimization model did not converge in time."
        else:
            hours = []
            for hour in range(24):
                if solver.Value(sleep[idx, hour]):
                    hours.append(ScheduleActivity.SLEEP)
                elif solver.Value(free[idx, hour]):
                    hours.append(ScheduleActivity.FREE)
                else:
                    hours.append(ScheduleActivity.WORK)
            rationale = _schedule_rationale(unit.kind, threat)

        npc_schedules.append(
            NpcSchedulePlan(
                npc_id=unit.npc_id,
                hours=hours,
                rationale=rationale,
            )
        )

    return SchedulePlanResponse(
        summary=f"{str(snapshot.faction_kind).capitalize()} faction schedule plan",
        npc_schedules=npc_schedules,
    )


def _add_resource_constraints(
    model: cp_model.CpModel,
    snapshot: FactionSnapshot,
    build_vars: dict[BuildingKind, cp_model.IntVar],
    train_vars: dict[UnitKind, cp_model.IntVar],
) -> None:
    resources = snapshot.resources
    model.Add(
        sum(BUILD_COSTS[kind].food * var for kind, var in build_vars.items())
        + sum(TRAIN_COSTS[kind].food * var for kind, var in train_vars.items())
        <= resources.food
    )
    model.Add(
        sum(BUILD_COSTS[kind].wood * var for kind, var in build_vars.items())
        + sum(TRAIN_COSTS[kind].wood * var for kind, var in train_vars.items())
        <= resources.wood
    )
    model.Add(
        sum(BUILD_COSTS[kind].stone * var for kind, var in build_vars.items())
        + sum(TRAIN_COSTS[kind].stone * var for kind, var in train_vars.items())
        <= resources.stone
    )
    model.Add(
        sum(BUILD_COSTS[kind].gold * var for kind, var in build_vars.items())
        + sum(TRAIN_COSTS[kind].gold * var for kind, var in train_vars.items())
        <= resources.gold
    )


def _add_building_prerequisites(
    model: cp_model.CpModel,
    snapshot: FactionSnapshot,
    build_vars: dict[BuildingKind, cp_model.IntVar],
    train_vars: dict[UnitKind, cp_model.IntVar],
) -> None:
    building_counts: dict[str, int] = {}
    for building in snapshot.buildings:
        if building.active and building.hp_ratio > 0.0:
            building_counts[building.kind] = building_counts.get(building.kind, 0) + 1

    has_archery = building_counts.get(BuildingKind.ARCHERY.value, 0) > 0
    has_barracks = building_counts.get(BuildingKind.BARRACKS.value, 0) > 0
    has_monastery = building_counts.get(BuildingKind.MONASTERY.value, 0) > 0
    has_garden = building_counts.get(BuildingKind.GARDEN.value, 0) > 0
    has_house = (
        building_counts.get(BuildingKind.HOUSE.value, 0) > 0
        or building_counts.get(BuildingKind.ORC_HOUSE.value, 0) > 0
    )

    if snapshot.faction_kind == FactionKind.HUMAN:
        if not has_archery:
            model.Add(train_vars[UnitKind.ARCHER] == 0)

        if not has_barracks:
            model.Add(train_vars[UnitKind.LANCER] == 0)
            model.Add(train_vars[UnitKind.WARRIOR] == 0)

        if not has_monastery:
            model.Add(train_vars[UnitKind.MONK] == 0)

    if not has_house:
        house_key = BuildingKind.HOUSE if snapshot.faction_kind == FactionKind.HUMAN else BuildingKind.ORC_HOUSE
        if house_key in build_vars:
            for var in train_vars.values():
                model.Add(var <= build_vars[house_key] * 2)

def _build_score(snapshot: FactionSnapshot, kind: BuildingKind) -> int:
    building_counts: dict[str, int] = {}
    for building in snapshot.buildings:
        if building.active and building.hp_ratio > 0.0:
            building_counts[building.kind] = building_counts.get(building.kind, 0) + 1

    wounded = snapshot.threat.wounded_allies
    yaml_score = _score_from_yaml(BUILD_SCORE_RULES_PATH, kind.value, _build_score_context(snapshot, building_counts))
    if yaml_score is not None:
        return yaml_score
    return 40


def _train_score(snapshot: FactionSnapshot, kind: UnitKind) -> int:
    yaml_score = _score_from_yaml(TRAIN_SCORE_RULES_PATH, kind.value, _train_score_context(snapshot))
    if yaml_score is not None:
        return yaml_score
    return 30


def _build_rationale(snapshot: FactionSnapshot, kind: BuildingKind) -> str:
    yaml_rationale = _rationale_from_yaml(BUILD_RATIONALES_PATH, kind.value)
    if yaml_rationale is not None:
        return yaml_rationale
    return "Improve the faction's strategic position."


def _train_rationale(snapshot: FactionSnapshot, kind: UnitKind) -> str:
    yaml_rationale = _rationale_from_yaml(TRAIN_RATIONALES_PATH, kind.value)
    if yaml_rationale is not None:
        return yaml_rationale
    return "Improve force composition."


def _command_actions(snapshot: FactionSnapshot, build_actions: list[BuildAction]) -> list[CommandAction]:
    actions = _command_actions_from_yaml(snapshot)
    economy_action = _economy_command_action(snapshot, build_actions)
    if economy_action is not None:
        actions.append(economy_action)
    if actions:
        return actions
    return [
        CommandAction(
            command="hold",
            priority=80,
            rationale="No urgent crisis detected; keep units in a stable defensive posture.",
        ),
        CommandAction(
            command="regroup",
            priority=65,
            rationale="Preserve cohesion until the next build and training cycle completes.",
        ),
    ]


def _combat_units(snapshot: FactionSnapshot) -> int:
    combat_kinds = {
        UnitKind.ARCHER.value,
        UnitKind.LANCER.value,
        UnitKind.WARRIOR.value,
        UnitKind.BARREL.value,
        UnitKind.TNT.value,
        UnitKind.TORCH.value,
    }
    return sum(1 for unit in snapshot.units if unit.kind in combat_kinds)


def _build_summary(
    snapshot: FactionSnapshot,
    build_actions: list[BuildAction],
    train_actions: list[TrainAction],
    command_actions: list[CommandAction],
) -> str:
    parts = [f"{str(snapshot.faction_kind).capitalize()} faction plan"]
    if build_actions:
        parts.append(f"build {', '.join(action.building_kind for action in build_actions)}")
    if train_actions:
        parts.append(
            "train "
            + ", ".join(f"{action.count}x {action.unit_kind}" for action in train_actions)
        )
    if command_actions:
        parts.append(f"primary command: {command_actions[0].command}")
    return " | ".join(parts)


def _fallback_response(snapshot: FactionSnapshot) -> PlanResponse:
    return PlanResponse(
        summary=f"{str(snapshot.faction_kind).capitalize()} faction fallback plan",
        command_actions=[
            CommandAction(
                command="hold",
                priority=100,
                rationale="Planner could not find a feasible optimization result in time; preserve the current position.",
            )
        ],
    )
def _fallback_schedule(kind: UnitKind) -> list[ScheduleActivity]:
    hours = [ScheduleActivity.WORK] * 24
    for hour in list(range(0, 8)):
        hours[hour] = ScheduleActivity.SLEEP
    if kind in (UnitKind.PAWN, UnitKind.MONK):
        for hour in (19, 20):
            hours[hour] = ScheduleActivity.FREE
    else:
        hours[19] = ScheduleActivity.FREE
    return hours
