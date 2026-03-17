class_name Unit
extends Node2D

const ResourceNodeData := preload("res://scripts/resource_node.gd")

enum Facing {
	WEST,
	SOUTH,
	EAST,
	NORTH,
}

enum Faction {
	COLONY_PLAYER,
	COLONY_OTHER,
}

const SETTLER_TEXTURES: Array[Texture2D] = [
	preload("res://assets/units/settlers/render/settler_4dir_render.png"),
	preload("res://assets/units/settlers/render/settler_4dir_variant_render.png"),
]
const SETTLER_INFO_PATHS: Array[String] = [
	"res://assets/units/settlers/render/settler_4dir_render.info.json",
	"res://assets/units/settlers/render/settler_4dir_variant_render.info.json",
]
const DEFAULT_FACING: int = Facing.SOUTH
const FRAME_SIZE: Vector2 = Vector2(128.0, 64.0)
const FOOT_ANCHOR: Vector2 = Vector2(0.0, -4.0)
const TOOL_HAMMER: StringName = &"hammer"
const TOOL_WAR_PICK: StringName = &"war_pick"
const TOOL_SWORD: StringName = &"sword"
const TOOL_PICKAXE: StringName = &"pickaxe"
const SLOT_PRIMARY: StringName = &"slot_primary"
const SLOT_SECONDARY: StringName = &"slot_secondary"
const SLOT_UTILITY: StringName = &"slot_utility"
const EQUIPMENT_SLOT_ORDER: Array[StringName] = [SLOT_PRIMARY, SLOT_SECONDARY, SLOT_UTILITY]
const EQUIPMENT_SLOT_TITLES: Dictionary = {
	SLOT_PRIMARY: "Слот 1",
	SLOT_SECONDARY: "Слот 2",
	SLOT_UTILITY: "Слот 3",
}
const TOOL_DEFINITIONS: Dictionary = {
	TOOL_HAMMER: {
		"name": "Молоток",
		"description": "+10% к добыче дерева, +1 к переноске.",
		"icon_path": "res://assets/tools/tool_hammer.png",
	},
	TOOL_WAR_PICK: {
		"name": "Боевой киркомолот",
		"description": "+10% к шансу поимки овцы.",
		"icon_path": "res://assets/tools/tool_war_pick.png",
	},
	TOOL_SWORD: {
		"name": "Меч",
		"description": "+15% к шансу поимки овцы.",
		"icon_path": "res://assets/tools/tool_sword.png",
	},
	TOOL_PICKAXE: {
		"name": "Кирка",
		"description": "+20% к добыче камня.",
		"icon_path": "res://assets/tools/tool_pickaxe.png",
	},
}

@export var move_speed: float = 120.0

@onready var sprite: Sprite2D = $Sprite2D
@onready var _beehave_tree: Node = $BeehaveTree

## Заполняется World при спавне — нужен для Beehave.
var world_grid: WorldGrid = null
var terrain_layer: TileMapLayer = null
var visual_offset: Vector2 = Vector2.ZERO
var world: Node = null

## Инвентарь: ResourceType -> количество. Макс 10 за поход.
const MAX_CARRY: int = 10
const MAX_HEALTH: int = 100

var inventory: Dictionary = {}
var display_name: String = "Поселенец"
var description: String = "Надежный участник лагеря."
var traits: Array = []
var equipment_slots: Dictionary = {}
var settler_data: SettlerData = null
var faction: int = Faction.COLONY_PLAYER
var grid_position: Vector2i = Vector2i.ZERO
var facing: int = DEFAULT_FACING

var _frame_rects: Array[Rect2i] = []
var _frame_offsets: Array[Vector2] = []
var _move_path: Array[Vector2i] = []
var _move_path_index: int = 0
var _terrain_layer: TileMapLayer = null
var _visual_offset: Vector2 = Vector2.ZERO
var _external_task_active: bool = false
var _settler_variant: int = 0


func _init() -> void:
	_clear_equipment_slots()


func set_settler_variant(index: int) -> void:
	_settler_variant = clampi(index, 0, SETTLER_TEXTURES.size() - 1)


func set_faction(new_faction: int) -> void:
	faction = new_faction


func get_faction() -> int:
	return faction


func set_settler_data(data: SettlerData) -> void:
	settler_data = data
	if data == null:
		return

	display_name = data.display_name
	description = data.description
	traits = data.traits.duplicate()
	_clear_equipment_slots()
	for slot_index in range(mini(EQUIPMENT_SLOT_ORDER.size(), data.starting_equipment.size())):
		equip_tool(EQUIPMENT_SLOT_ORDER[slot_index], StringName(str(data.starting_equipment[slot_index])))


func _ready() -> void:
	_load_frame_rects()
	sprite.centered = true
	sprite.texture = SETTLER_TEXTURES[_settler_variant]
	sprite.region_enabled = true
	set_facing(DEFAULT_FACING)


func _process(delta: float) -> void:
	if _terrain_layer == null or _move_path_index >= _move_path.size():
		return

	var target_cell: Vector2i = _move_path[_move_path_index]
	var target_world: Vector2 = _terrain_layer.map_to_local(target_cell) + _visual_offset
	var step_distance: float = move_speed * delta
	var to_target: Vector2 = target_world - position

	if to_target.length() <= step_distance:
		position = target_world
		grid_position = target_cell
		_move_path_index += 1
		if _move_path_index < _move_path.size():
			_set_facing_toward(_move_path[_move_path_index])
	else:
		position += to_target.normalized() * step_distance
		_set_facing_toward(target_cell)


func set_grid_position(coords: Vector2i) -> void:
	grid_position = coords


func is_moving() -> bool:
	return _move_path.size() > 0 and _move_path_index < _move_path.size()


func move_along_path(path: Array[Vector2i], path_terrain_layer: TileMapLayer, path_visual_offset: Vector2) -> void:
	if path.is_empty():
		return
	_move_path = path
	_move_path_index = 0
	_terrain_layer = path_terrain_layer
	_visual_offset = path_visual_offset
	if _move_path.size() > 0 and _move_path[0] == grid_position:
		_move_path_index = 1


func begin_external_task() -> void:
	_external_task_active = true
	if _beehave_tree != null:
		_beehave_tree.process_mode = Node.PROCESS_MODE_DISABLED


func end_external_task() -> void:
	_external_task_active = false
	if _beehave_tree != null:
		_beehave_tree.process_mode = Node.PROCESS_MODE_INHERIT


func is_external_task_active() -> bool:
	return _external_task_active


func set_hovered(is_hovered: bool) -> void:
	sprite.modulate = Color(1.18, 1.18, 1.18, 1.0) if is_hovered else Color.WHITE


func has_inventory() -> bool:
	for _k in inventory:
		if inventory[_k] > 0:
			return true
	return false


func add_to_inventory(rtype: int, amount: int) -> void:
	inventory[rtype] = inventory.get(rtype, 0) + amount


func get_inventory(rtype: int) -> int:
	return inventory.get(rtype, 0)


func clear_inventory() -> void:
	inventory.clear()


func get_max_carry_capacity() -> int:
	var capacity: int = MAX_CARRY
	if has_trait("Снабженец"):
		capacity += 2
	if _has_equipped_tool(TOOL_HAMMER):
		capacity += 1
	return capacity


func get_carry_space() -> int:
	var total: int = 0
	for _k in inventory:
		total += inventory[_k]
	return get_max_carry_capacity() - total


func get_inventory_summary() -> String:
	var parts: PackedStringArray = []
	for rtype in [ResourceNodeData.ResourceType.TREE, ResourceNodeData.ResourceType.STONE, ResourceNodeData.ResourceType.FOOD, ResourceNodeData.ResourceType.MEAT]:
		var amount: int = get_inventory(rtype)
		if amount > 0:
			parts.append("%s %d" % [_resource_display_name(rtype), amount])
	return "Пусто" if parts.is_empty() else ", ".join(parts)


func has_trait(trait_name: String) -> bool:
	return trait_name in traits


func get_traits_list() -> Array:
	return traits.duplicate()


func get_display_name() -> String:
	return display_name


func get_description() -> String:
	return description


func get_gather_request_amount(resource_node_type: int, base_amount: int) -> int:
	var requested: int = int(ceil(float(base_amount) * _gather_multiplier_for_resource(resource_node_type)))
	return maxi(1, mini(requested, get_carry_space()))


func get_hunt_success_bonus() -> float:
	var bonus: float = 0.0
	if has_trait("Охотник"):
		bonus += 0.10
	if _has_equipped_tool(TOOL_WAR_PICK):
		bonus += 0.10
	if _has_equipped_tool(TOOL_SWORD):
		bonus += 0.15
	return bonus


func get_equipped_tool(slot_id: StringName) -> StringName:
	return StringName(str(equipment_slots.get(slot_id, "")))


func equip_tool(slot_id: StringName, tool_id: StringName) -> void:
	if not EQUIPMENT_SLOT_ORDER.has(slot_id):
		return
	if not tool_id.is_empty() and not TOOL_DEFINITIONS.has(tool_id):
		return

	for candidate_slot: StringName in EQUIPMENT_SLOT_ORDER:
		if candidate_slot != slot_id and get_equipped_tool(candidate_slot) == tool_id:
			equipment_slots[candidate_slot] = StringName()

	equipment_slots[slot_id] = tool_id


func clear_equipped_tool(slot_id: StringName) -> void:
	if EQUIPMENT_SLOT_ORDER.has(slot_id):
		equipment_slots[slot_id] = StringName()


func get_portrait_texture() -> Texture2D:
	var portrait := AtlasTexture.new()
	portrait.atlas = SETTLER_TEXTURES[_settler_variant]
	if Facing.SOUTH < _frame_rects.size():
		portrait.region = _frame_rects[Facing.SOUTH]
	elif not _frame_rects.is_empty():
		portrait.region = _frame_rects[0]
	return portrait


func get_health() -> int:
	if _beehave_tree == null:
		return MAX_HEALTH
	var bb: Variant = _beehave_tree.get("blackboard")
	if bb == null or not bb.has_method("get_value"):
		return MAX_HEALTH
	return bb.get_value("health", MAX_HEALTH)


func set_facing(new_facing: int) -> void:
	facing = clampi(new_facing, Facing.WEST, Facing.NORTH)
	if _frame_rects.is_empty():
		return

	sprite.region_rect = _frame_rects[facing]
	if facing < _frame_offsets.size():
		sprite.offset = _frame_offsets[facing]


static func get_equipment_slot_ids() -> Array[StringName]:
	return EQUIPMENT_SLOT_ORDER.duplicate()


static func get_equipment_slot_title(slot_id: StringName) -> String:
	return String(EQUIPMENT_SLOT_TITLES.get(slot_id, "Слот"))


static func get_available_tool_ids() -> Array[StringName]:
	return [StringName(), TOOL_HAMMER, TOOL_WAR_PICK, TOOL_SWORD, TOOL_PICKAXE]


static func get_tool_definition(tool_id: StringName) -> Dictionary:
	if tool_id.is_empty():
		return {
			"name": "Пусто",
			"description": "Свободный слот.",
			"icon": null,
		}
	var definition: Dictionary = TOOL_DEFINITIONS.get(tool_id, {}).duplicate()
	if definition.has("icon_path"):
		definition["icon"] = load(String(definition.get("icon_path", "")))
	return definition


func _set_facing_toward(target_cell: Vector2i) -> void:
	var d: Vector2i = target_cell - grid_position
	if d.x < 0:
		set_facing(Facing.WEST)
	elif d.x > 0:
		set_facing(Facing.EAST)
	elif d.y < 0:
		set_facing(Facing.NORTH)
	elif d.y > 0:
		set_facing(Facing.SOUTH)


func _load_frame_rects() -> void:
	_frame_rects.clear()
	_frame_offsets.clear()

	var info_path: String = SETTLER_INFO_PATHS[_settler_variant]
	var file := FileAccess.open(info_path, FileAccess.READ)
	if file == null:
		push_error("Failed to open settler info: %s" % info_path)
		_frame_rects.append(Rect2i(128, 0, 128, 64))
		return

	var parsed: Variant = JSON.parse_string(file.get_as_text())
	if typeof(parsed) != TYPE_DICTIONARY:
		push_error("Invalid settler info JSON: %s" % info_path)
		_frame_rects.append(Rect2i(128, 0, 128, 64))
		return

	var data: Dictionary = parsed
	var frames: Array = data.get("frames", [])
	for frame_data_variant: Variant in frames:
		if not (frame_data_variant is Dictionary):
			continue

		var frame_data: Dictionary = frame_data_variant
		_frame_rects.append(
			Rect2i(
				int(frame_data.get("x", 0)),
				int(frame_data.get("y", 0)),
				int(frame_data.get("width", 128)),
				int(frame_data.get("height", 64))
			)
		)

	if _frame_rects.is_empty():
		_frame_rects.append(Rect2i(128, 0, 128, 64))

	_build_frame_offsets()


func _build_frame_offsets() -> void:
	var image: Image = SETTLER_TEXTURES[_settler_variant].get_image()
	image.convert(Image.FORMAT_RGBA8)

	for frame_rect: Rect2i in _frame_rects:
		var frame_image: Image = image.get_region(frame_rect)
		var bbox: Rect2i = frame_image.get_used_rect()
		if bbox.size == Vector2i.ZERO:
			_frame_offsets.append(Vector2.ZERO)
			continue

		var bottom_center := Vector2(
			float(bbox.position.x) + float(bbox.size.x) * 0.5,
			float(bbox.position.y + bbox.size.y)
		)
		var centered_offset := FOOT_ANCHOR - (bottom_center - FRAME_SIZE * 0.5)
		_frame_offsets.append(Vector2(round(centered_offset.x), round(centered_offset.y)))


func _clear_equipment_slots() -> void:
	for slot_id: StringName in EQUIPMENT_SLOT_ORDER:
		equipment_slots[slot_id] = StringName()


func _has_equipped_tool(tool_id: StringName) -> bool:
	for slot_id: StringName in EQUIPMENT_SLOT_ORDER:
		if get_equipped_tool(slot_id) == tool_id:
			return true
	return false


func _gather_multiplier_for_resource(resource_node_type: int) -> float:
	var multiplier: float = 1.0
	match resource_node_type:
		ResourceNodeData.ResourceType.TREE, ResourceNodeData.ResourceType.BUSH:
			if has_trait("Лесоруб"):
				multiplier += 0.20
			if _has_equipped_tool(TOOL_HAMMER):
				multiplier += 0.10
		ResourceNodeData.ResourceType.STONE:
			if has_trait("Каменотес"):
				multiplier += 0.20
			if _has_equipped_tool(TOOL_PICKAXE):
				multiplier += 0.20
	return multiplier


func _resource_display_name(resource_type: int) -> String:
	match resource_type:
		ResourceNodeData.ResourceType.TREE:
			return "Дерево"
		ResourceNodeData.ResourceType.STONE:
			return "Камень"
		ResourceNodeData.ResourceType.FOOD:
			return "Еда"
		ResourceNodeData.ResourceType.MEAT:
			return "Мясо"
		_:
			return "Ресурс"
