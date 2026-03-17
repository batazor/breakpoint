class_name CellTest
extends GdUnitTestSuite

const CellData := preload("res://scripts/cell.gd")
const ResourceNodeData := preload("res://scripts/resource_node.gd")


func test_height_and_moisture_are_clamped() -> void:
	var cell := CellData.new()

	cell.set_height(2.5)
	cell.set_moisture(-1.0)

	assert_float(cell.get_height()).is_equal(1.0)
	assert_float(cell.get_moisture()).is_equal(0.0)


func test_ocean_cell_is_not_walkable() -> void:
	var cell := CellData.new(Vector2i.ZERO, CellData.Terrain.OCEAN)

	assert_bool(cell.is_walkable()).is_false()


func test_food_resource_keeps_cell_walkable_but_tree_blocks_it() -> void:
	var cell := CellData.new(Vector2i.ZERO, CellData.Terrain.GRASS)

	cell.set_resource(ResourceNodeData.new(ResourceNodeData.ResourceType.FOOD, 8))
	assert_bool(cell.is_walkable()).is_true()

	cell.set_resource(ResourceNodeData.new(ResourceNodeData.ResourceType.TREE, 20))
	assert_bool(cell.is_walkable()).is_false()


func test_harvest_returns_taken_amount_and_clears_depleted_resource() -> void:
	var cell := CellData.new(Vector2i.ZERO, CellData.Terrain.GRASS)
	cell.set_resource(ResourceNodeData.new(ResourceNodeData.ResourceType.FOOD, 3))

	var harvest := cell.harvest(5)

	assert_dict(harvest).has_size(2)
	assert_int(harvest.get("type")).is_equal(ResourceNodeData.ResourceType.FOOD)
	assert_int(harvest.get("taken")).is_equal(3)
	assert_object(cell.get_resource()).is_null()
	assert_bool(cell.has_resource()).is_false()
	assert_bool(cell.is_walkable()).is_true()


func test_terrain_name_returns_unknown_for_invalid_value() -> void:
	assert_str(CellData.terrain_name(-99)).is_equal("UNKNOWN")
