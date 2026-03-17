class_name WorldGrid
extends RefCounted

const CellData := preload("res://scripts/cell.gd")
const ResourceNodeData := preload("res://scripts/resource_node.gd")
const WorldGeneratorData := preload("res://scripts/world_generator.gd")

const DEFAULT_WIDTH: int = 50
const DEFAULT_HEIGHT: int = 50
const TREE_CHANCE_FOREST: float = 0.22
const TREE_CHANCE_GRASS: float = 0.10
const BUSH_CHANCE_FOREST: float = 0.07
const BUSH_CHANCE_GRASS: float = 0.05
const STONE_CHANCE_ROCK: float = 0.10
const STONE_CHANCE_DIRT: float = 0.05
const STONE_CHANCE_GRASS: float = 0.03
const FOOD_CHANCE_FOREST: float = 0.05
const FOOD_CHANCE_GRASS: float = 0.03
const RESOURCE_NEIGHBOR_RADIUS: int = 1
const TREE_MIN_LAND_NEIGHBORS: int = 3
const FOOD_MIN_LAND_NEIGHBORS: int = 3
const STONE_MIN_LAND_NEIGHBORS: int = 2
const RANDOM_WALKABLE_SAFETY_MULTIPLIER: int = 4
const INVALID_COORDS: Vector2i = Vector2i(-1, -1)

var width: int
var height: int
var _cells: Array[CellData] = []
var _rng: RandomNumberGenerator = RandomNumberGenerator.new()
var _generator: WorldGeneratorData = WorldGeneratorData.new()
var _world_seed: int = 0


func _init(p_width: int = DEFAULT_WIDTH, p_height: int = DEFAULT_HEIGHT) -> void:
	width = p_width
	height = p_height
	_initialize_grid()


func _initialize_grid() -> void:
	_cells.clear()
	_cells.resize(width * height)

	for y in range(height):
		for x in range(width):
			var coords := Vector2i(x, y)
			_cells[_index(coords)] = CellData.new(coords, CellData.Terrain.GRASS)


func generate_world(world_seed: int = -1) -> void:
	if world_seed >= 0:
		_world_seed = world_seed
	else:
		_rng.randomize()
		_world_seed = int(_rng.randi())

	_rng.seed = _world_seed
	_generator.world_seed = _world_seed

	generate_terrain()
	generate_resources()


func generate_terrain() -> void:
	_generator.generate_into_cells(_cells, width, height)


func generate_resources() -> void:
	for y in range(height):
		for x in range(width):
			var coords := Vector2i(x, y)
			if _has_neighboring_resource(coords, RESOURCE_NEIGHBOR_RADIUS):
				continue

			var resource: ResourceNodeData = _pick_resource_for_cell(coords)
			if resource != null:
				set_resource(coords, resource)


func is_in_bounds(coords: Vector2i) -> bool:
	return coords.x >= 0 and coords.x < width and coords.y >= 0 and coords.y < height


func get_cell(coords: Vector2i) -> CellData:
	if not is_in_bounds(coords):
		return null
	return _cells[_index(coords)]


func is_cell_walkable_for_unit(coords: Vector2i) -> bool:
	var cell: CellData = get_cell(coords)
	if cell == null or not cell.is_walkable():
		return false

	var resource: ResourceNodeData = cell.get_resource()
	return resource == null or resource.is_walkable()


func is_cell_land(coords: Vector2i) -> bool:
	var cell: CellData = get_cell(coords)
	return cell != null and CellData.is_terrain_walkable(cell.get_terrain())


func get_land_neighbors(coords: Vector2i) -> Array[Vector2i]:
	var neighbors: Array[Vector2i] = []
	for offset: Vector2i in [Vector2i(-1, 0), Vector2i(1, 0), Vector2i(0, -1), Vector2i(0, 1)]:
		var candidate: Vector2i = coords + offset
		if is_in_bounds(candidate) and is_cell_land(candidate):
			neighbors.append(candidate)
	return neighbors


func collect_landmass(start: Vector2i) -> Array[Vector2i]:
	if not is_in_bounds(start) or not is_cell_land(start):
		return []

	var queue: Array[Vector2i] = [start]
	var visited: Dictionary = {start: true}
	var out: Array[Vector2i] = []

	while not queue.is_empty():
		var current: Vector2i = queue.pop_front()
		out.append(current)
		for neighbor: Vector2i in get_land_neighbors(current):
			if visited.has(neighbor):
				continue
			visited[neighbor] = true
			queue.append(neighbor)

	return out


func find_path(from: Vector2i, to: Vector2i) -> Array[Vector2i]:
	"""A* pathfinding. Returns empty array if no path."""
	if not is_in_bounds(from) or not is_in_bounds(to):
		return []
	if not is_cell_walkable_for_unit(to):
		return []
	if from == to:
		return [to]

	var open_set: Array[Vector2i] = [from]
	var came_from: Dictionary = {}
	var g_score: Dictionary = {from: 0}
	var f_score: Dictionary = {from: _heuristic(from, to)}

	while open_set.size() > 0:
		var current: Vector2i = _open_set_min(open_set, f_score)
		if current == to:
			return _reconstruct_path(came_from, current)

		open_set.erase(current)

		for neighbor: Vector2i in _get_walkable_neighbors(current):
			var tentative_g: int = g_score.get(current, 999999) + 1
			if tentative_g < g_score.get(neighbor, 999999):
				came_from[neighbor] = current
				g_score[neighbor] = tentative_g
				f_score[neighbor] = tentative_g + _heuristic(neighbor, to)
				if neighbor not in open_set:
					open_set.append(neighbor)

	return []


func get_walkable_neighbors(coords: Vector2i) -> Array[Vector2i]:
	return _get_walkable_neighbors(coords)


func _get_walkable_neighbors(coords: Vector2i) -> Array[Vector2i]:
	var out: Array[Vector2i] = []
	for offset: Vector2i in [Vector2i(-1, 0), Vector2i(1, 0), Vector2i(0, -1), Vector2i(0, 1)]:
		var neighbor_coords: Vector2i = coords + offset
		if is_in_bounds(neighbor_coords) and is_cell_walkable_for_unit(neighbor_coords):
			out.append(neighbor_coords)
	return out


func _heuristic(a: Vector2i, b: Vector2i) -> int:
	return abs(a.x - b.x) + abs(a.y - b.y)


func _open_set_min(open_set: Array[Vector2i], f_score: Dictionary) -> Vector2i:
	var best: Vector2i = open_set[0]
	var best_f: int = f_score.get(best, 999999)
	for candidate: Vector2i in open_set:
		var score: int = f_score.get(candidate, 999999)
		if score < best_f:
			best_f = score
			best = candidate
	return best


func _reconstruct_path(came_from: Dictionary, current: Vector2i) -> Array[Vector2i]:
	var path: Array[Vector2i] = []
	var node: Vector2i = current
	while node in came_from:
		path.insert(0, node)
		node = came_from[node]
	path.insert(0, node)
	return path


func get_random_walkable_cell() -> Vector2i:
	var attempts: int = width * height * RANDOM_WALKABLE_SAFETY_MULTIPLIER

	for _attempt in range(attempts):
		var coords := Vector2i(_rng.randi_range(0, width - 1), _rng.randi_range(0, height - 1))
		if is_cell_walkable_for_unit(coords):
			return coords

	return INVALID_COORDS


func set_resource(coords: Vector2i, resource: ResourceNodeData) -> bool:
	if resource == null or not can_place_resource(coords, resource.get_resource_type()):
		return false

	var cell: CellData = get_cell(coords)
	if cell == null:
		return false

	cell.set_resource(resource)
	return true


func clear_resource(coords: Vector2i) -> bool:
	var cell: CellData = get_cell(coords)
	if cell == null or cell.get_resource() == null:
		return false

	cell.clear_resource()
	return true


## Забирает до amount единиц с клетки. Возвращает {type: int, taken: int} или пустой Dictionary.
func harvest_resource(coords: Vector2i, requested: int) -> Dictionary:
	var cell: CellData = get_cell(coords)
	if cell == null:
		return {}
	return cell.harvest(requested)


## Клетка, на которой юнит должен стоять для сбора. Для FOOD — сама клетка, для TREE/STONE — сосед.
func get_gather_target(resource_coords: Vector2i) -> Vector2i:
	var cell: CellData = get_cell(resource_coords)
	if cell == null or cell.get_resource() == null:
		return INVALID_COORDS

	if cell.get_resource().is_walkable():
		return resource_coords

	for offset: Vector2i in [Vector2i(-1, 0), Vector2i(1, 0), Vector2i(0, -1), Vector2i(0, 1)]:
		var neighbor: Vector2i = resource_coords + offset
		if is_in_bounds(neighbor) and is_cell_walkable_for_unit(neighbor):
			return neighbor
	return INVALID_COORDS


## Ближайшая клетка с ресурсом, до которой есть путь. INVALID_COORDS если нет.
func find_nearest_resource(from_coords: Vector2i) -> Vector2i:
	var best: Vector2i = INVALID_COORDS
	var best_dist: int = 999999

	for y in range(height):
		for x in range(width):
			var coords := Vector2i(x, y)
			var cell: CellData = get_cell(coords)
			if cell == null or cell.get_resource() == null or cell.get_resource().is_depleted():
				continue

			var gather_target: Vector2i = get_gather_target(coords)
			if gather_target == INVALID_COORDS:
				continue

			var path: Array[Vector2i] = find_path(from_coords, gather_target)
			if path.is_empty():
				continue

			var dist: int = path.size()
			if dist < best_dist:
				best_dist = dist
				best = coords

	return best


func can_place_resource(coords: Vector2i, resource_type: int) -> bool:
	var cell: CellData = get_cell(coords)
	if cell == null or cell.get_resource() != null:
		return false

	match resource_type:
		ResourceNodeData.ResourceType.TREE:
			return cell.get_terrain() == CellData.Terrain.GRASS or cell.get_terrain() == CellData.Terrain.FOREST
		ResourceNodeData.ResourceType.STONE:
			return (
				cell.get_terrain() == CellData.Terrain.ROCK
				or cell.get_terrain() == CellData.Terrain.DIRT
				or cell.get_terrain() == CellData.Terrain.GRASS
			)
		ResourceNodeData.ResourceType.FOOD:
			return cell.get_terrain() == CellData.Terrain.GRASS or cell.get_terrain() == CellData.Terrain.FOREST
		ResourceNodeData.ResourceType.BUSH:
			return cell.get_terrain() == CellData.Terrain.GRASS or cell.get_terrain() == CellData.Terrain.FOREST
		ResourceNodeData.ResourceType.MEAT:
			return false
		_:
			return false


func _pick_resource_for_cell(coords: Vector2i) -> ResourceNodeData:
	var cell: CellData = get_cell(coords)
	if cell == null:
		return null

	var land_neighbors: int = _count_non_ocean_neighbors(coords, 1)

	match cell.get_terrain():
		CellData.Terrain.FOREST:
			if land_neighbors < TREE_MIN_LAND_NEIGHBORS:
				return null
			var forest_roll: float = _rng.randf()
			if forest_roll < TREE_CHANCE_FOREST:
				return _create_resource(ResourceNodeData.ResourceType.TREE)
			if forest_roll < TREE_CHANCE_FOREST + BUSH_CHANCE_FOREST:
				return _create_resource(ResourceNodeData.ResourceType.BUSH)
			if land_neighbors >= FOOD_MIN_LAND_NEIGHBORS and forest_roll < TREE_CHANCE_FOREST + BUSH_CHANCE_FOREST + FOOD_CHANCE_FOREST:
				return _create_resource(ResourceNodeData.ResourceType.FOOD)
		CellData.Terrain.GRASS:
			if land_neighbors < TREE_MIN_LAND_NEIGHBORS:
				return null
			var grass_roll: float = _rng.randf()
			if grass_roll < TREE_CHANCE_GRASS:
				return _create_resource(ResourceNodeData.ResourceType.TREE)
			if grass_roll < TREE_CHANCE_GRASS + BUSH_CHANCE_GRASS:
				return _create_resource(ResourceNodeData.ResourceType.BUSH)
			if land_neighbors >= FOOD_MIN_LAND_NEIGHBORS and grass_roll < TREE_CHANCE_GRASS + BUSH_CHANCE_GRASS + FOOD_CHANCE_GRASS:
				return _create_resource(ResourceNodeData.ResourceType.FOOD)
			if land_neighbors >= STONE_MIN_LAND_NEIGHBORS and grass_roll < TREE_CHANCE_GRASS + BUSH_CHANCE_GRASS + FOOD_CHANCE_GRASS + STONE_CHANCE_GRASS:
				return _create_resource(ResourceNodeData.ResourceType.STONE)
		CellData.Terrain.DIRT:
			if land_neighbors >= STONE_MIN_LAND_NEIGHBORS and _rng.randf() < STONE_CHANCE_DIRT:
				return _create_resource(ResourceNodeData.ResourceType.STONE)
		CellData.Terrain.ROCK:
			if land_neighbors >= STONE_MIN_LAND_NEIGHBORS and _rng.randf() < STONE_CHANCE_ROCK:
				return _create_resource(ResourceNodeData.ResourceType.STONE)
		_:
			return null

	return null


func _create_resource(resource_type: int) -> ResourceNodeData:
	match resource_type:
		ResourceNodeData.ResourceType.TREE:
			return ResourceNodeData.new(resource_type, _rng.randi_range(25, 60))
		ResourceNodeData.ResourceType.STONE:
			return ResourceNodeData.new(resource_type, _rng.randi_range(18, 45))
		ResourceNodeData.ResourceType.FOOD:
			return ResourceNodeData.new(resource_type, _rng.randi_range(8, 20))
		ResourceNodeData.ResourceType.BUSH:
			return ResourceNodeData.new(resource_type, 1)
		ResourceNodeData.ResourceType.MEAT:
			return ResourceNodeData.new(resource_type, _rng.randi_range(6, 16))
		_:
			return null


func _has_neighboring_resource(coords: Vector2i, radius: int) -> bool:
	for y in range(coords.y - radius, coords.y + radius + 1):
		for x in range(coords.x - radius, coords.x + radius + 1):
			var neighbor_coords := Vector2i(x, y)
			if neighbor_coords == coords or not is_in_bounds(neighbor_coords):
				continue

			var neighbor: CellData = get_cell(neighbor_coords)
			if neighbor != null and neighbor.get_resource() != null:
				return true

	return false


func _count_non_ocean_neighbors(coords: Vector2i, radius: int) -> int:
	var count: int = 0
	for y in range(coords.y - radius, coords.y + radius + 1):
		for x in range(coords.x - radius, coords.x + radius + 1):
			var neighbor_coords := Vector2i(x, y)
			if neighbor_coords == coords or not is_in_bounds(neighbor_coords):
				continue

			var neighbor: CellData = get_cell(neighbor_coords)
			if neighbor != null and neighbor.get_terrain() != CellData.Terrain.OCEAN:
				count += 1

	return count


func _index(coords: Vector2i) -> int:
	return coords.y * width + coords.x
