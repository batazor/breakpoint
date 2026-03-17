class_name FactionManagerTest
extends GdUnitTestSuite

const ResourceNodeData := preload("res://scripts/resource_node.gd")


func test_reset_builds_named_factions_with_default_relation() -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = 12345
	var manager := FactionManagerData.new()

	manager.reset([0, 1], rng)

	assert_str(manager.get_faction_name(0)).is_not_empty()
	assert_str(manager.get_faction_name(1)).is_not_empty()
	assert_int(manager.get_relation(0, 1)).is_equal(50)
	assert_int(manager.get_relation(1, 0)).is_equal(50)


func test_storage_and_trade_flags_are_managed_per_faction() -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = 7
	var manager := FactionManagerData.new()
	manager.reset([0, 1], rng)

	assert_int(manager.add_to_storage(1, ResourceNodeData.ResourceType.TREE, 12, 50)).is_equal(12)
	assert_int(manager.get_storage_amount(1, ResourceNodeData.ResourceType.TREE)).is_equal(12)
	assert_int(manager.remove_from_storage(1, ResourceNodeData.ResourceType.TREE, 5)).is_equal(5)
	assert_int(manager.get_storage_amount(1, ResourceNodeData.ResourceType.TREE)).is_equal(7)

	assert_bool(manager.is_trade_unlocked(1)).is_false()
	manager.set_trade_unlocked(1, true)
	assert_bool(manager.is_trade_unlocked(1)).is_true()


func test_relation_changes_are_symmetric_and_clamped() -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = 19
	var manager := FactionManagerData.new()
	manager.reset([0, 1], rng)

	assert_int(manager.change_relation(0, 1, 80, -100, 100)).is_equal(100)
	assert_int(manager.get_relation(0, 1)).is_equal(100)
	assert_int(manager.get_relation(1, 0)).is_equal(100)

	assert_int(manager.change_relation(0, 1, -250, -100, 100)).is_equal(-100)
	assert_int(manager.get_relation(0, 1)).is_equal(-100)
	assert_int(manager.get_relation(1, 0)).is_equal(-100)
