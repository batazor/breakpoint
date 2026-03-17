@tool
extends ActionLeaf

## Находит случайную проходимую клетку и записывает её в blackboard["target_coords"].
func tick(actor: Node, blackboard: Blackboard) -> int:
	var unit := actor as Unit
	if unit == null or unit.world_grid == null:
		return FAILURE

	var target := unit.world_grid.get_random_walkable_cell()
	if target == WorldGrid.INVALID_COORDS:
		return FAILURE

	blackboard.set_value("target_coords", target)
	return SUCCESS
