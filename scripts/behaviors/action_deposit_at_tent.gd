@tool
extends ActionLeaf

## Сдаёт все ресурсы в палатку. Вызывать когда юнит на клетке палатки.
func tick(actor: Node, _blackboard: Blackboard) -> int:
	var unit := actor as Unit
	if unit == null or unit.world == null or not unit.has_inventory():
		return FAILURE

	var tent_coords: Vector2i = unit.world.get_tent_coords_for_unit(unit)
	if unit.grid_position != tent_coords:
		return FAILURE

	for rtype in unit.inventory.keys():
		var amount: int = unit.inventory[rtype]
		if amount > 0:
			unit.world.add_to_tent_storage_for_faction(unit.get_faction(), rtype, amount)
	unit.clear_inventory()
	return SUCCESS
