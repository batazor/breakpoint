class_name WorldGridTest
extends GdUnitTestSuite

const CellData := preload("res://scripts/cell.gd")
const ResourceNodeData := preload("res://scripts/resource_node.gd")
const WorldGridData := preload("res://scripts/world_grid.gd")


func test_find_path_routes_around_blocked_ocean_cell() -> void:
	var grid := WorldGridData.new(3, 3)
	grid.get_cell(Vector2i(1, 1)).set_terrain(CellData.Terrain.OCEAN)

	var path := grid.find_path(Vector2i(0, 1), Vector2i(2, 1))

	assert_array(path).contains_exactly(
		Vector2i(0, 1),
		Vector2i(0, 0),
		Vector2i(1, 0),
		Vector2i(2, 0),
		Vector2i(2, 1)
	)


func test_find_path_returns_empty_if_target_cell_is_blocked() -> void:
	var grid := WorldGridData.new(3, 3)
	grid.set_resource(Vector2i(2, 1), ResourceNodeData.new(ResourceNodeData.ResourceType.TREE, 10))

	var path := grid.find_path(Vector2i(0, 1), Vector2i(2, 1))

	assert_array(path).is_empty()


func test_food_gather_target_is_same_cell() -> void:
	var grid := WorldGridData.new(3, 3)
	grid.set_resource(Vector2i(1, 1), ResourceNodeData.new(ResourceNodeData.ResourceType.FOOD, 6))

	assert_that(grid.get_gather_target(Vector2i(1, 1))).is_equal(Vector2i(1, 1))


func test_tree_gather_target_is_adjacent_walkable_cell() -> void:
	var grid := WorldGridData.new(3, 3)
	grid.set_resource(Vector2i(1, 1), ResourceNodeData.new(ResourceNodeData.ResourceType.TREE, 12))

	assert_that(grid.get_gather_target(Vector2i(1, 1))).is_equal(Vector2i(0, 1))


func test_set_resource_respects_terrain_rules() -> void:
	var grid := WorldGridData.new(2, 2)
	grid.get_cell(Vector2i(0, 0)).set_terrain(CellData.Terrain.OCEAN)
	grid.get_cell(Vector2i(1, 0)).set_terrain(CellData.Terrain.GRASS)

	var tree_on_ocean := grid.set_resource(Vector2i(0, 0), ResourceNodeData.new(ResourceNodeData.ResourceType.TREE, 10))
	var tree_on_grass := grid.set_resource(Vector2i(1, 0), ResourceNodeData.new(ResourceNodeData.ResourceType.TREE, 10))

	assert_bool(tree_on_ocean).is_false()
	assert_bool(tree_on_grass).is_true()


func test_bush_can_be_placed_on_grass_and_yields_one_wood() -> void:
	var grid := WorldGridData.new(2, 1)
	grid.get_cell(Vector2i(0, 0)).set_terrain(CellData.Terrain.GRASS)
	grid.get_cell(Vector2i(1, 0)).set_terrain(CellData.Terrain.OCEAN)

	var bush_on_grass := grid.set_resource(Vector2i(0, 0), ResourceNodeData.new(ResourceNodeData.ResourceType.BUSH, 1))
	var bush_on_ocean := grid.set_resource(Vector2i(1, 0), ResourceNodeData.new(ResourceNodeData.ResourceType.BUSH, 1))
	var harvest := grid.harvest_resource(Vector2i(0, 0), 3)

	assert_bool(bush_on_grass).is_true()
	assert_bool(bush_on_ocean).is_false()
	assert_that(int(harvest.get("type", -1))).is_equal(ResourceNodeData.ResourceType.TREE)
	assert_that(int(harvest.get("taken", 0))).is_equal(1)
