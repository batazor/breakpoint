class_name MapRendererTest
extends GdUnitTestSuite

const CellData := preload("res://scripts/cell.gd")
const MapRendererData := preload("res://scripts/map_renderer.gd")
const ResourceNodeData := preload("res://scripts/resource_node.gd")
const WorldGridData := preload("res://scripts/world_grid.gd")


func test_resource_sprites_use_same_anchor_and_origin_as_hover_logic() -> void:
	var setup: Dictionary = _create_renderer_setup()
	var renderer: MapRendererData = setup.get("renderer") as MapRendererData
	var terrain_layer: TileMapLayer = setup.get("terrain_layer") as TileMapLayer
	var resource_layer: TileMapLayer = setup.get("resource_layer") as TileMapLayer
	var grid: WorldGridData = WorldGridData.new(4, 1)

	grid.get_cell(Vector2i(0, 0)).set_terrain(CellData.Terrain.GRASS)
	grid.get_cell(Vector2i(1, 0)).set_terrain(CellData.Terrain.ROCK)
	grid.get_cell(Vector2i(2, 0)).set_terrain(CellData.Terrain.GRASS)
	grid.get_cell(Vector2i(3, 0)).set_terrain(CellData.Terrain.FOREST)
	grid.set_resource(Vector2i(0, 0), ResourceNodeData.new(ResourceNodeData.ResourceType.TREE, 20))
	grid.set_resource(Vector2i(1, 0), ResourceNodeData.new(ResourceNodeData.ResourceType.STONE, 20))
	grid.set_resource(Vector2i(2, 0), ResourceNodeData.new(ResourceNodeData.ResourceType.FOOD, 20))
	grid.set_resource(Vector2i(3, 0), ResourceNodeData.new(ResourceNodeData.ResourceType.BUSH, 1))

	renderer.render_resource_layer(grid, resource_layer)
	
	var tree_visual: Dictionary = renderer.get_resource_visual(grid.get_cell(Vector2i(0, 0)).get_resource(), Vector2i(0, 0))
	_assert_object_sprite(
		resource_layer,
		"Resource_0_0",
		terrain_layer.map_to_local(Vector2i(0, 0)),
		tree_visual.get("origin", Vector2.ZERO),
		"AnimatedSprite2D"
	)
	_assert_object_sprite(
		resource_layer,
		"Resource_1_0",
		terrain_layer.map_to_local(Vector2i(1, 0)),
		renderer.get_resource_visual(grid.get_cell(Vector2i(1, 0)).get_resource(), Vector2i(1, 0)).get("origin", Vector2.ZERO),
		"Sprite2D"
	)
	_assert_object_sprite(
		resource_layer,
		"Resource_2_0",
		terrain_layer.map_to_local(Vector2i(2, 0)),
		renderer.get_resource_visual(grid.get_cell(Vector2i(2, 0)).get_resource(), Vector2i(2, 0)).get("origin", Vector2.ZERO),
		"Sprite2D"
	)
	_assert_object_sprite(
		resource_layer,
		"Resource_3_0",
		terrain_layer.map_to_local(Vector2i(3, 0)),
		renderer.get_resource_visual(grid.get_cell(Vector2i(3, 0)).get_resource(), Vector2i(3, 0)).get("origin", Vector2.ZERO),
		"AnimatedSprite2D"
	)


func test_building_sprites_use_same_anchor_and_origin_as_hover_logic() -> void:
	var setup: Dictionary = _create_renderer_setup()
	var renderer: MapRendererData = setup.get("renderer") as MapRendererData
	var terrain_layer: TileMapLayer = setup.get("terrain_layer") as TileMapLayer
	var buildings_layer: TileMapLayer = setup.get("buildings_layer") as TileMapLayer

	renderer.render_buildings_layer(buildings_layer, {
		Vector2i(1, 1): MapRendererData.BUILDING_TENT,
		Vector2i(2, 1): MapRendererData.BUILDING_CAMPFIRE,
	})

	_assert_object_sprite(
		buildings_layer,
		"Building_1_1",
		terrain_layer.map_to_local(Vector2i(1, 1)),
		renderer.get_building_overlay_origin(MapRendererData.BUILDING_TENT),
		"Sprite2D"
	)
	_assert_object_sprite(
		buildings_layer,
		"Building_2_1",
		terrain_layer.map_to_local(Vector2i(2, 1)),
		renderer.get_building_overlay_origin(MapRendererData.BUILDING_CAMPFIRE),
		"Sprite2D"
	)


func test_refresh_cell_removes_resource_sprite_when_resource_is_removed() -> void:
	var setup: Dictionary = _create_renderer_setup()
	var renderer: MapRendererData = setup.get("renderer") as MapRendererData
	var terrain_layer: TileMapLayer = setup.get("terrain_layer") as TileMapLayer
	var resource_layer: TileMapLayer = setup.get("resource_layer") as TileMapLayer
	var grid: WorldGridData = WorldGridData.new(1, 1)

	grid.get_cell(Vector2i.ZERO).set_terrain(CellData.Terrain.GRASS)
	grid.set_resource(Vector2i.ZERO, ResourceNodeData.new(ResourceNodeData.ResourceType.TREE, 10))
	renderer.render_resource_layer(grid, resource_layer)
	assert_object(resource_layer.find_child("Resource_0_0", false, false)).is_not_null()

	grid.clear_resource(Vector2i.ZERO)
	renderer.refresh_cell(grid, Vector2i.ZERO, terrain_layer, resource_layer)

	assert_object(resource_layer.find_child("Resource_0_0", false, false)).is_null()


func test_tree_below_threshold_renders_stump_sprite() -> void:
	var setup: Dictionary = _create_renderer_setup()
	var renderer: MapRendererData = setup.get("renderer") as MapRendererData
	var terrain_layer: TileMapLayer = setup.get("terrain_layer") as TileMapLayer
	var resource_layer: TileMapLayer = setup.get("resource_layer") as TileMapLayer
	var grid: WorldGridData = WorldGridData.new(1, 1)

	grid.get_cell(Vector2i.ZERO).set_terrain(CellData.Terrain.GRASS)
	grid.set_resource(Vector2i.ZERO, ResourceNodeData.new(ResourceNodeData.ResourceType.TREE, 10))
	renderer.render_resource_layer(grid, resource_layer)

	var visual: Dictionary = renderer.get_resource_visual(grid.get_cell(Vector2i.ZERO).get_resource(), Vector2i.ZERO)
	_assert_object_sprite(
		resource_layer,
		"Resource_0_0",
		terrain_layer.map_to_local(Vector2i.ZERO),
		visual.get("origin", Vector2.ZERO),
		"Sprite2D"
	)


func _assert_object_sprite(
	layer: Node,
	node_name: String,
	expected_anchor: Vector2,
	expected_origin: Vector2,
	expected_sprite_type: String
) -> void:
	var anchor := layer.find_child(node_name, false, false) as Node2D
	assert_object(anchor).is_not_null()
	assert_that(anchor.position).is_equal(expected_anchor)
	
	var sprite := anchor.get_child(0) as Node2D
	assert_object(sprite).is_not_null()
	assert_str(sprite.get_class()).is_equal(expected_sprite_type)
	assert_that(sprite.position).is_equal(expected_origin)


func _create_renderer_setup() -> Dictionary:
	var terrain_layer: TileMapLayer = TileMapLayer.new()
	var resource_layer: TileMapLayer = TileMapLayer.new()
	var highlight_layer: TileMapLayer = TileMapLayer.new()
	var buildings_layer: TileMapLayer = TileMapLayer.new()
	var water_layer: Node2D = Node2D.new()
	var renderer: MapRendererData = MapRendererData.new()

	auto_free(terrain_layer)
	auto_free(resource_layer)
	auto_free(highlight_layer)
	auto_free(buildings_layer)
	auto_free(water_layer)

	renderer.setup_layers(terrain_layer, resource_layer, highlight_layer, buildings_layer, water_layer)

	return {
		"renderer": renderer,
		"terrain_layer": terrain_layer,
		"resource_layer": resource_layer,
		"highlight_layer": highlight_layer,
		"buildings_layer": buildings_layer,
		"water_layer": water_layer,
	}
