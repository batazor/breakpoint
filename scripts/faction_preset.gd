class_name FactionPresetData
extends Resource

@export var preset_id: StringName = &""
@export var display_role: String = ""
@export var build_interval_seconds: float = 75.0
@export var build_search_radius: int = 8
@export var max_buildings: int = 7
@export var build_plan: Array[Dictionary] = []
@export var diplomacy_interval_seconds: float = 95.0
@export var can_offer_quests: bool = true
@export var quest_offer_min_relation: int = 50
@export var can_send_aid: bool = true
@export var aid_min_relation: int = 80
@export var aid_player_food_threshold: int = 6
@export var aid_min_own_food: int = 12
@export var aid_food_amount: int = 4
@export var embargo_below_relation: int = 20


func get_build_plan() -> Array[Dictionary]:
	return build_plan.duplicate(true)
