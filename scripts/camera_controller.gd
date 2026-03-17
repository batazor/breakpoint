class_name CameraController
extends Camera2D

@export var move_speed: float = 800.0
@export var initial_zoom: float = 0.7
@export var zoom_speed: float = 0.1
@export var min_zoom: float = 0.5
@export var max_zoom: float = 2.0
@export var left_mouse_drag_enabled: bool = true
@export var left_drag_threshold: float = 8.0
@export var gesture_pan_multiplier: float = 1.0
@export var gesture_zoom_sensitivity: float = 1.0
@export var gesture_inertia_enabled: bool = true
@export var gesture_inertia_response: float = 0.35
@export var gesture_inertia_damping: float = 10.0
@export var gesture_inertia_threshold: float = 25.0
@export var map_size_tiles: Vector2i = Vector2i(50, 50)
@export var fallback_tile_size: Vector2 = Vector2(64.0, 32.0)
@export var bounds_margin_top_left: Vector2 = Vector2(192.0, 128.0)
@export var bounds_margin_bottom_right: Vector2 = Vector2(192.0, 320.0)
@export var zoom_travel_margin_horizontal: float = 320.0
@export var zoom_travel_margin_vertical: float = 260.0
@export var terrain_layer_path: NodePath = NodePath("../TerrainLayer")
@export var center_on_ready: bool = true

const POSITION_SMOOTHING: float = 14.0
const ZOOM_SMOOTHING: float = 16.0

var _terrain_layer: TileMapLayer = null
var _target_position: Vector2 = Vector2.ZERO
var _target_zoom: float = 1.0
var _is_dragging: bool = false
var _drag_button_index: int = -1
var _left_drag_pending: bool = false
var _drag_start_position: Vector2 = Vector2.ZERO
var _previous_mouse_position: Vector2 = Vector2.ZERO
var _is_initialized: bool = false
var _gesture_velocity: Vector2 = Vector2.ZERO


func _ready() -> void:
	make_current()
	_terrain_layer = get_node_or_null(terrain_layer_path) as TileMapLayer
	_target_position = position
	_target_zoom = _clamp_zoom_value(initial_zoom)
	zoom = Vector2.ONE * _target_zoom

	# Defer final setup so sibling TileMapLayers are fully configured first.
	call_deferred("_finish_setup")


func _process(delta: float) -> void:
	if not _is_initialized:
		return

	_update_keyboard_movement(delta)
	_update_gesture_inertia(delta)
	_apply_smoothing(delta)


func _input(event: InputEvent) -> void:
	if event.is_action_pressed("zoom_in"):
		_adjust_zoom(-zoom_speed)
		return

	if event.is_action_pressed("zoom_out"):
		_adjust_zoom(zoom_speed)
		return

	if event is InputEventMouseButton:
		_handle_mouse_button(event as InputEventMouseButton)
		return

	if event is InputEventPanGesture:
		_pan_from_gesture(event as InputEventPanGesture)
		return

	if event is InputEventMagnifyGesture:
		_zoom_from_gesture(event as InputEventMagnifyGesture)
		return

	if event is InputEventMouseMotion:
		_handle_mouse_motion(event as InputEventMouseMotion)


func _finish_setup() -> void:
	if center_on_ready:
		_target_position = _get_world_bounds().get_center()

	_target_position = _clamp_camera_position(_target_position)
	position = _target_position
	_is_initialized = true


func snap_to_world_position(target: Vector2) -> void:
	_target_position = _clamp_camera_position(target)
	position = _target_position


func pan_to_world_position(target: Vector2, duration: float) -> void:
	var clamped_target: Vector2 = _clamp_camera_position(target)
	if duration <= 0.0:
		snap_to_world_position(clamped_target)
		return

	var tween := create_tween()
	tween.set_ease(Tween.EASE_IN_OUT)
	tween.set_trans(Tween.TRANS_CUBIC)
	tween.tween_property(self, "_target_position", clamped_target, duration)


func _update_keyboard_movement(delta: float) -> void:
	var input_vector: Vector2 = Input.get_vector("move_left", "move_right", "move_up", "move_down")
	if input_vector == Vector2.ZERO:
		return

	_gesture_velocity = Vector2.ZERO
	var scaled_speed: float = move_speed * _target_zoom
	_target_position += input_vector.normalized() * scaled_speed * delta
	_target_position = _clamp_camera_position(_target_position)


func _apply_smoothing(delta: float) -> void:
	var new_zoom: float = lerpf(zoom.x, _target_zoom, _smoothing_weight(ZOOM_SMOOTHING, delta))
	zoom = Vector2.ONE * _clamp_zoom_value(new_zoom)

	_target_position = _clamp_camera_position(_target_position)
	position = position.lerp(_target_position, _smoothing_weight(POSITION_SMOOTHING, delta))
	position = _clamp_camera_position(position)


func _start_drag(button_index: int, pointer_position: Vector2) -> void:
	_is_dragging = true
	_drag_button_index = button_index
	_left_drag_pending = false
	_gesture_velocity = Vector2.ZERO
	_target_position = position
	_drag_start_position = pointer_position
	_previous_mouse_position = pointer_position


func _pan_from_mouse_drag(event: InputEventMouseMotion) -> void:
	var mouse_delta: Vector2 = event.position - _previous_mouse_position
	_previous_mouse_position = event.position

	_target_position -= mouse_delta * _target_zoom
	_target_position = _clamp_camera_position(_target_position)


func _handle_mouse_button(event: InputEventMouseButton) -> void:
	if event.button_index == MOUSE_BUTTON_MIDDLE:
		if event.pressed:
			_start_drag(MOUSE_BUTTON_MIDDLE, event.position)
			get_viewport().set_input_as_handled()
		elif _drag_button_index == MOUSE_BUTTON_MIDDLE:
			_stop_drag(true)
		return

	if not left_mouse_drag_enabled or event.button_index != MOUSE_BUTTON_LEFT:
		return

	if event.pressed:
		_left_drag_pending = true
		_drag_button_index = MOUSE_BUTTON_LEFT
		_drag_start_position = event.position
		_previous_mouse_position = event.position
		return

	if _drag_button_index == MOUSE_BUTTON_LEFT and _is_dragging:
		_stop_drag(true)
		return

	if _drag_button_index == MOUSE_BUTTON_LEFT:
		_left_drag_pending = false
		_drag_button_index = -1


func _handle_mouse_motion(event: InputEventMouseMotion) -> void:
	if _drag_button_index == MOUSE_BUTTON_LEFT and _left_drag_pending and not _is_dragging:
		if event.position.distance_to(_drag_start_position) >= left_drag_threshold:
			_start_drag(MOUSE_BUTTON_LEFT, _drag_start_position)
			_pan_from_mouse_drag(event)
			get_viewport().set_input_as_handled()
		return

	if not _is_dragging:
		return

	_pan_from_mouse_drag(event)
	get_viewport().set_input_as_handled()


func _stop_drag(consume_event: bool) -> void:
	_is_dragging = false
	_left_drag_pending = false
	_drag_button_index = -1
	if consume_event:
		get_viewport().set_input_as_handled()


func _pan_from_gesture(event: InputEventPanGesture) -> void:
	# macOS trackpads emit pan gestures instead of middle-mouse dragging.
	var pan_delta: Vector2 = -event.delta * gesture_pan_multiplier * _target_zoom
	_target_position += pan_delta
	_target_position = _clamp_camera_position(_target_position)

	if gesture_inertia_enabled:
		# Keep a rolling velocity estimate so the camera coasts after the gesture ends.
		var target_velocity: Vector2 = pan_delta * 60.0
		_gesture_velocity = _gesture_velocity.lerp(target_velocity, clampf(gesture_inertia_response, 0.0, 1.0))


func _adjust_zoom(delta_zoom: float) -> void:
	_target_zoom = _clamp_zoom_value(_target_zoom + delta_zoom)
	_target_position = _clamp_camera_position(_target_position)


func _zoom_from_gesture(event: InputEventMagnifyGesture) -> void:
	if is_zero_approx(event.factor - 1.0):
		return

	# Gesture factor > 1 means magnify, while Camera2D zoom uses smaller values to zoom in.
	var scaled_factor: float = pow(maxf(event.factor, 0.001), gesture_zoom_sensitivity)
	_target_zoom = _clamp_zoom_value(_target_zoom / scaled_factor)
	_target_position = _clamp_camera_position(_target_position)


func _clamp_zoom_value(value: float) -> float:
	return clampf(value, minf(min_zoom, max_zoom), maxf(min_zoom, max_zoom))


func _clamp_camera_position(candidate: Vector2) -> Vector2:
	var world_bounds: Rect2 = _get_world_bounds()
	var world_center: Vector2 = world_bounds.get_center()
	# Clamp against the visible viewport so the camera cannot drift far beyond the map edges.
	var clamp_zoom: float = _get_clamp_zoom()
	var half_view: Vector2 = get_viewport_rect().size * 0.5 * clamp_zoom
	var margin_scale: float = _get_zoom_margin_scale(clamp_zoom)
	var dynamic_top_left_margin: Vector2 = bounds_margin_top_left * margin_scale
	var dynamic_bottom_right_margin: Vector2 = bounds_margin_bottom_right * margin_scale
	var zoom_margin := Vector2(
		zoom_travel_margin_horizontal * margin_scale,
		zoom_travel_margin_vertical * margin_scale
	)

	var min_position: Vector2 = world_bounds.position - dynamic_top_left_margin - zoom_margin + half_view
	var max_position: Vector2 = world_bounds.end + dynamic_bottom_right_margin + zoom_margin - half_view

	return Vector2(
		_clamp_axis(candidate.x, min_position.x, max_position.x, world_center.x),
		_clamp_axis(candidate.y, min_position.y, max_position.y, world_center.y)
	)


func _clamp_axis(value: float, min_value: float, max_value: float, fallback_center: float) -> float:
	if min_value > max_value:
		return fallback_center
	return clampf(value, min_value, max_value)


func _get_world_bounds() -> Rect2:
	if map_size_tiles.x <= 0 or map_size_tiles.y <= 0:
		return Rect2(position, Vector2.ZERO)

	var corners: Array[Vector2] = [
		_map_to_world(Vector2i(0, 0)),
		_map_to_world(Vector2i(map_size_tiles.x - 1, 0)),
		_map_to_world(Vector2i(0, map_size_tiles.y - 1)),
		_map_to_world(Vector2i(map_size_tiles.x - 1, map_size_tiles.y - 1)),
	]

	var min_x: float = corners[0].x
	var max_x: float = corners[0].x
	var min_y: float = corners[0].y
	var max_y: float = corners[0].y

	for corner: Vector2 in corners:
		min_x = minf(min_x, corner.x)
		max_x = maxf(max_x, corner.x)
		min_y = minf(min_y, corner.y)
		max_y = maxf(max_y, corner.y)

	var half_tile: Vector2 = _get_half_tile_extents()
	var top_left := Vector2(min_x - half_tile.x, min_y - half_tile.y)
	var size := Vector2((max_x - min_x) + half_tile.x * 2.0, (max_y - min_y) + half_tile.y * 2.0)
	return Rect2(top_left, size)


func _map_to_world(coords: Vector2i) -> Vector2:
	if _terrain_layer != null and _terrain_layer.tile_set != null:
		return _terrain_layer.map_to_local(coords)

	var half_tile: Vector2 = _get_half_tile_extents()
	return Vector2(
		(coords.x - coords.y) * half_tile.x,
		(coords.x + coords.y) * half_tile.y
	)


func _get_half_tile_extents() -> Vector2:
	if _terrain_layer != null and _terrain_layer.tile_set != null:
		var tile_size: Vector2i = _terrain_layer.tile_set.tile_size
		return Vector2(float(tile_size.x) * 0.5, float(tile_size.y) * 0.5)

	return fallback_tile_size * 0.5


func _smoothing_weight(speed: float, delta: float) -> float:
	return 1.0 - exp(-speed * delta)


func _get_clamp_zoom() -> float:
	return _target_zoom if _is_initialized else zoom.x


func _get_zoom_margin_scale(clamp_zoom: float) -> float:
	# When zoomed in (Camera2D zoom < 1), allow extra travel to reach the map edges.
	return maxf(1.0, 1.0 / maxf(clamp_zoom, 0.001))


func _update_gesture_inertia(delta: float) -> void:
	if not gesture_inertia_enabled or _is_dragging or _gesture_velocity == Vector2.ZERO:
		return

	_target_position += _gesture_velocity * delta
	_target_position = _clamp_camera_position(_target_position)

	var damping_weight: float = _smoothing_weight(gesture_inertia_damping, delta)
	_gesture_velocity = _gesture_velocity.lerp(Vector2.ZERO, damping_weight)
	if _gesture_velocity.length() < gesture_inertia_threshold:
		_gesture_velocity = Vector2.ZERO
