extends Control

signal faction_clicked(faction: int)

const FACTION_ICON := preload("res://assets/ui/UI Elements/Icons/Icon_03.png")

@onready var _rows_container: VBoxContainer = $Panel/Margin/Content/Rows


func update_factions(entries: Array) -> void:
	for child: Node in _rows_container.get_children():
		child.queue_free()

	for entry: Dictionary in entries:
		_rows_container.add_child(_build_row(entry))


func _build_row(entry: Dictionary) -> Control:
	var faction: int = int(entry.get("faction", -1))
	var row := MarginContainer.new()
	row.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.mouse_filter = Control.MOUSE_FILTER_STOP
	row.gui_input.connect(_on_row_gui_input.bind(faction))

	var content := HBoxContainer.new()
	content.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	content.alignment = BoxContainer.ALIGNMENT_BEGIN
	content.add_theme_constant_override("separation", 10)
	row.add_child(content)

	var icon := TextureRect.new()
	icon.custom_minimum_size = Vector2(24.0, 24.0)
	icon.texture = FACTION_ICON
	icon.expand_mode = TextureRect.EXPAND_FIT_WIDTH_PROPORTIONAL
	icon.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	icon.modulate = entry.get("color", Color.WHITE)
	content.add_child(icon)

	var text_column := VBoxContainer.new()
	text_column.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	text_column.add_theme_constant_override("separation", 2)
	content.add_child(text_column)

	var title := Label.new()
	title.text = String(entry.get("title", "Фракция"))
	title.add_theme_font_size_override("font_size", 17)
	title.add_theme_color_override("font_color", Color(0.25, 0.14, 0.07, 1.0))
	text_column.add_child(title)

	var subtitle := Label.new()
	subtitle.text = String(entry.get("subtitle", ""))
	subtitle.add_theme_font_size_override("font_size", 14)
	subtitle.add_theme_color_override("font_color", Color(0.36, 0.24, 0.14, 0.95))
	text_column.add_child(subtitle)

	return row


func _on_row_gui_input(event: InputEvent, faction: int) -> void:
	if event is InputEventMouseButton:
		var ev := event as InputEventMouseButton
		if ev.button_index == MOUSE_BUTTON_LEFT and ev.pressed:
			faction_clicked.emit(faction)
