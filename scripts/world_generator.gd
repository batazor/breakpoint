class_name WorldGenerator
extends Resource

const CellData := preload("res://scripts/cell.gd")
const BiomeResolverData := preload("res://scripts/biome_resolver.gd")

@export var world_seed: int = 1337
@export var falloff_strength: float = 1.2
@export var falloff_power: float = 2.2
@export var center_height_bonus: float = 0.10
@export var height_frequency: float = 0.035
@export var moisture_frequency: float = 0.075
@export var continent_frequency: float = 0.016
@export var warp_frequency: float = 0.055
@export var warp_strength: float = 4.0
@export_range(0.0, 0.5, 0.01) var continent_variation_strength: float = 0.22
@export_range(0.0, 0.4, 0.01) var coastal_moisture_strength: float = 0.18
@export_range(0.0, 0.4, 0.01) var altitude_dryness_strength: float = 0.12
@export_range(1, 8, 1) var height_octaves: int = 5
@export_range(1, 8, 1) var moisture_octaves: int = 4

var biome_resolver: BiomeResolverData = BiomeResolverData.new()
var _height_noise: FastNoiseLite = FastNoiseLite.new()
var _moisture_noise: FastNoiseLite = FastNoiseLite.new()
var _continent_noise: FastNoiseLite = FastNoiseLite.new()
var _warp_noise_x: FastNoiseLite = FastNoiseLite.new()
var _warp_noise_y: FastNoiseLite = FastNoiseLite.new()


func _init() -> void:
	_configure_noise()


func generate_into_cells(cells: Array[CellData], map_width: int, map_height: int) -> void:
	_configure_noise()

	for cell: CellData in cells:
		if cell == null:
			continue

		var coords: Vector2i = cell.get_coords()
		var height_value: float = _sample_height(coords, map_width, map_height)
		var moisture_value: float = _sample_moisture(coords, height_value)

		cell.set_height(height_value)
		cell.set_moisture(moisture_value)
		cell.set_terrain(biome_resolver.get_terrain(height_value, moisture_value))
		cell.clear_resource()


func _configure_noise() -> void:
	_height_noise.seed = world_seed
	_height_noise.noise_type = FastNoiseLite.TYPE_SIMPLEX_SMOOTH
	_height_noise.frequency = height_frequency
	_height_noise.fractal_type = FastNoiseLite.FRACTAL_FBM
	_height_noise.fractal_octaves = height_octaves
	_height_noise.fractal_gain = 0.5
	_height_noise.fractal_lacunarity = 2.0

	_moisture_noise.seed = world_seed + 7919
	_moisture_noise.noise_type = FastNoiseLite.TYPE_PERLIN
	_moisture_noise.frequency = moisture_frequency
	_moisture_noise.fractal_type = FastNoiseLite.FRACTAL_FBM
	_moisture_noise.fractal_octaves = moisture_octaves
	_moisture_noise.fractal_gain = 0.5
	_moisture_noise.fractal_lacunarity = 2.1

	_continent_noise.seed = world_seed + 1237
	_continent_noise.noise_type = FastNoiseLite.TYPE_SIMPLEX
	_continent_noise.frequency = continent_frequency
	_continent_noise.fractal_type = FastNoiseLite.FRACTAL_FBM
	_continent_noise.fractal_octaves = 3
	_continent_noise.fractal_gain = 0.55
	_continent_noise.fractal_lacunarity = 2.0

	_warp_noise_x.seed = world_seed + 1777
	_warp_noise_x.noise_type = FastNoiseLite.TYPE_SIMPLEX
	_warp_noise_x.frequency = warp_frequency

	_warp_noise_y.seed = world_seed + 3559
	_warp_noise_y.noise_type = FastNoiseLite.TYPE_SIMPLEX
	_warp_noise_y.frequency = warp_frequency


func _sample_height(coords: Vector2i, map_width: int, map_height: int) -> float:
	var warped_coords: Vector2 = _warp_coords(coords)
	var base_height: float = _normalize_noise(_height_noise.get_noise_2d(warped_coords.x, warped_coords.y))
	var continent_shape: float = _normalize_noise(_continent_noise.get_noise_2d(warped_coords.x + 311.0, warped_coords.y - 173.0))
	var distance: float = _normalized_distance_to_center(coords, map_width, map_height)
	# Macro continent noise modulates the edge erosion so shorelines produce broader bays,
	# peninsulas, and less perfectly circular islands.
	var falloff_variation: float = lerpf(
		1.0 + continent_variation_strength,
		1.0 - continent_variation_strength,
		continent_shape
	)
	var mask: float = _continent_falloff(distance) * falloff_variation
	var center_bonus: float = (1.0 - distance) * center_height_bonus
	var inland_variation: float = (continent_shape - 0.5) * continent_variation_strength * 0.35
	return clampf(base_height + center_bonus + inland_variation - mask, 0.0, 1.0)


func _sample_moisture(coords: Vector2i, height_value: float) -> float:
	var warped_coords: Vector2 = _warp_coords(coords + Vector2i(131, 79))
	var base_moisture: float = _normalize_noise(_moisture_noise.get_noise_2d(warped_coords.x, warped_coords.y))
	# Cells near the shoreline get a humidity boost, while elevated terrain dries out a bit.
	var coast_delta: float = absf(height_value - biome_resolver.coast_level)
	var coastal_band: float = 1.0 - clampf(coast_delta / 0.18, 0.0, 1.0)
	var coastal_bonus: float = _smoothstep(0.0, 1.0, coastal_band) * coastal_moisture_strength
	var altitude_dryness: float = _smoothstep(biome_resolver.coast_level, 1.0, height_value) * altitude_dryness_strength
	return clampf(base_moisture + coastal_bonus - altitude_dryness, 0.0, 1.0)


func _warp_coords(coords: Vector2i) -> Vector2:
	var x: float = float(coords.x)
	var y: float = float(coords.y)
	# A light domain warp keeps coastlines from becoming perfectly smooth circles.
	var offset_x: float = _warp_noise_x.get_noise_2d(x, y) * warp_strength
	var offset_y: float = _warp_noise_y.get_noise_2d(x + 97.0, y - 53.0) * warp_strength
	return Vector2(x + offset_x, y + offset_y)


func _normalized_distance_to_center(coords: Vector2i, map_width: int, map_height: int) -> float:
	var center_x: float = float(map_width - 1) * 0.5
	var center_y: float = float(map_height - 1) * 0.5
	var nx: float = 0.0 if center_x <= 0.0 else (float(coords.x) - center_x) / center_x
	var ny: float = 0.0 if center_y <= 0.0 else (float(coords.y) - center_y) / center_y
	return clampf(sqrt((nx * nx) + (ny * ny)) / sqrt(2.0), 0.0, 1.0)


func _continent_falloff(distance_to_center: float) -> float:
	return pow(clampf(distance_to_center, 0.0, 1.0), falloff_power) * falloff_strength


func _normalize_noise(value: float) -> float:
	return clampf((value * 0.5) + 0.5, 0.0, 1.0)


func _smoothstep(edge0: float, edge1: float, value: float) -> float:
	if is_equal_approx(edge0, edge1):
		return 0.0

	var t: float = clampf((value - edge0) / (edge1 - edge0), 0.0, 1.0)
	return t * t * (3.0 - 2.0 * t)
