class_name FactionManagerData
extends Resource

const ResourceNodeData := preload("res://scripts/resource_node.gd")
const FactionNameLibraryData := preload("res://scripts/faction_name_library.gd")

const NO_SELECTION: Vector2i = Vector2i(-1, -1)
const DEFAULT_RELATION_VALUE: int = 50

var _tents: Dictionary = {}
var _tent_storage_by_faction: Dictionary = {}
var _faction_names: Dictionary = {}
var _faction_relations: Dictionary = {}
var _trade_unlocks: Dictionary = {}


func reset(factions: Array[int], rng: RandomNumberGenerator) -> void:
	_tents.clear()
	_tent_storage_by_faction.clear()
	_faction_names.clear()
	_faction_relations.clear()
	_trade_unlocks.clear()

	var generated_names: Array[String] = FactionNameLibraryData.new().generate_unique_names(factions.size(), rng)
	for index: int in range(factions.size()):
		var faction: int = factions[index]
		_faction_names[faction] = generated_names[index] if index < generated_names.size() else "Колония %d" % (faction + 1)
		_tents[faction] = NO_SELECTION
		_tent_storage_by_faction[faction] = _create_empty_tent_storage()
		_trade_unlocks[faction] = false
		_faction_relations[faction] = {}

	for faction_a: int in factions:
		for faction_b: int in factions:
			if faction_a == faction_b:
				continue
			_faction_relations[faction_a][faction_b] = DEFAULT_RELATION_VALUE


func get_all_tent_coords() -> Dictionary:
	return _tents.duplicate()


func get_tent_coords(faction: int) -> Vector2i:
	return _tents.get(faction, NO_SELECTION)


func set_tent_coords(faction: int, coords: Vector2i) -> void:
	_tents[faction] = coords


func get_tent_faction_at(coords: Vector2i) -> int:
	for faction_variant: Variant in _tents.keys():
		var faction: int = int(faction_variant)
		if _tents.get(faction, NO_SELECTION) == coords:
			return faction
	return -1


func get_storage_amount(faction: int, resource_type: int) -> int:
	var storage: Dictionary = _tent_storage_by_faction.get(faction, {})
	return int(storage.get(resource_type, 0))


func get_storage_snapshot(faction: int) -> Dictionary:
	var storage: Dictionary = _tent_storage_by_faction.get(faction, _create_empty_tent_storage())
	return storage.duplicate()


func add_to_storage(faction: int, resource_type: int, amount: int, capacity_per_resource: int) -> int:
	var storage: Dictionary = _tent_storage_by_faction.get(faction, _create_empty_tent_storage())
	_tent_storage_by_faction[faction] = storage
	var current: int = int(storage.get(resource_type, 0))
	var added: int = mini(amount, capacity_per_resource - current)
	storage[resource_type] = current + added
	return added


func remove_from_storage(faction: int, resource_type: int, amount: int) -> int:
	var storage: Dictionary = _tent_storage_by_faction.get(faction, _create_empty_tent_storage())
	_tent_storage_by_faction[faction] = storage
	var current: int = int(storage.get(resource_type, 0))
	var removed: int = mini(amount, current)
	storage[resource_type] = current - removed
	return removed


func get_faction_name(faction: int) -> String:
	return String(_faction_names.get(faction, "Колония"))


func get_relation(faction_a: int, faction_b: int) -> int:
	var relations: Dictionary = _faction_relations.get(faction_a, {})
	return int(relations.get(faction_b, DEFAULT_RELATION_VALUE))


func change_relation(faction_a: int, faction_b: int, delta: int, relation_min: int, relation_max: int) -> int:
	if faction_a == faction_b:
		return get_relation(faction_a, faction_b)

	var new_value: int = clampi(get_relation(faction_a, faction_b) + delta, relation_min, relation_max)
	var reverse_value: int = clampi(get_relation(faction_b, faction_a) + delta, relation_min, relation_max)
	var relations_a: Dictionary = _faction_relations.get(faction_a, {})
	var relations_b: Dictionary = _faction_relations.get(faction_b, {})
	relations_a[faction_b] = new_value
	relations_b[faction_a] = reverse_value
	_faction_relations[faction_a] = relations_a
	_faction_relations[faction_b] = relations_b
	return new_value


func is_trade_unlocked(faction: int) -> bool:
	return bool(_trade_unlocks.get(faction, false))


func set_trade_unlocked(faction: int, unlocked: bool) -> void:
	_trade_unlocks[faction] = unlocked


func _create_empty_tent_storage() -> Dictionary:
	return {
		ResourceNodeData.ResourceType.TREE: 0,
		ResourceNodeData.ResourceType.STONE: 0,
		ResourceNodeData.ResourceType.FOOD: 0,
	}
