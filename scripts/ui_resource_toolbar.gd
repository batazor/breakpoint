extends Control

@onready var _wood_label: Label = $Resources/WoodSlot/Label
@onready var _stone_label: Label = $Resources/StoneSlot/Label
@onready var _food_label: Label = $Resources/FoodSlot/Label
@onready var _influence_label: Label = $Resources/InfluenceSlot/Label


func update_resources(wood: int, stone: int, food: int, influence: int) -> void:
	_wood_label.text = str(wood)
	_stone_label.text = str(stone)
	_food_label.text = str(food)
	_influence_label.text = str(influence)
