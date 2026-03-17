extends Control

@onready var _summary_label: Label = $Panel/Margin/Content/SummaryLabel
@onready var _pending_label: RichTextLabel = $Panel/Margin/Content/PendingLabel
@onready var _mission_list: VBoxContainer = $Panel/Margin/Content/MissionList
@onready var _debuff_label: Label = $Panel/Margin/Content/DebuffLabel


func update_panel(entries: Array[Dictionary], pending_text: String, debuff_text: String, summary_text: String) -> void:
	_summary_label.text = summary_text
	_pending_label.visible = not pending_text.is_empty()
	_pending_label.text = pending_text
	_debuff_label.visible = not debuff_text.is_empty()
	_debuff_label.text = debuff_text

	for child: Node in _mission_list.get_children():
		child.queue_free()

	for entry: Dictionary in entries:
		var row := VBoxContainer.new()
		row.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		row.add_theme_constant_override("separation", 2)

		var title := Label.new()
		title.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		title.text = "%s %s" % [String(entry.get("prefix", "•")), String(entry.get("title", ""))]
		title.add_theme_font_size_override("font_size", 17)
		title.add_theme_color_override("font_color", entry.get("title_color", Color(0.24, 0.15, 0.08, 1.0)))
		row.add_child(title)

		var details := Label.new()
		details.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		details.text = String(entry.get("details", ""))
		details.add_theme_font_size_override("font_size", 14)
		details.add_theme_color_override("font_color", entry.get("details_color", Color(0.36, 0.24, 0.14, 0.95)))
		row.add_child(details)

		_mission_list.add_child(row)
