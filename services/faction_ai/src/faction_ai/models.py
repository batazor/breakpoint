from __future__ import annotations

from enum import StrEnum
from typing import Literal

from pydantic import BaseModel, Field, ConfigDict


class FactionKind(StrEnum):
    HUMAN = "human"
    ORC = "orc"


class BuildingKind(StrEnum):
    HOUSE = "house"
    TENT = "tent"
    GARDEN = "garden"
    ORC_HOUSE = "orc_house"
    ORC_TOWER = "orc_tower"
    ARCHERY = "archery"
    BARRACKS = "barracks"
    CASTLE = "castle"
    MONASTERY = "monastery"
    TOWER = "tower"


class UnitKind(StrEnum):
    PAWN = "pawn"
    ARCHER = "archer"
    LANCER = "lancer"
    WARRIOR = "warrior"
    MONK = "monk"
    BARREL = "barrel"
    TNT = "tnt"
    TORCH = "torch"


class ResourceStock(BaseModel):
    food: int = Field(ge=0, default=0)
    wood: int = Field(ge=0, default=0)
    stone: int = Field(ge=0, default=0)
    gold: int = Field(ge=0, default=0)


class BuildingState(BaseModel):
    kind: BuildingKind
    level: int = Field(ge=1, default=1)
    hp_ratio: float = Field(ge=0.0, le=1.0, default=1.0)
    active: bool = True


class UnitState(BaseModel):
    npc_id: int | None = Field(default=None, ge=0)
    kind: UnitKind
    hp_ratio: float = Field(ge=0.0, le=1.0, default=1.0)
    sleeping: bool = False
    stationed: bool = False
    rest: float = Field(ge=0.0, le=100.0, default=100.0)


class ThreatState(BaseModel):
    hostile_power_nearby: int = Field(ge=0, default=0)
    buildings_under_attack: int = Field(ge=0, default=0)
    wounded_allies: int = Field(ge=0, default=0)


class FactionCapacities(BaseModel):
    sleep_beds: int = Field(ge=0, default=0)
    ranged_training_slots: int = Field(ge=0, default=0)
    melee_training_slots: int = Field(ge=0, default=0)
    support_training_slots: int = Field(ge=0, default=0)


class FactionSnapshot(BaseModel):
    model_config = ConfigDict(use_enum_values=True)

    faction_id: int = Field(ge=0)
    faction_kind: FactionKind
    tick: int = Field(ge=0, default=0)
    resources: ResourceStock
    buildings: list[BuildingState] = Field(default_factory=list)
    units: list[UnitState] = Field(default_factory=list)
    threat: ThreatState = Field(default_factory=ThreatState)
    capacities: FactionCapacities = Field(default_factory=FactionCapacities)
    target_build_slots: int = Field(
        ge=0,
        default=1,
        description="How many new construction sites may be scheduled right now.",
    )
    idle_builder_slots: int = Field(
        ge=0,
        default=1,
        description="How many build-capable pawns are free for new tasks.",
    )


class BuildAction(BaseModel):
    type: Literal["build"] = "build"
    building_kind: BuildingKind
    priority: int = Field(ge=0, default=100)
    rationale: str


class TrainAction(BaseModel):
    type: Literal["train"] = "train"
    unit_kind: UnitKind
    count: int = Field(ge=1, default=1)
    priority: int = Field(ge=0, default=100)
    rationale: str


class CommandAction(BaseModel):
    type: Literal["command"] = "command"
    command: Literal[
        "hold",
        "raid",
        "defend",
        "recover",
        "garrison_towers",
        "regroup",
        "gather_food",
        "gather_wood",
        "gather_stone",
    ]
    priority: int = Field(ge=0, default=100)
    rationale: str


class PlanResponse(BaseModel):
    model_config = ConfigDict(use_enum_values=True)

    summary: str
    build_actions: list[BuildAction] = Field(default_factory=list)
    train_actions: list[TrainAction] = Field(default_factory=list)
    command_actions: list[CommandAction] = Field(default_factory=list)


class ScheduleActivity(StrEnum):
    SLEEP = "sleep"
    WORK = "work"
    FREE = "free"


class NpcSchedulePlan(BaseModel):
    npc_id: int = Field(ge=0)
    hours: list[ScheduleActivity] = Field(min_length=24, max_length=24)
    rationale: str


class SchedulePlanResponse(BaseModel):
    model_config = ConfigDict(use_enum_values=True)

    summary: str
    npc_schedules: list[NpcSchedulePlan] = Field(default_factory=list)


class DescriptionSubjectType(StrEnum):
    NPC = "npc"
    FACTION = "faction"


class SubjectHistoryEvent(BaseModel):
    tick: int | None = Field(default=None, ge=0)
    title: str = Field(min_length=1, max_length=120)
    details: str = Field(min_length=1, max_length=400)
    impact: Literal["positive", "negative", "mixed", "neutral"] = "neutral"


class DescriptionRequest(BaseModel):
    model_config = ConfigDict(use_enum_values=True)

    subject_type: DescriptionSubjectType
    subject_name: str = Field(min_length=1, max_length=80)
    faction_name: str | None = Field(default=None, max_length=80)
    faction_kind: FactionKind | None = None
    traits: list[str] = Field(default_factory=list, max_length=16)
    stats: dict[str, str | int | float | bool] = Field(default_factory=dict)
    relationships: dict[str, str | int | float | bool] = Field(default_factory=dict)
    history_events: list[SubjectHistoryEvent] = Field(default_factory=list, max_length=24)
    mood: float = Field(default=0.0, ge=-100.0, le=100.0, description="NPC mood: -100 (sad) to 100 (happy)")
    writing_style: Literal["brief", "flavor", "report"] = "flavor"
    max_new_tokens: int = Field(default=180, ge=32, le=512)


class DescriptionResponse(BaseModel):
    description: str
    model: str


class DescriptionStreamDelta(BaseModel):
    event: Literal["delta"] = "delta"
    delta: str


class DescriptionStreamFinal(BaseModel):
    event: Literal["final"] = "final"
    description: str
    model: str
