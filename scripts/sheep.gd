class_name Sheep
extends Node2D

const FRAME_SIZE: Vector2i = Vector2i(128, 128)
const FOOT_ANCHOR: Vector2 = Vector2(0.0, -4.0)
## Сдвиг вверх, чтобы спрайт не перекрывал водные тайлы ниже (изометрия 128x64)
const VISUAL_OFFSET: Vector2 = Vector2(0.0, -28.0)
const IDLE_TEXTURE_PATH: String = "res://assets/animals/sheep/Sheep_Grass.png"
const MOVE_TEXTURE_PATH: String = "res://assets/animals/sheep/Sheep_Move.png"
const IDLE_FRAME_COUNT: int = 12
const MOVE_FRAME_COUNT: int = 4
const IDLE_ANIMATION: StringName = &"idle"
const MOVE_ANIMATION: StringName = &"move"
const IDLE_FPS: float = 6.0
const MOVE_FPS: float = 9.0
const WANDER_INTERVAL_MIN: float = 1.5
const WANDER_INTERVAL_MAX: float = 3.0

@export var move_speed: float = 138.0

@onready var sprite: AnimatedSprite2D = $AnimatedSprite2D

var world_grid: WorldGrid = null
var terrain_layer: TileMapLayer = null
var world: Node = null
var grid_position: Vector2i = Vector2i.ZERO

var _move_path: Array[Vector2i] = []
var _move_path_index: int = 0
var _rng: RandomNumberGenerator = RandomNumberGenerator.new()
var _wander_timer: float = 0.0

static var _shared_frames: SpriteFrames = null
static var _animation_offsets: Dictionary = {}


func configure(p_world_grid: WorldGrid, p_terrain_layer: TileMapLayer, p_world: Node, coords: Vector2i, rng_seed: int) -> void:
	world_grid = p_world_grid
	terrain_layer = p_terrain_layer
	world = p_world
	grid_position = coords
	position = terrain_layer.map_to_local(coords) + VISUAL_OFFSET
	_rng.seed = rng_seed


func _ready() -> void:
	_ensure_sprite_frames()
	sprite.sprite_frames = _shared_frames
	sprite.centered = true
	if _shared_frames == null or not _shared_frames.has_animation(IDLE_ANIMATION):
		return
	_play_animation(IDLE_ANIMATION)
	_reset_wander_timer()


func _process(delta: float) -> void:
	if terrain_layer == null:
		return

	if _advance_movement(delta):
		return

	_wander_timer -= delta
	if _wander_timer > 0.0:
		return

	_reset_wander_timer()
	_try_wander()


func is_moving() -> bool:
	return _move_path_index < _move_path.size()


func move_to_cell(target_coords: Vector2i) -> bool:
	if world_grid == null or terrain_layer == null:
		return false
	if target_coords == grid_position:
		return true

	var path: Array[Vector2i] = world_grid.find_path(grid_position, target_coords)
	if path.is_empty():
		return false

	move_along_path(path)
	return true


func move_along_path(path: Array[Vector2i]) -> void:
	_move_path = path
	_move_path_index = 0
	if _move_path.size() > 0 and _move_path[0] == grid_position:
		_move_path_index = 1
	if is_moving():
		_set_facing_toward(_move_path[_move_path_index])
		_play_animation(MOVE_ANIMATION)
	else:
		_play_animation(IDLE_ANIMATION)


func stop() -> void:
	_move_path.clear()
	_move_path_index = 0
	_play_animation(IDLE_ANIMATION)


func panic_escape_from(threat_coords: Vector2i) -> bool:
	if world_grid == null:
		return false

	var best_target: Vector2i = WorldGrid.INVALID_COORDS
	var best_score: int = -1
	var candidates: Array[Vector2i] = world_grid.get_walkable_neighbors(grid_position)
	candidates.shuffle()

	for candidate: Vector2i in candidates:
		if not _can_move_to(candidate):
			continue

		var score: int = abs(candidate.x - threat_coords.x) + abs(candidate.y - threat_coords.y)
		if score > best_score:
			best_score = score
			best_target = candidate

	if best_target == WorldGrid.INVALID_COORDS:
		return false

	move_along_path([grid_position, best_target])
	return true


func _try_wander() -> void:
	if world_grid == null or is_moving():
		return

	var candidates: Array[Vector2i] = world_grid.get_walkable_neighbors(grid_position)
	candidates.shuffle()

	for candidate: Vector2i in candidates:
		if not _can_move_to(candidate):
			continue
		move_along_path([grid_position, candidate])
		return


func _can_move_to(coords: Vector2i) -> bool:
	if coords == grid_position:
		return false
	if world != null and world.has_method("can_place_sheep_at"):
		return bool(world.call("can_place_sheep_at", coords, self))
	return world_grid != null and world_grid.is_cell_walkable_for_unit(coords)


func _advance_movement(delta: float) -> bool:
	if not is_moving():
		return false

	var target_cell: Vector2i = _move_path[_move_path_index]
	var target_world: Vector2 = terrain_layer.map_to_local(target_cell) + VISUAL_OFFSET
	var step_distance: float = move_speed * delta
	var to_target: Vector2 = target_world - position

	if to_target.length() <= step_distance:
		position = target_world
		grid_position = target_cell
		_move_path_index += 1
		if is_moving():
			_set_facing_toward(_move_path[_move_path_index])
		else:
			_play_animation(IDLE_ANIMATION)
	else:
		position += to_target.normalized() * step_distance
		_set_facing_toward(target_cell)

	return true


func _set_facing_toward(target_cell: Vector2i) -> void:
	var delta: Vector2i = target_cell - grid_position
	if delta.x < 0:
		sprite.flip_h = true
	elif delta.x > 0:
		sprite.flip_h = false


func _play_animation(animation_name: StringName) -> void:
	if sprite.sprite_frames == null or not sprite.sprite_frames.has_animation(animation_name):
		return
	if sprite.animation == animation_name and sprite.is_playing():
		return

	sprite.offset = _animation_offsets.get(animation_name, Vector2.ZERO)
	sprite.play(animation_name)


func _reset_wander_timer() -> void:
	_wander_timer = _rng.randf_range(WANDER_INTERVAL_MIN, WANDER_INTERVAL_MAX)


func _ensure_sprite_frames() -> void:
	if _shared_frames != null and _shared_frames.has_animation(IDLE_ANIMATION) and _shared_frames.has_animation(MOVE_ANIMATION):
		return

	_shared_frames = SpriteFrames.new()
	_animation_offsets.clear()
	var idle_texture: Texture2D = _load_texture(IDLE_TEXTURE_PATH)
	var move_texture: Texture2D = _load_texture(MOVE_TEXTURE_PATH)

	if idle_texture == null or move_texture == null:
		push_error("Failed to load sheep textures.")
		return

	_add_animation(IDLE_ANIMATION, idle_texture, IDLE_FRAME_COUNT, IDLE_FPS)
	_add_animation(MOVE_ANIMATION, move_texture, MOVE_FRAME_COUNT, MOVE_FPS)


func _load_texture(path: String) -> Texture2D:
	var texture := load(path) as Texture2D
	if texture != null:
		return texture

	var image: Image = Image.load_from_file(ProjectSettings.globalize_path(path))
	if image == null:
		return null

	image.convert(Image.FORMAT_RGBA8)
	return ImageTexture.create_from_image(image)


func _add_animation(animation_name: StringName, texture: Texture2D, frame_count: int, fps: float) -> void:
	_shared_frames.add_animation(animation_name)
	_shared_frames.set_animation_speed(animation_name, fps)
	_shared_frames.set_animation_loop(animation_name, true)
	_animation_offsets[animation_name] = _calculate_animation_offset(texture, frame_count)

	for frame_index in range(frame_count):
		var atlas := AtlasTexture.new()
		atlas.atlas = texture
		atlas.region = Rect2(frame_index * FRAME_SIZE.x, 0, FRAME_SIZE.x, FRAME_SIZE.y)
		_shared_frames.add_frame(animation_name, atlas)


func _calculate_animation_offset(texture: Texture2D, frame_count: int) -> Vector2:
	var image: Image = texture.get_image()
	image.convert(Image.FORMAT_RGBA8)

	var total := Vector2.ZERO
	var counted: int = 0
	for frame_index in range(frame_count):
		var frame_image: Image = image.get_region(Rect2i(frame_index * FRAME_SIZE.x, 0, FRAME_SIZE.x, FRAME_SIZE.y))
		var bbox: Rect2i = frame_image.get_used_rect()
		if bbox.size == Vector2i.ZERO:
			continue

		var bottom_center := Vector2(
			float(bbox.position.x) + float(bbox.size.x) * 0.5,
			float(bbox.position.y + bbox.size.y)
		)
		total += FOOT_ANCHOR - (bottom_center - Vector2(FRAME_SIZE) * 0.5)
		counted += 1

	if counted <= 0:
		return Vector2.ZERO

	var offset: Vector2 = total / float(counted)
	return Vector2(round(offset.x), round(offset.y))
