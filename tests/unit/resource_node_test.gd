class_name ResourceNodeTest
extends GdUnitTestSuite

const ResourceNodeData := preload("res://scripts/resource_node.gd")


func test_init_clamps_negative_amount_to_zero() -> void:
	var resource := ResourceNodeData.new(ResourceNodeData.ResourceType.STONE, -4)

	assert_int(resource.get_amount()).is_equal(0)
	assert_bool(resource.is_depleted()).is_true()


func test_food_is_walkable_and_tree_is_not() -> void:
	var food := ResourceNodeData.new(ResourceNodeData.ResourceType.FOOD, 6)
	var tree := ResourceNodeData.new(ResourceNodeData.ResourceType.TREE, 6)

	assert_bool(food.is_walkable()).is_true()
	assert_bool(tree.is_walkable()).is_false()


func test_harvest_takes_up_to_available_amount() -> void:
	var resource := ResourceNodeData.new(ResourceNodeData.ResourceType.STONE, 5)

	var taken := resource.harvest(9)

	assert_int(taken).is_equal(5)
	assert_int(resource.get_amount()).is_equal(0)
	assert_bool(resource.is_depleted()).is_true()


func test_type_name_returns_unknown_for_invalid_value() -> void:
	assert_str(ResourceNodeData.type_name(-1)).is_equal("UNKNOWN")
