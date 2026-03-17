@tool
extends ActionLeaf

## Простой idle — ничего не делает, возвращает SUCCESS.
func tick(_actor: Node, _blackboard: Blackboard) -> int:
	return SUCCESS
