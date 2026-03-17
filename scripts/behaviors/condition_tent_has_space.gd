@tool
extends ConditionLeaf

const ResourceNodeData := preload("res://scripts/resource_node.gd")

## SUCCESS если в палатке есть место хотя бы для одного типа ресурса.
func tick(actor: Node, _blackboard: Blackboard) -> int:
	var unit := actor as Unit
	if unit == null or unit.world == null:
		return FAILURE

	var world: Node = unit.world
	if not world.has_method("get_tent_free_space"):
		return FAILURE

	for rtype in [ResourceNodeData.ResourceType.TREE, ResourceNodeData.ResourceType.STONE, ResourceNodeData.ResourceType.FOOD]:
		if world.get_tent_free_space(rtype) > 0:
			return SUCCESS
	return FAILURE
