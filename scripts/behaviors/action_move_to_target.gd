@tool
extends ActionLeaf

## Двигается к target_coords из blackboard. RUNNING пока идёт, SUCCESS по прибытии.
func tick(actor: Node, blackboard: Blackboard) -> int:
	var unit := actor as Unit
	if unit == null or unit.world_grid == null or unit.terrain_layer == null:
		return FAILURE

	var target: Variant = blackboard.get_value("target_coords", null)
	if target == null or not (target is Vector2i):
		return FAILURE

	var target_coords: Vector2i = target
	if unit.grid_position == target_coords:
		blackboard.erase_value("target_coords")
		return SUCCESS

	if unit.is_moving():
		return RUNNING

	var path: Array[Vector2i] = unit.world_grid.find_path(unit.grid_position, target_coords)
	if path.is_empty():
		blackboard.erase_value("target_coords")
		return FAILURE

	unit.move_along_path(path, unit.terrain_layer, unit.visual_offset)
	return RUNNING
