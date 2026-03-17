extends Control

signal talk_requested(unit: Unit)
signal order_requested(unit: Unit)
signal closed()

const UnitData := preload("res://scripts/unit.gd")

@onready var _close_button: Button = $Panel/Margin/Content/Header/Identity/TopRow/CloseButton
@onready var _portrait: TextureRect = $Panel/Margin/Content/Header/PortraitFrame/Portrait
@onready var _name_label: Label = $Panel/Margin/Content/Header/Identity/TopRow/Name
@onready var _description_label: Label = $Panel/Margin/Content/Header/Identity/Description
@onready var _traits_container: HFlowContainer = $Panel/Margin/Content/Header/Identity/Traits
@onready var _health_bar: ProgressBar = $Panel/Margin/Content/Stats/HealthRow/HealthBar
@onready var _health_label: Label = $Panel/Margin/Content/Stats/HealthRow/HealthLabel
@onready var _state_label: Label = $Panel/Margin/Content/Stats/StateValue
@onready var _dialogue_branch_label: Label = $Panel/Margin/Content/Stats/DialogueValue
@onready var _inventory_label: Label = $Panel/Margin/Content/Stats/InventoryValue
@onready var _tools_container: HBoxContainer = $Panel/Margin/Content/Tools/Slots
@onready var _talk_button: Button = $Panel/Margin/Content/Actions/TalkButton
@onready var _order_button: Button = $Panel/Margin/Content/Actions/OrderButton
@onready var _equipment_menu: PopupMenu = $EquipmentMenu

var _unit: UnitData = null
var _slot_buttons: Dictionary = {}
var _menu_slot_id: StringName = StringName()


func _ready() -> void:
	visible = false
	mouse_filter = Control.MOUSE_FILTER_PASS
	_close_button.pressed.connect(_on_close_pressed)
	_talk_button.pressed.connect(_on_talk_pressed)
	_order_button.pressed.connect(_on_order_pressed)
	_equipment_menu.id_pressed.connect(_on_equipment_menu_id_pressed)
	_build_slot_buttons()


func show_card(unit: UnitData, status_text: String, dialogue_branch_text: String, allow_order: bool = true) -> void:
	_unit = unit
	_refresh_card(status_text, dialogue_branch_text, allow_order)
	visible = true


func hide_card() -> void:
	if not visible and _unit == null:
		return
	visible = false
	_unit = null
	_equipment_menu.hide()
	closed.emit()


func is_card_open() -> bool:
	return visible and _unit != null


func get_unit() -> UnitData:
	return _unit


func refresh_card(status_text: String, dialogue_branch_text: String, allow_order: bool = true) -> void:
	_refresh_card(status_text, dialogue_branch_text, allow_order)


func _refresh_card(status_text: String, dialogue_branch_text: String, allow_order: bool = true) -> void:
	if _unit == null:
		return

	_portrait.texture = _unit.get_portrait_texture()
	_name_label.text = _unit.get_display_name()
	_description_label.text = _unit.get_description()
	_health_bar.max_value = UnitData.MAX_HEALTH
	_health_bar.value = _unit.get_health()
	_health_label.text = "%d/%d" % [_unit.get_health(), UnitData.MAX_HEALTH]
	_state_label.text = status_text
	_dialogue_branch_label.text = dialogue_branch_text
	_inventory_label.text = _unit.get_inventory_summary()
	_order_button.disabled = not allow_order
	_order_button.tooltip_text = "" if allow_order else "Приказы доступны только своей колонии."
	_rebuild_traits()
	_refresh_equipment_buttons()


func _build_slot_buttons() -> void:
	for child: Node in _tools_container.get_children():
		child.queue_free()
	_slot_buttons.clear()

	for slot_id: StringName in UnitData.get_equipment_slot_ids():
		var button := Button.new()
		button.custom_minimum_size = Vector2(92.0, 84.0)
		button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		button.focus_mode = Control.FOCUS_NONE
		button.clip_text = true
		button.icon_alignment = HORIZONTAL_ALIGNMENT_CENTER
		button.expand_icon = true
		button.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		button.pressed.connect(_on_equipment_slot_pressed.bind(slot_id))
		_tools_container.add_child(button)
		_slot_buttons[slot_id] = button


func _rebuild_traits() -> void:
	for child: Node in _traits_container.get_children():
		child.queue_free()

	for trait_name: String in _unit.get_traits_list():
		var label := Label.new()
		label.text = trait_name
		label.add_theme_font_size_override("font_size", 15)
		label.add_theme_color_override("font_color", Color(0.27, 0.15, 0.08, 1.0))
		var style := StyleBoxFlat.new()
		style.bg_color = Color(0.94, 0.87, 0.72, 0.95)
		style.border_color = Color(0.55, 0.37, 0.19, 0.85)
		style.border_width_left = 1
		style.border_width_top = 1
		style.border_width_right = 1
		style.border_width_bottom = 1
		style.corner_radius_top_left = 10
		style.corner_radius_top_right = 10
		style.corner_radius_bottom_right = 10
		style.corner_radius_bottom_left = 10
		label.add_theme_stylebox_override("normal", style)
		_traits_container.add_child(label)


func _refresh_equipment_buttons() -> void:
	for slot_id: StringName in UnitData.get_equipment_slot_ids():
		var button: Button = _slot_buttons.get(slot_id, null)
		if button == null:
			continue

		var tool_id: StringName = _unit.get_equipped_tool(slot_id)
		var tool_def: Dictionary = UnitData.get_tool_definition(tool_id)
		var tool_name: String = String(tool_def.get("name", "Пусто"))
		var slot_title: String = UnitData.get_equipment_slot_title(slot_id)
		button.text = "%s\n%s" % [slot_title, tool_name]
		button.icon = tool_def.get("icon", null)
		button.tooltip_text = String(tool_def.get("description", ""))


func _open_equipment_menu(slot_id: StringName, anchor_button: Button) -> void:
	_menu_slot_id = slot_id
	_equipment_menu.clear()

	var menu_index: int = 0
	for tool_id: StringName in UnitData.get_available_tool_ids():
		var tool_def: Dictionary = UnitData.get_tool_definition(tool_id)
		_equipment_menu.add_item(String(tool_def.get("name", "")), menu_index)
		_equipment_menu.set_item_metadata(menu_index, tool_id)
		var icon: Texture2D = tool_def.get("icon", null)
		if icon != null:
			_equipment_menu.set_item_icon(menu_index, icon)
		menu_index += 1

	var rect := Rect2i(
		int(anchor_button.global_position.x),
		int(anchor_button.global_position.y + anchor_button.size.y),
		220,
		10
	)
	_equipment_menu.popup(rect)


func _on_equipment_slot_pressed(slot_id: StringName) -> void:
	if _unit == null:
		return
	var button: Button = _slot_buttons.get(slot_id, null)
	if button != null:
		_open_equipment_menu(slot_id, button)


func _on_equipment_menu_id_pressed(menu_id: int) -> void:
	if _unit == null or _menu_slot_id.is_empty():
		return
	var tool_id: StringName = _equipment_menu.get_item_metadata(menu_id)
	if tool_id.is_empty():
		_unit.clear_equipped_tool(_menu_slot_id)
	else:
		_unit.equip_tool(_menu_slot_id, tool_id)
	_refresh_equipment_buttons()


func _on_close_pressed() -> void:
	hide_card()


func _on_talk_pressed() -> void:
	if _unit != null:
		talk_requested.emit(_unit)


func _on_order_pressed() -> void:
	if _unit != null:
		order_requested.emit(_unit)
