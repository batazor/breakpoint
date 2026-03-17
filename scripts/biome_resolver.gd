class_name BiomeResolver
extends Resource

const CellData := preload("res://scripts/cell.gd")

@export var ocean_level: float = 0.35
@export var coast_level: float = 0.42
@export var rocky_level: float = 0.78
@export var sand_moisture: float = 0.20
@export var dirt_moisture: float = 0.38
@export var forest_moisture: float = 0.70


func get_terrain(height: float, moisture: float) -> int:
	var clamped_height: float = clampf(height, 0.0, 1.0)
	var clamped_moisture: float = clampf(moisture, 0.0, 1.0)

	if clamped_height < ocean_level:
		return CellData.Terrain.OCEAN
	if clamped_height < coast_level:
		return CellData.Terrain.COAST
	if clamped_height >= rocky_level and clamped_moisture < forest_moisture:
		return CellData.Terrain.ROCK
	if clamped_moisture < sand_moisture:
		return CellData.Terrain.SAND
	if clamped_moisture < dirt_moisture:
		return CellData.Terrain.DIRT
	if clamped_moisture < forest_moisture:
		return CellData.Terrain.GRASS
	return CellData.Terrain.FOREST
