@tool
extends ActionLeaf

## Собирает ресурс с клетки resource_coords. Юнит должен стоять на gather target.
func tick(actor: Node, blackboard: Blackboard) -> int:
	var unit := actor as Unit
	if unit == null or unit.world_grid == null or unit.world == null:
		return FAILURE

	var resource_coords: Variant = blackboard.get_value("resource_coords", null)
	if resource_coords == null or not (resource_coords is Vector2i):
		return FAILURE

	var gather_target: Vector2i = unit.world_grid.get_gather_target(resource_coords)
	if unit.grid_position != gather_target:
		return FAILURE

	var cell: Cell = unit.world_grid.get_cell(resource_coords)
	if cell == null or cell.get_resource() == null:
		blackboard.erase_value("resource_coords")
		return FAILURE

	var to_take: int = unit.get_gather_request_amount(cell.get_resource().get_resource_type(), 5)
	if to_take <= 0:
		blackboard.erase_value("resource_coords")
		return SUCCESS

	var result: Dictionary = unit.world_grid.harvest_resource(resource_coords, to_take)
	if result.is_empty():
		blackboard.erase_value("resource_coords")
		return FAILURE

	unit.add_to_inventory(result["type"], result["taken"])
	unit.world.refresh_resource_cell(resource_coords)
	blackboard.erase_value("resource_coords")
	return SUCCESS
