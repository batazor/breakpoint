extends Control

signal option_selected(option_id: StringName)
signal closed()

const CARD_MIN_SIZE: Vector2 = Vector2(248.0, 116.0)
const PANEL_MIN_SIZE: Vector2 = Vector2(620.0, 0.0)

@onready var _backdrop: ColorRect = $Backdrop
@onready var _panel: PanelContainer = $Center/Panel
@onready var _title_label: Label = $Center/Panel/Margin/Content/Header/Title
@onready var _body_label: Label = $Center/Panel/Margin/Content/Body
@onready var _options_container: HFlowContainer = $Center/Panel/Margin/Content/Options
@onready var _close_button: Button = $Center/Panel/Margin/Content/Header/CloseButton

var _panel_style: StyleBoxFlat = null
var _card_normal_style: StyleBoxFlat = null
var _card_hover_style: StyleBoxFlat = null
var _card_pressed_style: StyleBoxFlat = null
var _card_disabled_style: StyleBoxFlat = null
var _close_style: StyleBoxFlat = null


func _ready() -> void:
	visible = false
	mouse_filter = Control.MOUSE_FILTER_STOP
	_panel.custom_minimum_size = PANEL_MIN_SIZE
	_build_theme_overrides()
	_close_button.pressed.connect(_on_close_pressed)
	_backdrop.gui_input.connect(_on_backdrop_gui_input)


func show_prompt(title: String, body: String, options: Array[Dictionary]) -> void:
	_title_label.text = title
	_body_label.text = body
	_rebuild_options(options)
	visible = true


func hide_prompt() -> void:
	if not visible:
		return
	visible = false
	_clear_options()
	closed.emit()


func is_prompt_open() -> bool:
	return visible


func _build_theme_overrides() -> void:
	_panel_style = StyleBoxFlat.new()
	_panel_style.bg_color = Color(0.96, 0.91, 0.78, 0.98)
	_panel_style.border_width_left = 3
	_panel_style.border_width_top = 3
	_panel_style.border_width_right = 3
	_panel_style.border_width_bottom = 3
	_panel_style.border_color = Color(0.42, 0.28, 0.16, 0.95)
	_panel_style.corner_radius_top_left = 18
	_panel_style.corner_radius_top_right = 18
	_panel_style.corner_radius_bottom_right = 18
	_panel_style.corner_radius_bottom_left = 18
	_panel.set("theme_override_styles/panel", _panel_style)

	_card_normal_style = _make_card_style(Color(0.97, 0.93, 0.82, 1.0), Color(0.48, 0.32, 0.18, 0.95))
	_card_hover_style = _make_card_style(Color(1.0, 0.96, 0.86, 1.0), Color(0.18, 0.42, 0.78, 1.0))
	_card_pressed_style = _make_card_style(Color(0.92, 0.88, 0.77, 1.0), Color(0.18, 0.42, 0.78, 1.0))
	_card_disabled_style = _make_card_style(Color(0.79, 0.75, 0.69, 0.92), Color(0.45, 0.39, 0.33, 0.72))

	_close_style = StyleBoxFlat.new()
	_close_style.bg_color = Color(0.44, 0.29, 0.16, 0.08)
	_close_style.corner_radius_top_left = 10
	_close_style.corner_radius_top_right = 10
	_close_style.corner_radius_bottom_right = 10
	_close_style.corner_radius_bottom_left = 10
	_close_button.set("theme_override_styles/normal", _close_style)
	_close_button.set("theme_override_styles/hover", _make_card_style(Color(0.91, 0.84, 0.7, 1.0), Color(0.44, 0.29, 0.16, 0.95), 1))
	_close_button.set("theme_override_styles/pressed", _make_card_style(Color(0.86, 0.8, 0.68, 1.0), Color(0.44, 0.29, 0.16, 0.95), 1))
	_close_button.set("theme_override_colors/font_color", Color(0.34, 0.2, 0.12, 1.0))
	_close_button.set("theme_override_font_sizes/font_size", 22)


func _make_card_style(fill: Color, border: Color, border_width: int = 2) -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = fill
	style.border_width_left = border_width
	style.border_width_top = border_width
	style.border_width_right = border_width
	style.border_width_bottom = border_width
	style.border_color = border
	style.corner_radius_top_left = 14
	style.corner_radius_top_right = 14
	style.corner_radius_bottom_right = 14
	style.corner_radius_bottom_left = 14
	return style


func _rebuild_options(options: Array[Dictionary]) -> void:
	_clear_options()

	for option_variant: Variant in options:
		if not (option_variant is Dictionary):
			continue
		var option: Dictionary = option_variant
		var option_button := Button.new()
		option_button.custom_minimum_size = CARD_MIN_SIZE
		option_button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		option_button.size_flags_vertical = Control.SIZE_FILL
		option_button.focus_mode = Control.FOCUS_NONE
		option_button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		option_button.clip_contents = true
		option_button.text = ""
		option_button.disabled = not bool(option.get("enabled", true))
		option_button.set("theme_override_styles/normal", _card_normal_style)
		option_button.set("theme_override_styles/hover", _card_hover_style)
		option_button.set("theme_override_styles/pressed", _card_pressed_style)
		option_button.set("theme_override_styles/disabled", _card_disabled_style)

		var margin := MarginContainer.new()
		margin.set_anchors_preset(Control.PRESET_FULL_RECT)
		margin.offset_left = 16.0
		margin.offset_top = 14.0
		margin.offset_right = -16.0
		margin.offset_bottom = -14.0
		option_button.add_child(margin)

		var content := VBoxContainer.new()
		content.size_flags_vertical = Control.SIZE_EXPAND_FILL
		content.add_theme_constant_override("separation", 8)
		margin.add_child(content)

		var title_label := Label.new()
		title_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		title_label.text = str(option.get("title", ""))
		title_label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		title_label.set("theme_override_font_sizes/font_size", 24)
		title_label.set("theme_override_colors/font_color", Color(0.26, 0.16, 0.09, 1.0))
		content.add_child(title_label)

		var description_label := Label.new()
		description_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		description_label.size_flags_vertical = Control.SIZE_EXPAND_FILL
		description_label.vertical_alignment = VERTICAL_ALIGNMENT_TOP
		description_label.text = str(option.get("description", ""))
		description_label.set("theme_override_font_sizes/font_size", 18)
		description_label.set("theme_override_colors/font_color", Color(0.35, 0.24, 0.16, 0.92))
		content.add_child(description_label)

		if option_button.disabled:
			option_button.mouse_default_cursor_shape = Control.CURSOR_ARROW
			title_label.modulate = Color(1.0, 1.0, 1.0, 0.62)
			description_label.modulate = Color(1.0, 1.0, 1.0, 0.62)

		var option_id: StringName = StringName(str(option.get("id", "")))
		option_button.pressed.connect(_on_option_pressed.bind(option_id))
		_options_container.add_child(option_button)


func _clear_options() -> void:
	for child: Node in _options_container.get_children():
		child.queue_free()


func _on_option_pressed(option_id: StringName) -> void:
	option_selected.emit(option_id)


func _on_close_pressed() -> void:
	hide_prompt()


func _on_backdrop_gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		hide_prompt()
