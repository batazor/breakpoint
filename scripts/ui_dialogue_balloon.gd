extends "res://addons/dialogue_manager/example_balloon/example_balloon.gd"

@onready var _action_button: Button = %ActionButton


func _ready() -> void:
	super._ready()
	_action_button.hide()
	_action_button.pressed.connect(_on_action_button_pressed)


func _process(delta: float) -> void:
	super._process(delta)
	_update_action_button()


func _update_action_button() -> void:
	if not is_instance_valid(_action_button):
		return
	if not is_instance_valid(dialogue_line):
		_action_button.hide()
		return
	if dialogue_line.responses.size() > 0:
		_action_button.hide()
		return

	if dialogue_label.is_typing:
		_action_button.text = "Пропустить"
		_action_button.show()
		return

	if is_waiting_for_input:
		_action_button.text = "Закрыть" if dialogue_line.next_id in ["END", "END!", "", null] else "Далее"
		_action_button.show()
		return

	_action_button.hide()


func _on_action_button_pressed() -> void:
	if not is_instance_valid(dialogue_line):
		return

	if dialogue_label.is_typing:
		dialogue_label.skip_typing()
		return

	if is_waiting_for_input and dialogue_line.responses.size() == 0:
		next(dialogue_line.next_id)
