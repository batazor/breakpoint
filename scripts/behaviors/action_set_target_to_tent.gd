@tool
extends ActionLeaf

## Устанавливает target_coords = палатка.
func tick(actor: Node, blackboard: Blackboard) -> int:
	var unit := actor as Unit
	if unit == null or unit.world == null:
		return FAILURE

	var tent_coords: Vector2i = unit.world.get_tent_coords_for_unit(unit)
	if tent_coords == Vector2i(-1, -1):
		return FAILURE

	blackboard.set_value("target_coords", tent_coords)
	return SUCCESS
