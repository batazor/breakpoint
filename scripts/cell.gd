class_name Cell
extends RefCounted

const ResourceNodeData := preload("res://scripts/resource_node.gd")

enum Terrain {
	OCEAN,
	COAST,
	GRASS,
	FOREST,
	DIRT,
	SAND,
	ROCK,
}

var coords: Vector2i
var terrain: int
var height: float
var moisture: float
var walkable: bool
var resource: ResourceNodeData = null


func _init(
	p_coords: Vector2i = Vector2i.ZERO,
	p_terrain: int = Terrain.GRASS,
	p_height: float = 0.0,
	p_moisture: float = 0.0
) -> void:
	coords = p_coords
	terrain = p_terrain
	height = p_height
	moisture = p_moisture
	refresh_walkable()


func set_terrain(p_terrain: int) -> void:
	terrain = p_terrain
	refresh_walkable()


func get_coords() -> Vector2i:
	return coords


func get_terrain() -> int:
	return terrain


func set_height(p_height: float) -> void:
	height = clampf(p_height, 0.0, 1.0)


func get_height() -> float:
	return height


func set_moisture(p_moisture: float) -> void:
	moisture = clampf(p_moisture, 0.0, 1.0)


func get_moisture() -> float:
	return moisture


func set_resource(p_resource: ResourceNodeData) -> void:
	resource = p_resource
	refresh_walkable()


func get_resource() -> ResourceNodeData:
	return resource


func clear_resource() -> void:
	resource = null
	refresh_walkable()


func has_resource() -> bool:
	return resource != null


## Забирает до amount единиц с ресурса. Возвращает {type: int, taken: int} или null.
func harvest(requested: int) -> Dictionary:
	if resource == null or resource.is_depleted():
		return {}
	var rtype: int = ResourceNodeData.harvest_yield_type(resource.get_resource_type())
	var taken: int = resource.harvest(requested)
	if resource.is_depleted():
		clear_resource()
	return {"type": rtype, "taken": taken}


func is_walkable() -> bool:
	return walkable


func refresh_walkable() -> void:
	# Keep walkability derived from terrain + resource so later systems read one value.
	walkable = is_terrain_walkable(terrain) and (resource == null or resource.walkable)


static func is_terrain_walkable(p_terrain: int) -> bool:
	return p_terrain != Terrain.OCEAN


static func terrain_name(p_terrain: int) -> String:
	match p_terrain:
		Terrain.OCEAN:
			return "OCEAN"
		Terrain.COAST:
			return "COAST"
		Terrain.GRASS:
			return "GRASS"
		Terrain.FOREST:
			return "FOREST"
		Terrain.DIRT:
			return "DIRT"
		Terrain.SAND:
			return "SAND"
		Terrain.ROCK:
			return "ROCK"
		_:
			return "UNKNOWN"
