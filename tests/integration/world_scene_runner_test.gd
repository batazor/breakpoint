class_name WorldSceneRunnerTest
extends GdUnitTestSuite

const CellData := preload("res://scripts/cell.gd")
const MapRendererData := preload("res://scripts/map_renderer.gd")
const ResourceNodeData := preload("res://scripts/resource_node.gd")

const WORLD_SCENE_PATH := "res://scenes/world.tscn"
const TREE_TEST_COORDS := Vector2i(10, 10)


func test_world_scene_bootstraps_runtime_nodes_and_units() -> void:
	var runner: GdUnitSceneRunner = scene_runner(WORLD_SCENE_PATH)
	await _await_scene_bootstrap()

	var world: Node = runner.scene()
	assert_object(world).is_not_null()
	assert_object(runner.find_child("UICanvas", true, false)).is_not_null()
	assert_object(runner.find_child("ObjectAnchorDebugOverlay", true, false)).is_not_null()
	assert_object(runner.find_child("HoverContentOverlay", true, false)).is_not_null()
	assert_object(runner.find_child("MissionsPanel", true, false)).is_not_null()
	assert_object(runner.find_child("FactionsPanel", true, false)).is_not_null()
	assert_object(runner.find_child("TerrainLayer", false, false)).is_not_null()
	assert_object(runner.find_child("WaterRocksLayer", false, false)).is_not_null()
	assert_object(runner.find_child("DucksLayer", false, false)).is_not_null()
	assert_object(runner.find_child("LandDecorLayer", false, false)).is_not_null()
	assert_object(runner.find_child("CloudsLayer", false, false)).is_not_null()
	assert_object(runner.find_child("AnimalsLayer", false, false)).is_not_null()
	var units: Array = world.get("_units")
	assert_int(units.size()).is_equal(3)
	assert_array(world.get("_sheep")).has_size(10)
	assert_array(world.get("_water_rocks")).is_not_empty()
	assert_array(world.get("_ducks")).has_size(6)
	assert_array(world.get("_land_rocks")).is_not_empty()
	assert_array(world.get("_clouds")).is_not_empty()
	assert_object(world.get("_grid")).is_not_null()
	assert_object(world.get("_renderer")).is_not_null()

	var tents: Dictionary = world.call("get_all_tent_coords")
	assert_int(tents.size()).is_equal(2)
	var player_tent: Vector2i = tents.get(0, WorldGrid.INVALID_COORDS)
	var other_tent: Vector2i = tents.get(1, WorldGrid.INVALID_COORDS)
	assert_that(player_tent).is_not_equal(WorldGrid.INVALID_COORDS)
	assert_that(other_tent).is_equal(WorldGrid.INVALID_COORDS)
	assert_str(world.call("get_faction_name", 0)).is_not_empty()
	assert_str(world.call("get_faction_name", 1)).is_not_empty()
	assert_int(world.call("get_faction_relation", 0, 1)).is_equal(50)
	assert_bool(world.call("is_empire_island_revealed")).is_false()


func test_empire_island_reveals_late_and_spawns_the_other_colony() -> void:
	var runner: GdUnitSceneRunner = scene_runner(WORLD_SCENE_PATH)
	await _await_scene_bootstrap()

	var world: Node = runner.scene()
	assert_bool(world.call("is_empire_island_revealed")).is_false()
	assert_bool(runner.invoke("force_activate_empire_island")).is_true()
	assert_bool(world.call("is_empire_island_revealed")).is_true()

	var tents: Dictionary = world.call("get_all_tent_coords")
	var other_tent: Vector2i = tents.get(1, WorldGrid.INVALID_COORDS)
	assert_that(other_tent).is_not_equal(WorldGrid.INVALID_COORDS)
	assert_bool((world.get("_empire_island_cells") as Dictionary).has(other_tent)).is_true()
	assert_bool((world.get("_units") as Array).size() >= 5).is_true()


func test_mission_offer_can_be_accepted_and_completed_through_storage_progress() -> void:
	var runner: GdUnitSceneRunner = scene_runner(WORLD_SCENE_PATH)
	await _await_scene_bootstrap()

	var world: Node = runner.scene()
	var units: Array = world.get("_units")
	assert_array(units).is_not_empty()
	var unit: Node = units[0] as Node

	assert_bool(runner.invoke("_create_mission_offer_for_unit", unit)).is_true()
	assert_bool((world.get("_pending_mission_offer") as Dictionary).is_empty()).is_false()

	runner.invoke("accept_pending_mission_offer")
	var active_mission: Dictionary = world.get("_active_mission")
	assert_that(StringName(active_mission.get("id", &""))).is_equal(&"gather_wood_20")

	runner.invoke("add_to_tent_storage", ResourceNodeData.ResourceType.TREE, 20)
	runner.invoke("_update_mission_state", 0.1)

	assert_bool((world.get("_active_mission") as Dictionary).is_empty()).is_true()
	assert_bool((world.get("_completed_mission_ids") as Array).has(&"gather_wood_20")).is_true()
	assert_int(runner.invoke("get_influence")).is_equal(8)


func test_clicking_npc_opens_npc_card_with_personal_data() -> void:
	var runner: GdUnitSceneRunner = scene_runner(WORLD_SCENE_PATH)
	await _await_scene_bootstrap()

	var world: Node = runner.scene()
	var units: Array = world.get("_units")
	assert_array(units).is_not_empty()
	var unit: Node = units[0] as Node

	runner.invoke("_handle_primary_click", unit.get("grid_position"))

	var npc_card: Node = world.get("_npc_card")
	assert_object(npc_card).is_not_null()
	assert_bool(npc_card.is_card_open()).is_true()
	assert_that(npc_card.get_unit()).is_equal(unit)
	assert_str(unit.call("get_display_name")).is_not_empty()
	assert_array(unit.call("get_traits_list")).is_not_empty()


func test_left_click_moves_selected_unit_and_right_click_opens_build_prompt() -> void:
	var runner: GdUnitSceneRunner = scene_runner(WORLD_SCENE_PATH)
	await _await_scene_bootstrap()

	var world: Node = runner.scene()
	var units: Array = world.get("_units")
	assert_array(units).is_not_empty()
	var unit: Node = units[0] as Node
	var target_coords: Vector2i = _find_walkable_empty_tile(world, unit.get("grid_position"))
	assert_that(target_coords).is_not_equal(WorldGrid.INVALID_COORDS)

	world.set("_selected_unit", unit)
	world.set("_influence_points", 5)

	runner.invoke("_handle_primary_click", target_coords)

	assert_that(world.get("_selected_tile")).is_equal(target_coords)
	assert_bool(unit.is_moving()).is_true()
	assert_bool(world.get("_action_prompt").is_prompt_open()).is_false()

	world.set("_selected_unit", unit)
	runner.invoke("_close_action_prompt")
	runner.invoke("_handle_secondary_click", target_coords)

	assert_that(world.get("_selected_tile")).is_equal(target_coords)
	assert_bool(world.get("_action_prompt").is_prompt_open()).is_true()


func test_right_click_on_other_tent_opens_diplomacy_prompt() -> void:
	var runner: GdUnitSceneRunner = scene_runner(WORLD_SCENE_PATH)
	await _await_scene_bootstrap()

	var world: Node = runner.scene()
	assert_bool(runner.invoke("force_activate_empire_island")).is_true()
	var tents: Dictionary = world.call("get_all_tent_coords")
	var other_tent: Vector2i = tents.get(1, WorldGrid.INVALID_COORDS)
	assert_that(other_tent).is_not_equal(WorldGrid.INVALID_COORDS)

	runner.invoke("_handle_secondary_click", other_tent)

	assert_bool(world.get("_action_prompt").is_prompt_open()).is_true()
	assert_that(world.get("_action_prompt_context").get("type", StringName())).is_equal(&"diplomacy")
	assert_int(world.get("_action_prompt_context").get("faction", -1)).is_equal(1)


func test_diplomatic_gift_and_envoy_update_relation_state() -> void:
	var runner: GdUnitSceneRunner = scene_runner(WORLD_SCENE_PATH)
	await _await_scene_bootstrap()

	var world: Node = runner.scene()
	assert_bool(runner.invoke("force_activate_empire_island")).is_true()
	runner.invoke("add_to_tent_storage", ResourceNodeData.ResourceType.TREE, 10)
	world.set("_influence_points", 3)

	var base_relation: int = runner.invoke("get_faction_relation", 0, 1)
	assert_bool(runner.invoke("_offer_faction_gift", 1, ResourceNodeData.ResourceType.TREE, 10)).is_true()
	assert_int(runner.invoke("get_tent_storage", ResourceNodeData.ResourceType.TREE)).is_equal(0)
	assert_int(runner.invoke("get_tent_storage_for_faction", 1, ResourceNodeData.ResourceType.TREE)).is_greater_equal(10)
	assert_int(runner.invoke("get_faction_relation", 0, 1)).is_equal(base_relation + 3)

	assert_bool(runner.invoke("_send_envoy_to_other_faction", 1)).is_true()
	var pending_offer: Dictionary = world.get("_pending_diplomatic_offer")
	assert_bool(pending_offer.is_empty()).is_false()
	assert_int(pending_offer.get("faction", -1)).is_equal(1)


func test_empire_diplomacy_turn_generates_offer_when_idle() -> void:
	var runner: GdUnitSceneRunner = scene_runner(WORLD_SCENE_PATH)
	await _await_scene_bootstrap()

	assert_bool(runner.invoke("force_activate_empire_island")).is_true()
	var world: Node = runner.scene()
	assert_that(runner.invoke("_perform_empire_diplomacy_turn")).is_equal(&"quest")
	var pending_offer: Dictionary = world.get("_pending_diplomatic_offer")
	assert_bool(pending_offer.is_empty()).is_false()
	assert_int(pending_offer.get("faction", -1)).is_equal(1)


func test_empire_diplomacy_turn_sends_food_aid_when_relations_are_friendly() -> void:
	var runner: GdUnitSceneRunner = scene_runner(WORLD_SCENE_PATH)
	await _await_scene_bootstrap()

	var world: Node = runner.scene()
	assert_bool(runner.invoke("force_activate_empire_island")).is_true()
	runner.invoke("change_faction_relation", 0, 1, 30)
	runner.invoke("add_to_tent_storage_for_faction", 1, ResourceNodeData.ResourceType.FOOD, 20)

	var player_food_before: int = runner.invoke("get_tent_storage", ResourceNodeData.ResourceType.FOOD)
	var other_food_before: int = runner.invoke("get_tent_storage_for_faction", 1, ResourceNodeData.ResourceType.FOOD)

	assert_that(runner.invoke("_perform_empire_diplomacy_turn")).is_equal(&"aid")
	assert_int(runner.invoke("get_tent_storage", ResourceNodeData.ResourceType.FOOD)).is_equal(player_food_before + 4)
	assert_int(runner.invoke("get_tent_storage_for_faction", 1, ResourceNodeData.ResourceType.FOOD)).is_equal(other_food_before - 4)
	assert_int(world.call("get_faction_relation", 0, 1)).is_equal(84)
	assert_bool((world.get("_pending_diplomatic_offer") as Dictionary).is_empty()).is_true()


func test_campfire_approval_rewards_influence_and_closed_offer_does_not_reopen() -> void:
	var runner: GdUnitSceneRunner = scene_runner(WORLD_SCENE_PATH)
	await _await_scene_bootstrap()

	var world: Node = runner.scene()
	runner.invoke("add_to_tent_storage", ResourceNodeData.ResourceType.TREE, 2)
	world.set("_influence_points", 0)

	var target_coords: Vector2i = runner.invoke("_find_campfire_spot")
	assert_that(target_coords).is_not_equal(Vector2i(-1, -1))

	runner.invoke("_open_campfire_proposal", target_coords)
	assert_that(world.get("_campfire_proposal_target")).is_equal(target_coords)

	runner.invoke("approve_campfire_request")
	assert_int(runner.invoke("get_influence")).is_equal(5)
	assert_that(world.get("_campfire_build_target")).is_equal(target_coords)
	assert_that(world.get("_campfire_proposal_target")).is_equal(Vector2i(-1, -1))

	world.set("_campfire_build_target", Vector2i(-1, -1))
	world.set("_campfire_builder", null)
	runner.invoke("_open_campfire_proposal", target_coords)
	var balloon: Node = world.get("_active_dialogue_balloon")
	assert_object(balloon).is_not_null()
	balloon.queue_free()
	await await_idle_frame()
	await await_idle_frame()

	assert_bool(runner.invoke("_is_dialogue_active")).is_false()
	assert_that(world.get("_campfire_proposal_target")).is_equal(Vector2i(-1, -1))
	assert_float(world.get("_campfire_proposal_cooldown")).is_greater(0.0)


func test_other_colony_builds_imperial_building_when_stockpile_ready() -> void:
	var runner: GdUnitSceneRunner = scene_runner(WORLD_SCENE_PATH)
	await _await_scene_bootstrap()

	var world: Node = runner.scene()
	assert_bool(runner.invoke("force_activate_empire_island")).is_true()
	assert_int((world.get("_placed_buildings") as Dictionary).size()).is_equal(0)

	runner.invoke("add_to_tent_storage_for_faction", 1, ResourceNodeData.ResourceType.TREE, 40)
	runner.invoke("add_to_tent_storage_for_faction", 1, ResourceNodeData.ResourceType.STONE, 20)
	assert_bool(runner.invoke("_try_empire_build_step")).is_true()

	var placed_buildings: Dictionary = world.get("_placed_buildings")
	assert_bool(placed_buildings.is_empty()).is_false()
	var built_coords: Vector2i = placed_buildings.keys()[0]
	var built_type: int = placed_buildings.get(built_coords, -1)
	assert_int(world.get("_building_factions").get(built_coords, -1)).is_equal(1)
	assert_bool((world.get("_empire_island_cells") as Dictionary).has(built_coords)).is_true()
	assert_bool(
		built_type in [
			MapRendererData.BUILDING_IMPERIAL_HOUSE_1,
			MapRendererData.BUILDING_IMPERIAL_HOUSE_2,
			MapRendererData.BUILDING_IMPERIAL_HOUSE_3,
			MapRendererData.BUILDING_IMPERIAL_TOWER,
			MapRendererData.BUILDING_IMPERIAL_ARCHERY,
			MapRendererData.BUILDING_IMPERIAL_BARRACKS,
		]
	).is_true()


func test_sheep_respawn_stops_at_map_cap() -> void:
	var runner: GdUnitSceneRunner = scene_runner(WORLD_SCENE_PATH)
	await _await_scene_bootstrap()

	var world: Node = runner.scene()
	for _index in range(10):
		runner.invoke("_try_spawn_sheep")

	assert_array(world.get("_sheep")).has_size(15)


func test_sheep_avoid_campfire_radius() -> void:
	var runner: GdUnitSceneRunner = scene_runner(WORLD_SCENE_PATH)
	await _await_scene_bootstrap()
	
	var world: Node = runner.scene()
	var campfire_coords := Vector2i(20, 20)
	_prepare_open_grass_patch(world, campfire_coords, 5)
	_clear_all_sheep(world)
	var near_coords: Vector2i = _find_placeable_sheep_candidate(runner, campfire_coords, 1, 3)
	var far_coords: Vector2i = _find_placeable_sheep_candidate(runner, campfire_coords, 4, 5)
	assert_that(near_coords).is_not_equal(WorldGrid.INVALID_COORDS)
	assert_that(far_coords).is_not_equal(WorldGrid.INVALID_COORDS)
	world.set("_campfire_coords", campfire_coords)
	
	assert_bool(runner.invoke("can_place_sheep_at", near_coords)).is_false()
	assert_bool(runner.invoke("can_place_sheep_at", far_coords)).is_true()


func test_ducks_spawn_only_on_water_cells() -> void:
	var runner: GdUnitSceneRunner = scene_runner(WORLD_SCENE_PATH)
	await _await_scene_bootstrap()

	var world: Node = runner.scene()
	var grid: WorldGrid = world.get("_grid") as WorldGrid
	var ducks: Array = world.get("_ducks")

	assert_array(ducks).is_not_empty()
	for duck_variant: Variant in ducks:
		var duck: Node2D = duck_variant as Node2D
		assert_object(duck).is_not_null()
		var coords: Vector2i = duck.get_meta("grid_coords", WorldGrid.INVALID_COORDS)
		var cell: CellData = grid.get_cell(coords)
		assert_object(cell).is_not_null()
		assert_int(cell.get_terrain()).is_equal(CellData.Terrain.OCEAN)


func test_water_rocks_spawn_only_on_water_cells() -> void:
	var runner: GdUnitSceneRunner = scene_runner(WORLD_SCENE_PATH)
	await _await_scene_bootstrap()

	var world: Node = runner.scene()
	var grid: WorldGrid = world.get("_grid") as WorldGrid
	var water_rocks: Array = world.get("_water_rocks")

	assert_array(water_rocks).is_not_empty()
	for rock_variant: Variant in water_rocks:
		var water_rock: Node2D = rock_variant as Node2D
		assert_object(water_rock).is_not_null()
		var coords: Vector2i = water_rock.get_meta("grid_coords", WorldGrid.INVALID_COORDS)
		var cell: CellData = grid.get_cell(coords)
		assert_object(cell).is_not_null()
		assert_bool(
			cell.get_terrain() == CellData.Terrain.OCEAN or cell.get_terrain() == CellData.Terrain.COAST
		).is_true()


func test_land_rocks_spawn_only_on_land_cells() -> void:
	var runner: GdUnitSceneRunner = scene_runner(WORLD_SCENE_PATH)
	await _await_scene_bootstrap()

	var world: Node = runner.scene()
	var grid: WorldGrid = world.get("_grid") as WorldGrid
	var land_rocks: Array = world.get("_land_rocks")

	assert_array(land_rocks).is_not_empty()
	for rock_variant: Variant in land_rocks:
		var land_rock: Node2D = rock_variant as Node2D
		assert_object(land_rock).is_not_null()
		var coords: Vector2i = land_rock.get_meta("grid_coords", WorldGrid.INVALID_COORDS)
		var cell: CellData = grid.get_cell(coords)
		assert_object(cell).is_not_null()
		assert_bool(
			cell.get_terrain() != CellData.Terrain.OCEAN and cell.get_terrain() != CellData.Terrain.COAST
		).is_true()


func test_clouds_spawn_on_edge_water_cells() -> void:
	var runner: GdUnitSceneRunner = scene_runner(WORLD_SCENE_PATH)
	await _await_scene_bootstrap()

	var world: Node = runner.scene()
	var grid: WorldGrid = world.get("_grid") as WorldGrid
	var clouds: Array = world.get("_clouds")

	assert_array(clouds).is_not_empty()
	for cloud_variant: Variant in clouds:
		var cloud: Node2D = cloud_variant as Node2D
		assert_object(cloud).is_not_null()
		var coords: Vector2i = cloud.get_meta("grid_coords", WorldGrid.INVALID_COORDS)
		var cell: CellData = grid.get_cell(coords)
		assert_object(cell).is_not_null()
		assert_bool(
			cell.get_terrain() == CellData.Terrain.OCEAN or cell.get_terrain() == CellData.Terrain.COAST
		).is_true()
		assert_int(runner.invoke("_edge_distance_to_map_border", coords)).is_less_equal(8)


func test_tent_overhang_pixel_maps_back_to_building_tile() -> void:
	var runner: GdUnitSceneRunner = scene_runner(WORLD_SCENE_PATH)
	await _await_scene_bootstrap()

	var world: Node = runner.scene()
	var terrain_layer := runner.find_child("TerrainLayer", false, false) as TileMapLayer
	var renderer: MapRendererData = world.get("_renderer") as MapRendererData
	var tent_coords: Vector2i = world.get("_tent_coords")
	var tent_hit_image: Image = world.get("_tent_hit_image")
	var sample: Dictionary = _find_overhang_sample(
		tent_hit_image,
		terrain_layer,
		tent_coords,
		renderer.get_building_overlay_origin(MapRendererData.BUILDING_TENT)
	)

	assert_that(sample.get("raw_coords")).is_not_equal(tent_coords)
	assert_that(runner.invoke("_get_building_tile_at_mouse", sample.get("local_pos"))).is_equal(tent_coords)


func test_resource_overhang_pixel_maps_back_to_owning_resource_tile() -> void:
	var runner: GdUnitSceneRunner = scene_runner(WORLD_SCENE_PATH)
	await _await_scene_bootstrap()

	var world: Node = runner.scene()
	var terrain_layer := runner.find_child("TerrainLayer", false, false) as TileMapLayer
	var renderer: MapRendererData = world.get("_renderer") as MapRendererData
	
	_prepare_tree_resource(world, TREE_TEST_COORDS)
	
	var tree_hit_image: Image = _texture_to_image(
		renderer.get_resource_visual(
			ResourceNodeData.new(ResourceNodeData.ResourceType.TREE, 20),
			TREE_TEST_COORDS
		).get("texture", null)
	)
	var sample: Dictionary = _find_overhang_sample(
		tree_hit_image,
		terrain_layer,
		TREE_TEST_COORDS,
		renderer.get_resource_overlay_origin(ResourceNodeData.ResourceType.TREE)
	)

	assert_that(sample.get("raw_coords")).is_not_equal(TREE_TEST_COORDS)
	assert_that(runner.invoke("_get_resource_tile_at_mouse", sample.get("local_pos"), sample.get("raw_coords"))).is_equal(TREE_TEST_COORDS)


func test_resource_hit_detection_handles_far_vertical_overhang() -> void:
	var runner: GdUnitSceneRunner = scene_runner(WORLD_SCENE_PATH)
	await _await_scene_bootstrap()

	var world: Node = runner.scene()
	var terrain_layer := runner.find_child("TerrainLayer", false, false) as TileMapLayer
	var renderer: MapRendererData = world.get("_renderer") as MapRendererData
	
	_prepare_tree_resource(world, TREE_TEST_COORDS)
	
	var tree_hit_image: Image = _texture_to_image(
		renderer.get_resource_visual(
			ResourceNodeData.new(ResourceNodeData.ResourceType.TREE, 20),
			TREE_TEST_COORDS
		).get("texture", null)
	)
	var sample: Dictionary = _find_farthest_vertical_overhang_sample(
		tree_hit_image,
		terrain_layer,
		TREE_TEST_COORDS,
		renderer.get_resource_overlay_origin(ResourceNodeData.ResourceType.TREE)
	)

	assert_int(abs(sample.get("raw_coords").y - TREE_TEST_COORDS.y)).is_greater_equal(4)
	assert_that(runner.invoke("_get_resource_tile_at_mouse", sample.get("local_pos"), sample.get("raw_coords"))).is_equal(TREE_TEST_COORDS)


func test_hover_overlay_uses_resource_origin_for_positioning() -> void:
	var runner: GdUnitSceneRunner = scene_runner(WORLD_SCENE_PATH)
	await _await_scene_bootstrap()

	var world: Node = runner.scene()
	var terrain_layer := runner.find_child("TerrainLayer", false, false) as TileMapLayer
	var hover_overlay := runner.find_child("HoverContentOverlay", true, false) as Sprite2D
	var renderer: MapRendererData = world.get("_renderer") as MapRendererData

	_prepare_tree_resource(world, TREE_TEST_COORDS)
	world.set("_hovered_tile", TREE_TEST_COORDS)
	runner.invoke("_update_hover_content_overlay")
	
	var tree_visual: Dictionary = renderer.get_resource_visual(
		ResourceNodeData.new(ResourceNodeData.ResourceType.TREE, 20),
		TREE_TEST_COORDS
	)
	var expected_position: Vector2 = terrain_layer.map_to_local(TREE_TEST_COORDS) + tree_visual.get("origin", Vector2.ZERO)
	
	assert_bool(hover_overlay.visible).is_true()
	assert_that(hover_overlay.position).is_equal(expected_position)
	assert_that(hover_overlay.texture).is_equal(tree_visual.get("texture", null))


func _prepare_tree_resource(world: Node, coords: Vector2i) -> void:
	var grid: WorldGrid = world.get("_grid") as WorldGrid

	for y in range(coords.y - 1, coords.y + 2):
		for x in range(coords.x - 1, coords.x + 2):
			var candidate := Vector2i(x, y)
			if not grid.is_in_bounds(candidate):
				continue
			var cell: Cell = grid.get_cell(candidate)
			if cell == null:
				continue
			cell.clear_resource()
			cell.set_terrain(CellData.Terrain.GRASS)
			world.call("refresh_resource_cell", candidate)

	grid.set_resource(coords, ResourceNodeData.new(ResourceNodeData.ResourceType.TREE, 20))
	world.call("refresh_resource_cell", coords)


func _prepare_open_grass_patch(world: Node, center: Vector2i, radius: int) -> void:
	var grid: WorldGrid = world.get("_grid") as WorldGrid

	for y in range(center.y - radius, center.y + radius + 1):
		for x in range(center.x - radius, center.x + radius + 1):
			var coords := Vector2i(x, y)
			if not grid.is_in_bounds(coords):
				continue
			var cell: Cell = grid.get_cell(coords)
			if cell == null:
				continue
			cell.clear_resource()
			cell.set_terrain(CellData.Terrain.GRASS)
			world.call("refresh_resource_cell", coords)


func _clear_all_sheep(world: Node) -> void:
	var sheep_list: Array = world.get("_sheep")
	for sheep_variant: Variant in sheep_list:
		var sheep: Node = sheep_variant as Node
		if sheep != null and is_instance_valid(sheep):
			sheep.queue_free()
	world.set("_sheep", [])


func _find_placeable_sheep_candidate(
	runner: GdUnitSceneRunner,
	center: Vector2i,
	min_distance: int,
	max_distance: int
) -> Vector2i:
	for y in range(center.y - max_distance, center.y + max_distance + 1):
		for x in range(center.x - max_distance, center.x + max_distance + 1):
			var coords := Vector2i(x, y)
			var distance: int = abs(coords.x - center.x) + abs(coords.y - center.y)
			if distance < min_distance or distance > max_distance:
				continue
			if bool(runner.invoke("can_place_sheep_at", coords)):
				return coords
	return WorldGrid.INVALID_COORDS


func _find_walkable_empty_tile(world: Node, center: Vector2i) -> Vector2i:
	var grid: WorldGrid = world.get("_grid") as WorldGrid

	for radius in range(1, 7):
		for y in range(center.y - radius, center.y + radius + 1):
			for x in range(center.x - radius, center.x + radius + 1):
				var coords := Vector2i(x, y)
				if not grid.is_in_bounds(coords):
					continue
				if not grid.is_cell_walkable_for_unit(coords):
					continue
				if world.call("_get_unit_at", coords) != null:
					continue
				if world.call("_get_building_type_at", coords) >= 0:
					continue
				var cell: CellData = grid.get_cell(coords)
				if cell == null or cell.get_resource() != null:
					continue
				return coords

	return WorldGrid.INVALID_COORDS


func _texture_to_image(texture: Texture2D) -> Image:
	if texture == null:
		return null
	var image: Image = texture.get_image()
	image.convert(Image.FORMAT_RGBA8)
	return image


func _await_scene_bootstrap() -> void:
	await await_idle_frame()
	await await_idle_frame()
	await await_idle_frame()


func _find_overhang_sample(
	hit_image: Image,
	terrain_layer: TileMapLayer,
	coords: Vector2i,
	texture_origin: Vector2
) -> Dictionary:
	var top_left: Vector2 = terrain_layer.map_to_local(coords) + texture_origin

	for y in range(hit_image.get_height()):
		for x in range(hit_image.get_width()):
			if hit_image.get_pixel(x, y).a <= 0.05:
				continue

			var local_pos := top_left + Vector2(float(x) + 0.5, float(y) + 0.5)
			var raw_coords: Vector2i = terrain_layer.local_to_map(local_pos)
			if raw_coords != coords:
				return {
					"local_pos": local_pos,
					"raw_coords": raw_coords,
				}

	fail("Expected to find an overhang sample for %s but none was found." % [coords])
	return {}


func _find_farthest_vertical_overhang_sample(
	hit_image: Image,
	terrain_layer: TileMapLayer,
	coords: Vector2i,
	texture_origin: Vector2
) -> Dictionary:
	var top_left: Vector2 = terrain_layer.map_to_local(coords) + texture_origin
	var best_sample: Dictionary = {}
	var best_delta: int = -1

	for y in range(hit_image.get_height()):
		for x in range(hit_image.get_width()):
			if hit_image.get_pixel(x, y).a <= 0.05:
				continue

			var local_pos := top_left + Vector2(float(x) + 0.5, float(y) + 0.5)
			var raw_coords: Vector2i = terrain_layer.local_to_map(local_pos)
			var vertical_delta: int = abs(raw_coords.y - coords.y)
			if raw_coords == coords or vertical_delta <= best_delta:
				continue

			best_delta = vertical_delta
			best_sample = {
				"local_pos": local_pos,
				"raw_coords": raw_coords,
			}

	if best_sample.is_empty():
		fail("Expected to find a far overhang sample for %s but none was found." % [coords])
	return best_sample
