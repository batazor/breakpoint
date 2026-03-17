class_name BiomeResolverTest
extends GdUnitTestSuite

const BiomeResolverData := preload("res://scripts/biome_resolver.gd")
const CellData := preload("res://scripts/cell.gd")


func test_height_below_ocean_level_returns_ocean() -> void:
	var resolver := BiomeResolverData.new()

	assert_int(resolver.get_terrain(0.2, 0.5)).is_equal(CellData.Terrain.OCEAN)


func test_height_between_ocean_and_coast_returns_coast() -> void:
	var resolver := BiomeResolverData.new()

	assert_int(resolver.get_terrain(0.4, 0.5)).is_equal(CellData.Terrain.COAST)


func test_high_and_dry_cell_becomes_rock() -> void:
	var resolver := BiomeResolverData.new()

	assert_int(resolver.get_terrain(0.9, 0.2)).is_equal(CellData.Terrain.ROCK)


func test_moisture_thresholds_map_to_sand_dirt_grass_and_forest() -> void:
	var resolver := BiomeResolverData.new()

	assert_int(resolver.get_terrain(0.6, 0.1)).is_equal(CellData.Terrain.SAND)
	assert_int(resolver.get_terrain(0.6, 0.3)).is_equal(CellData.Terrain.DIRT)
	assert_int(resolver.get_terrain(0.6, 0.5)).is_equal(CellData.Terrain.GRASS)
	assert_int(resolver.get_terrain(0.6, 0.9)).is_equal(CellData.Terrain.FOREST)


func test_inputs_are_clamped_before_resolving() -> void:
	var resolver := BiomeResolverData.new()

	assert_int(resolver.get_terrain(-1.0, 2.0)).is_equal(CellData.Terrain.OCEAN)
