@tool
extends ConditionLeaf

## SUCCESS если юнит несёт ресурсы.
func tick(actor: Node, _blackboard: Blackboard) -> int:
	var unit := actor as Unit
	return SUCCESS if unit != null and unit.has_inventory() else FAILURE
