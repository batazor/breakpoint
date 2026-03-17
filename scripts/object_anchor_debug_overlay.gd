extends Node2D

const CellData := preload("res://scripts/cell.gd")
const ResourceNodeData := preload("res://scripts/resource_node.gd")
const MapRendererData := preload("res://scripts/map_renderer.gd")

const NO_SELECTION: Vector2i = Vector2i(-1, -1)

var world: Node = null
var terrain_layer: TileMapLayer = null
var renderer: MapRendererData = null
var enabled: bool = true:
	set(value):
		enabled = value
		visible = value
		queue_redraw()


func _ready() -> void:
	z_index = 20
	visible = enabled


func _process(_delta: float) -> void:
	if enabled:
		queue_redraw()


func _draw() -> void:
	if not enabled or world == null or terrain_layer == null or renderer == null:
		return

	var tents: Dictionary = world.call("get_all_tent_coords")
	for faction_variant: Variant in tents.keys():
		var faction: int = int(faction_variant)
		var coords: Vector2i = tents.get(faction, NO_SELECTION)
		var color: Color = world.call("get_faction_color", faction)
		_draw_building_anchor(coords, MapRendererData.BUILDING_TENT, Color(color.r, color.g, color.b, 0.95))
	_draw_building_anchor(world.call("get_campfire_coords"), MapRendererData.BUILDING_CAMPFIRE, Color(1.0, 0.42, 0.18, 0.95))

	var selected_tile: Vector2i = world.get("_selected_tile")
	var hovered_tile: Vector2i = world.get("_hovered_tile")
	_draw_resource_anchor(selected_tile, Color(0.24, 0.86, 1.0, 0.95))
	if hovered_tile != selected_tile:
		_draw_resource_anchor(hovered_tile, Color(0.32, 1.0, 0.52, 0.95))


func _draw_building_anchor(coords: Vector2i, building_type: int, color: Color) -> void:
	if coords == NO_SELECTION:
		return

	var origin: Vector2 = renderer.get_building_overlay_origin(building_type)
	var support_size: Vector2 = renderer.get_building_support_size(building_type)
	var render_size: Vector2 = renderer.get_building_render_size()
	_draw_anchor_visuals(coords, origin, support_size, render_size, color)


func _draw_resource_anchor(coords: Vector2i, color: Color) -> void:
	if coords == NO_SELECTION:
		return

	var grid: WorldGrid = world.get("_grid") as WorldGrid
	if grid == null:
		return

	var cell: CellData = grid.get_cell(coords)
	if cell == null or cell.get_resource() == null:
		return

	var resource_type: int = cell.get_resource().get_resource_type()
	var origin: Vector2 = renderer.get_resource_overlay_origin(resource_type)
	var support_size: Vector2 = renderer.get_resource_support_size(resource_type)
	var render_size: Vector2 = renderer.get_resource_render_size_for_type(resource_type)
	_draw_anchor_visuals(coords, origin, support_size, render_size, color)


func _draw_anchor_visuals(
	coords: Vector2i,
	origin: Vector2,
	support_size: Vector2,
	render_size: Vector2,
	color: Color
) -> void:
	var center: Vector2 = terrain_layer.map_to_local(coords)
	var top_left: Vector2 = center + origin

	draw_rect(Rect2(top_left, render_size), Color(color.r, color.g, color.b, 0.12), false, 1.0, true)
	_draw_support_diamond(center, support_size, color)
	_draw_anchor_cross(center, color)


func _draw_anchor_cross(center: Vector2, color: Color) -> void:
	var cross_radius: float = 6.0
	draw_line(center + Vector2(-cross_radius, 0.0), center + Vector2(cross_radius, 0.0), color, 2.0, true)
	draw_line(center + Vector2(0.0, -cross_radius), center + Vector2(0.0, cross_radius), color, 2.0, true)
	draw_circle(center, 2.5, color)


func _draw_support_diamond(center: Vector2, support_size: Vector2, color: Color) -> void:
	var half_width: float = support_size.x * 0.5
	var half_height: float = support_size.y * 0.5
	var top: Vector2 = center + Vector2(0.0, -half_height)
	var right: Vector2 = center + Vector2(half_width, 0.0)
	var bottom: Vector2 = center + Vector2(0.0, half_height)
	var left: Vector2 = center + Vector2(-half_width, 0.0)

	draw_line(top, right, color, 2.0, true)
	draw_line(right, bottom, color, 2.0, true)
	draw_line(bottom, left, color, 2.0, true)
	draw_line(left, top, color, 2.0, true)
