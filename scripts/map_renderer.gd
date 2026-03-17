class_name MapRenderer
extends RefCounted

const CellData := preload("res://scripts/cell.gd")
const ResourceNodeData := preload("res://scripts/resource_node.gd")

const TILE_SIZE: Vector2i = Vector2i(128, 64)
const TILE_ORIGIN: Vector2i = Vector2i(-(TILE_SIZE.x >> 1), -(TILE_SIZE.y >> 1))
const RESOURCE_RENDER_SIZE: Vector2i = Vector2i(160, 192)
const TREE_RENDER_SIZE: Vector2i = Vector2i(192, 256)
const BUILDING_RENDER_SIZE: Vector2i = RESOURCE_RENDER_SIZE
const TERRAIN_TILE_COUNT: int = 7
const RESOURCE_TILE_COUNT: int = 5

const TERRAIN_OCEAN_TILE: Vector2i = Vector2i(0, 0)
const TERRAIN_COAST_TILE: Vector2i = Vector2i(1, 0)
const TERRAIN_GRASS_TILE: Vector2i = Vector2i(2, 0)
const TERRAIN_FOREST_TILE: Vector2i = Vector2i(3, 0)
const TERRAIN_DIRT_TILE: Vector2i = Vector2i(4, 0)
const TERRAIN_SAND_TILE: Vector2i = Vector2i(5, 0)
const TERRAIN_ROCK_TILE: Vector2i = Vector2i(6, 0)

const RESOURCE_TREE_TILE: Vector2i = Vector2i(0, 0)
const RESOURCE_STONE_TILE: Vector2i = Vector2i(1, 0)
const RESOURCE_FOOD_TILE: Vector2i = Vector2i(2, 0)
const RESOURCE_BUSH_TILE: Vector2i = Vector2i(3, 0)
const RESOURCE_MEAT_TILE: Vector2i = Vector2i(4, 0)

const HOVER_TILE: Vector2i = Vector2i(0, 0)
const SELECTED_TILE: Vector2i = Vector2i(1, 0)
const SELECTED_CONTENT_TILE: Vector2i = Vector2i(2, 0)

const GRASS_TEXTURE_PATH: String = "res://assets/terrain/render/grass_tile_render.png"
const WATER_TEXTURE_PATH: String = "res://assets/terrain/render/water_tile_render.png"
const ROCK_TEXTURE_PATH: String = "res://assets/terrain/render/rock_tile_render.png"
const DIRT_TEXTURE_PATH: String = "res://assets/terrain/render/dirt_tile_render.png"
const SAND_TEXTURE_PATH: String = "res://assets/terrain/render/sand_tile_render.png"
const SHORE_WATER_SHADER_PATH: String = "res://shaders/shore_water.gdshader"
const WATER_FOAM_SPRITEFRAMES_PATH: String = "res://assets/terrain/water_foam_sprite_frames.tres"
const WATER_FOAM_TEXTURE_PATH: String = "res://assets/terrain/Water Foam.png"

const STONE_TEXTURE_PATH: String = "res://assets/resources/render/stone_tile_render.png"
const BERRY_BUSH_TEXTURE_PATH: String = "res://assets/resources/render/berry_bush_tile_render.png"
const MEAT_TEXTURE_PATH: String = "res://assets/resources/meat/meat_resource.png"
const TENT_TEXTURE_PATH: String = "res://assets/buildings/render/tent_tile_render.png"
const CAMPFIRE_TEXTURE_PATH: String = "res://assets/buildings/render/campfire_tile_render.png"
const FISHING_BOAT_TEXTURE_PATH: String = "res://assets/buildings/render/fishing_boat_tile_render.png"
const IMPERIAL_HOUSE_1_TEXTURE_PATH: String = "res://assets/buildings/imperial/house_1.png"
const IMPERIAL_HOUSE_2_TEXTURE_PATH: String = "res://assets/buildings/imperial/house_2.png"
const IMPERIAL_HOUSE_3_TEXTURE_PATH: String = "res://assets/buildings/imperial/house_3.png"
const IMPERIAL_ARCHERY_TEXTURE_PATH: String = "res://assets/buildings/imperial/archery.png"
const IMPERIAL_BARRACKS_TEXTURE_PATH: String = "res://assets/buildings/imperial/barracks.png"
const IMPERIAL_TOWER_TEXTURE_PATH: String = "res://assets/buildings/imperial/tower.png"
const TREE_TEXTURE_PATHS: Array[String] = [
	"res://assets/resources/trees/tree_variant_1.png",
	"res://assets/resources/trees/tree_variant_2.png",
	"res://assets/resources/trees/tree_variant_3.png",
	"res://assets/resources/trees/tree_variant_4.png",
]
const BUSH_TEXTURE_PATHS: Array[String] = [
	"res://assets/resources/bushes/Bushe1.png",
	"res://assets/resources/bushes/Bushe2.png",
	"res://assets/resources/bushes/Bushe3.png",
	"res://assets/resources/bushes/Bushe4.png",
]
const TREE_STUMP_TEXTURE_PATHS: Array[String] = [
	"res://assets/resources/trees/stump_variant_1.png",
	"res://assets/resources/trees/stump_variant_2.png",
	"res://assets/resources/trees/stump_variant_3.png",
	"res://assets/resources/trees/stump_variant_4.png",
]
const BUILDING_TENT_TILE: Vector2i = Vector2i(0, 0)
const BUILDING_CAMPFIRE_TILE: Vector2i = Vector2i(1, 0)
const BUILDING_FISHING_BOAT_TILE: Vector2i = Vector2i(2, 0)
const BUILDING_TENT: int = 0
const BUILDING_CAMPFIRE: int = 1
const BUILDING_FISHING_BOAT: int = 2
const BUILDING_IMPERIAL_HOUSE_1: int = 3
const BUILDING_IMPERIAL_HOUSE_2: int = 4
const BUILDING_IMPERIAL_HOUSE_3: int = 5
const BUILDING_IMPERIAL_ARCHERY: int = 6
const BUILDING_IMPERIAL_BARRACKS: int = 7
const BUILDING_IMPERIAL_TOWER: int = 8
const TREE_VARIANT_FRAME_COUNT: int = 8
const TREE_ANIMATION_FPS: float = 5.0
const TREE_STUMP_THRESHOLD: int = 15
const BUSH_VARIANT_FRAME_COUNT: int = 8
const BUSH_ANIMATION_FPS: float = 4.0

const TREE_FOOTPRINT_WIDTH: int = 116
const STONE_FOOTPRINT_WIDTH: int = 116
const FOOD_FOOTPRINT_WIDTH: int = 88
const BUSH_FOOTPRINT_WIDTH: int = 72
const TENT_FOOTPRINT_WIDTH: int = 72
const CAMPFIRE_FOOTPRINT_WIDTH: int = 44
const FISHING_BOAT_FOOTPRINT_WIDTH: int = 96
const IMPERIAL_HOUSE_FOOTPRINT_WIDTH: int = 72
const IMPERIAL_ARCHERY_FOOTPRINT_WIDTH: int = 96
const IMPERIAL_BARRACKS_FOOTPRINT_WIDTH: int = 108
const IMPERIAL_TOWER_FOOTPRINT_WIDTH: int = 60

const SHORE_NORTH: int = 1
const SHORE_EAST: int = 2
const SHORE_SOUTH: int = 4
const SHORE_WEST: int = 8
const SHORE_NORTH_EAST: int = 16
const SHORE_SOUTH_EAST: int = 32
const SHORE_SOUTH_WEST: int = 64
const SHORE_NORTH_WEST: int = 128

var _terrain_tile_set: TileSet
var _resource_tile_set: TileSet
var _highlight_tile_set: TileSet
var _terrain_source_id: int = -1
var _resource_source_id: int = -1
var _highlight_source_id: int = -1
var _grass_texture: Texture2D
var _water_texture: Texture2D
var _rock_texture: Texture2D
var _dirt_texture: Texture2D
var _sand_texture: Texture2D
var _water_noise_texture: Texture2D
var _water_foam_texture: Texture2D
var _water_shader: Shader
var _tree_sprite_frames: Array[SpriteFrames] = []
var _tree_stump_textures: Array[Texture2D] = []
var _bush_sprite_frames: Array[SpriteFrames] = []
var _stone_texture: Texture2D
var _berry_bush_texture: Texture2D
var _meat_texture: Texture2D
var _tent_texture: Texture2D
var _campfire_texture: Texture2D
var _fishing_boat_texture: Texture2D
var _imperial_building_textures: Dictionary = {}
var _building_tile_set: TileSet
var _building_source_id: int = -1
var _terrain_layer: TileMapLayer = null
var _resource_layer: Node = null
var _buildings_layer: Node = null
var _water_layer: Node2D = null
var _water_shore_mask_cache: Dictionary = {}

func setup_layers(
	terrain_layer: TileMapLayer,
	resource_layer: TileMapLayer,
	highlight_layer: TileMapLayer,
	buildings_layer: TileMapLayer = null,
	water_layer: Node2D = null
) -> void:
	_terrain_layer = terrain_layer
	_resource_layer = resource_layer
	_buildings_layer = buildings_layer
	_water_layer = water_layer
	_load_render_textures()
	_water_shore_mask_cache.clear()
	_terrain_tile_set = _build_terrain_tileset()
	_resource_tile_set = _build_resource_tileset()
	_highlight_tile_set = _build_highlight_tileset()

	terrain_layer.tile_set = _terrain_tile_set
	highlight_layer.tile_set = _highlight_tile_set
	resource_layer.clear()
	_clear_object_layer(_resource_layer)
	if _buildings_layer != null:
		_building_tile_set = _build_building_tileset()
		if _buildings_layer is TileMapLayer:
			(_buildings_layer as TileMapLayer).clear()
		_clear_object_layer(_buildings_layer)


func render_world(
	grid: WorldGrid,
	terrain_layer: TileMapLayer,
	resource_layer: TileMapLayer,
	buildings_layer: TileMapLayer = null,
	building_tiles: Dictionary = {}
) -> void:
	render_terrain_layer(grid, terrain_layer)
	clear_water_overlay()
	render_resource_layer(grid, resource_layer)
	if buildings_layer != null:
		render_buildings_layer(buildings_layer, building_tiles)


func render_terrain_layer(grid: WorldGrid, layer: TileMapLayer) -> void:
	layer.clear()

	for y in range(grid.height):
		for x in range(grid.width):
			var coords := Vector2i(x, y)
			var cell: CellData = grid.get_cell(coords)
			if cell == null:
				continue

			layer.set_cell(coords, _terrain_source_id, _terrain_tile(cell))


func render_water_overlay(_grid: WorldGrid, _layer: TileMapLayer) -> void:
	clear_water_overlay()
	return


func clear_water_overlay() -> void:
	if _water_layer == null:
		return

	for child: Node in _water_layer.get_children():
		child.queue_free()


func render_resource_layer(grid: WorldGrid, layer: TileMapLayer) -> void:
	_clear_object_layer(layer)
	var entries: Array[Dictionary] = []

	for y in range(grid.height):
		for x in range(grid.width):
			var coords := Vector2i(x, y)
			var cell: CellData = grid.get_cell(coords)
			if cell == null or cell.get_resource() == null:
				continue
	
			var visual: Dictionary = get_resource_visual(cell.get_resource(), coords)
			if visual.is_empty():
				continue
			entries.append({
				"coords": coords,
				"sort_y": _terrain_layer.map_to_local(coords).y,
				"texture": visual.get("texture", null),
				"origin": visual.get("origin", Vector2.ZERO),
				"name": "Resource_%d_%d" % [coords.x, coords.y],
				"sprite_frames": visual.get("sprite_frames", null),
				"frame": visual.get("frame", 0),
				"frame_progress": visual.get("frame_progress", 0.0),
			})

	_render_object_entries(layer, entries)


func render_buildings_layer(layer: TileMapLayer, building_tiles: Dictionary) -> void:
	_clear_object_layer(layer)
	var entries: Array[Dictionary] = []

	for coords_variant: Variant in building_tiles.keys():
		if not (coords_variant is Vector2i):
			continue

		var coords: Vector2i = coords_variant
		var building_type: int = int(building_tiles[coords])
		entries.append({
			"coords": coords,
			"sort_y": _terrain_layer.map_to_local(coords).y,
			"texture": get_building_overlay_texture(building_type),
			"origin": get_building_overlay_origin(building_type),
			"name": "Building_%d_%d" % [coords.x, coords.y],
		})

	_render_object_entries(layer, entries)


func refresh_cell(grid: WorldGrid, coords: Vector2i, terrain_layer: TileMapLayer, resource_layer: TileMapLayer) -> void:
	var cell: CellData = grid.get_cell(coords)
	if cell == null:
		return

	terrain_layer.set_cell(coords, _terrain_source_id, _terrain_tile(cell))
	_refresh_single_resource_cell(grid, coords, resource_layer)


func _refresh_single_resource_cell(grid: WorldGrid, coords: Vector2i, resource_layer: Node) -> void:
	var node_name: String = "Resource_%d_%d" % [coords.x, coords.y]
	var existing: Node = resource_layer.get_node_or_null(node_name)
	if existing != null:
		resource_layer.remove_child(existing)
		existing.queue_free()

	var cell: CellData = grid.get_cell(coords)
	if cell == null or cell.get_resource() == null:
		return

	var visual: Dictionary = get_resource_visual(cell.get_resource(), coords)
	if visual.is_empty():
		return

	var entry: Dictionary = {
		"coords": coords,
		"sort_y": _terrain_layer.map_to_local(coords).y,
		"texture": visual.get("texture", null),
		"origin": visual.get("origin", Vector2.ZERO),
		"name": node_name,
		"sprite_frames": visual.get("sprite_frames", null),
		"frame": visual.get("frame", 0),
		"frame_progress": visual.get("frame_progress", 0.0),
	}
	_add_object_entry(resource_layer, entry)
	var anchor: Node = resource_layer.get_node(node_name)
	var insert_idx: int = _find_object_insert_index(resource_layer, entry)
	if insert_idx >= 0 and insert_idx != anchor.get_index():
		resource_layer.move_child(anchor, insert_idx)


func _render_object_entries(layer: Node, entries: Array[Dictionary]) -> void:
	if layer == null or _terrain_layer == null:
		return

	entries.sort_custom(Callable(self, "_compare_object_entries"))
	for entry: Dictionary in entries:
		_add_object_entry(layer, entry)


func _compare_object_entries(a: Dictionary, b: Dictionary) -> bool:
	var a_sort_y: float = float(a.get("sort_y", 0.0))
	var b_sort_y: float = float(b.get("sort_y", 0.0))
	if not is_equal_approx(a_sort_y, b_sort_y):
		return a_sort_y < b_sort_y

	var a_coords: Vector2i = a.get("coords", Vector2i.ZERO)
	var b_coords: Vector2i = b.get("coords", Vector2i.ZERO)
	if a_coords.y != b_coords.y:
		return a_coords.y < b_coords.y
	return a_coords.x < b_coords.x


func _find_object_insert_index(layer: Node, entry: Dictionary) -> int:
	var entry_sort_y: float = float(entry.get("sort_y", 0.0))
	var entry_coords: Vector2i = entry.get("coords", Vector2i.ZERO)
	var idx: int = 0
	for child: Node in layer.get_children():
		if not child.name.begins_with("Resource_"):
			idx += 1
			continue
		var parts: PackedStringArray = child.name.split("_")
		if parts.size() < 3:
			idx += 1
			continue
		var child_coords := Vector2i(int(parts[1]), int(parts[2]))
		var child_sort_y: float = child.position.y
		if is_equal_approx(entry_sort_y, child_sort_y):
			if entry_coords.y != child_coords.y:
				if entry_coords.y < child_coords.y:
					return idx
			elif entry_coords.x < child_coords.x:
				return idx
		elif entry_sort_y < child_sort_y:
			return idx
		idx += 1
	return idx


func _add_object_entry(layer: Node, entry: Dictionary) -> void:
	var coords: Vector2i = entry.get("coords", Vector2i.ZERO)
	var texture: Texture2D = entry.get("texture", null)
	if texture == null:
		return

	var anchor := Node2D.new()
	anchor.name = String(entry.get("name", "Object"))
	anchor.position = _terrain_layer.map_to_local(coords)

	var sprite_frames: SpriteFrames = entry.get("sprite_frames", null)
	if sprite_frames != null:
		var animated_sprite := AnimatedSprite2D.new()
		animated_sprite.centered = false
		animated_sprite.sprite_frames = sprite_frames
		animated_sprite.animation = &"default"
		animated_sprite.position = entry.get("origin", Vector2.ZERO)
		animated_sprite.frame = int(entry.get("frame", 0))
		animated_sprite.frame_progress = float(entry.get("frame_progress", 0.0))
		animated_sprite.play()
		anchor.add_child(animated_sprite)
	else:
		var sprite := Sprite2D.new()
		sprite.centered = false
		sprite.texture = texture
		sprite.position = entry.get("origin", Vector2.ZERO)
		anchor.add_child(sprite)
	layer.add_child(anchor)


func _clear_object_layer(layer: Node) -> void:
	if layer == null:
		return

	if layer is TileMapLayer:
		(layer as TileMapLayer).clear()

	for child: Node in layer.get_children():
		child.free()


func update_highlight_layer(
	hover_coords: Vector2i,
	selected_coords: Vector2i,
	selected_has_content: bool,
	layer: TileMapLayer
) -> void:
	layer.clear()

	if hover_coords != Vector2i(-1, -1) and hover_coords != selected_coords:
		layer.set_cell(hover_coords, _highlight_source_id, HOVER_TILE)

	if selected_coords != Vector2i(-1, -1):
		var selected_tile := SELECTED_CONTENT_TILE if selected_has_content else SELECTED_TILE
		layer.set_cell(selected_coords, _highlight_source_id, selected_tile)


func _terrain_tile(cell: CellData) -> Vector2i:
	match cell.get_terrain():
		CellData.Terrain.OCEAN:
			return TERRAIN_OCEAN_TILE
		CellData.Terrain.COAST:
			return TERRAIN_COAST_TILE
		CellData.Terrain.GRASS:
			return TERRAIN_GRASS_TILE
		CellData.Terrain.FOREST:
			return TERRAIN_FOREST_TILE
		CellData.Terrain.DIRT:
			return TERRAIN_DIRT_TILE
		CellData.Terrain.SAND:
			return TERRAIN_SAND_TILE
		CellData.Terrain.ROCK:
			return TERRAIN_ROCK_TILE
		_:
			return TERRAIN_GRASS_TILE


func _shoreline_bits(grid: WorldGrid, coords: Vector2i) -> int:
	var bits: int = 0
	var north: Vector2i = coords + Vector2i(0, -1)
	var east: Vector2i = coords + Vector2i(1, 0)
	var south: Vector2i = coords + Vector2i(0, 1)
	var west: Vector2i = coords + Vector2i(-1, 0)
	var north_east: Vector2i = coords + Vector2i(1, -1)
	var south_east: Vector2i = coords + Vector2i(1, 1)
	var south_west: Vector2i = coords + Vector2i(-1, 1)
	var north_west: Vector2i = coords + Vector2i(-1, -1)

	if _is_land_for_shore(grid, north):
		bits |= SHORE_NORTH
	if _is_land_for_shore(grid, east):
		bits |= SHORE_EAST
	if _is_land_for_shore(grid, south):
		bits |= SHORE_SOUTH
	if _is_land_for_shore(grid, west):
		bits |= SHORE_WEST
	if _is_land_for_shore(grid, north_east):
		bits |= SHORE_NORTH_EAST
	if _is_land_for_shore(grid, south_east):
		bits |= SHORE_SOUTH_EAST
	if _is_land_for_shore(grid, south_west):
		bits |= SHORE_SOUTH_WEST
	if _is_land_for_shore(grid, north_west):
		bits |= SHORE_NORTH_WEST

	return bits


func _is_land_for_shore(grid: WorldGrid, coords: Vector2i) -> bool:
	if not grid.is_in_bounds(coords):
		return false

	var cell: CellData = grid.get_cell(coords)
	return cell != null and cell.get_terrain() != CellData.Terrain.OCEAN


func _create_water_material(shore_bits: int, coords: Vector2i) -> ShaderMaterial:
	var material := ShaderMaterial.new()
	material.shader = _water_shader
	material.set_shader_parameter("texture_albedo", _water_texture)
	material.set_shader_parameter("texture_noise", _water_noise_texture)
	material.set_shader_parameter("texture_foam", _water_foam_texture)
	material.set_shader_parameter("shore_mask", _get_shore_mask_texture(shore_bits))
	material.set_shader_parameter("time_scale", 1.15)
	material.set_shader_parameter("wave_speed", 1.35)
	material.set_shader_parameter("distortion_strength", 0.02)
	material.set_shader_parameter("foam_intensity", 1.0)
	material.set_shader_parameter("foam_width", 0.34)
	material.set_shader_parameter("foam_anim_speed", 8.0)
	var foam_frames: float = 48.0
	if _water_foam_texture != null and _water_foam_texture.get_width() < 512:
		foam_frames = 1.0
	material.set_shader_parameter("foam_frame_count", foam_frames)
	material.set_shader_parameter("water_tint", Color(0.78, 0.92, 1.0, 1.0))
	material.set_shader_parameter("opacity", 0.96)
	material.set_shader_parameter("uv_offset", Vector2(coords.x, coords.y) * 0.173)
	material.set_shader_parameter("phase_offset", fposmod(float((coords.x * 17) + (coords.y * 31)) * 0.19, TAU))
	return material


func _get_shore_mask_texture(shore_bits: int) -> Texture2D:
	if _water_shore_mask_cache.has(shore_bits):
		return _water_shore_mask_cache[shore_bits] as Texture2D

	var texture := _build_shore_mask_texture(shore_bits)
	_water_shore_mask_cache[shore_bits] = texture
	return texture


func _build_shore_mask_texture(shore_bits: int) -> Texture2D:
	return ImageTexture.create_from_image(_build_shore_mask_image(shore_bits))


func _build_shore_mask_image(shore_bits: int) -> Image:
	var image := Image.create(TILE_SIZE.x, TILE_SIZE.y, false, Image.FORMAT_RGBA8)
	image.fill(Color(0.0, 0.0, 0.0, 0.0))

	var alpha_image: Image = _water_texture.get_image()
	alpha_image.convert(Image.FORMAT_RGBA8)

	var top := Vector2(float(TILE_SIZE.x >> 1), 0.0)
	var right := Vector2(float(TILE_SIZE.x - 1), float(TILE_SIZE.y >> 1))
	var bottom := Vector2(float(TILE_SIZE.x >> 1), float(TILE_SIZE.y - 1))
	var left := Vector2(0.0, float(TILE_SIZE.y >> 1))
	var top_right_mid := (top + right) * 0.5
	var bottom_right_mid := (right + bottom) * 0.5
	var bottom_left_mid := (bottom + left) * 0.5
	var top_left_mid := (left + top) * 0.5
	var edge_width: float = 10.0
	var diagonal_width: float = 13.0

	for y in range(TILE_SIZE.y):
		for x in range(TILE_SIZE.x):
			var alpha: float = alpha_image.get_pixel(x, y).a
			if alpha <= 0.02:
				continue

			var point := Vector2(float(x) + 0.5, float(y) + 0.5)
			var shore_value: float = 0.0

			if shore_bits & SHORE_NORTH:
				shore_value = max(shore_value, _mask_edge_strength(point, left, top, edge_width))
				shore_value = max(shore_value, _mask_edge_strength(point, top, right, edge_width))
			if shore_bits & SHORE_EAST:
				shore_value = max(shore_value, _mask_edge_strength(point, top, right, edge_width))
				shore_value = max(shore_value, _mask_edge_strength(point, right, bottom, edge_width))
			if shore_bits & SHORE_SOUTH:
				shore_value = max(shore_value, _mask_edge_strength(point, right, bottom, edge_width))
				shore_value = max(shore_value, _mask_edge_strength(point, bottom, left, edge_width))
			if shore_bits & SHORE_WEST:
				shore_value = max(shore_value, _mask_edge_strength(point, bottom, left, edge_width))
				shore_value = max(shore_value, _mask_edge_strength(point, left, top, edge_width))
			if shore_bits & SHORE_NORTH_EAST:
				shore_value = max(shore_value, _mask_corner_strength(point, top_right_mid, diagonal_width))
				shore_value = max(shore_value, _mask_edge_strength(point, top, right, edge_width * 0.85))
			if shore_bits & SHORE_SOUTH_EAST:
				shore_value = max(shore_value, _mask_corner_strength(point, bottom_right_mid, diagonal_width))
				shore_value = max(shore_value, _mask_edge_strength(point, right, bottom, edge_width * 0.85))
			if shore_bits & SHORE_SOUTH_WEST:
				shore_value = max(shore_value, _mask_corner_strength(point, bottom_left_mid, diagonal_width))
				shore_value = max(shore_value, _mask_edge_strength(point, bottom, left, edge_width * 0.85))
			if shore_bits & SHORE_NORTH_WEST:
				shore_value = max(shore_value, _mask_corner_strength(point, top_left_mid, diagonal_width))
				shore_value = max(shore_value, _mask_edge_strength(point, left, top, edge_width * 0.85))

			shore_value = clampf(shore_value, 0.0, 1.0)
			image.set_pixel(x, y, Color(shore_value, shore_value, shore_value, alpha))

	return image


func _mask_edge_strength(point: Vector2, edge_from: Vector2, edge_to: Vector2, width: float) -> float:
	var distance: float = _distance_to_segment(point, edge_from, edge_to)
	return 1.0 - _smoothstep(0.0, width, distance)


func _mask_corner_strength(point: Vector2, corner_center: Vector2, width: float) -> float:
	var distance: float = point.distance_to(corner_center)
	return 1.0 - _smoothstep(0.0, width, distance)


func _distance_to_segment(point: Vector2, edge_from: Vector2, edge_to: Vector2) -> float:
	var edge: Vector2 = edge_to - edge_from
	var edge_length_squared: float = edge.length_squared()
	if edge_length_squared <= 0.0001:
		return point.distance_to(edge_from)

	var t: float = clampf((point - edge_from).dot(edge) / edge_length_squared, 0.0, 1.0)
	var closest: Vector2 = edge_from + (edge * t)
	return point.distance_to(closest)


func _smoothstep(edge0: float, edge1: float, x: float) -> float:
	if is_equal_approx(edge0, edge1):
		return 0.0

	var t: float = clampf((x - edge0) / (edge1 - edge0), 0.0, 1.0)
	return t * t * (3.0 - 2.0 * t)


func _resource_tile(resource_type: int) -> Vector2i:
	match resource_type:
		ResourceNodeData.ResourceType.TREE:
			return RESOURCE_TREE_TILE
		ResourceNodeData.ResourceType.STONE:
			return RESOURCE_STONE_TILE
		ResourceNodeData.ResourceType.FOOD:
			return RESOURCE_FOOD_TILE
		ResourceNodeData.ResourceType.BUSH:
			return RESOURCE_BUSH_TILE
		ResourceNodeData.ResourceType.MEAT:
			return RESOURCE_MEAT_TILE
		_:
			return RESOURCE_FOOD_TILE


func _building_tile(building_type: int) -> Vector2i:
	match building_type:
		BUILDING_CAMPFIRE:
			return BUILDING_CAMPFIRE_TILE
		_:
			return BUILDING_TENT_TILE


func _build_terrain_tileset() -> TileSet:
	var tile_set := TileSet.new()
	tile_set.tile_shape = TileSet.TILE_SHAPE_ISOMETRIC
	tile_set.tile_size = TILE_SIZE

	var atlas_source := TileSetAtlasSource.new()
	# The current prototype reuses sand for coast and grass for forest until dedicated biome art exists.
	atlas_source.texture = _build_atlas_texture([
		_water_texture,
		_sand_texture,
		_grass_texture,
		_grass_texture,
		_dirt_texture,
		_sand_texture,
		_rock_texture,
	])
	atlas_source.texture_region_size = TILE_SIZE

	for x in range(TERRAIN_TILE_COUNT):
		var atlas_coords := Vector2i(x, 0)
		atlas_source.create_tile(atlas_coords)
		var tile_data: TileData = atlas_source.get_tile_data(atlas_coords, 0)
		tile_data.texture_origin = TILE_ORIGIN

	_terrain_source_id = tile_set.add_source(atlas_source)
	return tile_set


func _build_resource_tileset() -> TileSet:
	var tile_set := TileSet.new()
	tile_set.tile_shape = TileSet.TILE_SHAPE_ISOMETRIC
	tile_set.tile_size = TILE_SIZE

	var atlas_source := TileSetAtlasSource.new()
	atlas_source.texture = _build_resource_atlas_texture([
		_tree_preview_texture(0),
		_stone_texture,
		_berry_bush_texture,
		_bush_preview_texture(0),
		_meat_texture,
	])
	atlas_source.texture_region_size = RESOURCE_RENDER_SIZE

	for x in range(RESOURCE_TILE_COUNT):
		var atlas_coords := Vector2i(x, 0)
		atlas_source.create_tile(atlas_coords)
		var tile_data: TileData = atlas_source.get_tile_data(atlas_coords, 0)
		tile_data.texture_origin = _resource_origin(_atlas_coords_to_resource_type(atlas_coords))

	_resource_source_id = tile_set.add_source(atlas_source)
	return tile_set


func _build_highlight_tileset() -> TileSet:
	var tile_set := TileSet.new()
	tile_set.tile_shape = TileSet.TILE_SHAPE_ISOMETRIC
	tile_set.tile_size = TILE_SIZE

	var atlas_source := TileSetAtlasSource.new()
	atlas_source.texture = _build_highlight_texture()
	atlas_source.texture_region_size = TILE_SIZE
	atlas_source.create_tile(HOVER_TILE)
	atlas_source.create_tile(SELECTED_TILE)
	atlas_source.create_tile(SELECTED_CONTENT_TILE)

	for tile_coords: Vector2i in [HOVER_TILE, SELECTED_TILE, SELECTED_CONTENT_TILE]:
		var tile_data: TileData = atlas_source.get_tile_data(tile_coords, 0)
		tile_data.texture_origin = TILE_ORIGIN

	_highlight_source_id = tile_set.add_source(atlas_source)
	return tile_set


func _build_building_tileset() -> TileSet:
	var tile_set := TileSet.new()
	tile_set.tile_shape = TileSet.TILE_SHAPE_ISOMETRIC
	tile_set.tile_size = TILE_SIZE

	var atlas_source := TileSetAtlasSource.new()
	atlas_source.texture = _build_resource_atlas_texture([_tent_texture, _campfire_texture, _fishing_boat_texture])
	atlas_source.texture_region_size = BUILDING_RENDER_SIZE
	for atlas_coords: Vector2i in [BUILDING_TENT_TILE, BUILDING_CAMPFIRE_TILE, BUILDING_FISHING_BOAT_TILE]:
		atlas_source.create_tile(atlas_coords)
		var tile_data: TileData = atlas_source.get_tile_data(atlas_coords, 0)
		tile_data.texture_origin = _building_origin(_atlas_coords_to_building_type(atlas_coords))

	_building_source_id = tile_set.add_source(atlas_source)
	return tile_set


func _build_atlas_texture(textures: Array[Texture2D]) -> Texture2D:
	var atlas := Image.create(TILE_SIZE.x * textures.size(), TILE_SIZE.y, false, Image.FORMAT_RGBA8)
	atlas.fill(Color(0.0, 0.0, 0.0, 0.0))

	for tile_index in range(textures.size()):
		_blit_tile_texture(atlas, tile_index, textures[tile_index])

	return ImageTexture.create_from_image(atlas)


func _build_resource_atlas_texture(textures: Array[Texture2D]) -> Texture2D:
	var atlas := Image.create(
		RESOURCE_RENDER_SIZE.x * textures.size(),
		RESOURCE_RENDER_SIZE.y,
		false,
		Image.FORMAT_RGBA8
	)
	atlas.fill(Color(0.0, 0.0, 0.0, 0.0))

	for tile_index in range(textures.size()):
		_blit_resource_texture(atlas, tile_index, textures[tile_index])

	return ImageTexture.create_from_image(atlas)


func _blit_tile_texture(atlas: Image, tile_index: int, texture: Texture2D) -> void:
	var tile_image: Image = texture.get_image()
	tile_image.convert(Image.FORMAT_RGBA8)
	if tile_image.get_width() != TILE_SIZE.x or tile_image.get_height() != TILE_SIZE.y:
		tile_image.resize(TILE_SIZE.x, TILE_SIZE.y, Image.INTERPOLATE_BILINEAR)

	var destination := Vector2i(tile_index * TILE_SIZE.x, 0)
	atlas.blit_rect(tile_image, Rect2i(Vector2i.ZERO, TILE_SIZE), destination)


func _blit_resource_texture(atlas: Image, tile_index: int, texture: Texture2D) -> void:
	var tile_image: Image = texture.get_image()
	tile_image.convert(Image.FORMAT_RGBA8)
	if tile_image.get_width() != RESOURCE_RENDER_SIZE.x or tile_image.get_height() != RESOURCE_RENDER_SIZE.y:
		tile_image.resize(RESOURCE_RENDER_SIZE.x, RESOURCE_RENDER_SIZE.y, Image.INTERPOLATE_BILINEAR)

	var destination := Vector2i(tile_index * RESOURCE_RENDER_SIZE.x, 0)
	atlas.blit_rect(tile_image, Rect2i(Vector2i.ZERO, RESOURCE_RENDER_SIZE), destination)


func _load_render_textures() -> void:
	_grass_texture = _load_png_texture(GRASS_TEXTURE_PATH, TILE_SIZE)
	_water_texture = _load_png_texture(WATER_TEXTURE_PATH, TILE_SIZE)
	_rock_texture = _load_png_texture(ROCK_TEXTURE_PATH, TILE_SIZE)
	_dirt_texture = _load_png_texture(DIRT_TEXTURE_PATH, TILE_SIZE)
	_sand_texture = _load_png_texture(SAND_TEXTURE_PATH, TILE_SIZE)
	_water_shader = load(SHORE_WATER_SHADER_PATH) as Shader
	_water_noise_texture = _build_water_noise_texture(Vector2i(256, 256))
	_water_foam_texture = _load_water_foam_texture()
	_load_tree_visuals()
	_load_bush_visuals()
	_stone_texture = _load_png_texture(STONE_TEXTURE_PATH, RESOURCE_RENDER_SIZE)
	_berry_bush_texture = _load_png_texture(BERRY_BUSH_TEXTURE_PATH, RESOURCE_RENDER_SIZE)
	_meat_texture = _load_and_pad_texture(MEAT_TEXTURE_PATH, RESOURCE_RENDER_SIZE, false)
	_tent_texture = _load_png_texture(TENT_TEXTURE_PATH, BUILDING_RENDER_SIZE)
	_campfire_texture = _load_png_texture(CAMPFIRE_TEXTURE_PATH, BUILDING_RENDER_SIZE)
	_fishing_boat_texture = _load_png_texture(FISHING_BOAT_TEXTURE_PATH, BUILDING_RENDER_SIZE)
	_imperial_building_textures = {
		BUILDING_IMPERIAL_HOUSE_1: _load_png_texture(IMPERIAL_HOUSE_1_TEXTURE_PATH, Vector2i(128, 192), false),
		BUILDING_IMPERIAL_HOUSE_2: _load_png_texture(IMPERIAL_HOUSE_2_TEXTURE_PATH, Vector2i(128, 192), false),
		BUILDING_IMPERIAL_HOUSE_3: _load_png_texture(IMPERIAL_HOUSE_3_TEXTURE_PATH, Vector2i(128, 192), false),
		BUILDING_IMPERIAL_ARCHERY: _load_png_texture(IMPERIAL_ARCHERY_TEXTURE_PATH, Vector2i(192, 256), false),
		BUILDING_IMPERIAL_BARRACKS: _load_png_texture(IMPERIAL_BARRACKS_TEXTURE_PATH, Vector2i(192, 256), false),
		BUILDING_IMPERIAL_TOWER: _load_png_texture(IMPERIAL_TOWER_TEXTURE_PATH, Vector2i(128, 256), false),
	}


func _load_tree_visuals() -> void:
	_tree_sprite_frames.clear()
	_tree_stump_textures.clear()

	for path: String in TREE_TEXTURE_PATHS:
		var frames: Array[Texture2D] = _slice_tree_sprite_sheet(path)
		var sprite_frames := SpriteFrames.new()
		sprite_frames.set_animation_speed(&"default", TREE_ANIMATION_FPS)
		sprite_frames.set_animation_loop(&"default", true)
		for frame_texture: Texture2D in frames:
			sprite_frames.add_frame(&"default", frame_texture)
		_tree_sprite_frames.append(sprite_frames)

	for path: String in TREE_STUMP_TEXTURE_PATHS:
		_tree_stump_textures.append(_load_and_pad_texture(path, TREE_RENDER_SIZE, false))


func _load_bush_visuals() -> void:
	_bush_sprite_frames.clear()

	for path: String in BUSH_TEXTURE_PATHS:
		var frames: Array[Texture2D] = _slice_bush_sprite_sheet(path)
		var sprite_frames := SpriteFrames.new()
		sprite_frames.set_animation_speed(&"default", BUSH_ANIMATION_FPS)
		sprite_frames.set_animation_loop(&"default", true)
		for frame_texture: Texture2D in frames:
			sprite_frames.add_frame(&"default", frame_texture)
		_bush_sprite_frames.append(sprite_frames)


func _load_png_texture(path: String, fallback_size: Vector2i, use_resource_loader: bool = true) -> Texture2D:
	if use_resource_loader:
		var texture := load(path) as Texture2D
		if texture != null:
			return texture

	var image := Image.load_from_file(ProjectSettings.globalize_path(path))
	if image == null:
		push_error("Failed to load texture: %s" % path)
		return ImageTexture.create_from_image(Image.create(fallback_size.x, fallback_size.y, false, Image.FORMAT_RGBA8))

	image.convert(Image.FORMAT_RGBA8)
	return ImageTexture.create_from_image(image)


func _load_and_pad_texture(path: String, target_size: Vector2i, use_resource_loader: bool = true) -> Texture2D:
	var texture: Texture2D = _load_png_texture(path, target_size, use_resource_loader)
	return _pad_texture_to_size(texture, target_size)


func _pad_texture_to_size(texture: Texture2D, target_size: Vector2i) -> Texture2D:
	if texture == null:
		return null

	var image: Image = texture.get_image()
	image.convert(Image.FORMAT_RGBA8)
	if image.get_width() == target_size.x and image.get_height() == target_size.y:
		return ImageTexture.create_from_image(image)

	var padded := Image.create(target_size.x, target_size.y, false, Image.FORMAT_RGBA8)
	padded.fill(Color(0.0, 0.0, 0.0, 0.0))
	var paste_x: int = maxi(0, (target_size.x - image.get_width()) >> 1)
	var paste_y: int = maxi(0, target_size.y - image.get_height())
	padded.blit_rect(image, Rect2i(Vector2i.ZERO, Vector2i(image.get_width(), image.get_height())), Vector2i(paste_x, paste_y))
	return ImageTexture.create_from_image(padded)


func _slice_tree_sprite_sheet(path: String) -> Array[Texture2D]:
	var frames: Array[Texture2D] = []
	var texture: Texture2D = _load_png_texture(path, TREE_RENDER_SIZE, false)
	if texture == null:
		return frames

	var sheet: Image = texture.get_image()
	sheet.convert(Image.FORMAT_RGBA8)
	var frame_width: int = maxi(1, int(round(float(sheet.get_width()) / float(TREE_VARIANT_FRAME_COUNT))))
	var frame_height: int = sheet.get_height()

	for frame_index in range(TREE_VARIANT_FRAME_COUNT):
		var frame_image := Image.create(TREE_RENDER_SIZE.x, TREE_RENDER_SIZE.y, false, Image.FORMAT_RGBA8)
		frame_image.fill(Color(0.0, 0.0, 0.0, 0.0))
		var source_rect := Rect2i(Vector2i(frame_index * frame_width, 0), Vector2i(frame_width, frame_height))
		var paste_x: int = maxi(0, (TREE_RENDER_SIZE.x - frame_width) >> 1)
		var paste_y: int = maxi(0, TREE_RENDER_SIZE.y - frame_height)
		frame_image.blit_rect(sheet, source_rect, Vector2i(paste_x, paste_y))
		frames.append(ImageTexture.create_from_image(frame_image))

	return frames


func _slice_bush_sprite_sheet(path: String) -> Array[Texture2D]:
	var frames: Array[Texture2D] = []
	var texture: Texture2D = _load_png_texture(path, RESOURCE_RENDER_SIZE, false)
	if texture == null:
		return frames

	var sheet: Image = texture.get_image()
	sheet.convert(Image.FORMAT_RGBA8)
	var frame_width: int = maxi(1, int(round(float(sheet.get_width()) / float(BUSH_VARIANT_FRAME_COUNT))))
	var frame_height: int = sheet.get_height()

	for frame_index in range(BUSH_VARIANT_FRAME_COUNT):
		var frame_image := Image.create(RESOURCE_RENDER_SIZE.x, RESOURCE_RENDER_SIZE.y, false, Image.FORMAT_RGBA8)
		frame_image.fill(Color(0.0, 0.0, 0.0, 0.0))
		var source_rect := Rect2i(Vector2i(frame_index * frame_width, 0), Vector2i(frame_width, frame_height))
		var paste_x: int = maxi(0, (RESOURCE_RENDER_SIZE.x - frame_width) >> 1)
		var paste_y: int = maxi(0, RESOURCE_RENDER_SIZE.y - frame_height)
		frame_image.blit_rect(sheet, source_rect, Vector2i(paste_x, paste_y))
		frames.append(ImageTexture.create_from_image(frame_image))

	return frames


func _load_water_foam_texture() -> Texture2D:
	for path in [WATER_FOAM_SPRITEFRAMES_PATH, "res://assets/terrain/Water Foam.tres"]:
		var sprite_frames: SpriteFrames = load(path) as SpriteFrames
		if sprite_frames != null and sprite_frames.has_animation(&"default"):
			var frame_count: int = sprite_frames.get_frame_count(&"default")
			if frame_count > 0:
				var frame_texture: Texture2D = sprite_frames.get_frame_texture(&"default", 0)
				if frame_texture is AtlasTexture:
					return (frame_texture as AtlasTexture).atlas
				return frame_texture
	var png_texture: Texture2D = _load_png_texture(WATER_FOAM_TEXTURE_PATH, Vector2i(256, 64), false)
	if png_texture != null and png_texture.get_width() > 1 and png_texture.get_height() > 1:
		return png_texture
	return _build_water_foam_texture(Vector2i(256, 64))


func _build_water_noise_texture(size: Vector2i) -> Texture2D:
	var image := Image.create(size.x, size.y, false, Image.FORMAT_RGBA8)

	for y in range(size.y):
		for x in range(size.x):
			var u: float = float(x) / float(size.x)
			var v: float = float(y) / float(size.y)
			var wave_a: float = 0.5 + 0.5 * sin(TAU * ((u * 3.0) + (v * 1.0)))
			var wave_b: float = 0.5 + 0.5 * sin(TAU * ((u * 1.0) - (v * 4.0)) + 1.7)
			var wave_c: float = 0.5 + 0.5 * cos(TAU * ((u * 2.5) + (v * 2.0)) + 0.9)
			var value: float = clampf((wave_a * 0.4) + (wave_b * 0.35) + (wave_c * 0.25), 0.0, 1.0)
			image.set_pixel(x, y, Color(value, value, value, 1.0))

	return ImageTexture.create_from_image(image)


func _build_water_foam_texture(size: Vector2i) -> Texture2D:
	var image := Image.create(size.x, size.y, false, Image.FORMAT_RGBA8)

	for y in range(size.y):
		for x in range(size.x):
			var u: float = float(x) / float(size.x)
			var v: float = float(y) / float(size.y)
			var wave_a: float = 0.5 + 0.5 * sin(TAU * ((u * 4.0) + (v * 3.0)) + 0.6)
			var wave_b: float = 0.5 + 0.5 * sin(TAU * ((u * 7.0) - (v * 5.0)) + 2.4)
			var wave_c: float = 0.5 + 0.5 * cos(TAU * ((u * 5.5) + (v * 6.5)) + 1.2)
			var pattern: float = (wave_a * 0.45) + (wave_b * 0.35) + (wave_c * 0.20)
			var breakup: float = 0.75 + (0.25 * (0.5 + 0.5 * sin(TAU * ((u * 2.0) + (v * 2.0)))))
			var alpha: float = _smoothstep(0.58, 0.88, pattern) * breakup
			image.set_pixel(x, y, Color(0.94, 0.96, 0.97, alpha))

	return ImageTexture.create_from_image(image)


func get_content_overlay_texture(resource: ResourceNodeData, has_building: bool, building_type: int = BUILDING_TENT) -> Texture2D:
	if has_building:
		return get_building_overlay_texture(building_type)
	if resource == null:
		return null

	return get_resource_visual(resource, Vector2i.ZERO).get("texture", null)


func get_resource_visual(resource: ResourceNodeData, coords: Vector2i = Vector2i.ZERO) -> Dictionary:
	if resource == null:
		return {}

	var resource_type: int = resource.get_resource_type()
	match resource_type:
		ResourceNodeData.ResourceType.TREE:
			var tree_variant: int = _tree_variant_index(coords)
			if resource.get_amount() < TREE_STUMP_THRESHOLD:
				var stump_texture: Texture2D = _tree_stump_texture(tree_variant)
				return {
					"texture": stump_texture,
					"origin": Vector2(_resource_origin_for_texture(resource_type, stump_texture)),
					"render_size": Vector2(_texture_size(stump_texture)),
				}

			var tree_texture: Texture2D = _tree_preview_texture(tree_variant)
			return {
				"texture": tree_texture,
				"origin": Vector2(_resource_origin_for_texture(resource_type, tree_texture)),
				"render_size": Vector2(_texture_size(tree_texture)),
				"sprite_frames": _tree_frames(tree_variant),
				"frame": _tree_start_frame(coords),
				"frame_progress": _tree_start_progress(coords),
			}
		ResourceNodeData.ResourceType.STONE:
			return {
				"texture": _stone_texture,
				"origin": Vector2(_resource_origin_for_texture(resource_type, _stone_texture)),
				"render_size": Vector2(_texture_size(_stone_texture)),
			}
		ResourceNodeData.ResourceType.FOOD:
			return {
				"texture": _berry_bush_texture,
				"origin": Vector2(_resource_origin_for_texture(resource_type, _berry_bush_texture)),
				"render_size": Vector2(_texture_size(_berry_bush_texture)),
			}
		ResourceNodeData.ResourceType.BUSH:
			var bush_variant: int = _bush_variant_index(coords)
			var bush_texture: Texture2D = _bush_preview_texture(bush_variant)
			return {
				"texture": bush_texture,
				"origin": Vector2(_resource_origin_for_texture(resource_type, bush_texture)),
				"render_size": Vector2(_texture_size(bush_texture)),
				"sprite_frames": _bush_frames(bush_variant),
				"frame": _bush_start_frame(coords),
				"frame_progress": _bush_start_progress(coords),
			}
		ResourceNodeData.ResourceType.MEAT:
			return {
				"texture": _meat_texture,
				"origin": Vector2(_resource_origin_for_texture(resource_type, _meat_texture)),
				"render_size": Vector2(_texture_size(_meat_texture)),
			}
		_:
			return {}


func get_building_overlay_texture(building_type: int) -> Texture2D:
	match building_type:
		BUILDING_CAMPFIRE:
			return _campfire_texture
		BUILDING_FISHING_BOAT:
			return _fishing_boat_texture
		BUILDING_IMPERIAL_HOUSE_1, BUILDING_IMPERIAL_HOUSE_2, BUILDING_IMPERIAL_HOUSE_3, BUILDING_IMPERIAL_ARCHERY, BUILDING_IMPERIAL_BARRACKS, BUILDING_IMPERIAL_TOWER:
			return _imperial_building_textures.get(building_type, null)
		_:
			return _tent_texture


func get_content_overlay_origin(has_building: bool, content_type: int = -1) -> Vector2:
	if has_building:
		return Vector2(_building_origin(content_type))
	return Vector2(_resource_origin(content_type))


func get_resource_overlay_origin(resource_type: int) -> Vector2:
	return Vector2(_resource_origin(resource_type))


func get_building_overlay_origin(building_type: int) -> Vector2:
	return Vector2(_building_origin(building_type))


func get_resource_support_size(resource_type: int) -> Vector2:
	match resource_type:
		ResourceNodeData.ResourceType.STONE:
			return Vector2(STONE_FOOTPRINT_WIDTH, STONE_FOOTPRINT_WIDTH * 0.5)
		ResourceNodeData.ResourceType.FOOD:
			return Vector2(FOOD_FOOTPRINT_WIDTH, FOOD_FOOTPRINT_WIDTH * 0.5)
		ResourceNodeData.ResourceType.BUSH:
			return Vector2(BUSH_FOOTPRINT_WIDTH, BUSH_FOOTPRINT_WIDTH * 0.5)
		_:
			return Vector2(TREE_FOOTPRINT_WIDTH, TREE_FOOTPRINT_WIDTH * 0.5)


func get_building_support_size(building_type: int) -> Vector2:
	match building_type:
		BUILDING_CAMPFIRE:
			return Vector2(CAMPFIRE_FOOTPRINT_WIDTH, CAMPFIRE_FOOTPRINT_WIDTH * 0.5)
		BUILDING_FISHING_BOAT:
			return Vector2(FISHING_BOAT_FOOTPRINT_WIDTH, FISHING_BOAT_FOOTPRINT_WIDTH * 0.5)
		BUILDING_IMPERIAL_ARCHERY:
			return Vector2(IMPERIAL_ARCHERY_FOOTPRINT_WIDTH, IMPERIAL_ARCHERY_FOOTPRINT_WIDTH * 0.5)
		BUILDING_IMPERIAL_BARRACKS:
			return Vector2(IMPERIAL_BARRACKS_FOOTPRINT_WIDTH, IMPERIAL_BARRACKS_FOOTPRINT_WIDTH * 0.5)
		BUILDING_IMPERIAL_TOWER:
			return Vector2(IMPERIAL_TOWER_FOOTPRINT_WIDTH, IMPERIAL_TOWER_FOOTPRINT_WIDTH * 0.5)
		BUILDING_IMPERIAL_HOUSE_1, BUILDING_IMPERIAL_HOUSE_2, BUILDING_IMPERIAL_HOUSE_3:
			return Vector2(IMPERIAL_HOUSE_FOOTPRINT_WIDTH, IMPERIAL_HOUSE_FOOTPRINT_WIDTH * 0.5)
		_:
			return Vector2(TENT_FOOTPRINT_WIDTH, TENT_FOOTPRINT_WIDTH * 0.5)


func get_resource_render_size() -> Vector2:
	return Vector2(TREE_RENDER_SIZE)


func get_resource_render_size_for_type(resource_type: int) -> Vector2:
	match resource_type:
		ResourceNodeData.ResourceType.TREE:
			return Vector2(TREE_RENDER_SIZE)
		ResourceNodeData.ResourceType.BUSH:
			return Vector2(RESOURCE_RENDER_SIZE)
		_:
			return Vector2(RESOURCE_RENDER_SIZE)


func get_building_render_size() -> Vector2:
	return Vector2(BUILDING_RENDER_SIZE)


func get_building_render_size_for_type(building_type: int) -> Vector2:
	var texture: Texture2D = get_building_overlay_texture(building_type)
	return Vector2(_texture_size(texture))


func _texture_size(texture: Texture2D) -> Vector2i:
	if texture == null:
		return Vector2i.ZERO
	return Vector2i(texture.get_width(), texture.get_height())


func _tree_variant_index(coords: Vector2i) -> int:
	if _tree_sprite_frames.is_empty():
		return 0
	var seed_value: int = abs((coords.x * 92821) ^ (coords.y * 68917))
	return posmod(seed_value, _tree_sprite_frames.size())


func _tree_frames(variant_index: int) -> SpriteFrames:
	if _tree_sprite_frames.is_empty():
		return null
	return _tree_sprite_frames[posmod(variant_index, _tree_sprite_frames.size())]


func _tree_preview_texture(variant_index: int) -> Texture2D:
	var frames: SpriteFrames = _tree_frames(variant_index)
	if frames == null or frames.get_frame_count(&"default") <= 0:
		return null
	return frames.get_frame_texture(&"default", 0)


func _tree_stump_texture(variant_index: int) -> Texture2D:
	if _tree_stump_textures.is_empty():
		return null
	return _tree_stump_textures[posmod(variant_index, _tree_stump_textures.size())]


func _bush_variant_index(coords: Vector2i) -> int:
	if _bush_sprite_frames.is_empty():
		return 0
	var seed_value: int = abs((coords.x * 71237) ^ (coords.y * 53161))
	return posmod(seed_value, _bush_sprite_frames.size())


func _bush_frames(variant_index: int) -> SpriteFrames:
	if _bush_sprite_frames.is_empty():
		return null
	return _bush_sprite_frames[posmod(variant_index, _bush_sprite_frames.size())]


func _bush_preview_texture(variant_index: int) -> Texture2D:
	var frames: SpriteFrames = _bush_frames(variant_index)
	if frames == null or frames.get_frame_count(&"default") <= 0:
		return null
	return frames.get_frame_texture(&"default", 0)


func _tree_start_frame(coords: Vector2i) -> int:
	return posmod(abs((coords.x * 13) + (coords.y * 7)), TREE_VARIANT_FRAME_COUNT)


func _tree_start_progress(coords: Vector2i) -> float:
	return fposmod(float(abs((coords.x * 37) - (coords.y * 17))) * 0.137, 1.0)


func _bush_start_frame(coords: Vector2i) -> int:
	return posmod(abs((coords.x * 9) + (coords.y * 5)), BUSH_VARIANT_FRAME_COUNT)


func _bush_start_progress(coords: Vector2i) -> float:
	return fposmod(float(abs((coords.x * 19) - (coords.y * 11))) * 0.173, 1.0)


func _atlas_coords_to_resource_type(atlas_coords: Vector2i) -> int:
	match atlas_coords:
		RESOURCE_STONE_TILE:
			return ResourceNodeData.ResourceType.STONE
		RESOURCE_FOOD_TILE:
			return ResourceNodeData.ResourceType.FOOD
		RESOURCE_BUSH_TILE:
			return ResourceNodeData.ResourceType.BUSH
		RESOURCE_MEAT_TILE:
			return ResourceNodeData.ResourceType.MEAT
		_:
			return ResourceNodeData.ResourceType.TREE


func _atlas_coords_to_building_type(atlas_coords: Vector2i) -> int:
	match atlas_coords:
		BUILDING_CAMPFIRE_TILE:
			return BUILDING_CAMPFIRE
		BUILDING_FISHING_BOAT_TILE:
			return BUILDING_FISHING_BOAT
		_:
			return BUILDING_TENT


func _resource_origin(resource_type: int) -> Vector2i:
	match resource_type:
		ResourceNodeData.ResourceType.STONE:
			return _origin_for_support_footprint(STONE_FOOTPRINT_WIDTH, RESOURCE_RENDER_SIZE)
		ResourceNodeData.ResourceType.FOOD:
			return _origin_for_support_footprint(FOOD_FOOTPRINT_WIDTH, RESOURCE_RENDER_SIZE)
		ResourceNodeData.ResourceType.BUSH:
			return _origin_for_support_footprint(BUSH_FOOTPRINT_WIDTH, RESOURCE_RENDER_SIZE)
		ResourceNodeData.ResourceType.MEAT:
			return _origin_for_support_footprint(FOOD_FOOTPRINT_WIDTH, RESOURCE_RENDER_SIZE)
		_:
			return _origin_for_support_footprint(TREE_FOOTPRINT_WIDTH, TREE_RENDER_SIZE)


func _building_origin(building_type: int) -> Vector2i:
	var render_size: Vector2i = _texture_size(get_building_overlay_texture(building_type))
	match building_type:
		BUILDING_CAMPFIRE:
			return _origin_for_support_footprint(CAMPFIRE_FOOTPRINT_WIDTH, render_size)
		BUILDING_FISHING_BOAT:
			return _origin_for_support_footprint(FISHING_BOAT_FOOTPRINT_WIDTH, render_size)
		BUILDING_IMPERIAL_ARCHERY:
			return _origin_for_support_footprint(IMPERIAL_ARCHERY_FOOTPRINT_WIDTH, render_size)
		BUILDING_IMPERIAL_BARRACKS:
			return _origin_for_support_footprint(IMPERIAL_BARRACKS_FOOTPRINT_WIDTH, render_size)
		BUILDING_IMPERIAL_TOWER:
			return _origin_for_support_footprint(IMPERIAL_TOWER_FOOTPRINT_WIDTH, render_size)
		BUILDING_IMPERIAL_HOUSE_1, BUILDING_IMPERIAL_HOUSE_2, BUILDING_IMPERIAL_HOUSE_3:
			return _origin_for_support_footprint(IMPERIAL_HOUSE_FOOTPRINT_WIDTH, render_size)
		_:
			return _origin_for_support_footprint(TENT_FOOTPRINT_WIDTH, render_size)


func _resource_origin_for_texture(resource_type: int, texture: Texture2D) -> Vector2i:
	var render_size: Vector2i = _texture_size(texture)
	match resource_type:
		ResourceNodeData.ResourceType.STONE:
			return _origin_for_support_footprint(STONE_FOOTPRINT_WIDTH, render_size)
		ResourceNodeData.ResourceType.FOOD:
			return _origin_for_support_footprint(FOOD_FOOTPRINT_WIDTH, render_size)
		ResourceNodeData.ResourceType.BUSH:
			return _origin_for_support_footprint(BUSH_FOOTPRINT_WIDTH, render_size)
		ResourceNodeData.ResourceType.MEAT:
			return _origin_for_support_footprint(FOOD_FOOTPRINT_WIDTH, render_size)
		_:
			return _origin_for_support_footprint(TREE_FOOTPRINT_WIDTH, render_size)


func _origin_for_support_footprint(footprint_width: int, render_size: Vector2i) -> Vector2i:
	var footprint_height: int = int(round(float(footprint_width) * 0.5))
	var pivot_y: int = render_size.y - (footprint_height >> 1)
	return Vector2i(-(render_size.x >> 1), -pivot_y)


func _build_highlight_texture() -> Texture2D:
	var image := Image.create(TILE_SIZE.x * 3, TILE_SIZE.y, false, Image.FORMAT_RGBA8)
	image.fill(Color(0.0, 0.0, 0.0, 0.0))
	_draw_hover_diamond(image, 0)
	_draw_selected_diamond(image, TILE_SIZE.x)
	_draw_selected_content_diamond(image, TILE_SIZE.x * 2)
	return ImageTexture.create_from_image(image)


func _draw_hover_diamond(image: Image, offset_x: int) -> void:
	_fill_diamond(image, offset_x, Color(1.0, 1.0, 1.0, 0.12))
	_draw_diamond_outline(image, offset_x, Color(1.0, 1.0, 1.0, 0.22))


func _draw_selected_diamond(image: Image, offset_x: int) -> void:
	_fill_diamond(image, offset_x, Color(1.0, 0.95, 0.52, 0.12))
	_draw_diamond_outline(image, offset_x, Color(1.0, 0.95, 0.52, 0.95))


func _draw_selected_content_diamond(image: Image, offset_x: int) -> void:
	_fill_diamond(image, offset_x, Color(1.0, 1.0, 1.0, 0.22))
	_fill_diamond(image, offset_x, Color(1.0, 0.95, 0.52, 0.10))
	_draw_diamond_outline(image, offset_x, Color(1.0, 0.95, 0.52, 0.98))


func _draw_diamond_outline(image: Image, offset_x: int, color: Color) -> void:
	var half_width: int = TILE_SIZE.x >> 1
	var half_height: int = TILE_SIZE.y >> 1
	var center_x: int = offset_x + half_width
	var top := Vector2i(center_x, 0)
	var right := Vector2i(offset_x + TILE_SIZE.x - 1, half_height)
	var bottom := Vector2i(center_x, TILE_SIZE.y - 1)
	var left := Vector2i(offset_x, half_height)

	_draw_line(image, top, right, color)
	_draw_line(image, right, bottom, color)
	_draw_line(image, bottom, left, color)
	_draw_line(image, left, top, color)


func _fill_diamond(image: Image, offset_x: int, color: Color) -> void:
	var half_width: int = TILE_SIZE.x >> 1
	var half_height: int = TILE_SIZE.y >> 1
	var center_x: int = offset_x + half_width

	for y in range(TILE_SIZE.y):
		var normalized_y: float = absf(float(y - half_height) / float(half_height))
		var row_half_width: int = int(round((1.0 - normalized_y) * float(half_width - 1)))
		var start_x: int = center_x - row_half_width
		var end_x: int = center_x + row_half_width
		for x in range(start_x, end_x + 1):
			if x >= offset_x and x < offset_x + TILE_SIZE.x:
				image.set_pixel(x, y, color)


func _draw_line(image: Image, from: Vector2i, to: Vector2i, color: Color) -> void:
	var steps: int = maxi(abs(to.x - from.x), abs(to.y - from.y))
	if steps == 0:
		image.set_pixel(from.x, from.y, color)
		return

	for i in range(steps + 1):
		var t: float = float(i) / float(steps)
		var x: int = int(round(lerpf(float(from.x), float(to.x), t)))
		var y: int = int(round(lerpf(float(from.y), float(to.y), t)))
		if x >= 0 and x < image.get_width() and y >= 0 and y < image.get_height():
			image.set_pixel(x, y, color)
