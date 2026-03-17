@tool
extends ActionLeaf

const MAX_HEALTH: int = 100
const RECOVERY_TENT_PER_MIN: float = 2.0
const RECOVERY_CAMPFIRE_PER_MIN: float = 1.0

## Инициализирует здоровье в blackboard, восполняет в палатке (2/мин) и у костра (1/мин в радиусе 1 клетки).
## Всегда возвращает FAILURE, чтобы Selector перешёл к следующим действиям.
func tick(actor: Node, blackboard: Blackboard) -> int:
	var unit := actor as Unit
	if unit == null or unit.world == null:
		return FAILURE

	if not blackboard.has_value("health"):
		blackboard.set_value("health", MAX_HEALTH)
		blackboard.set_value("health_last_tick_msec", Time.get_ticks_msec())
		return FAILURE

	var health: int = blackboard.get_value("health", MAX_HEALTH)
	var last_msec: int = blackboard.get_value("health_last_tick_msec", 0)
	var current_msec: int = Time.get_ticks_msec()
	var elapsed_min: float = (current_msec - last_msec) / 60000.0
	blackboard.set_value("health_last_tick_msec", current_msec)

	if health >= MAX_HEALTH:
		return FAILURE

	var tent_coords: Vector2i = unit.world.get_tent_coords_for_unit(unit)
	var campfire_coords: Vector2i = unit.world.get_campfire_coords_for_faction(unit.get_faction())

	var recovery: float = 0.0
	if unit.grid_position == tent_coords:
		recovery = RECOVERY_TENT_PER_MIN * elapsed_min
	elif campfire_coords.x >= 0 and campfire_coords.y >= 0:
		var d: Vector2i = unit.grid_position - campfire_coords
		if abs(d.x) <= 1 and abs(d.y) <= 1:
			recovery = RECOVERY_CAMPFIRE_PER_MIN * elapsed_min

	if recovery > 0:
		health = mini(MAX_HEALTH, health + int(ceil(recovery)))
		blackboard.set_value("health", health)

	return FAILURE
