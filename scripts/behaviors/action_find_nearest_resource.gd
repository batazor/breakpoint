@tool
extends ActionLeaf

## Находит ближайший ресурс, записывает resource_coords и target_coords (где стоять для сбора).
func tick(actor: Node, blackboard: Blackboard) -> int:
	var unit := actor as Unit
	if unit == null or unit.world_grid == null:
		return FAILURE

	var resource_coords: Vector2i = unit.world_grid.find_nearest_resource(unit.grid_position)
	if resource_coords == WorldGrid.INVALID_COORDS:
		return FAILURE

	var gather_target: Vector2i = unit.world_grid.get_gather_target(resource_coords)
	if gather_target == WorldGrid.INVALID_COORDS:
		return FAILURE

	blackboard.set_value("resource_coords", resource_coords)
	blackboard.set_value("target_coords", gather_target)
	return SUCCESS
