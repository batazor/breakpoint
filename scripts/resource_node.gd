class_name ResourceNode
extends RefCounted

enum ResourceType {
	TREE,
	STONE,
	FOOD,
	BUSH,
	MEAT,
}

var type: int
var amount: int
var walkable: bool


func _init(p_type: int, p_amount: int) -> void:
	type = p_type
	amount = maxi(0, p_amount)
	walkable = is_type_walkable(type)


func get_resource_type() -> int:
	return type


func get_amount() -> int:
	return amount


func is_depleted() -> bool:
	return amount <= 0


## Забирает до amount единиц. Возвращает фактически забранное количество.
func harvest(requested: int) -> int:
	var taken := mini(requested, amount)
	amount -= taken
	return taken


func is_walkable() -> bool:
	return walkable


static func is_type_walkable(p_type: int) -> bool:
	return p_type == ResourceType.FOOD or p_type == ResourceType.MEAT


static func type_name(p_type: int) -> String:
	match p_type:
		ResourceType.TREE:
			return "TREE"
		ResourceType.STONE:
			return "STONE"
		ResourceType.FOOD:
			return "FOOD"
		ResourceType.BUSH:
			return "BUSH"
		ResourceType.MEAT:
			return "MEAT"
		_:
			return "UNKNOWN"


static func harvest_yield_type(p_type: int) -> int:
	if p_type == ResourceType.BUSH:
		return ResourceType.TREE
	if p_type == ResourceType.MEAT:
		return ResourceType.FOOD
	return p_type
