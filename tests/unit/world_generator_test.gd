class_name WorldGeneratorTest
extends GdUnitTestSuite

const CellData := preload("res://scripts/cell.gd")
const WorldGeneratorData := preload("res://scripts/world_generator.gd")


func test_generate_into_cells_is_deterministic_for_same_seed() -> void:
	var generator := WorldGeneratorData.new()
	generator.world_seed = 12345

	var first_cells: Array[CellData] = _build_cells(8, 8)
	var second_cells: Array[CellData] = _build_cells(8, 8)

	generator.generate_into_cells(first_cells, 8, 8)
	generator.generate_into_cells(second_cells, 8, 8)

	for i in range(first_cells.size()):
		var first: CellData = first_cells[i]
		var second: CellData = second_cells[i]
		assert_float(first.get_height()).is_equal_approx(second.get_height(), 0.0001)
		assert_float(first.get_moisture()).is_equal_approx(second.get_moisture(), 0.0001)
		assert_int(first.get_terrain()).is_equal(second.get_terrain())


func test_different_seed_changes_generated_map() -> void:
	var first_generator := WorldGeneratorData.new()
	var second_generator := WorldGeneratorData.new()
	first_generator.world_seed = 100
	second_generator.world_seed = 200

	var first_cells: Array[CellData] = _build_cells(10, 10)
	var second_cells: Array[CellData] = _build_cells(10, 10)
	first_generator.generate_into_cells(first_cells, 10, 10)
	second_generator.generate_into_cells(second_cells, 10, 10)

	var changed_cells: int = 0
	for i in range(first_cells.size()):
		var first: CellData = first_cells[i]
		var second: CellData = second_cells[i]
		if (
			not is_equal_approx(first.get_height(), second.get_height())
			or not is_equal_approx(first.get_moisture(), second.get_moisture())
			or first.get_terrain() != second.get_terrain()
		):
			changed_cells += 1

	assert_int(changed_cells).is_greater(0)


func test_center_region_is_higher_on_average_than_corners() -> void:
	var generator := WorldGeneratorData.new()
	generator.world_seed = 1337

	var cells: Array[CellData] = _build_cells(25, 25)
	generator.generate_into_cells(cells, 25, 25)

	var center_average: float = _average_height(cells, 25, [
		Vector2i(11, 11), Vector2i(12, 11), Vector2i(13, 11),
		Vector2i(11, 12), Vector2i(12, 12), Vector2i(13, 12),
		Vector2i(11, 13), Vector2i(12, 13), Vector2i(13, 13),
	])
	var corner_average: float = _average_height(cells, 25, [
		Vector2i(0, 0), Vector2i(1, 0), Vector2i(0, 1), Vector2i(1, 1),
		Vector2i(23, 0), Vector2i(24, 0), Vector2i(23, 1), Vector2i(24, 1),
		Vector2i(0, 23), Vector2i(1, 23), Vector2i(0, 24), Vector2i(1, 24),
		Vector2i(23, 23), Vector2i(24, 23), Vector2i(23, 24), Vector2i(24, 24),
	])

	assert_float(center_average).is_greater(corner_average)


func _build_cells(width: int, height: int) -> Array[CellData]:
	var cells: Array[CellData] = []
	cells.resize(width * height)

	for y in range(height):
		for x in range(width):
			var coords := Vector2i(x, y)
			cells[(y * width) + x] = CellData.new(coords, CellData.Terrain.GRASS)

	return cells


func _average_height(cells: Array[CellData], width: int, coords_list: Array[Vector2i]) -> float:
	var total: float = 0.0

	for coords: Vector2i in coords_list:
		total += cells[(coords.y * width) + coords.x].get_height()

	return total / float(coords_list.size())
