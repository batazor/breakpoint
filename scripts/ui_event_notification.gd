extends Control

const DISPLAY_DURATION: float = 5.5
const FADE_DURATION: float = 0.6

@onready var _panel: PanelContainer = $Panel
@onready var _title_label: Label = $Panel/Margin/Content/Title
@onready var _body_label: Label = $Panel/Margin/Content/Body

var _hide_timer: float = -1.0


func _ready() -> void:
	visible = false


func _process(delta: float) -> void:
	if _hide_timer < 0.0:
		return
	_hide_timer -= delta
	if _hide_timer <= 0.0:
		_hide_with_fade()


func show_event(title: String, body: String) -> void:
	_title_label.text = title
	_body_label.text = body
	modulate.a = 1.0
	visible = true
	_hide_timer = DISPLAY_DURATION


func _hide_with_fade() -> void:
	_hide_timer = -1.0
	var tween := create_tween()
	tween.tween_property(self, "modulate:a", 0.0, FADE_DURATION)
	tween.tween_callback(_on_fade_finished)


func _on_fade_finished() -> void:
	visible = false
	modulate.a = 1.0
