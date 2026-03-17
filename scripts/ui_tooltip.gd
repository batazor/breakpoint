extends PanelContainer

const MOUSE_OFFSET: Vector2 = Vector2(16.0, 16.0)
const MARGIN: float = 8.0

@onready var _label: Label = $Margin/Label


func _ready() -> void:
	var style := StyleBoxFlat.new()
	style.bg_color = Color(0.12, 0.12, 0.18, 0.95)
	style.border_width_left = 2
	style.border_width_top = 2
	style.border_width_right = 2
	style.border_width_bottom = 2
	style.border_color = Color(0.4, 0.4, 0.5, 0.8)
	style.corner_radius_top_left = 4
	style.corner_radius_top_right = 4
	style.corner_radius_bottom_right = 4
	style.corner_radius_bottom_left = 4
	add_theme_stylebox_override("panel", style)


func _process(_delta: float) -> void:
	if visible:
		_follow_mouse()


func _follow_mouse() -> void:
	var viewport: Viewport = get_viewport()
	if viewport == null:
		return

	var mouse_pos: Vector2 = viewport.get_mouse_position()
	var tooltip_size: Vector2 = self.size
	var viewport_size: Vector2 = viewport.get_visible_rect().size

	position = mouse_pos + MOUSE_OFFSET

	# Keep tooltip on screen
	if position.x + tooltip_size.x > viewport_size.x - MARGIN:
		position.x = viewport_size.x - tooltip_size.x - MARGIN
	if position.y + tooltip_size.y > viewport_size.y - MARGIN:
		position.y = viewport_size.y - tooltip_size.y - MARGIN
	if position.x < MARGIN:
		position.x = MARGIN
	if position.y < MARGIN:
		position.y = MARGIN


func show_tooltip(text: String) -> void:
	if text.is_empty():
		hide_tooltip()
		return

	_label.text = text
	visible = true


func hide_tooltip() -> void:
	visible = false
