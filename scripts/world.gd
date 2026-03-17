extends Node2D

const CellData := preload("res://scripts/cell.gd")
const ResourceNodeData := preload("res://scripts/resource_node.gd")
const CameraControllerData := preload("res://scripts/camera_controller.gd")
const UnitData := preload("res://scripts/unit.gd")
const SheepData := preload("res://scripts/sheep.gd")
const UnitScene := preload("res://scenes/unit.tscn")
const SheepScene := preload("res://scenes/sheep.tscn")
const ResourceToolbarScene := preload("res://scenes/ui_resource_toolbar.tscn")
const MissionsPanelScene := preload("res://scenes/ui_missions_panel.tscn")
const FactionsPanelScene := preload("res://scenes/ui_factions_panel.tscn")
const NPCCardScene := preload("res://scenes/ui_npc_card.tscn")
const TooltipScene := preload("res://scenes/ui_tooltip.tscn")
const ActionPromptScene := preload("res://scenes/ui_action_prompt.tscn")
const EventNotificationScene := preload("res://scenes/ui_event_notification.tscn")
const MapRendererData := preload("res://scripts/map_renderer.gd")
const ObjectAnchorDebugOverlayScript := preload("res://scripts/object_anchor_debug_overlay.gd")
const NPC_DIALOGUE_PATH: String = "res://dialogue/npc.dialogue"
const BUILD_REQUEST_DIALOGUE_PATH: String = "res://dialogue/build_request.dialogue"
const PLAYER_FACTION_PRESET_PATH: String = "res://data/factions/player_colony.tres"
const OTHER_FACTION_PRESET_PATH: String = "res://data/factions/imperial_black_colony.tres"

const WORLD_WIDTH: int = 50
const WORLD_HEIGHT: int = 50
const NO_SELECTION: Vector2i = Vector2i(-1, -1)
const NO_HOVER: Vector2i = Vector2i(-1, -1)
const UNIT_VISUAL_OFFSET: Vector2 = Vector2.ZERO
const CAMPFIRE_WOOD_BURN_INTERVAL_SECONDS: float = 600.0
const CAMPFIRE_BUILD_RADIUS: int = 2
const BUILD_PROPOSAL_COOLDOWN_SECONDS: float = 30.0
const INFLUENCE_TICK_SECONDS: float = 60.0
const MANUAL_NPC_COMMAND_INFLUENCE_COST: int = 1
const MANUAL_RESOURCE_GATHER_INFLUENCE_COST: int = 1
const BUILD_CARD_INFLUENCE_COST: int = 5
const BUILD_CARD_CAMPFIRE_WOOD_COST: int = 1
const BUILD_CARD_FISHING_BOAT_WOOD_COST: int = 4
const BUILD_CARD_FISHING_BOAT_STONE_COST: int = 2
const MANUAL_GATHER_AMOUNT: int = 5
const CAMPFIRE_APPROVAL_INFLUENCE_REWARD: int = 5
const CAMPFIRE_DENIAL_INFLUENCE_COST: int = 10
const FACTION_RELATION_MIN: int = -100
const FACTION_RELATION_MAX: int = 100
const RELATION_THRESHOLD_HOSTILE: int = -30
const RELATION_THRESHOLD_WARY: int = 20
const RELATION_THRESHOLD_NEUTRAL: int = 50
const RELATION_THRESHOLD_FRIENDLY: int = 80
const DIPLOMACY_ENVOY_INFLUENCE_COST: int = 3
const DIPLOMACY_GIFT_WOOD_AMOUNT: int = 10
const DIPLOMACY_GIFT_STONE_AMOUNT: int = 10
const DIPLOMACY_GIFT_FOOD_AMOUNT: int = 5
const DIPLOMACY_GIFT_WOOD_RELATION_GAIN: int = 3
const DIPLOMACY_GIFT_STONE_RELATION_GAIN: int = 3
const DIPLOMACY_GIFT_FOOD_RELATION_GAIN: int = 5
const DIPLOMACY_TRADE_MIN_RELATION: int = 20
const DIPLOMACY_TRADE_BEST_RELATION: int = 50
const DIPLOMACY_TRADE_WOOD_AMOUNT: int = 10
const DIPLOMACY_TRADE_STONE_AMOUNT: int = 10
const DIPLOMACY_TRADE_FOOD_NEUTRAL_RETURN: int = 3
const DIPLOMACY_TRADE_FOOD_FRIENDLY_RETURN: int = 5
const DIPLOMATIC_QUEST_TIME_LIMIT_SECONDS: float = 11.0 * 60.0
const EMPIRE_BUILD_INTERVAL_SECONDS: float = 75.0
const EMPIRE_DIPLOMACY_INTERVAL_SECONDS: float = 95.0
const EMPIRE_BUILD_SEARCH_RADIUS: int = 8
const EMPIRE_MAX_BUILDINGS: int = 7
const EMPIRE_ISLAND_REVEAL_SECONDS: float = 600.0
const EMPIRE_ISLAND_BORDER_BAND: int = 7
const EMPIRE_ISLAND_MIN_PLAYER_DISTANCE: int = 18
const EMPIRE_ISLAND_RADIUS_X: int = 8
const EMPIRE_ISLAND_RADIUS_Y: int = 6
const EMPIRE_INITIAL_TREE_STOCKPILE: int = 6
const EMPIRE_INITIAL_STONE_STOCKPILE: int = 2
const EMPIRE_INITIAL_FOOD_STOCKPILE: int = 4
const EMPIRE_DIPLOMACY_AID_PLAYER_FOOD_THRESHOLD: int = 6
const EMPIRE_DIPLOMACY_AID_MIN_OTHER_FOOD: int = 12
const EMPIRE_DIPLOMACY_AID_FOOD_AMOUNT: int = 4
const EMPIRE_REVEAL_FOG_FADE_DURATION: float = 2.2
const EMPIRE_REVEAL_CAMERA_PAN_DURATION: float = 2.0
const SHRUB_RESPAWN_INTERVAL_SECONDS: float = 95.0
const MAX_SHRUB_COUNT: int = 24
const SHRUB_GROWTH_CANDIDATE_ATTEMPTS: int = 72
const INITIAL_SHEEP_COUNT: int = 10
const MAX_SHEEP_COUNT: int = 15
const SHEEP_RESPAWN_INTERVAL_SECONDS: float = 120.0
const SHEEP_BREED_SPAWN_CHANCE: float = 0.65
const SHEEP_FOOD_NEED_THRESHOLD: int = 10
const SHEEP_FOOD_YIELD: int = 8
const SHEEP_HUNT_SUCCESS_CHANCE: float = 0.7
const SHEEP_HUNT_ESCAPE_DISTANCE: int = 2
const SHEEP_ESCAPE_SEARCH_RADIUS: int = 4
const SHEEP_CAMPFIRE_AVOID_RADIUS: int = 3
const SHEEP_CAMPFIRE_FEAR_RADIUS: int = 4
const SHEEP_SPAWN_CANDIDATE_ATTEMPTS: int = 64
const INITIAL_DUCK_COUNT: int = 6
const MAX_DUCK_COUNT: int = 12
const DUCK_RESPAWN_INTERVAL_SECONDS: float = 150.0
const DUCK_SPAWN_CANDIDATE_ATTEMPTS: int = 96
const DUCK_MIN_SPACING: int = 2
const DUCK_FRAME_SIZE: Vector2i = Vector2i(32, 32)
const DUCK_TEXTURE_PATH: String = "res://assets/decorations/ducks/rubber_duck.png"
const WATER_FOAM_TEXTURE_PATH: String = "res://assets/terrain/Water Foam.png"
const WATER_FOAM_FRAME_SIZE: Vector2i = Vector2i(64, 64)
const WATER_FOAM_FRAME_COUNT: int = 48
const WATER_FOAM_ANIMATION_FPS: float = 8.0
const DUCK_ANIMATION_FPS: float = 4.0
const DUCK_CLICK_PHRASES: Array[String] = [
	"Кря!",
	"Кря-кря!",
	"Кряк!",
	"Кря-кря-кря!",
	"Кряк-кряк!",
	"Кря-кря-кря-кря!",
	"Кряк-кряк-кряк!",
	"Кря... Кря...",
	"Кря! *плывёт прочь*",
	"Кряк?",
	"Кря-кря-кряк!",
	"Кря! (Утка делает вид, что не замечает тебя)",
]
const SHEEP_CLICK_PHRASES: Array[String] = [
	"Бе!",
	"Бе-е!",
	"Ме!",
	"Ме-е!",
	"Бе-е-е!",
	"Ме-е-е!",
	"Бе... Бе...",
	"Ме! *щиплет траву*",
	"Бе-е?",
	"Ме-е-е-е!",
	"Бе! *смотрит с недоумением*",
	"Ме... *продолжает жевать*",
]
const INITIAL_LAND_ROCK_COUNT: int = 18
const LAND_ROCK_MIN_SPACING: int = 2
const LAND_ROCK_SPAWN_CANDIDATE_ATTEMPTS: int = 96
const LAND_ROCK_TEXTURE_PATHS: Array[String] = [
	"res://assets/decorations/rocks/Rock1.png",
	"res://assets/decorations/rocks/Rock2.png",
	"res://assets/decorations/rocks/Rock3.png",
	"res://assets/decorations/rocks/Rock4.png",
]
const INITIAL_WATER_ROCK_COUNT: int = 8
const MAX_WATER_ROCK_COUNT: int = 14
const WATER_ROCK_RESPAWN_INTERVAL_SECONDS: float = 180.0
const WATER_ROCK_SPAWN_CANDIDATE_ATTEMPTS: int = 96
const WATER_ROCK_MIN_SPACING: int = 3
const WATER_ROCK_FRAME_SIZE: Vector2i = Vector2i(64, 64)
const WATER_ROCK_VARIANT_FRAME_COUNT: int = 16
const WATER_ROCK_ANIMATION_FPS: float = 4.0
const WATER_ROCK_TEXTURE_PATHS: Array[String] = [
	"res://assets/decorations/water_rocks/Water Rocks_01.png",
	"res://assets/decorations/water_rocks/Water Rocks_02.png",
	"res://assets/decorations/water_rocks/Water Rocks_03.png",
	"res://assets/decorations/water_rocks/Water Rocks_04.png",
]
const INITIAL_CLOUD_COUNT: int = 7
const MAX_CLOUD_COUNT: int = 11
const CLOUD_RESPAWN_INTERVAL_SECONDS: float = 210.0
const CLOUD_SPAWN_CANDIDATE_ATTEMPTS: int = 96
const CLOUD_MIN_SPACING: int = 4
const CLOUD_EDGE_BAND: int = 8
const CLOUD_MIN_WATER_NEIGHBORS: int = 12
const CLOUD_TEXTURE_PATHS: Array[String] = [
	"res://assets/decorations/clouds/Clouds_01.png",
	"res://assets/decorations/clouds/Clouds_02.png",
	"res://assets/decorations/clouds/Clouds_03.png",
	"res://assets/decorations/clouds/Clouds_04.png",
	"res://assets/decorations/clouds/Clouds_05.png",
	"res://assets/decorations/clouds/Clouds_06.png",
	"res://assets/decorations/clouds/Clouds_07.png",
	"res://assets/decorations/clouds/Clouds_08.png",
]
const MISSIONS_PANEL_DELAY_SECONDS: float = 20.0
const MISSION_OFFER_COOLDOWN_SECONDS: float = 75.0
const MISSION_FAILURE_DEBUFF_DURATION_SECONDS: float = 180.0
const MISSION_FAILURE_INFLUENCE_MULTIPLIER: float = 0.5
const DEBUG_OVERLAY_TOGGLE_KEY: Key = KEY_F3
const INITIAL_PLAYER_NPC_COUNT: int = 3
const INITIAL_OTHER_NPC_COUNT_RANGE: Vector2i = Vector2i(2, 3)
const INITIAL_PLAYER_TREE_STOCKPILE: int = 10
const INITIAL_PLAYER_STONE_STOCKPILE: int = 10
const INITIAL_PLAYER_FOOD_STOCKPILE: int = 10
const FACTION_TENT_MIN_DISTANCE: int = 10
const FACTION_TENT_MAX_DISTANCE: int = 15
const SETTLER_NAMES: Array[String] = [
	"Ивар",
	"Мира",
	"Борис",
	"Тала",
	"Рудольф",
	"Яна",
]
const SETTLER_DESCRIPTIONS: Array[String] = [
	"Держит лагерь в тонусе и всегда ищет, что принести к палатке.",
	"Спокойно работает под давлением и не теряет голову в пути.",
	"Предпочитает тяжелую работу разговорам и ценит надежный инструмент.",
	"Быстро переключается между поручениями и следит за общим порядком.",
]
const SETTLER_TRAIT_SETS: Array[Array] = [
	["Лесоруб", "Снабженец"],
	["Охотник"],
	["Каменотес"],
	["Охотник", "Снабженец"],
]

const FACTION_COLORS: Dictionary = {
	UnitData.Faction.COLONY_PLAYER: Color(0.2, 0.51, 0.86, 1.0),
	UnitData.Faction.COLONY_OTHER: Color(0.82, 0.32, 0.27, 1.0),
}
const FACTION_EVENT_RELATION_DELTAS: Dictionary = {
	&"quest_completed": 10,
	&"gift_wood": DIPLOMACY_GIFT_WOOD_RELATION_GAIN,
	&"gift_stone": DIPLOMACY_GIFT_STONE_RELATION_GAIN,
	&"gift_food": DIPLOMACY_GIFT_FOOD_RELATION_GAIN,
	&"help_in_battle": 10,
	&"build_helpful_structure": 2,
	&"stole_resources": -15,
	&"attacked_unit": -25,
	&"destroyed_building": -30,
	&"refused_quest": -5,
	&"took_reserved_resource": -3,
	&"first_meeting_polite": 5,
	&"trade_fair": 2,
	&"trade_hard_bargain": -2,
	&"sheep_competition": -2,
	&"aid_sent": 4,
}

@onready var terrain_layer: TileMapLayer = $TerrainLayer
@onready var water_layer: Node2D = $WaterLayer
@onready var water_rocks_layer: Node2D = $WaterRocksLayer
@onready var ducks_layer: Node2D = $DucksLayer
@onready var land_decor_layer: Node2D = $LandDecorLayer
@onready var clouds_layer: Node2D = $CloudsLayer
@onready var resource_layer: TileMapLayer = $ResourceLayer
@onready var buildings_layer: TileMapLayer = $BuildingsLayer
@onready var animals_layer: Node2D = $AnimalsLayer
@onready var fog_overlay_layer: Node2D = $FogOverlayLayer
@onready var highlight_layer: TileMapLayer = $HighlightLayer
@onready var camera_controller: CameraControllerData = $Camera2D
@onready var animated_sprite_2d_water: AnimatedSprite2D = get_node_or_null("WaterLayer/AnimatedSprite2DWater")

const TENT_CAPACITY_PER_RESOURCE: int = 50

var _grid: WorldGrid
var _tent_coords: Vector2i = Vector2i(-1, -1)
var _campfire_coords: Vector2i = Vector2i(-1, -1)
var _campfire_burn_timer: float = 0.0
var _campfire_builder: UnitData = null
var _campfire_build_target: Vector2i = NO_SELECTION
var _campfire_proposal_target: Vector2i = NO_SELECTION
var _campfire_proposal_cooldown: float = 0.0
var _campfire_reward_pending: bool = false
var _campfire_reward_awarded: bool = false
var _influence_points: int = 0
var _influence_progress: float = 0.0
var _renderer: MapRenderer
var _placed_buildings: Dictionary = {}
var _building_factions: Dictionary = {}
var _selected_tile: Vector2i = NO_SELECTION
var _hovered_tile: Vector2i = NO_HOVER
var _units: Array[UnitData] = []
var _sheep: Array[SheepData] = []
var _selected_unit: UnitData = null
var _shrub_growth_timer: float = 0.0
var _sheep_spawn_timer: float = 0.0
var _sheep_spawn_serial: int = 0
var _sheep_rng: RandomNumberGenerator = RandomNumberGenerator.new()
var _active_sheep_hunts: Array[Dictionary] = []
var _manual_resource_gather_tasks: Array[Dictionary] = []
var _ducks: Array[Node2D] = []
var _duck_spawn_timer: float = 0.0
var _duck_spawn_serial: int = 0
var _duck_rng: RandomNumberGenerator = RandomNumberGenerator.new()
var _duck_sprite_frames: SpriteFrames = null
var _land_rocks: Array[Node2D] = []
var _land_rock_spawn_serial: int = 0
var _land_rock_rng: RandomNumberGenerator = RandomNumberGenerator.new()
var _land_rock_textures: Array[Texture2D] = []
var _water_rocks: Array[Node2D] = []
var _water_rock_spawn_timer: float = 0.0
var _water_rock_spawn_serial: int = 0
var _water_rock_motion_time: float = 0.0
var _water_rock_rng: RandomNumberGenerator = RandomNumberGenerator.new()
var _water_rock_sprite_frames: Array[SpriteFrames] = []
var _clouds: Array[Node2D] = []
var _cloud_spawn_timer: float = 0.0
var _cloud_spawn_serial: int = 0
var _cloud_motion_time: float = 0.0
var _cloud_rng: RandomNumberGenerator = RandomNumberGenerator.new()
var _cloud_textures: Array[Texture2D] = []
var _faction_name_rng: RandomNumberGenerator = RandomNumberGenerator.new()
var _faction_manager: FactionManagerData = FactionManagerData.new()
var _faction_presets: Dictionary = {}
var _tent_storage: Dictionary = {}
var _resource_toolbar: Control = null
var _factions_panel: Control = null
var _missions_panel: Control = null
var _npc_card: Control = null
var _tooltip: Control = null
var _action_prompt = null
var _action_prompt_context: Dictionary = {}
var _active_dialogue_balloon: Node = null
var _active_dialogue_context: StringName = &""
var _npc_dialogue_resource: Resource = null
var _build_request_dialogue_resource: Resource = null
var _hover_content_overlay: Sprite2D = null
var _debug_anchor_overlay: Node2D = null
var _mission_chain_index: int = 0
var _active_mission: Dictionary = {}
var _pending_mission_offer: Dictionary = {}
var _active_diplomatic_quest: Dictionary = {}
var _pending_diplomatic_offer: Dictionary = {}
var _empire_build_timer: float = 0.0
var _empire_diplomacy_timer: float = 0.0
var _world_elapsed_time: float = 0.0
var _empire_island_revealed: bool = false
var _planned_empire_tent_coords: Vector2i = NO_SELECTION
var _planned_empire_unit_count: int = 0
var _planned_empire_island_center: Vector2i = NO_SELECTION
var _planned_empire_island_terrain: Dictionary = {}
var _empire_island_cells: Dictionary = {}
var _empire_fog_overlay: Node2D = null
var _event_notification: Control = null
var _mission_offer_cooldown: float = 0.0
var _mission_failure_debuff_timer: float = 0.0
var _mission_ui_refresh_timer: float = 0.0
var _completed_mission_ids: Array[StringName] = []
var _failed_mission_ids: Array[StringName] = []
var _tent_hit_image: Image = null
var _campfire_hit_image: Image = null
var _fishing_boat_hit_image: Image = null
var _building_hit_images: Dictionary = {}
var _tree_hit_image: Image = null
var _stone_hit_image: Image = null
var _food_hit_image: Image = null
var _bush_hit_image: Image = null
var _texture_hit_image_cache: Dictionary = {}


func _ready() -> void:
	_grid = WorldGrid.new(WORLD_WIDTH, WORLD_HEIGHT)
	_grid.generate_world()
	_sheep_rng.randomize()
	_duck_rng.randomize()
	_land_rock_rng.randomize()
	_water_rock_rng.randomize()
	_cloud_rng.randomize()
	_faction_name_rng.randomize()
	_initialize_factions()
	
	_renderer = MapRenderer.new()
	_renderer.setup_layers(terrain_layer, resource_layer, highlight_layer, buildings_layer, water_layer)
	_duck_sprite_frames = _load_duck_sprite_frames()
	_land_rock_textures = _load_land_rock_textures()
	_water_rock_sprite_frames = _load_water_rock_sprite_frames()
	_cloud_textures = _load_cloud_textures()
	_npc_dialogue_resource = _load_dialogue_resource_from_text(NPC_DIALOGUE_PATH)
	_build_request_dialogue_resource = _load_dialogue_resource_from_text(BUILD_REQUEST_DIALOGUE_PATH)
	_setup_content_hit_images()
	_spawn_initial_colonies()
	_renderer.render_world(_grid, terrain_layer, resource_layer, buildings_layer, _get_building_tiles())
	_spawn_initial_water_rocks()
	_spawn_initial_land_rocks()
	_spawn_initial_clouds()
	_spawn_initial_ducks()
	_spawn_initial_sheep()
	_setup_object_anchor_debug_overlay()
	_setup_hover_content_overlay()
	_setup_animated_sprite_2d_water()
	_update_highlight_layer()
	_setup_resource_toolbar()
	_missions_panel.visible = false
	_update_missions_panel(true)


func _process(delta: float) -> void:
	_update_empire_island_progress(delta)
	_update_influence(delta)
	_update_mission_state(delta)
	_update_diplomacy_state(delta)
	_update_empire_building_ai(delta)
	_update_empire_diplomacy_ai(delta)
	_update_npc_card()
	_update_water_rocks(delta)
	_update_water_rock_spawn(delta)
	_update_clouds(delta)
	_update_cloud_spawn(delta)
	_update_duck_spawn(delta)
	_update_shrub_growth(delta)
	_update_sheep_spawn(delta)
	_update_sheep_campfire_fear()
	_update_sheep_hunt()
	_update_manual_resource_gather_tasks()
	_update_build_proposal_cooldown(delta)
	_try_create_campfire()
	_update_campfire_construction()
	_update_campfire_fuel(delta)


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo and event.keycode == DEBUG_OVERLAY_TOGGLE_KEY:
		_toggle_object_anchor_debug_overlay()
		return

	if event is InputEventKey and event.pressed and not event.echo and event.keycode == KEY_ESCAPE:
		_close_npc_card()
		return

	if event is InputEventMouseMotion:
		_update_hovered_tile()
		return

	if event is InputEventMouseButton and not event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		_handle_primary_click(_get_tile_coords_at_mouse())
		return

	if event is InputEventMouseButton and not event.pressed and event.button_index == MOUSE_BUTTON_RIGHT:
		_handle_secondary_click(_get_tile_coords_at_mouse())


func _handle_primary_click(tile_coords: Vector2i) -> void:
	if _grid == null:
		return

	if not _grid.is_in_bounds(tile_coords):
		_close_action_prompt()
		_close_npc_card()
		_selected_tile = NO_SELECTION
		_update_highlight_layer()
		return

	var duck_at: Node2D = _get_duck_at(tile_coords)
	if duck_at != null:
		_close_action_prompt()
		if DUCK_CLICK_PHRASES.is_empty():
			return
		var phrase: String = DUCK_CLICK_PHRASES[_duck_rng.randi_range(0, DUCK_CLICK_PHRASES.size() - 1)]
		if phrase == "Кря! *плывёт прочь*":
			_relocate_duck(duck_at, tile_coords)
		if _event_notification != null and _event_notification.has_method("show_event"):
			_event_notification.show_event("Утка", phrase)
		return

	var sheep_at: SheepData = _get_sheep_at(tile_coords)
	if sheep_at != null:
		_close_action_prompt()
		if not SHEEP_CLICK_PHRASES.is_empty() and _event_notification != null and _event_notification.has_method("show_event"):
			var sheep_phrase: String = SHEEP_CLICK_PHRASES[_sheep_rng.randi_range(0, SHEEP_CLICK_PHRASES.size() - 1)]
			_event_notification.show_event("Овца", sheep_phrase)
		return

	var unit_at: UnitData = _get_unit_at(tile_coords)
	if unit_at != null:
		_close_action_prompt()
		if _is_player_unit(unit_at):
			_selected_unit = unit_at
		_selected_tile = tile_coords
		_update_highlight_layer()
		if not (_campfire_proposal_target != NO_SELECTION and _active_dialogue_context == &"campfire_proposal"):
			_open_npc_card(unit_at)
			print("Selected NPC at (%d, %d)" % [tile_coords.x, tile_coords.y])
		return

	_close_npc_card()
	_selected_tile = tile_coords
	_update_highlight_layer()
	_print_selected_cell(_selected_tile)

	var selected_cell: CellData = _grid.get_cell(tile_coords)
	if selected_cell == null:
		_close_action_prompt()
		return

	_close_action_prompt()
	if _selected_unit == null:
		return
	if not _is_player_unit(_selected_unit):
		return

	if selected_cell.get_resource() != null:
		return

	if _get_building_type_at(tile_coords) >= 0 or _get_sheep_at(tile_coords) != null:
		return

	if not _grid.is_cell_walkable_for_unit(tile_coords):
		return

	_command_selected_unit_to_tile(tile_coords)


func _handle_secondary_click(tile_coords: Vector2i) -> void:
	if _grid == null:
		return
	if not _grid.is_in_bounds(tile_coords):
		_close_action_prompt()
		_close_npc_card()
		return

	var duck_at_sec: Node2D = _get_duck_at(tile_coords)
	if duck_at_sec != null:
		if not DUCK_CLICK_PHRASES.is_empty():
			var phrase_sec: String = DUCK_CLICK_PHRASES[_duck_rng.randi_range(0, DUCK_CLICK_PHRASES.size() - 1)]
			if phrase_sec == "Кря! *плывёт прочь*":
				_relocate_duck(duck_at_sec, tile_coords)
			if _event_notification != null and _event_notification.has_method("show_event"):
				_event_notification.show_event("Утка", phrase_sec)
		return

	var sheep_at_sec: SheepData = _get_sheep_at(tile_coords)
	if sheep_at_sec != null:
		if not SHEEP_CLICK_PHRASES.is_empty() and _event_notification != null and _event_notification.has_method("show_event"):
			_event_notification.show_event("Овца", SHEEP_CLICK_PHRASES[_sheep_rng.randi_range(0, SHEEP_CLICK_PHRASES.size() - 1)])
		return

	_close_npc_card()
	_selected_tile = tile_coords
	_update_highlight_layer()
	_print_selected_cell(tile_coords)

	var selected_cell: CellData = _grid.get_cell(tile_coords)
	if selected_cell == null:
		_close_action_prompt()
		return

	if selected_cell.get_resource() != null:
		_open_resource_action_prompt(tile_coords, selected_cell.get_resource())
		return

	var building_type: int = _get_building_type_at(tile_coords)
	if building_type == MapRendererData.BUILDING_TENT:
		var tent_faction: int = _get_tent_faction_at(tile_coords)
		if tent_faction == UnitData.Faction.COLONY_OTHER:
			_open_diplomacy_action_prompt(tent_faction, tile_coords)
			return
	if building_type >= 0 or _get_sheep_at(tile_coords) != null:
		_close_action_prompt()
		return

	if _can_open_build_prompt_at(tile_coords):
		_open_build_action_prompt(tile_coords)
	else:
		_close_action_prompt()


func _command_selected_unit_to_mouse() -> void:
	if _grid == null:
		return
	_command_selected_unit_to_tile(_get_tile_coords_at_mouse())


func _command_selected_unit_to_tile(tile_coords: Vector2i) -> void:
	if _grid == null or _selected_unit == null:
		return
	if _selected_unit.is_external_task_active():
		print("NPC is busy with an external task")
		return

	if not _grid.is_in_bounds(tile_coords):
		return
	if not _grid.is_cell_walkable_for_unit(tile_coords):
		return

	var path: Array[Vector2i] = _grid.find_path(_selected_unit.grid_position, tile_coords)
	if path.is_empty():
		return
	if not _try_spend_influence(MANUAL_NPC_COMMAND_INFLUENCE_COST):
		print("Not enough influence to command NPC")
		return

	_close_action_prompt()
	_selected_unit.move_along_path(path, terrain_layer, UNIT_VISUAL_OFFSET)
	_selected_tile = tile_coords
	_update_highlight_layer()
	print("NPC moving to (%d, %d), influence left: %d" % [tile_coords.x, tile_coords.y, _influence_points])


func _print_selected_cell(coords: Vector2i) -> void:
	var cell: CellData = _grid.get_cell(coords)
	if cell == null:
		return

	var resource: ResourceNodeData = cell.get_resource()
	var cell_coords: Vector2i = cell.get_coords()
	var building_type: int = _get_building_type_at(coords)
	var has_npc: bool = _get_unit_at(coords) != null
	var sheep_at: SheepData = _get_sheep_at(coords)

	print("Cell: (%d, %d)" % [cell_coords.x, cell_coords.y])
	print("Terrain: %s" % CellData.terrain_name(cell.get_terrain()))
	print("Height: %.2f" % cell.get_height())
	print("Moisture: %.2f" % cell.get_moisture())

	if resource == null:
		print("Resource: NONE")
	else:
		print("Resource: %s" % ResourceNodeData.type_name(resource.get_resource_type()))
		print("Amount: %d" % resource.get_amount())

	print("Building: %s" % _building_name(building_type))
	print("NPC: %s" % ("SETTLER" if has_npc else "NONE"))
	print("Animal: %s" % ("SHEEP" if sheep_at != null else "NONE"))
	print("Walkable: %s" % _bool_text(cell.is_walkable()))
	print("")


func _bool_text(value: bool) -> String:
	return "true" if value else "false"


func _building_name(building_type: int) -> String:
	match building_type:
		MapRendererData.BUILDING_TENT:
			return "TENT"
		MapRendererData.BUILDING_CAMPFIRE:
			return "CAMPFIRE"
		MapRendererData.BUILDING_FISHING_BOAT:
			return "FISHING_BOAT"
		MapRendererData.BUILDING_IMPERIAL_HOUSE_1:
			return "IMPERIAL_HOUSE_1"
		MapRendererData.BUILDING_IMPERIAL_HOUSE_2:
			return "IMPERIAL_HOUSE_2"
		MapRendererData.BUILDING_IMPERIAL_HOUSE_3:
			return "IMPERIAL_HOUSE_3"
		MapRendererData.BUILDING_IMPERIAL_ARCHERY:
			return "IMPERIAL_ARCHERY"
		MapRendererData.BUILDING_IMPERIAL_BARRACKS:
			return "IMPERIAL_BARRACKS"
		MapRendererData.BUILDING_IMPERIAL_TOWER:
			return "IMPERIAL_TOWER"
		_:
			return "NONE"


func _building_display_name(building_type: int) -> String:
	match building_type:
		MapRendererData.BUILDING_TENT:
			return "Палатка"
		MapRendererData.BUILDING_CAMPFIRE:
			return "Костер"
		MapRendererData.BUILDING_FISHING_BOAT:
			return "Рыбацкая лодка"
		MapRendererData.BUILDING_IMPERIAL_HOUSE_1, MapRendererData.BUILDING_IMPERIAL_HOUSE_2, MapRendererData.BUILDING_IMPERIAL_HOUSE_3:
			return "Имперский дом"
		MapRendererData.BUILDING_IMPERIAL_ARCHERY:
			return "Имперская стрельня"
		MapRendererData.BUILDING_IMPERIAL_BARRACKS:
			return "Имперские казармы"
		MapRendererData.BUILDING_IMPERIAL_TOWER:
			return "Имперская башня"
		_:
			return "Здание"


func _get_unit_at(coords: Vector2i) -> UnitData:
	for u: UnitData in _units:
		if u.grid_position == coords:
			return u
	return null


func _show_npc_dialogue(unit: UnitData) -> void:
	if unit == null:
		return
	_close_npc_card()
	_close_action_prompt()
	if not _is_player_unit(unit):
		_show_other_faction_dialogue(unit)
		return
	if _is_player_unit(unit) and _show_mission_offer_for_unit(unit):
		return
	var dialogue_resource: Resource = _build_personalized_npc_dialogue_resource(unit)
	if dialogue_resource == null:
		return

	var title: String = _npc_dialogue_title(unit)
	_show_dialogue(
		dialogue_resource,
		title,
		[self, unit],
		&"npc"
	)


func _npc_dialogue_title(unit: UnitData) -> String:
	if unit.is_external_task_active():
		return "busy"
	if float(unit.get_health()) < (float(UnitData.MAX_HEALTH) * 0.5):
		return "wounded"
	if unit.has_inventory():
		return "carrying"
	if _campfire_coords != NO_SELECTION:
		return "campfire"
	return "greeting"


func _npc_dialogue_branch_label(unit: UnitData) -> String:
	match _npc_dialogue_title(unit):
		"busy":
			return "busy"
		"wounded":
			return "wounded"
		"carrying":
			return "carrying"
		"campfire":
			return "campfire"
		_:
			return "greeting"


func _npc_status_text(unit: UnitData) -> String:
	if unit == null:
		return "Ожидает приказа"
	if unit == _campfire_builder and _campfire_build_target != NO_SELECTION:
		return "Строит костер"
	for task: Dictionary in _manual_resource_gather_tasks:
		if task.get("unit", null) == unit:
			return "Собирает ресурс"
	for hunt: Dictionary in _active_sheep_hunts:
		if hunt.get("hunter", null) == unit:
			return "Охотится на овцу"
	if unit.is_external_task_active():
		return "Выполняет приказ"
	if unit.has_inventory():
		return "Несет припасы в лагерь"
	if unit.is_moving():
		return "Идет к цели"
	return "Ожидает приказа"


func _build_personalized_npc_dialogue_resource(unit: UnitData) -> Resource:
	var file := FileAccess.open(NPC_DIALOGUE_PATH, FileAccess.READ)
	if file == null:
		return _load_dialogue_resource_from_text(NPC_DIALOGUE_PATH)

	var dialogue_text: String = file.get_as_text()
	dialogue_text = dialogue_text.replace("Поселенец:", "%s:" % unit.get_display_name())
	return DialogueManager.create_resource_from_text(dialogue_text)


func _show_other_faction_dialogue(unit: UnitData) -> bool:
	if unit == null:
		return false
	if _show_pending_diplomatic_offer_for_unit(unit):
		return true
	var dialogue_text: String = _build_other_faction_dialogue_text(unit)
	var resource: Resource = DialogueManager.create_resource_from_text(dialogue_text)
	if resource == null:
		return false
	return _show_dialogue(resource, "other_faction", [{ "world": self }, unit], &"other_faction")


func _show_pending_diplomatic_offer_for_unit(unit: UnitData) -> bool:
	if unit == null or _pending_diplomatic_offer.is_empty():
		return false
	if int(_pending_diplomatic_offer.get("faction", -1)) != unit.get_faction():
		return false
	var resource: Resource = DialogueManager.create_resource_from_text(_build_diplomatic_offer_dialogue_text(_pending_diplomatic_offer))
	if resource == null:
		return false
	return _show_dialogue(resource, "diplomatic_offer", [{ "world": self }, unit], &"diplomatic_offer")


func _build_other_faction_dialogue_text(unit: UnitData) -> String:
	var relation: int = get_faction_relation(UnitData.Faction.COLONY_PLAYER, unit.get_faction())
	var faction_name: String = get_faction_name(unit.get_faction())
	var state_label: String = _relation_state_label(relation)
	var text := "~ other_faction\n"
	text += "%s: Я из %s. Сейчас между нами %s: %d.\n" % [unit.get_display_name(), faction_name, state_label.to_lower(), relation]
	text += "- Как вы относитесь к нашему лагерю?\n"
	text += "\t%s: %s\n" % [unit.get_display_name(), _relation_flavor_text(relation)]
	text += "\t=> END\n"
	if _active_diplomatic_quest.is_empty() and _pending_diplomatic_offer.is_empty():
		text += "- Есть работа или просьба?\n"
		text += "\tdo world.offer_diplomatic_quest_for_faction(%d)\n" % unit.get_faction()
		text += "\t%s: Если хочешь, обсудим это сразу.\n" % unit.get_display_name()
		text += "\t=> END\n"
	elif not _active_diplomatic_quest.is_empty() and int(_active_diplomatic_quest.get("faction", -1)) == unit.get_faction():
		text += "- Напомни условия нашего соглашения.\n"
		text += "\t%s: %s\n" % [unit.get_display_name(), _diplomatic_quest_progress_text(_active_diplomatic_quest)]
		text += "\t=> END\n"
	text += "- До встречи.\n"
	text += "\t%s: Будем смотреть по вашим поступкам.\n" % unit.get_display_name()
	text += "\t=> END\n"
	return text


func _on_active_dialogue_balloon_exited() -> void:
	var previous_context: StringName = _active_dialogue_context
	_active_dialogue_balloon = null
	_active_dialogue_context = &""
	if previous_context == &"campfire_proposal" and _campfire_proposal_target != NO_SELECTION and _campfire_build_target == NO_SELECTION:
		_clear_campfire_proposal(true, false)


func _is_dialogue_active() -> bool:
	return is_instance_valid(_active_dialogue_balloon)


func _show_dialogue(resource: Resource, title: String, extra_game_states: Array, context: StringName) -> bool:
	if resource == null:
		return false

	if _is_dialogue_active():
		return false

	_active_dialogue_context = context
	_active_dialogue_balloon = DialogueManager.show_dialogue_balloon(resource, title, extra_game_states)
	if is_instance_valid(_active_dialogue_balloon):
		_active_dialogue_balloon.tree_exited.connect(_on_active_dialogue_balloon_exited, CONNECT_ONE_SHOT)
		return true
	_active_dialogue_context = &""
	return false


func _load_dialogue_resource_from_text(path: String) -> Resource:
	if not FileAccess.file_exists(path):
		push_error("Dialogue file not found: %s" % path)
		return null

	var source_text: String = FileAccess.get_file_as_string(path)
	if source_text.is_empty():
		push_error("Dialogue file is empty: %s" % path)
		return null

	return DialogueManager.create_resource_from_text(source_text)


func _mission_definitions() -> Array[Dictionary]:
	return [
		{
			"id": &"gather_wood_20",
			"title": "Собрать 20 дерева",
			"description": "Нужно быстро пополнить запас древесины для лагеря.",
			"kind": &"resource",
			"resource_type": ResourceNodeData.ResourceType.TREE,
			"target": 20,
			"time_limit": 14.0 * 60.0,
			"reward_influence": 8,
			"failure_penalty_influence": 5,
		},
		{
			"id": &"build_campfire",
			"title": "Построить костер",
			"description": "Без костра лагерь выглядит временным и уязвимым.",
			"kind": &"building",
			"building_type": MapRendererData.BUILDING_CAMPFIRE,
			"target": 1,
			"time_limit": 11.0 * 60.0,
			"reward_influence": 10,
			"failure_penalty_influence": 6,
		},
		{
			"id": &"gather_food_30",
			"title": "Добудь 30 еды",
			"description": "Нам нужен запас еды, чтобы лагерь пережил длинный цикл работ.",
			"kind": &"resource",
			"resource_type": ResourceNodeData.ResourceType.FOOD,
			"target": 30,
			"time_limit": 18.0 * 60.0,
			"reward_influence": 12,
			"failure_penalty_influence": 8,
		},
	]


func _show_mission_offer_for_unit(unit: UnitData) -> bool:
	if _is_dialogue_active():
		return false
	if not _pending_mission_offer.is_empty():
		if int(_pending_mission_offer.get("offered_by_unit_id", -1)) != unit.get_instance_id():
			return false
		return _show_pending_mission_offer_dialogue()
	if not _active_mission.is_empty():
		return false
	if _mission_offer_cooldown > 0.0:
		return false
	if unit.is_external_task_active():
		return false
	return _create_mission_offer_for_unit(unit)


func _create_mission_offer_for_unit(unit: UnitData) -> bool:
	var mission_def: Dictionary = _next_mission_definition()
	if mission_def.is_empty():
		return false

	_pending_mission_offer = mission_def.duplicate(true)
	_pending_mission_offer["offered_by_unit_id"] = unit.get_instance_id()
	_pending_mission_offer["offered_by_name"] = _unit_display_name(unit)
	_update_missions_panel(true)
	return _show_pending_mission_offer_dialogue()


func _next_mission_definition() -> Dictionary:
	var definitions: Array[Dictionary] = _mission_definitions()
	if _mission_chain_index < 0 or _mission_chain_index >= definitions.size():
		return {}
	return definitions[_mission_chain_index].duplicate(true)


func _show_pending_mission_offer_dialogue() -> bool:
	if _pending_mission_offer.is_empty():
		return false
	var dialogue_text: String = _build_mission_offer_dialogue_text(_pending_mission_offer)
	var resource: Resource = DialogueManager.create_resource_from_text(dialogue_text)
	if resource == null:
		return false
	return _show_dialogue(resource, "mission_offer", [{ "world": self }], &"mission_offer")


func _build_mission_offer_dialogue_text(mission: Dictionary) -> String:
	var speaker: String = String(mission.get("offered_by_name", "Поселенец"))
	var reward_influence: int = int(mission.get("reward_influence", 0))
	var penalty_influence: int = int(mission.get("failure_penalty_influence", 0))
	var minutes: int = int(round(float(mission.get("time_limit", 0.0)) / 60.0))
	var text := "~ mission_offer\n"
	text += "%s: У меня есть конкретная цель для лагеря. %s На это я закладываю около %d минут с запасом. Награда за успех: +%d влияния. Если провалим, потеряем %d влияния и на время замедлим прирост влияния.\n" % [
		speaker,
		_mission_offer_brief(mission),
		minutes,
		reward_influence,
		penalty_influence,
	]
	text += "- Принять цель\n"
	text += "\tdo world.accept_pending_mission_offer()\n"
	text += "\t%s: Отлично. Тогда считаем это приоритетом.\n" % speaker
	text += "\t=> END\n"
	text += "- Отказаться\n"
	text += "\tdo world.decline_pending_mission_offer()\n"
	text += "\t%s: Хорошо. Подождем более удобного момента.\n" % speaker
	text += "\t=> END\n"
	return text


func _mission_offer_brief(mission: Dictionary) -> String:
	match StringName(mission.get("kind", &"")):
		&"resource":
			var resource_type: int = int(mission.get("resource_type", -1))
			return "Нужно %d %s." % [int(mission.get("target", 0)), _resource_target_label(resource_type)]
		&"building":
			if int(mission.get("building_type", -1)) == MapRendererData.BUILDING_CAMPFIRE:
				return "Нужно поставить костер у лагеря."
			return String(mission.get("description", "Нужно завершить стройку."))
		_:
			return String(mission.get("description", "Нужно выполнить цель."))


func accept_pending_mission_offer() -> void:
	if _pending_mission_offer.is_empty():
		return

	_active_mission = _pending_mission_offer.duplicate(true)
	_active_mission["progress"] = 0
	_active_mission["accepted"] = true
	_active_mission["time_remaining"] = float(_active_mission.get("time_limit", 0.0))
	_pending_mission_offer.clear()
	_mission_chain_index += 1
	_update_missions_panel(true)


func decline_pending_mission_offer() -> void:
	if _pending_mission_offer.is_empty():
		return
	_pending_mission_offer.clear()
	_mission_offer_cooldown = MISSION_OFFER_COOLDOWN_SECONDS
	_update_missions_panel(true)


func _update_mission_state(delta: float) -> void:
	_mission_ui_refresh_timer += delta
	if _mission_offer_cooldown > 0.0:
		_mission_offer_cooldown = maxf(0.0, _mission_offer_cooldown - delta)

	if _mission_failure_debuff_timer > 0.0:
		_mission_failure_debuff_timer = maxf(0.0, _mission_failure_debuff_timer - delta)

	if _active_mission.is_empty():
		_update_missions_panel()
		return

	var time_remaining: float = maxf(0.0, float(_active_mission.get("time_remaining", 0.0)) - delta)
	_active_mission["time_remaining"] = time_remaining
	if _is_active_mission_completed():
		_complete_active_mission()
		return
	if time_remaining <= 0.0:
		_fail_active_mission()
		return
	_update_missions_panel()


func _is_active_mission_completed() -> bool:
	if _active_mission.is_empty():
		return false

	match StringName(_active_mission.get("kind", &"")):
		&"resource":
			return int(_active_mission.get("progress", 0)) >= int(_active_mission.get("target", 0))
		&"building":
			var building_type: int = int(_active_mission.get("building_type", -1))
			if building_type == MapRendererData.BUILDING_CAMPFIRE:
				return _campfire_coords != NO_SELECTION
			return false
		_:
			return false


func _complete_active_mission() -> void:
	if _active_mission.is_empty():
		return
	var mission_id: StringName = StringName(_active_mission.get("id", &""))
	if mission_id != StringName():
		_completed_mission_ids.append(mission_id)
	add_influence(int(_active_mission.get("reward_influence", 0)))
	_active_mission.clear()
	_update_missions_panel(true)


func _fail_active_mission() -> void:
	if _active_mission.is_empty():
		return
	var mission_id: StringName = StringName(_active_mission.get("id", &""))
	if mission_id != StringName():
		_failed_mission_ids.append(mission_id)
	_try_spend_influence(int(_active_mission.get("failure_penalty_influence", 0)))
	_mission_failure_debuff_timer = MISSION_FAILURE_DEBUFF_DURATION_SECONDS
	_active_mission.clear()
	_update_missions_panel(true)


func _notify_resource_deposited_for_faction(faction: int, resource_type: int, amount: int) -> void:
	if faction != UnitData.Faction.COLONY_PLAYER or _active_mission.is_empty() or amount <= 0:
		return
	if StringName(_active_mission.get("kind", &"")) != &"resource":
		return
	if int(_active_mission.get("resource_type", -1)) != resource_type:
		return
	_active_mission["progress"] = int(_active_mission.get("progress", 0)) + amount
	_update_missions_panel(true)


func _current_influence_gain_multiplier() -> float:
	if _mission_failure_debuff_timer > 0.0:
		return MISSION_FAILURE_INFLUENCE_MULTIPLIER
	return 1.0


func _unit_display_name(unit: UnitData) -> String:
	if unit == null:
		return "Поселенец"
	return unit.get_display_name()


func _mission_summary_text() -> String:
	return "Выполнено: %d  Провалено: %d" % [_completed_mission_ids.size(), _failed_mission_ids.size()]


func _pending_mission_summary_text() -> String:
	if _pending_mission_offer.is_empty():
		return ""
	return "[b]%s[/b] предлагает цель: %s (%s)" % [
		String(_pending_mission_offer.get("offered_by_name", "Поселенец")),
		String(_pending_mission_offer.get("title", "")),
		_mission_progress_text(_pending_mission_offer),
	]


func _active_mission_debuff_text() -> String:
	if _mission_failure_debuff_timer <= 0.0:
		return ""
	return "После провала лагерь сбавил темп: влияние копится в 2 раза медленнее еще %s." % _format_duration(_mission_failure_debuff_timer)


func _build_mission_panel_entries() -> Array[Dictionary]:
	var entries: Array[Dictionary] = []
	var definitions: Array[Dictionary] = _mission_definitions()
	for index in range(definitions.size()):
		var mission: Dictionary = definitions[index]
		var mission_id: StringName = StringName(mission.get("id", &""))
		var status_prefix: String = "•"
		var title_color: Color = Color(0.24, 0.15, 0.08, 1.0)
		var details_color: Color = Color(0.36, 0.24, 0.14, 0.95)
		var details: String = String(mission.get("description", ""))

		if not _active_mission.is_empty() and StringName(_active_mission.get("id", &"")) == mission_id:
			status_prefix = "▶"
			title_color = Color(0.16, 0.36, 0.18, 1.0)
			details = "%s Прогресс: %s. Осталось: %s. Награда: +%d влияния." % [
				String(mission.get("description", "")),
				_mission_progress_text(_active_mission),
				_format_duration(float(_active_mission.get("time_remaining", 0.0))),
				int(_active_mission.get("reward_influence", 0)),
			]
		elif mission_id in _completed_mission_ids:
			status_prefix = "✓"
			title_color = Color(0.2, 0.43, 0.22, 1.0)
			details = "Цель выполнена. Награда получена."
		elif mission_id in _failed_mission_ids:
			status_prefix = "✕"
			title_color = Color(0.55, 0.16, 0.12, 1.0)
			details = "Цель провалена. Был применен штраф и временный дебафф."
		elif not _pending_mission_offer.is_empty() and StringName(_pending_mission_offer.get("id", &"")) == mission_id:
			status_prefix = "?"
			title_color = Color(0.5, 0.32, 0.07, 1.0)
			details = "Есть предложение от %s. Поговори с ним, чтобы принять или отказаться." % String(_pending_mission_offer.get("offered_by_name", "поселенца"))
		elif index < _mission_chain_index:
			details = "Этап цепочки уже закрыт."
		else:
			details = "Следующая цель цепочки. Награда: +%d влияния. Провал: -%d влияния." % [
				int(mission.get("reward_influence", 0)),
				int(mission.get("failure_penalty_influence", 0)),
			]

		entries.append(
			{
				"prefix": status_prefix,
				"title": String(mission.get("title", "")),
				"details": details,
				"title_color": title_color,
				"details_color": details_color,
			}
		)
	return entries


func _mission_progress_text(mission: Dictionary) -> String:
	var target: int = int(mission.get("target", 0))
	if target <= 0:
		return "0/0"

	match StringName(mission.get("kind", &"")):
		&"resource":
			var progress: int = int(mission.get("progress", 0))
			return "%d/%d" % [clampi(progress, 0, target), target]
		&"building":
			var building_type: int = int(mission.get("building_type", -1))
			if building_type == MapRendererData.BUILDING_CAMPFIRE:
				return "%d/%d" % [1 if _campfire_coords != NO_SELECTION else 0, target]
			return "0/%d" % target
		_:
			return "0/%d" % target


func _resource_target_label(resource_type: int) -> String:
	match resource_type:
		ResourceNodeData.ResourceType.TREE:
			return "дерева"
		ResourceNodeData.ResourceType.FOOD:
			return "еды"
		ResourceNodeData.ResourceType.MEAT:
			return "мяса"
		ResourceNodeData.ResourceType.STONE:
			return "камня"
		_:
			return "ресурса"


func _format_duration(seconds: float) -> String:
	var total_seconds: int = maxi(0, int(ceil(seconds)))
	var minutes: int = int(total_seconds / 60.0)
	var secs: int = total_seconds % 60
	return "%02d:%02d" % [minutes, secs]


func _update_diplomacy_state(delta: float) -> void:
	if _active_diplomatic_quest.is_empty():
		return

	var time_remaining: float = maxf(0.0, float(_active_diplomatic_quest.get("time_remaining", 0.0)) - delta)
	_active_diplomatic_quest["time_remaining"] = time_remaining
	if time_remaining <= 0.0:
		_fail_active_diplomatic_quest()
	_update_factions_panel()


func _update_empire_island_progress(delta: float) -> void:
	if _empire_island_revealed:
		return

	_world_elapsed_time += delta
	if _world_elapsed_time < EMPIRE_ISLAND_REVEAL_SECONDS:
		return

	_activate_empire_island()


func _update_empire_building_ai(delta: float) -> void:
	if not _empire_island_revealed:
		return
	var preset: FactionPresetData = get_faction_preset(UnitData.Faction.COLONY_OTHER)
	var interval: float = preset.build_interval_seconds if preset != null and preset.build_interval_seconds > 0.0 else EMPIRE_BUILD_INTERVAL_SECONDS
	_empire_build_timer += delta
	if _empire_build_timer < interval:
		return
	_empire_build_timer = 0.0
	_try_empire_build_step()


func _update_empire_diplomacy_ai(delta: float) -> void:
	if not _empire_island_revealed:
		return
	var preset: FactionPresetData = get_faction_preset(UnitData.Faction.COLONY_OTHER)
	var interval: float = preset.diplomacy_interval_seconds if preset != null and preset.diplomacy_interval_seconds > 0.0 else EMPIRE_DIPLOMACY_INTERVAL_SECONDS
	_empire_diplomacy_timer += delta
	if _empire_diplomacy_timer < interval:
		return
	_empire_diplomacy_timer = 0.0
	_perform_empire_diplomacy_turn()


func _perform_empire_diplomacy_turn() -> StringName:
	if not _empire_island_revealed:
		return &"inactive"
	var faction: int = UnitData.Faction.COLONY_OTHER
	var preset: FactionPresetData = get_faction_preset(faction)
	var relation: int = get_faction_relation(UnitData.Faction.COLONY_PLAYER, faction)

	if preset == null:
		return &"idle"
	if not _pending_diplomatic_offer.is_empty() or not _active_diplomatic_quest.is_empty():
		return &"busy"

	if preset.can_send_aid and relation >= preset.aid_min_relation and _should_empire_send_food_aid(faction):
		if _send_empire_food_aid(faction):
			return &"aid"

	if preset.can_offer_quests and relation >= preset.quest_offer_min_relation:
		offer_diplomatic_quest_for_faction(faction)
		return &"quest" if not _pending_diplomatic_offer.is_empty() else &"idle"

	if relation < preset.embargo_below_relation and _faction_manager.is_trade_unlocked(faction):
		_faction_manager.set_trade_unlocked(faction, false)
		_update_factions_panel()
		return &"embargo"

	return &"idle"


func _should_empire_send_food_aid(faction: int) -> bool:
	var preset: FactionPresetData = get_faction_preset(faction)
	if preset == null:
		return false
	return (
		get_tent_storage(ResourceNodeData.ResourceType.FOOD) <= preset.aid_player_food_threshold
		and get_tent_storage_for_faction(faction, ResourceNodeData.ResourceType.FOOD) >= preset.aid_min_own_food
	)


func _send_empire_food_aid(faction: int) -> bool:
	var preset: FactionPresetData = get_faction_preset(faction)
	if preset == null:
		return false
	var removed: int = remove_from_tent_storage_for_faction(faction, ResourceNodeData.ResourceType.FOOD, preset.aid_food_amount)
	if removed <= 0:
		return false
	add_to_tent_storage(ResourceNodeData.ResourceType.FOOD, removed)
	apply_faction_event(UnitData.Faction.COLONY_PLAYER, faction, &"aid_sent")
	_update_factions_panel()
	return true


func _try_empire_build_step() -> bool:
	if not _empire_island_revealed:
		return false
	var faction: int = UnitData.Faction.COLONY_OTHER
	var preset: FactionPresetData = get_faction_preset(faction)
	var max_buildings: int = preset.max_buildings if preset != null and preset.max_buildings > 0 else EMPIRE_MAX_BUILDINGS
	if _count_buildings_owned_by_faction(faction) >= max_buildings:
		return false

	var plan: Array[Dictionary] = _empire_build_plan()
	for spec: Dictionary in plan:
		if not _can_empire_afford_building(faction, spec):
			continue
		if not _should_empire_build_spec(faction, spec):
			continue

		var target_coords: Vector2i = _find_empire_build_site(faction, int(spec.get("building_type", -1)))
		if target_coords == NO_SELECTION:
			continue
		return _place_empire_building(faction, target_coords, spec)

	return false


func _empire_build_plan() -> Array[Dictionary]:
	var preset: FactionPresetData = get_faction_preset(UnitData.Faction.COLONY_OTHER)
	if preset != null and not preset.get_build_plan().is_empty():
		return preset.get_build_plan()
	return []


func _should_empire_build_spec(faction: int, spec: Dictionary) -> bool:
	var building_type: int = int(spec.get("building_type", -1))
	var limit: int = int(spec.get("limit", 1))
	return _count_buildings_of_type_for_faction(faction, building_type) < limit


func _can_empire_afford_building(faction: int, spec: Dictionary) -> bool:
	return (
		get_tent_storage_for_faction(faction, ResourceNodeData.ResourceType.TREE) >= int(spec.get("wood", 0))
		and get_tent_storage_for_faction(faction, ResourceNodeData.ResourceType.STONE) >= int(spec.get("stone", 0))
	)


func _place_empire_building(faction: int, coords: Vector2i, spec: Dictionary) -> bool:
	var wood_cost: int = int(spec.get("wood", 0))
	var stone_cost: int = int(spec.get("stone", 0))
	var building_type: int = int(spec.get("building_type", -1))
	if building_type < 0:
		return false

	var spent_wood: int = remove_from_tent_storage_for_faction(faction, ResourceNodeData.ResourceType.TREE, wood_cost)
	var spent_stone: int = remove_from_tent_storage_for_faction(faction, ResourceNodeData.ResourceType.STONE, stone_cost)
	if spent_wood < wood_cost or spent_stone < stone_cost:
		if spent_wood > 0:
			add_to_tent_storage_for_faction(faction, ResourceNodeData.ResourceType.TREE, spent_wood)
		if spent_stone > 0:
			add_to_tent_storage_for_faction(faction, ResourceNodeData.ResourceType.STONE, spent_stone)
		return false

	_placed_buildings[coords] = building_type
	_building_factions[coords] = faction
	_refresh_buildings_layer()
	_update_highlight_layer()
	_update_hover_content_overlay()
	_update_tooltip()
	_update_factions_panel()
	return true


func _find_empire_build_site(faction: int, building_type: int) -> Vector2i:
	var tent_coords: Vector2i = get_tent_coords_for_faction(faction)
	if tent_coords == NO_SELECTION:
		return NO_SELECTION

	var preset: FactionPresetData = get_faction_preset(faction)
	var search_radius: int = preset.build_search_radius if preset != null and preset.build_search_radius > 0 else EMPIRE_BUILD_SEARCH_RADIUS
	var best_coords: Vector2i = NO_SELECTION
	var best_score: float = -INF
	for y in range(tent_coords.y - search_radius, tent_coords.y + search_radius + 1):
		for x in range(tent_coords.x - search_radius, tent_coords.x + search_radius + 1):
			var candidate := Vector2i(x, y)
			if not _can_place_empire_building_at(faction, candidate):
				continue
			var score: float = _score_empire_build_site(faction, candidate, building_type)
			if score > best_score:
				best_score = score
				best_coords = candidate
	return best_coords


func _can_place_empire_building_at(faction: int, coords: Vector2i) -> bool:
	if _grid == null or not _grid.is_in_bounds(coords):
		return false
	if faction == UnitData.Faction.COLONY_OTHER and not _empire_island_cells.has(coords):
		return false
	if _is_reserved_base_tile(coords):
		return false
	if _placed_buildings.has(coords):
		return false
	if _get_unit_at(coords) != null or _get_sheep_at(coords) != null:
		return false

	var cell: CellData = _grid.get_cell(coords)
	if cell == null or cell.get_resource() != null:
		return false
	if cell.get_terrain() == CellData.Terrain.OCEAN or cell.get_terrain() == CellData.Terrain.COAST:
		return false
	if not _grid.is_cell_walkable_for_unit(coords):
		return false

	var tent_coords: Vector2i = get_tent_coords_for_faction(faction)
	if tent_coords == NO_SELECTION:
		return false
	var path: Array[Vector2i] = _grid.find_path(tent_coords, coords)
	return not path.is_empty()


func _score_empire_build_site(faction: int, coords: Vector2i, building_type: int) -> float:
	var tent_coords: Vector2i = get_tent_coords_for_faction(faction)
	var cell: CellData = _grid.get_cell(coords)
	if cell == null:
		return -INF

	var distance: int = _distance_between_cells(tent_coords, coords)
	var score: float = 10.0 - absf(float(distance) - 4.0)
	score += cell.get_height() * 1.5
	score += cell.get_moisture() * 0.4
	score -= float(_count_neighboring_resources(coords, 1)) * 0.3
	score -= float(_count_neighboring_buildings(coords, 1)) * 0.5

	match building_type:
		MapRendererData.BUILDING_IMPERIAL_TOWER:
			score += cell.get_height() * 2.5
		MapRendererData.BUILDING_IMPERIAL_ARCHERY, MapRendererData.BUILDING_IMPERIAL_BARRACKS:
			score += maxf(0.0, 5.0 - float(distance)) * 0.8
		_:
			score += cell.get_moisture() * 0.5

	return score


func _count_buildings_owned_by_faction(faction: int) -> int:
	var count: int = 0
	for coords_variant: Variant in _building_factions.keys():
		var coords: Vector2i = coords_variant
		if int(_building_factions.get(coords, -1)) == faction:
			count += 1
	return count


func _count_buildings_of_type_for_faction(faction: int, building_type: int) -> int:
	var count: int = 0
	for coords_variant: Variant in _placed_buildings.keys():
		var coords: Vector2i = coords_variant
		if int(_placed_buildings.get(coords, -1)) == building_type and int(_building_factions.get(coords, -1)) == faction:
			count += 1
	return count


func _count_neighboring_buildings(coords: Vector2i, radius: int) -> int:
	var count: int = 0
	for y in range(coords.y - radius, coords.y + radius + 1):
		for x in range(coords.x - radius, coords.x + radius + 1):
			var candidate := Vector2i(x, y)
			if candidate == coords:
				continue
			if _get_building_type_at(candidate) >= 0:
				count += 1
	return count


func offer_diplomatic_quest_for_faction(faction: int) -> void:
	if faction == UnitData.Faction.COLONY_PLAYER:
		return
	if not _pending_diplomatic_offer.is_empty() or not _active_diplomatic_quest.is_empty():
		return

	_pending_diplomatic_offer = _build_diplomatic_quest_definition(faction)
	_close_active_dialogue(&"other_faction")
	_update_factions_panel()


func _build_diplomatic_quest_definition(faction: int) -> Dictionary:
	var relation: int = get_faction_relation(UnitData.Faction.COLONY_PLAYER, faction)
	if not _faction_manager.is_trade_unlocked(faction):
		return {
			"id": &"open_trade_stone",
			"faction": faction,
			"title": "Открыть торговлю",
			"description": "Принести 10 камня, чтобы наладить постоянный обмен.",
			"request_type": ResourceNodeData.ResourceType.STONE,
			"request_amount": 10,
			"reward_type": ResourceNodeData.ResourceType.FOOD,
			"reward_amount": 6,
			"relation_reward": 12,
			"time_remaining": DIPLOMATIC_QUEST_TIME_LIMIT_SECONDS,
			"unlock_trade": true,
		}

	if relation >= RELATION_THRESHOLD_NEUTRAL:
		return {
			"id": &"shared_stockpile_wood",
			"faction": faction,
			"title": "Общий запас древесины",
			"description": "Принести 15 дерева для общего склада у границы лагерей.",
			"request_type": ResourceNodeData.ResourceType.TREE,
			"request_amount": 15,
			"reward_type": ResourceNodeData.ResourceType.FOOD,
			"reward_amount": 5,
			"relation_reward": 8,
			"time_remaining": DIPLOMATIC_QUEST_TIME_LIMIT_SECONDS,
			"unlock_trade": false,
		}

	return {
		"id": &"warm_meal_food",
		"faction": faction,
		"title": "Теплая еда на обмен",
		"description": "Принести 5 еды, чтобы смягчить разговор и доказать добрые намерения.",
		"request_type": ResourceNodeData.ResourceType.FOOD,
		"request_amount": 5,
		"reward_type": ResourceNodeData.ResourceType.TREE,
		"reward_amount": 8,
		"relation_reward": 6,
		"time_remaining": DIPLOMATIC_QUEST_TIME_LIMIT_SECONDS,
		"unlock_trade": false,
	}


func _build_diplomatic_offer_dialogue_text(quest: Dictionary) -> String:
	var faction: int = int(quest.get("faction", UnitData.Faction.COLONY_OTHER))
	var faction_name: String = get_faction_name(faction)
	var request_type: int = int(quest.get("request_type", -1))
	var reward_type: int = int(quest.get("reward_type", -1))
	var text := "~ diplomatic_offer\n"
	text += "%s: Есть предложение. %s За это дадим %d %s и улучшим отношения на %d.\n" % [
		faction_name,
		String(quest.get("description", "")),
		int(quest.get("reward_amount", 0)),
		_resource_display_name(reward_type).to_lower(),
		int(quest.get("relation_reward", 0)),
	]
	text += "%s: Нужно %d %s, времени с запасом около %d минут.\n" % [
		faction_name,
		int(quest.get("request_amount", 0)),
		_resource_display_name(request_type).to_lower(),
		int(round(float(quest.get("time_remaining", 0.0)) / 60.0)),
	]
	text += "- Принять договор\n"
	text += "\tdo world.accept_pending_diplomatic_offer()\n"
	text += "\t%s: Хорошо. Ждем поставку у нашей палатки.\n" % faction_name
	text += "\t=> END\n"
	text += "- Отказаться\n"
	text += "\tdo world.decline_pending_diplomatic_offer()\n"
	text += "\t%s: Запомним это.\n" % faction_name
	text += "\t=> END\n"
	return text


func accept_pending_diplomatic_offer() -> void:
	if _pending_diplomatic_offer.is_empty():
		return
	_active_diplomatic_quest = _pending_diplomatic_offer.duplicate(true)
	_pending_diplomatic_offer.clear()
	_update_factions_panel()


func decline_pending_diplomatic_offer() -> void:
	if _pending_diplomatic_offer.is_empty():
		return
	var faction: int = int(_pending_diplomatic_offer.get("faction", UnitData.Faction.COLONY_OTHER))
	_pending_diplomatic_offer.clear()
	apply_faction_event(UnitData.Faction.COLONY_PLAYER, faction, &"refused_quest")
	_update_factions_panel()


func _fail_active_diplomatic_quest() -> void:
	if _active_diplomatic_quest.is_empty():
		return
	var faction: int = int(_active_diplomatic_quest.get("faction", UnitData.Faction.COLONY_OTHER))
	_active_diplomatic_quest.clear()
	apply_faction_event(UnitData.Faction.COLONY_PLAYER, faction, &"refused_quest")
	_update_factions_panel()


func _diplomatic_quest_progress_text(quest: Dictionary) -> String:
	return "Нужно %d %s. До конца соглашения: %s." % [
		int(quest.get("request_amount", 0)),
		_resource_display_name(int(quest.get("request_type", -1))).to_lower(),
		_format_duration(float(quest.get("time_remaining", 0.0))),
	]


func change_faction_relation(faction_a: int, faction_b: int, delta: int) -> int:
	var new_value: int = _faction_manager.change_relation(
		faction_a,
		faction_b,
		delta,
		FACTION_RELATION_MIN,
		FACTION_RELATION_MAX
	)
	_update_factions_panel()
	_update_tooltip()
	return new_value


func apply_faction_event(faction_a: int, faction_b: int, event_id: StringName) -> int:
	return change_faction_relation(faction_a, faction_b, int(FACTION_EVENT_RELATION_DELTAS.get(event_id, 0)))


func _relation_state_label(value: int) -> String:
	if value < RELATION_THRESHOLD_HOSTILE:
		return "Вражда"
	if value < RELATION_THRESHOLD_WARY:
		return "Недоверие"
	if value < RELATION_THRESHOLD_NEUTRAL:
		return "Нейтрал"
	if value < RELATION_THRESHOLD_FRIENDLY:
		return "Дружелюбие"
	return "Союз"


func _relation_flavor_text(value: int) -> String:
	if value < RELATION_THRESHOLD_HOSTILE:
		return "Мы ждем проблемы и держим припасы при себе."
	if value < RELATION_THRESHOLD_WARY:
		return "Пока не торопимся доверять и лишнего не обещаем."
	if value < RELATION_THRESHOLD_NEUTRAL:
		return "Смотрим друг на друга спокойно. Без лишней теплоты, но и без повода для ссоры."
	if value < RELATION_THRESHOLD_FRIENDLY:
		return "С вами уже можно иметь дело. Если будете держать слово, откроем больше возможностей."
	return "Мы готовы действовать почти как союзники."


func _can_trade_with_faction(faction: int) -> bool:
	return _faction_manager.is_trade_unlocked(faction) or get_faction_relation(UnitData.Faction.COLONY_PLAYER, faction) > DIPLOMACY_TRADE_MIN_RELATION


func _close_active_dialogue(context: StringName = &"") -> void:
	if not is_instance_valid(_active_dialogue_balloon):
		return
	if not context.is_empty() and _active_dialogue_context != context:
		return

	_active_dialogue_balloon.queue_free()
	_active_dialogue_balloon = null
	_active_dialogue_context = &""


func _is_action_prompt_open() -> bool:
	return _action_prompt != null and _action_prompt.has_method("is_prompt_open") and _action_prompt.is_prompt_open()


func _show_action_prompt(title: String, body: String, options: Array[Dictionary], context: Dictionary) -> bool:
	if _action_prompt == null or not _action_prompt.has_method("show_prompt"):
		return false
	if _is_dialogue_active():
		return false
	_action_prompt_context = context.duplicate(true)
	_action_prompt.show_prompt(title, body, options)
	return true


func _close_action_prompt() -> void:
	if _action_prompt == null or not _action_prompt.has_method("hide_prompt"):
		_action_prompt_context.clear()
		return
	if _is_action_prompt_open():
		_action_prompt.hide_prompt()
	else:
		_action_prompt_context.clear()


func _open_npc_card(unit: UnitData) -> void:
	if _npc_card == null or not _npc_card.has_method("show_card") or unit == null:
		return
	_npc_card.show_card(unit, _npc_status_text(unit), _npc_dialogue_branch_label(unit), _is_player_unit(unit))


func _close_npc_card() -> void:
	if _npc_card == null or not _npc_card.has_method("hide_card"):
		return
	if _npc_card.is_card_open():
		_npc_card.hide_card()


func _update_npc_card() -> void:
	if _npc_card == null or not _npc_card.has_method("refresh_card") or not _npc_card.is_card_open():
		return
	var unit: UnitData = _npc_card.get_unit()
	if unit == null or not is_instance_valid(unit):
		_close_npc_card()
		return
	_npc_card.refresh_card(_npc_status_text(unit), _npc_dialogue_branch_label(unit), _is_player_unit(unit))


func _on_npc_card_talk_requested(unit: UnitData) -> void:
	_show_npc_dialogue(unit)


func _on_npc_card_order_requested(unit: UnitData) -> void:
	if unit == null or not _is_player_unit(unit):
		return
	_selected_unit = unit
	_selected_tile = unit.grid_position
	_update_highlight_layer()
	_close_npc_card()


func _on_action_prompt_closed() -> void:
	_action_prompt_context.clear()


func _on_action_prompt_option_selected(option_id: StringName) -> void:
	var context_type: StringName = StringName(str(_action_prompt_context.get("type", "")))
	var target_coords: Vector2i = _action_prompt_context.get("coords", NO_SELECTION)
	_close_action_prompt()

	match option_id:
		&"gather_resource":
			_start_manual_resource_gather(target_coords)
		&"build_campfire":
			_start_manual_campfire_build(target_coords)
		&"build_fishing_boat":
			_place_fishing_boat(target_coords)
		&"diplomacy_envoy":
			_send_envoy_to_other_faction(int(_action_prompt_context.get("faction", UnitData.Faction.COLONY_OTHER)))
		&"gift_wood":
			_offer_faction_gift(int(_action_prompt_context.get("faction", UnitData.Faction.COLONY_OTHER)), ResourceNodeData.ResourceType.TREE, DIPLOMACY_GIFT_WOOD_AMOUNT)
		&"gift_stone":
			_offer_faction_gift(int(_action_prompt_context.get("faction", UnitData.Faction.COLONY_OTHER)), ResourceNodeData.ResourceType.STONE, DIPLOMACY_GIFT_STONE_AMOUNT)
		&"gift_food":
			_offer_faction_gift(int(_action_prompt_context.get("faction", UnitData.Faction.COLONY_OTHER)), ResourceNodeData.ResourceType.FOOD, DIPLOMACY_GIFT_FOOD_AMOUNT)
		&"trade_wood_for_food":
			_execute_faction_trade(int(_action_prompt_context.get("faction", UnitData.Faction.COLONY_OTHER)), ResourceNodeData.ResourceType.TREE)
		&"trade_stone_for_food":
			_execute_faction_trade(int(_action_prompt_context.get("faction", UnitData.Faction.COLONY_OTHER)), ResourceNodeData.ResourceType.STONE)
		&"deliver_faction_quest":
			_deliver_active_diplomatic_quest()
		_:
			if not context_type.is_empty():
				print("Unhandled action prompt option '%s' for context '%s'" % [String(option_id), String(context_type)])


func _open_resource_action_prompt(coords: Vector2i, resource: ResourceNodeData) -> void:
	if resource == null:
		_close_action_prompt()
		return

	var resource_name: String = _resource_display_name(resource.get_resource_type())
	var can_gather: bool = _can_issue_manual_gather(coords)
	var description: String = "Отправить поселенца добывать ресурс. Цена: %d влияние." % MANUAL_RESOURCE_GATHER_INFLUENCE_COST
	if not can_gather:
		description += " %s" % _manual_gather_block_reason(coords)

	_show_action_prompt(
		"Добыть ресурс?",
		"%s (%d). Выбери, отправлять ли поселенца на добычу." % [resource_name, resource.get_amount()],
		[
			{
				"id": &"gather_resource",
				"title": "Добыть %s" % resource_name.to_lower(),
				"description": description,
				"enabled": can_gather,
			}
		],
		{
			"type": &"resource",
			"coords": coords,
		}
	)


func _open_build_action_prompt(coords: Vector2i) -> void:
	_show_action_prompt(
		"Строительство",
		"Выбери, что строить на клетке (%d, %d). Базовая цена постройки: %d влияния." % [coords.x, coords.y, BUILD_CARD_INFLUENCE_COST],
		_build_action_options(coords),
		{
			"type": &"build",
			"coords": coords,
		}
	)


func _build_action_options(coords: Vector2i) -> Array[Dictionary]:
	var options: Array[Dictionary] = []
	var campfire_enabled: bool = _can_start_manual_campfire_build(coords)
	var campfire_description: String = "Костер. Цена: %d влияния, %d дерева." % [BUILD_CARD_INFLUENCE_COST, BUILD_CARD_CAMPFIRE_WOOD_COST]
	if not campfire_enabled:
		campfire_description += " %s" % _manual_campfire_block_reason(coords)
	options.append(
		{
			"id": &"build_campfire",
			"title": "Костер",
			"description": campfire_description,
			"enabled": campfire_enabled,
		}
	)

	var fishing_boat_enabled: bool = _can_place_fishing_boat(coords)
	var boat_description: String = "Рыбацкая лодка. Цена: %d влияния, %d дерева, %d камня." % [BUILD_CARD_INFLUENCE_COST, BUILD_CARD_FISHING_BOAT_WOOD_COST, BUILD_CARD_FISHING_BOAT_STONE_COST]
	if not fishing_boat_enabled:
		boat_description += " %s" % _fishing_boat_block_reason(coords)
	options.append(
		{
			"id": &"build_fishing_boat",
			"title": "Рыбацкая лодка",
			"description": boat_description,
			"enabled": fishing_boat_enabled,
		}
	)
	return options


func _open_diplomacy_action_prompt(faction: int, coords: Vector2i) -> void:
	_show_action_prompt(
		"Дипломатия",
		"%s. Отношения: %d (%s)." % [
			get_faction_name(faction),
			get_faction_relation(UnitData.Faction.COLONY_PLAYER, faction),
			_relation_state_label(get_faction_relation(UnitData.Faction.COLONY_PLAYER, faction)),
		],
		_build_diplomacy_action_options(faction),
		{
			"type": &"diplomacy",
			"coords": coords,
			"faction": faction,
		}
	)


func _build_diplomacy_action_options(faction: int) -> Array[Dictionary]:
	var options: Array[Dictionary] = []
	var trade_unlocked: bool = _can_trade_with_faction(faction)
	var relation: int = get_faction_relation(UnitData.Faction.COLONY_PLAYER, faction)

	options.append(
		{
			"id": &"diplomacy_envoy",
			"title": "Отправить посла",
			"description": "Цена: %d влияния. Открывает диалог и может дать новый квест." % DIPLOMACY_ENVOY_INFLUENCE_COST,
			"enabled": can_spend_influence(DIPLOMACY_ENVOY_INFLUENCE_COST),
		}
	)
	options.append(
		{
			"id": &"gift_wood",
			"title": "Подарить 10 дерева",
			"description": "Перевести древесину соседям. Эффект: +%d отношения." % DIPLOMACY_GIFT_WOOD_RELATION_GAIN,
			"enabled": get_tent_storage(ResourceNodeData.ResourceType.TREE) >= DIPLOMACY_GIFT_WOOD_AMOUNT,
		}
	)
	options.append(
		{
			"id": &"gift_stone",
			"title": "Подарить 10 камня",
			"description": "Перевести камень соседям. Эффект: +%d отношения." % DIPLOMACY_GIFT_STONE_RELATION_GAIN,
			"enabled": get_tent_storage(ResourceNodeData.ResourceType.STONE) >= DIPLOMACY_GIFT_STONE_AMOUNT,
		}
	)
	options.append(
		{
			"id": &"gift_food",
			"title": "Подарить 5 еды",
			"description": "Более ценный жест. Эффект: +%d отношения." % DIPLOMACY_GIFT_FOOD_RELATION_GAIN,
			"enabled": get_tent_storage(ResourceNodeData.ResourceType.FOOD) >= DIPLOMACY_GIFT_FOOD_AMOUNT,
		}
	)

	var quest_delivery_enabled: bool = _can_deliver_active_diplomatic_quest_to_faction(faction)
	var quest_delivery_description: String = "Передать ресурсы по активному соглашению."
	if not quest_delivery_enabled:
		quest_delivery_description = _diplomatic_delivery_block_reason(faction)
	options.append(
		{
			"id": &"deliver_faction_quest",
			"title": "Закрыть договор",
			"description": quest_delivery_description,
			"enabled": quest_delivery_enabled,
		}
	)

	var food_return: int = DIPLOMACY_TRADE_FOOD_FRIENDLY_RETURN if relation > DIPLOMACY_TRADE_BEST_RELATION else DIPLOMACY_TRADE_FOOD_NEUTRAL_RETURN
	options.append(
		{
			"id": &"trade_wood_for_food",
			"title": "Обменять 10 дерева",
			"description": "Получить %d еды. %s" % [food_return, "Торговля доступна." if trade_unlocked else "Нужно отношение выше 20 или открыть торговлю квестом."],
			"enabled": trade_unlocked and get_tent_storage(ResourceNodeData.ResourceType.TREE) >= DIPLOMACY_TRADE_WOOD_AMOUNT,
		}
	)
	options.append(
		{
			"id": &"trade_stone_for_food",
			"title": "Обменять 10 камня",
			"description": "Получить %d еды. %s" % [food_return, "Торговля доступна." if trade_unlocked else "Нужно отношение выше 20 или открыть торговлю квестом."],
			"enabled": trade_unlocked and get_tent_storage(ResourceNodeData.ResourceType.STONE) >= DIPLOMACY_TRADE_STONE_AMOUNT,
		}
	)
	return options


func _can_open_build_prompt_at(coords: Vector2i) -> bool:
	if _grid == null or not _grid.is_in_bounds(coords):
		return false
	if _get_unit_at(coords) != null or _get_sheep_at(coords) != null:
		return false
	var cell: CellData = _grid.get_cell(coords)
	if cell == null or cell.get_resource() != null:
		return false
	return _get_building_type_at(coords) < 0


func _send_envoy_to_other_faction(faction: int) -> bool:
	if not _try_spend_influence(DIPLOMACY_ENVOY_INFLUENCE_COST):
		return false
	if _pending_diplomatic_offer.is_empty() and _active_diplomatic_quest.is_empty():
		offer_diplomatic_quest_for_faction(faction)
	if _pending_diplomatic_offer.is_empty():
		apply_faction_event(UnitData.Faction.COLONY_PLAYER, faction, &"first_meeting_polite")
		return true
	_show_pending_diplomatic_offer_dialogue_for_faction(faction)
	return true


func _show_pending_diplomatic_offer_dialogue_for_faction(faction: int) -> bool:
	if _pending_diplomatic_offer.is_empty():
		return false
	if int(_pending_diplomatic_offer.get("faction", -1)) != faction:
		return false
	var resource: Resource = DialogueManager.create_resource_from_text(_build_diplomatic_offer_dialogue_text(_pending_diplomatic_offer))
	if resource == null:
		return false
	return _show_dialogue(resource, "diplomatic_offer", [{ "world": self }], &"diplomatic_offer")


func _offer_faction_gift(faction: int, resource_type: int, amount: int) -> bool:
	var removed: int = remove_from_tent_storage(resource_type, amount)
	if removed < amount:
		if removed > 0:
			add_to_tent_storage(resource_type, removed)
		return false
	add_to_tent_storage_for_faction(faction, resource_type, removed)
	match resource_type:
		ResourceNodeData.ResourceType.TREE:
			apply_faction_event(UnitData.Faction.COLONY_PLAYER, faction, &"gift_wood")
		ResourceNodeData.ResourceType.STONE:
			apply_faction_event(UnitData.Faction.COLONY_PLAYER, faction, &"gift_stone")
		ResourceNodeData.ResourceType.FOOD:
			apply_faction_event(UnitData.Faction.COLONY_PLAYER, faction, &"gift_food")
	return true


func _trade_food_return_for_faction(faction: int) -> int:
	var relation: int = get_faction_relation(UnitData.Faction.COLONY_PLAYER, faction)
	return DIPLOMACY_TRADE_FOOD_FRIENDLY_RETURN if relation > DIPLOMACY_TRADE_BEST_RELATION else DIPLOMACY_TRADE_FOOD_NEUTRAL_RETURN


func _execute_faction_trade(faction: int, offer_resource_type: int) -> bool:
	if not _can_trade_with_faction(faction):
		return false
	var offer_amount: int = DIPLOMACY_TRADE_WOOD_AMOUNT if offer_resource_type == ResourceNodeData.ResourceType.TREE else DIPLOMACY_TRADE_STONE_AMOUNT
	var removed: int = remove_from_tent_storage(offer_resource_type, offer_amount)
	if removed < offer_amount:
		if removed > 0:
			add_to_tent_storage(offer_resource_type, removed)
		return false
	add_to_tent_storage_for_faction(faction, offer_resource_type, removed)
	add_to_tent_storage(ResourceNodeData.ResourceType.FOOD, _trade_food_return_for_faction(faction))
	apply_faction_event(UnitData.Faction.COLONY_PLAYER, faction, &"trade_fair")
	return true


func _can_deliver_active_diplomatic_quest_to_faction(faction: int) -> bool:
	if _active_diplomatic_quest.is_empty():
		return false
	if int(_active_diplomatic_quest.get("faction", -1)) != faction:
		return false
	var request_type: int = int(_active_diplomatic_quest.get("request_type", -1))
	var request_amount: int = int(_active_diplomatic_quest.get("request_amount", 0))
	return get_tent_storage(request_type) >= request_amount


func _diplomatic_delivery_block_reason(faction: int) -> String:
	if _active_diplomatic_quest.is_empty():
		return "Нет активного договора."
	if int(_active_diplomatic_quest.get("faction", -1)) != faction:
		return "Текущий договор заключен с другой стороной."
	return _diplomatic_quest_progress_text(_active_diplomatic_quest)


func _deliver_active_diplomatic_quest() -> bool:
	if _active_diplomatic_quest.is_empty():
		return false
	var faction: int = int(_active_diplomatic_quest.get("faction", UnitData.Faction.COLONY_OTHER))
	var request_type: int = int(_active_diplomatic_quest.get("request_type", -1))
	var request_amount: int = int(_active_diplomatic_quest.get("request_amount", 0))
	var reward_type: int = int(_active_diplomatic_quest.get("reward_type", -1))
	var reward_amount: int = int(_active_diplomatic_quest.get("reward_amount", 0))

	var removed: int = remove_from_tent_storage(request_type, request_amount)
	if removed < request_amount:
		if removed > 0:
			add_to_tent_storage(request_type, removed)
		return false

	add_to_tent_storage_for_faction(faction, request_type, removed)
	add_to_tent_storage(reward_type, reward_amount)
	if bool(_active_diplomatic_quest.get("unlock_trade", false)):
		_faction_manager.set_trade_unlocked(faction, true)
	change_faction_relation(UnitData.Faction.COLONY_PLAYER, faction, int(_active_diplomatic_quest.get("relation_reward", 0)))
	apply_faction_event(UnitData.Faction.COLONY_PLAYER, faction, &"quest_completed")
	_active_diplomatic_quest.clear()
	_update_factions_panel()
	return true


func _resource_display_name(resource_type: int) -> String:
	match resource_type:
		ResourceNodeData.ResourceType.TREE:
			return "Дерево"
		ResourceNodeData.ResourceType.STONE:
			return "Камень"
		ResourceNodeData.ResourceType.FOOD:
			return "Ягоды"
		ResourceNodeData.ResourceType.MEAT:
			return "Мясо"
		ResourceNodeData.ResourceType.BUSH:
			return "Кустарник"
		_:
			return "Ресурс"


func _can_issue_manual_gather(resource_coords: Vector2i) -> bool:
	if _grid == null or not _grid.is_in_bounds(resource_coords):
		return false
	if not can_spend_influence(MANUAL_RESOURCE_GATHER_INFLUENCE_COST):
		return false
	var cell: CellData = _grid.get_cell(resource_coords)
	if cell == null or cell.get_resource() == null:
		return false
	return _find_available_resource_gatherer(resource_coords) != null


func _manual_gather_block_reason(resource_coords: Vector2i) -> String:
	if not can_spend_influence(MANUAL_RESOURCE_GATHER_INFLUENCE_COST):
		return "Недостаточно влияния."
	var cell: CellData = _grid.get_cell(resource_coords)
	if cell == null or cell.get_resource() == null:
		return "Ресурс уже исчез."
	if _find_available_resource_gatherer(resource_coords) == null:
		return "Нет свободного поселенца с путем до ресурса."
	return ""


func _find_available_resource_gatherer(resource_coords: Vector2i) -> UnitData:
	var gather_target: Vector2i = _grid.get_gather_target(resource_coords)
	if gather_target == WorldGrid.INVALID_COORDS:
		return null

	var best_unit: UnitData = null
	var best_score: int = 999999

	for unit: UnitData in _units:
		if unit == null or not _is_player_unit(unit) or unit.is_external_task_active() or unit.is_moving() or unit.has_inventory():
			continue
		if _is_unit_already_manual_gathering(unit):
			continue
		if unit.grid_position == gather_target:
			return unit
		var path: Array[Vector2i] = _grid.find_path(unit.grid_position, gather_target)
		if path.is_empty():
			continue
		var score: int = path.size()
		if score < best_score:
			best_score = score
			best_unit = unit

	return best_unit


func _is_unit_already_manual_gathering(unit: UnitData) -> bool:
	for task: Dictionary in _manual_resource_gather_tasks:
		if task.get("unit", null) == unit:
			return true
	return false


func _start_manual_resource_gather(resource_coords: Vector2i) -> bool:
	var gatherer: UnitData = _find_available_resource_gatherer(resource_coords)
	if gatherer == null:
		return false
	if not _try_spend_influence(MANUAL_RESOURCE_GATHER_INFLUENCE_COST):
		return false

	var gather_target: Vector2i = _grid.get_gather_target(resource_coords)
	if gather_target == WorldGrid.INVALID_COORDS:
		add_influence(MANUAL_RESOURCE_GATHER_INFLUENCE_COST)
		return false

	var path: Array[Vector2i] = []
	if gatherer.grid_position != gather_target:
		path = _grid.find_path(gatherer.grid_position, gather_target)
		if path.is_empty():
			add_influence(MANUAL_RESOURCE_GATHER_INFLUENCE_COST)
			return false

	gatherer.begin_external_task()
	_manual_resource_gather_tasks.append(
		{
			"unit": gatherer,
			"resource_coords": resource_coords,
			"gather_target": gather_target,
		}
	)
	if gatherer.grid_position != gather_target:
		gatherer.move_along_path(path, terrain_layer, UNIT_VISUAL_OFFSET)
	print("Settler sent to gather resource at (%d, %d)" % [resource_coords.x, resource_coords.y])
	return true


func _update_manual_resource_gather_tasks() -> void:
	if _manual_resource_gather_tasks.is_empty():
		return

	var remaining_tasks: Array[Dictionary] = []
	for task: Dictionary in _manual_resource_gather_tasks:
		var unit: UnitData = task.get("unit", null)
		var resource_coords: Vector2i = task.get("resource_coords", NO_SELECTION)
		var gather_target: Vector2i = task.get("gather_target", WorldGrid.INVALID_COORDS)

		if unit == null or not is_instance_valid(unit):
			continue
		if resource_coords == NO_SELECTION or not _grid.is_in_bounds(resource_coords):
			if unit.is_external_task_active():
				unit.end_external_task()
			continue

		var cell: CellData = _grid.get_cell(resource_coords)
		if cell == null or cell.get_resource() == null:
			if unit.is_external_task_active():
				unit.end_external_task()
			refresh_resource_cell(resource_coords)
			continue

		if gather_target == WorldGrid.INVALID_COORDS:
			gather_target = _grid.get_gather_target(resource_coords)
			if gather_target == WorldGrid.INVALID_COORDS:
				unit.end_external_task()
				continue
			task["gather_target"] = gather_target

		if unit.is_moving():
			remaining_tasks.append(task)
			continue

		if unit.grid_position != gather_target:
			var path: Array[Vector2i] = _grid.find_path(unit.grid_position, gather_target)
			if path.is_empty():
				unit.end_external_task()
				continue
			unit.move_along_path(path, terrain_layer, UNIT_VISUAL_OFFSET)
			remaining_tasks.append(task)
			continue

		var resource_type: int = cell.get_resource().get_resource_type()
		var requested_amount: int = unit.get_gather_request_amount(resource_type, MANUAL_GATHER_AMOUNT)
		if requested_amount <= 0:
			unit.end_external_task()
			continue

		var harvest_result: Dictionary = _grid.harvest_resource(resource_coords, requested_amount)
		var taken: int = int(harvest_result.get("taken", 0))
		if taken > 0:
			unit.add_to_inventory(int(harvest_result.get("type", -1)), taken)
		unit.end_external_task()
		refresh_resource_cell(resource_coords)

	_manual_resource_gather_tasks = remaining_tasks


func _update_shrub_growth(delta: float) -> void:
	if _grid == null:
		return
	if _count_resources_of_type(ResourceNodeData.ResourceType.BUSH) >= MAX_SHRUB_COUNT:
		return

	_shrub_growth_timer += delta
	while _shrub_growth_timer >= SHRUB_RESPAWN_INTERVAL_SECONDS:
		_shrub_growth_timer -= SHRUB_RESPAWN_INTERVAL_SECONDS
		_try_spawn_shrub_growth()
		if _count_resources_of_type(ResourceNodeData.ResourceType.BUSH) >= MAX_SHRUB_COUNT:
			return


func _try_spawn_shrub_growth() -> bool:
	var target_coords: Vector2i = _find_shrub_growth_cell()
	if target_coords == NO_SELECTION:
		return false

	var spawned: bool = _grid.set_resource(target_coords, ResourceNodeData.new(ResourceNodeData.ResourceType.BUSH, 1))
	if not spawned:
		return false

	refresh_resource_cell(target_coords)
	return true


func _find_shrub_growth_cell() -> Vector2i:
	var best_coords: Vector2i = NO_SELECTION
	var best_score: float = -INF

	for _attempt in range(SHRUB_GROWTH_CANDIDATE_ATTEMPTS):
		var candidate := Vector2i(randi_range(0, WORLD_WIDTH - 1), randi_range(0, WORLD_HEIGHT - 1))
		if not _can_grow_shrub_at(candidate):
			continue
		var score: float = _score_shrub_growth_cell(candidate)
		if score > best_score:
			best_score = score
			best_coords = candidate

	if best_coords != NO_SELECTION:
		return best_coords

	for y in range(WORLD_HEIGHT):
		for x in range(WORLD_WIDTH):
			var candidate := Vector2i(x, y)
			if not _can_grow_shrub_at(candidate):
				continue
			var score: float = _score_shrub_growth_cell(candidate)
			if score > best_score:
				best_score = score
				best_coords = candidate

	return best_coords


func _can_grow_shrub_at(coords: Vector2i) -> bool:
	if _grid == null or not _grid.is_in_bounds(coords):
		return false
	if _is_reserved_base_tile(coords):
		return false
	if _get_building_type_at(coords) >= 0:
		return false
	if _get_unit_at(coords) != null or _get_sheep_at(coords) != null:
		return false
	if not _grid.can_place_resource(coords, ResourceNodeData.ResourceType.BUSH):
		return false
	if _count_neighboring_resources(coords, 1) > 1:
		return false
	return true


func _score_shrub_growth_cell(coords: Vector2i) -> float:
	var cell: CellData = _grid.get_cell(coords)
	if cell == null:
		return -INF

	var score: float = 0.0
	match cell.get_terrain():
		CellData.Terrain.FOREST:
			score += 2.6
		CellData.Terrain.GRASS:
			score += 2.1
		_:
			return -INF

	score += cell.get_moisture() * 0.9
	score += (1.0 - absf(cell.get_height() - 0.55)) * 0.35
	score += float(_count_neighboring_resource_type(coords, ResourceNodeData.ResourceType.TREE, 2)) * 0.18
	score += float(_count_neighboring_resource_type(coords, ResourceNodeData.ResourceType.BUSH, 2)) * 0.08
	score -= float(_count_neighboring_resources(coords, 1)) * 0.28
	return score


func _count_resources_of_type(resource_type: int) -> int:
	var count: int = 0
	for y in range(WORLD_HEIGHT):
		for x in range(WORLD_WIDTH):
			var cell: CellData = _grid.get_cell(Vector2i(x, y))
			if cell == null or cell.get_resource() == null:
				continue
			if cell.get_resource().get_resource_type() == resource_type:
				count += 1
	return count


func _count_neighboring_resources(coords: Vector2i, radius: int) -> int:
	var count: int = 0
	for y in range(coords.y - radius, coords.y + radius + 1):
		for x in range(coords.x - radius, coords.x + radius + 1):
			var candidate := Vector2i(x, y)
			if candidate == coords or not _grid.is_in_bounds(candidate):
				continue
			var cell: CellData = _grid.get_cell(candidate)
			if cell != null and cell.get_resource() != null:
				count += 1
	return count


func _count_neighboring_resource_type(coords: Vector2i, resource_type: int, radius: int) -> int:
	var count: int = 0
	for y in range(coords.y - radius, coords.y + radius + 1):
		for x in range(coords.x - radius, coords.x + radius + 1):
			var candidate := Vector2i(x, y)
			if candidate == coords or not _grid.is_in_bounds(candidate):
				continue
			var cell: CellData = _grid.get_cell(candidate)
			if cell == null or cell.get_resource() == null:
				continue
			if cell.get_resource().get_resource_type() == resource_type:
				count += 1
	return count


func _setup_resource_toolbar() -> void:
	var canvas := CanvasLayer.new()
	canvas.name = "UICanvas"
	add_child(canvas)

	_resource_toolbar = ResourceToolbarScene.instantiate()
	canvas.add_child(_resource_toolbar)
	_factions_panel = FactionsPanelScene.instantiate()
	canvas.add_child(_factions_panel)
	if _factions_panel.has_signal("faction_clicked"):
		_factions_panel.connect("faction_clicked", Callable(self, "_on_factions_panel_faction_clicked"))
	_missions_panel = MissionsPanelScene.instantiate()
	canvas.add_child(_missions_panel)
	_npc_card = NPCCardScene.instantiate()
	canvas.add_child(_npc_card)
	if _npc_card.has_signal("talk_requested"):
		_npc_card.connect("talk_requested", Callable(self, "_on_npc_card_talk_requested"))
	if _npc_card.has_signal("order_requested"):
		_npc_card.connect("order_requested", Callable(self, "_on_npc_card_order_requested"))

	_tooltip = TooltipScene.instantiate()
	_tooltip.mouse_filter = Control.MOUSE_FILTER_IGNORE
	canvas.add_child(_tooltip)

	_action_prompt = ActionPromptScene.instantiate()
	canvas.add_child(_action_prompt)
	if _action_prompt.has_signal("option_selected"):
		_action_prompt.connect("option_selected", Callable(self, "_on_action_prompt_option_selected"))
	if _action_prompt.has_signal("closed"):
		_action_prompt.connect("closed", Callable(self, "_on_action_prompt_closed"))

	_event_notification = EventNotificationScene.instantiate()
	canvas.add_child(_event_notification)

	_update_resource_toolbar()
	_update_factions_panel()


func _update_resource_toolbar() -> void:
	if _resource_toolbar != null and _resource_toolbar.has_method("update_resources"):
		var w: int = get_tent_storage(ResourceNodeData.ResourceType.TREE)
		var s: int = get_tent_storage(ResourceNodeData.ResourceType.STONE)
		var f: int = get_tent_storage(ResourceNodeData.ResourceType.FOOD)
		_resource_toolbar.update_resources(w, s, f, _influence_points)


func _update_factions_panel() -> void:
	if _factions_panel == null or not _factions_panel.has_method("update_factions"):
		return

	var player_name: String = get_faction_name(UnitData.Faction.COLONY_PLAYER)
	var player_role: String = _get_faction_role_label(UnitData.Faction.COLONY_PLAYER)
	var entries: Array[Dictionary] = [
		{
			"faction": UnitData.Faction.COLONY_PLAYER,
			"title": "%s (игрок)" % player_name if player_role.is_empty() else "%s, %s (игрок)" % [player_name, player_role],
			"subtitle": "Палатка: %s. Поселенцев: %d." % [_format_coords(get_tent_coords_for_faction(UnitData.Faction.COLONY_PLAYER)), _count_units_for_faction(UnitData.Faction.COLONY_PLAYER)],
			"color": get_faction_color(UnitData.Faction.COLONY_PLAYER),
		},
	]
	if is_empire_island_revealed():
		var other_name: String = get_faction_name(UnitData.Faction.COLONY_OTHER)
		var other_role: String = _get_faction_role_label(UnitData.Faction.COLONY_OTHER)
		var relation: int = get_faction_relation(UnitData.Faction.COLONY_PLAYER, UnitData.Faction.COLONY_OTHER)
		var relation_state: String = _relation_state_label(relation)
		var trade_status: String = "торговля открыта" if _can_trade_with_faction(UnitData.Faction.COLONY_OTHER) else "торговля закрыта"
		var diplomacy_summary: String = "%s, %s." % [relation_state, trade_status]
		if not _active_diplomatic_quest.is_empty():
			diplomacy_summary += " Активный договор: %s" % _diplomatic_quest_progress_text(_active_diplomatic_quest)
		elif not _pending_diplomatic_offer.is_empty():
			diplomacy_summary += " Есть новое предложение."
		entries.append({
			"faction": UnitData.Faction.COLONY_OTHER,
			"title": other_name if other_role.is_empty() else "%s, %s" % [other_name, other_role],
			"subtitle": "Отношения: %d/100. %s Палатка: %s. Поселенцев: %d." % [relation, diplomacy_summary, _format_coords(get_tent_coords_for_faction(UnitData.Faction.COLONY_OTHER)), _count_units_for_faction(UnitData.Faction.COLONY_OTHER)],
			"color": get_faction_color(UnitData.Faction.COLONY_OTHER),
		})
	_factions_panel.update_factions(entries)


func _on_factions_panel_faction_clicked(faction: int) -> void:
	if faction == UnitData.Faction.COLONY_PLAYER:
		return
	var tent_coords: Vector2i = get_tent_coords_for_faction(faction)
	if tent_coords == NO_SELECTION:
		return
	_open_diplomacy_action_prompt(faction, tent_coords)


func _update_missions_panel(force: bool = false) -> void:
	if _missions_panel == null or not _missions_panel.has_method("update_panel"):
		return
	if _world_elapsed_time < MISSIONS_PANEL_DELAY_SECONDS:
		_missions_panel.visible = false
		return
	if not _missions_panel.visible:
		_missions_panel.visible = true
	if not force and _mission_ui_refresh_timer < 0.25:
		return
	_mission_ui_refresh_timer = 0.0
	_missions_panel.update_panel(
		_build_mission_panel_entries(),
		_pending_mission_summary_text(),
		_active_mission_debuff_text(),
		_mission_summary_text()
	)


func get_influence() -> int:
	return _influence_points


func add_influence(amount: int) -> void:
	if amount <= 0:
		return
	_influence_points += amount
	_update_resource_toolbar()
	_update_tooltip()


func can_spend_influence(amount: int) -> bool:
	if amount <= 0:
		return true
	return _influence_points >= amount


func _update_influence(delta: float) -> void:
	_influence_progress += delta * _current_influence_gain_multiplier()
	var gained: int = int(floor(_influence_progress / INFLUENCE_TICK_SECONDS))
	if gained <= 0:
		_update_missions_panel()
		return
	_influence_progress -= float(gained) * INFLUENCE_TICK_SECONDS
	_influence_points += gained
	_update_resource_toolbar()
	_update_tooltip()
	_update_missions_panel(true)


func _try_spend_influence(amount: int) -> bool:
	if not can_spend_influence(amount):
		return false
	if amount <= 0:
		return true
	_influence_points -= amount
	_update_resource_toolbar()
	_update_tooltip()
	return true


func get_tent_coords() -> Vector2i:
	return get_tent_coords_for_faction(UnitData.Faction.COLONY_PLAYER)


func get_tent_coords_for_faction(faction: int) -> Vector2i:
	return _faction_manager.get_tent_coords(faction)


func get_tent_coords_for_unit(unit: UnitData) -> Vector2i:
	if unit == null:
		return NO_SELECTION
	return get_tent_coords_for_faction(unit.get_faction())


func get_all_tent_coords() -> Dictionary:
	return _faction_manager.get_all_tent_coords()


func is_empire_island_revealed() -> bool:
	return _empire_island_revealed


func get_world_elapsed_time() -> float:
	return _world_elapsed_time


func force_activate_empire_island(skip_cinematic: bool = true) -> bool:
	_world_elapsed_time = maxf(_world_elapsed_time, EMPIRE_ISLAND_REVEAL_SECONDS)
	return _activate_empire_island(skip_cinematic)


func get_campfire_coords() -> Vector2i:
	return _campfire_coords


func get_campfire_coords_for_faction(faction: int) -> Vector2i:
	if faction == UnitData.Faction.COLONY_PLAYER:
		return _campfire_coords
	return NO_SELECTION


func get_tent_storage(rtype: int) -> int:
	return get_tent_storage_for_faction(UnitData.Faction.COLONY_PLAYER, rtype)


func get_tent_storage_for_faction(faction: int, rtype: int) -> int:
	return _faction_manager.get_storage_amount(faction, rtype)


func get_tent_storage_for_unit(unit: UnitData, rtype: int) -> int:
	if unit == null:
		return 0
	return get_tent_storage_for_faction(unit.get_faction(), rtype)


func get_tent_free_space(rtype: int) -> int:
	return TENT_CAPACITY_PER_RESOURCE - get_tent_storage(rtype)


func get_tent_free_space_for_faction(faction: int, rtype: int) -> int:
	return TENT_CAPACITY_PER_RESOURCE - get_tent_storage_for_faction(faction, rtype)


func add_to_tent_storage(rtype: int, amount: int) -> int:
	return add_to_tent_storage_for_faction(UnitData.Faction.COLONY_PLAYER, rtype, amount)


func add_to_tent_storage_for_faction(faction: int, rtype: int, amount: int) -> int:
	var added: int = _faction_manager.add_to_storage(faction, rtype, amount, TENT_CAPACITY_PER_RESOURCE)
	if faction == UnitData.Faction.COLONY_PLAYER:
		_tent_storage = _faction_manager.get_storage_snapshot(faction)
	_update_resource_toolbar()
	_update_tooltip()
	_notify_resource_deposited_for_faction(faction, rtype, added)
	return added


func remove_from_tent_storage(rtype: int, amount: int) -> int:
	return remove_from_tent_storage_for_faction(UnitData.Faction.COLONY_PLAYER, rtype, amount)


func remove_from_tent_storage_for_faction(faction: int, rtype: int, amount: int) -> int:
	var removed: int = _faction_manager.remove_from_storage(faction, rtype, amount)
	if faction == UnitData.Faction.COLONY_PLAYER:
		_tent_storage = _faction_manager.get_storage_snapshot(faction)
	_update_resource_toolbar()
	_update_tooltip()
	return removed


func get_faction_name(faction: int) -> String:
	return _faction_manager.get_faction_name(faction)


func get_faction_color(faction: int) -> Color:
	return FACTION_COLORS.get(faction, Color.WHITE)


func get_faction_preset(faction: int) -> FactionPresetData:
	var preset: Variant = _faction_presets.get(faction, null)
	return preset as FactionPresetData


func _get_faction_role_label(faction: int) -> String:
	var preset: FactionPresetData = get_faction_preset(faction)
	if preset == null:
		return ""
	return preset.display_role


func get_faction_relation(faction_a: int, faction_b: int) -> int:
	return _faction_manager.get_relation(faction_a, faction_b)


func _get_tent_faction_at(coords: Vector2i) -> int:
	return _faction_manager.get_tent_faction_at(coords)


func _is_player_unit(unit: UnitData) -> bool:
	return unit != null and unit.get_faction() == UnitData.Faction.COLONY_PLAYER


func _count_units_for_faction(faction: int) -> int:
	var count: int = 0
	for unit: UnitData in _units:
		if unit != null and unit.get_faction() == faction:
			count += 1
	return count


func _format_coords(coords: Vector2i) -> String:
	if coords == NO_SELECTION:
		return "не найдено"
	return "(%d, %d)" % [coords.x, coords.y]


func _is_reserved_base_tile(coords: Vector2i) -> bool:
	return (
		_get_tent_faction_at(coords) >= 0
		or coords == _campfire_coords
		or coords == _campfire_build_target
		or coords == _campfire_proposal_target
	)


func refresh_resource_cell(coords: Vector2i) -> void:
	_remove_land_rock_at(coords)
	if _renderer != null and terrain_layer != null and resource_layer != null:
		_renderer.refresh_cell(_grid, coords, terrain_layer, resource_layer)
	_update_highlight_layer()
	_update_hover_content_overlay()
	_update_tooltip()


func _get_building_tiles() -> Dictionary:
	var building_tiles: Dictionary = _placed_buildings.duplicate()
	for tent_coords_variant: Variant in _faction_manager.get_all_tent_coords().values():
		if tent_coords_variant is Vector2i and tent_coords_variant != NO_SELECTION:
			building_tiles[tent_coords_variant] = MapRendererData.BUILDING_TENT
	if _campfire_coords != NO_SELECTION:
		building_tiles[_campfire_coords] = MapRendererData.BUILDING_CAMPFIRE
	return building_tiles


func _refresh_buildings_layer() -> void:
	if _renderer == null or buildings_layer == null:
		return
	_remove_land_rocks_for_buildings()
	_renderer.render_buildings_layer(buildings_layer, _get_building_tiles())


func _get_building_type_at(coords: Vector2i) -> int:
	if _placed_buildings.has(coords):
		return int(_placed_buildings[coords])
	if coords == _campfire_coords:
		return MapRendererData.BUILDING_CAMPFIRE
	if _get_tent_faction_at(coords) >= 0:
		return MapRendererData.BUILDING_TENT
	return -1


func _get_building_faction_at(coords: Vector2i) -> int:
	var tent_faction: int = _get_tent_faction_at(coords)
	if tent_faction >= 0:
		return tent_faction
	if coords == _campfire_coords:
		return UnitData.Faction.COLONY_PLAYER
	return int(_building_factions.get(coords, UnitData.Faction.COLONY_PLAYER))


func _initialize_factions() -> void:
	_faction_manager = FactionManagerData.new()
	_faction_manager.reset(
		[UnitData.Faction.COLONY_PLAYER, UnitData.Faction.COLONY_OTHER],
		_faction_name_rng
	)
	_load_faction_presets()
	_tent_coords = NO_SELECTION
	_tent_storage = _faction_manager.get_storage_snapshot(UnitData.Faction.COLONY_PLAYER)


func _load_faction_presets() -> void:
	_faction_presets.clear()
	var default_player_preset := FactionPresetData.new()
	default_player_preset.display_role = "Экспедиционная колония"
	var default_other_preset := FactionPresetData.new()
	default_other_preset.display_role = "Соседняя колония"
	default_other_preset.build_interval_seconds = EMPIRE_BUILD_INTERVAL_SECONDS
	default_other_preset.build_search_radius = EMPIRE_BUILD_SEARCH_RADIUS
	default_other_preset.max_buildings = EMPIRE_MAX_BUILDINGS
	default_other_preset.diplomacy_interval_seconds = EMPIRE_DIPLOMACY_INTERVAL_SECONDS
	default_other_preset.can_offer_quests = true
	default_other_preset.quest_offer_min_relation = RELATION_THRESHOLD_NEUTRAL
	default_other_preset.can_send_aid = true
	default_other_preset.aid_min_relation = RELATION_THRESHOLD_FRIENDLY
	default_other_preset.aid_player_food_threshold = EMPIRE_DIPLOMACY_AID_PLAYER_FOOD_THRESHOLD
	default_other_preset.aid_min_own_food = EMPIRE_DIPLOMACY_AID_MIN_OTHER_FOOD
	default_other_preset.aid_food_amount = EMPIRE_DIPLOMACY_AID_FOOD_AMOUNT
	default_other_preset.embargo_below_relation = RELATION_THRESHOLD_WARY

	_faction_presets[UnitData.Faction.COLONY_PLAYER] = load(PLAYER_FACTION_PRESET_PATH) if ResourceLoader.exists(PLAYER_FACTION_PRESET_PATH) else default_player_preset
	_faction_presets[UnitData.Faction.COLONY_OTHER] = load(OTHER_FACTION_PRESET_PATH) if ResourceLoader.exists(OTHER_FACTION_PRESET_PATH) else default_other_preset


func _create_empty_tent_storage() -> Dictionary:
	return {
		ResourceNodeData.ResourceType.TREE: 0,
		ResourceNodeData.ResourceType.STONE: 0,
		ResourceNodeData.ResourceType.FOOD: 0,
	}


func _spawn_initial_colonies() -> void:
	var player_tent: Vector2i = _grid.get_random_walkable_cell()
	if player_tent == WorldGrid.INVALID_COORDS:
		push_error("Failed to find a valid spawn tile for the player colony.")
		return

	_spawn_colony(UnitData.Faction.COLONY_PLAYER, player_tent, INITIAL_PLAYER_NPC_COUNT)
	add_to_tent_storage(ResourceNodeData.ResourceType.TREE, INITIAL_PLAYER_TREE_STOCKPILE)
	add_to_tent_storage(ResourceNodeData.ResourceType.STONE, INITIAL_PLAYER_STONE_STOCKPILE)
	add_to_tent_storage(ResourceNodeData.ResourceType.FOOD, INITIAL_PLAYER_FOOD_STOCKPILE)
	_plan_empire_island(player_tent)
	if _planned_empire_island_center != NO_SELECTION:
		_setup_empire_fog_overlay()

	if _units.size() > 0:
		camera_controller.snap_to_world_position(_units[0].position)


func _plan_empire_island(player_tent: Vector2i) -> void:
	_planned_empire_tent_coords = NO_SELECTION
	_planned_empire_unit_count = 0
	_planned_empire_island_center = NO_SELECTION
	_planned_empire_island_terrain.clear()
	_empire_island_cells.clear()

	var island_center: Vector2i = _find_empire_island_center(player_tent)
	if island_center == WorldGrid.INVALID_COORDS:
		push_warning("Failed to find a valid ocean region for the imperial island.")
		return

	var island_plan: Dictionary = _build_empire_island_plan(island_center)
	if island_plan.is_empty():
		push_warning("Failed to build an island plan for the imperial faction.")
		return

	_planned_empire_island_center = island_center
	_planned_empire_tent_coords = island_plan.get("tent_coords", NO_SELECTION)
	_planned_empire_island_terrain = island_plan.get("terrain", {}).duplicate()
	_planned_empire_unit_count = randi_range(INITIAL_OTHER_NPC_COUNT_RANGE.x, INITIAL_OTHER_NPC_COUNT_RANGE.y)


func _setup_empire_fog_overlay() -> void:
	if fog_overlay_layer == null or terrain_layer == null or _planned_empire_island_terrain.is_empty():
		return
	if _empire_fog_overlay != null and is_instance_valid(_empire_fog_overlay):
		return
	if _cloud_textures.is_empty():
		return

	var center_world: Vector2 = terrain_layer.map_to_local(_planned_empire_island_center)
	var rng := RandomNumberGenerator.new()
	rng.seed = hash(Vector2i(_planned_empire_island_center.x, _planned_empire_island_center.y)) + 1703

	_empire_fog_overlay = Node2D.new()
	_empire_fog_overlay.name = "EmpireFogOverlay"

	var ring_count: int = 4
	var clouds_per_ring: int = 20
	var inner_radius: float = 85.0
	var ring_width: float = 48.0

	for ring_idx in range(ring_count):
		var ring_radius: float = inner_radius + ring_width * float(ring_idx) + rng.randf_range(0.0, 12.0)
		for i in range(clouds_per_ring):
			var angle: float = (TAU * float(i) / float(clouds_per_ring)) + rng.randf_range(-0.08, 0.08)
			var r: float = ring_radius + rng.randf_range(-18.0, 18.0)
			var pos: Vector2 = center_world + Vector2(cos(angle) * r, sin(angle) * r)

			var texture: Texture2D = _cloud_textures[rng.randi_range(0, _cloud_textures.size() - 1)]
			var sprite := Sprite2D.new()
			sprite.centered = true
			sprite.texture = texture
			sprite.position = pos
			sprite.modulate = Color(1.0, 1.0, 1.0, rng.randf_range(0.82, 0.95))
			sprite.scale = Vector2.ONE * rng.randf_range(0.9, 1.15)
			sprite.flip_h = rng.randf() < 0.5
			_empire_fog_overlay.add_child(sprite)

	fog_overlay_layer.add_child(_empire_fog_overlay)


func _find_empire_island_center(player_tent: Vector2i) -> Vector2i:
	var best_coords: Vector2i = WorldGrid.INVALID_COORDS
	var best_score: float = -INF

	for y in range(WORLD_HEIGHT):
		for x in range(WORLD_WIDTH):
			var candidate := Vector2i(x, y)
			if not _is_valid_empire_island_center(candidate, player_tent):
				continue

			var score: float = float(_distance_between_cells(player_tent, candidate))
			score += float(EMPIRE_ISLAND_BORDER_BAND - _edge_distance_to_map_border(candidate)) * 0.4
			score += _score_empire_island_water_clearance(candidate) * 1.2
			if score > best_score:
				best_score = score
				best_coords = candidate

	return best_coords


func _is_valid_empire_island_center(candidate: Vector2i, player_tent: Vector2i) -> bool:
	if not _grid.is_in_bounds(candidate):
		return false
	if _edge_distance_to_map_border(candidate) > EMPIRE_ISLAND_BORDER_BAND:
		return false
	if _distance_between_cells(player_tent, candidate) < EMPIRE_ISLAND_MIN_PLAYER_DISTANCE:
		return false

	var center_cell: CellData = _grid.get_cell(candidate)
	if center_cell == null or center_cell.get_terrain() != CellData.Terrain.OCEAN:
		return false

	var water_clearance: float = _score_empire_island_water_clearance(candidate)
	return water_clearance >= 0.85


func _score_empire_island_water_clearance(center: Vector2i) -> float:
	var total: int = 0
	var water_cells: int = 0
	for y in range(center.y - EMPIRE_ISLAND_RADIUS_Y - 1, center.y + EMPIRE_ISLAND_RADIUS_Y + 2):
		for x in range(center.x - EMPIRE_ISLAND_RADIUS_X - 1, center.x + EMPIRE_ISLAND_RADIUS_X + 2):
			var coords := Vector2i(x, y)
			if not _grid.is_in_bounds(coords):
				continue
			total += 1
			var cell: CellData = _grid.get_cell(coords)
			if cell != null and (cell.get_terrain() == CellData.Terrain.OCEAN or cell.get_terrain() == CellData.Terrain.COAST):
				water_cells += 1
	return float(water_cells) / maxf(1.0, float(total))


func _build_empire_island_plan(center: Vector2i) -> Dictionary:
	var terrain_by_cell: Dictionary = {}
	var tent_candidates: Array[Vector2i] = []

	for y in range(center.y - EMPIRE_ISLAND_RADIUS_Y - 1, center.y + EMPIRE_ISLAND_RADIUS_Y + 2):
		for x in range(center.x - EMPIRE_ISLAND_RADIUS_X - 1, center.x + EMPIRE_ISLAND_RADIUS_X + 2):
			var coords := Vector2i(x, y)
			if not _grid.is_in_bounds(coords):
				continue

			var shape: float = _empire_island_shape_value(center, coords)
			if shape <= 0.0:
				continue

			var terrain: int = _pick_empire_island_terrain(coords, shape)
			terrain_by_cell[coords] = terrain
			if terrain == CellData.Terrain.GRASS or terrain == CellData.Terrain.DIRT or terrain == CellData.Terrain.FOREST:
				tent_candidates.append(coords)

	if tent_candidates.is_empty():
		return {}
	var best_tent_coords: Vector2i = tent_candidates[0]
	var best_tent_score: float = _score_empire_tent_candidate(center, best_tent_coords, terrain_by_cell)
	for candidate: Vector2i in tent_candidates:
		var candidate_score: float = _score_empire_tent_candidate(center, candidate, terrain_by_cell)
		if candidate_score > best_tent_score:
			best_tent_score = candidate_score
			best_tent_coords = candidate

	return {
		"terrain": terrain_by_cell,
		"tent_coords": best_tent_coords,
	}


func _empire_island_shape_value(center: Vector2i, coords: Vector2i) -> float:
	var nx: float = float(coords.x - center.x) / float(EMPIRE_ISLAND_RADIUS_X)
	var ny: float = float(coords.y - center.y) / float(EMPIRE_ISLAND_RADIUS_Y)
	var ellipse_distance: float = sqrt((nx * nx) + (ny * ny))
	var jitter: float = (_coord_noise_01(coords, 97) - 0.5) * 0.18
	var threshold: float = 1.0 + jitter
	if ellipse_distance > threshold:
		return 0.0
	return clampf(1.0 - (ellipse_distance / maxf(0.001, threshold)), 0.0, 1.0)


func _pick_empire_island_terrain(coords: Vector2i, shape: float) -> int:
	var noise: float = _coord_noise_01(coords, 211)
	if shape < 0.22:
		return CellData.Terrain.SAND
	if shape > 0.74 and noise > 0.72:
		return CellData.Terrain.FOREST
	if shape > 0.58 and noise < 0.18:
		return CellData.Terrain.ROCK
	if noise < 0.1:
		return CellData.Terrain.DIRT
	return CellData.Terrain.GRASS


func _score_empire_tent_candidate(center: Vector2i, coords: Vector2i, terrain_by_cell: Dictionary) -> float:
	var score: float = 10.0 - float(_distance_between_cells(center, coords))
	score += float(_count_land_neighbors(coords, terrain_by_cell)) * 1.5
	var terrain: int = int(terrain_by_cell.get(coords, CellData.Terrain.GRASS))
	if terrain == CellData.Terrain.GRASS:
		score += 2.0
	elif terrain == CellData.Terrain.DIRT:
		score += 1.0
	return score


func _coord_noise_01(coords: Vector2i, salt: int) -> float:
	var state: int = int(coords.x * 92821 + coords.y * 68917 + salt * 131)
	state = int((state ^ 0x9e3779b9) & 0x7fffffff)
	state = int((state * 1103515245 + 12345) & 0x7fffffff)
	return float(state % 10000) / 10000.0


func _count_land_neighbors(coords: Vector2i, terrain_by_cell: Dictionary) -> int:
	var count: int = 0
	for offset: Vector2i in [Vector2i(-1, 0), Vector2i(1, 0), Vector2i(0, -1), Vector2i(0, 1)]:
		var neighbor: Vector2i = coords + offset
		if terrain_by_cell.has(neighbor):
			count += 1
	return count


func _activate_empire_island(skip_cinematic: bool = false) -> bool:
	if _empire_island_revealed:
		return true
	if _planned_empire_tent_coords == NO_SELECTION or _planned_empire_island_terrain.is_empty():
		return false

	if skip_cinematic or _empire_fog_overlay == null or not is_instance_valid(_empire_fog_overlay):
		if _empire_fog_overlay != null and is_instance_valid(_empire_fog_overlay):
			_empire_fog_overlay.queue_free()
			_empire_fog_overlay = null
		return _do_empire_island_activation()

	_play_empire_reveal_sequence()
	return true


func _play_empire_reveal_sequence() -> void:
	var island_world_pos: Vector2 = terrain_layer.map_to_local(_planned_empire_island_center)
	camera_controller.pan_to_world_position(island_world_pos, EMPIRE_REVEAL_CAMERA_PAN_DURATION)

	if _event_notification != null and _event_notification.has_method("show_event"):
		_event_notification.show_event("Империя", "На горизонте появился остров — новая колония высадилась на этих землях.")

	var tween := create_tween()
	tween.set_ease(Tween.EASE_IN_OUT)
	tween.set_trans(Tween.TRANS_CUBIC)
	tween.tween_property(_empire_fog_overlay, "modulate:a", 0.0, EMPIRE_REVEAL_FOG_FADE_DURATION)
	tween.tween_callback(_on_empire_fog_faded)


func _on_empire_fog_faded() -> void:
	_do_empire_island_activation()
	if _empire_fog_overlay != null and is_instance_valid(_empire_fog_overlay):
		_empire_fog_overlay.queue_free()
		_empire_fog_overlay = null


func _do_empire_island_activation() -> bool:
	if _empire_island_revealed:
		return true
	if _planned_empire_tent_coords == NO_SELECTION or _planned_empire_island_terrain.is_empty():
		return false

	for coords_variant: Variant in _planned_empire_island_terrain.keys():
		var coords: Vector2i = coords_variant
		var cell: CellData = _grid.get_cell(coords)
		if cell == null:
			continue
		cell.clear_resource()
		cell.set_height(maxf(cell.get_height(), 0.38 + (_empire_island_shape_value(_planned_empire_island_center, coords) * 0.34)))
		cell.set_moisture(clampf(0.32 + (_coord_noise_01(coords, 503) * 0.48), 0.0, 1.0))
		cell.set_terrain(int(_planned_empire_island_terrain.get(coords, CellData.Terrain.GRASS)))

	_seed_empire_island_resources()
	_spawn_colony(UnitData.Faction.COLONY_OTHER, _planned_empire_tent_coords, _planned_empire_unit_count)
	add_to_tent_storage_for_faction(UnitData.Faction.COLONY_OTHER, ResourceNodeData.ResourceType.TREE, EMPIRE_INITIAL_TREE_STOCKPILE)
	add_to_tent_storage_for_faction(UnitData.Faction.COLONY_OTHER, ResourceNodeData.ResourceType.STONE, EMPIRE_INITIAL_STONE_STOCKPILE)
	add_to_tent_storage_for_faction(UnitData.Faction.COLONY_OTHER, ResourceNodeData.ResourceType.FOOD, EMPIRE_INITIAL_FOOD_STOCKPILE)
	_empire_island_cells = _coords_to_lookup(_grid.collect_landmass(_planned_empire_tent_coords))
	_empire_island_revealed = true
	_empire_build_timer = 0.0
	_empire_diplomacy_timer = 0.0
	_refresh_world_layers_after_empire_activation()
	return true


func _seed_empire_island_resources() -> void:
	var tree_candidates: Array[Vector2i] = []
	var stone_candidates: Array[Vector2i] = []
	var food_candidates: Array[Vector2i] = []

	for coords_variant: Variant in _planned_empire_island_terrain.keys():
		var coords: Vector2i = coords_variant
		if coords == _planned_empire_tent_coords:
			continue
		var terrain: int = int(_planned_empire_island_terrain.get(coords, CellData.Terrain.GRASS))
		if _distance_between_cells(coords, _planned_empire_tent_coords) <= 1:
			continue
		match terrain:
			CellData.Terrain.FOREST, CellData.Terrain.GRASS:
				tree_candidates.append(coords)
				if terrain == CellData.Terrain.GRASS:
					food_candidates.append(coords)
			CellData.Terrain.ROCK:
				stone_candidates.append(coords)
			CellData.Terrain.DIRT:
				food_candidates.append(coords)

	_place_seed_resources(tree_candidates, ResourceNodeData.ResourceType.TREE, 4, 18)
	_place_seed_resources(stone_candidates, ResourceNodeData.ResourceType.STONE, 2, 16)
	_place_seed_resources(food_candidates, ResourceNodeData.ResourceType.FOOD, 1, 14)


func _place_seed_resources(candidates: Array[Vector2i], resource_type: int, max_count: int, amount: int) -> void:
	var placed: int = 0
	for coords: Vector2i in candidates:
		if placed >= max_count:
			return
		if _grid.set_resource(coords, ResourceNodeData.new(resource_type, amount)):
			placed += 1


func _coords_to_lookup(coords_list: Array[Vector2i]) -> Dictionary:
	var lookup: Dictionary = {}
	for coords: Vector2i in coords_list:
		lookup[coords] = true
	return lookup


func _refresh_world_layers_after_empire_activation() -> void:
	if _renderer != null:
		_renderer.render_world(_grid, terrain_layer, resource_layer, buildings_layer, _get_building_tiles())
	_clear_water_decorations_on_land()
	_update_highlight_layer()
	_update_hover_content_overlay()
	_update_tooltip()
	_update_factions_panel()


func _clear_water_decorations_on_land() -> void:
	_clear_water_decoration_nodes(_ducks, ducks_layer)
	_clear_water_decoration_nodes(_water_rocks, water_rocks_layer)
	_clear_water_decoration_nodes(_clouds, clouds_layer)


func _clear_water_decoration_nodes(entries: Array, layer: Node) -> void:
	var kept: Array = []
	for entry_variant: Variant in entries:
		var entry: Node2D = entry_variant as Node2D
		if entry == null or not is_instance_valid(entry):
			continue
		var coords: Vector2i = entry.get_meta("grid_coords", WorldGrid.INVALID_COORDS)
		var cell: CellData = _grid.get_cell(coords)
		var is_water: bool = (
			cell != null
			and (cell.get_terrain() == CellData.Terrain.OCEAN or cell.get_terrain() == CellData.Terrain.COAST)
		)
		if is_water:
			kept.append(entry)
			continue
		if layer != null and entry.get_parent() == layer:
			layer.remove_child(entry)
		entry.queue_free()

	entries.clear()
	entries.append_array(kept)


func _spawn_colony(faction: int, tent_coords: Vector2i, unit_count: int) -> void:
	_faction_manager.set_tent_coords(faction, tent_coords)
	if faction == UnitData.Faction.COLONY_PLAYER:
		_tent_coords = tent_coords
		_tent_storage = _faction_manager.get_storage_snapshot(faction)

	var spawn_cells: Array[Vector2i] = _grid.get_walkable_neighbors(tent_coords)
	if spawn_cells.is_empty():
		spawn_cells.append(tent_coords)

	var used: Array[Vector2i] = []
	for i in range(unit_count):
		var unit_coords: Vector2i = _pick_colony_spawn_cell(tent_coords, spawn_cells, used)
		if unit_coords == WorldGrid.INVALID_COORDS:
			break
		used.append(unit_coords)
		_spawn_unit_for_faction(faction, unit_coords, i)


func _pick_colony_spawn_cell(tent_coords: Vector2i, preferred_cells: Array[Vector2i], used: Array[Vector2i]) -> Vector2i:
	for candidate: Vector2i in preferred_cells:
		if candidate not in used:
			return candidate

	for radius in range(1, 4):
		for y in range(tent_coords.y - radius, tent_coords.y + radius + 1):
			for x in range(tent_coords.x - radius, tent_coords.x + radius + 1):
				var candidate := Vector2i(x, y)
				if candidate in used:
					continue
				if not _grid.is_cell_walkable_for_unit(candidate):
					continue
				return candidate

	return WorldGrid.INVALID_COORDS


func _spawn_unit_for_faction(faction: int, unit_coords: Vector2i, colony_index: int) -> void:
	var unit: UnitData = UnitScene.instantiate() as UnitData
	if unit == null:
		return

	unit.set_grid_position(unit_coords)
	unit.position = terrain_layer.map_to_local(unit_coords) + UNIT_VISUAL_OFFSET
	unit.world_grid = _grid
	unit.terrain_layer = terrain_layer
	unit.visual_offset = UNIT_VISUAL_OFFSET
	unit.world = self
	unit.set_faction(faction)
	unit.set_settler_variant(randi() % UnitData.SETTLER_TEXTURES.size())
	unit.set_settler_data(_create_settler_data(faction, colony_index))
	add_child(unit)
	_units.append(unit)
	_print_spawn_info(unit_coords)


func _create_settler_data(faction: int, index: int) -> SettlerData:
	var data := SettlerData.new()
	var faction_label: String = "A" if faction == UnitData.Faction.COLONY_PLAYER else "B"
	data.display_name = "%s %s" % [SETTLER_NAMES[index % SETTLER_NAMES.size()], faction_label]
	data.description = SETTLER_DESCRIPTIONS[index % SETTLER_DESCRIPTIONS.size()]
	data.traits = (SETTLER_TRAIT_SETS[index % SETTLER_TRAIT_SETS.size()] as Array).duplicate()
	data.starting_equipment = _starting_equipment_for_traits(data.traits)
	return data


func _starting_equipment_for_traits(traits: Array) -> Array[StringName]:
	var equipment: Array[StringName] = []
	if "Охотник" in traits:
		equipment.append(UnitData.TOOL_SWORD)
	if "Каменотес" in traits:
		equipment.append(UnitData.TOOL_PICKAXE)
	if "Лесоруб" in traits:
		equipment.append(UnitData.TOOL_HAMMER)
	if equipment.is_empty():
		equipment.append(UnitData.TOOL_WAR_PICK)
	return equipment


func _load_duck_sprite_frames() -> SpriteFrames:
	var image := Image.load_from_file(ProjectSettings.globalize_path(DUCK_TEXTURE_PATH))
	if image == null:
		push_error("Failed to load duck texture: %s" % DUCK_TEXTURE_PATH)
		return null

	image.convert(Image.FORMAT_RGBA8)
	var frame_count: int = maxi(1, int(round(float(image.get_width()) / float(DUCK_FRAME_SIZE.x))))
	var sprite_frames := SpriteFrames.new()
	sprite_frames.set_animation_speed(&"default", DUCK_ANIMATION_FPS)
	sprite_frames.set_animation_loop(&"default", true)

	for frame_index in range(frame_count):
		var frame_image := Image.create(DUCK_FRAME_SIZE.x, DUCK_FRAME_SIZE.y, false, Image.FORMAT_RGBA8)
		frame_image.fill(Color(0.0, 0.0, 0.0, 0.0))
		frame_image.blit_rect(
			image,
			Rect2i(Vector2i(frame_index * DUCK_FRAME_SIZE.x, 0), DUCK_FRAME_SIZE),
			Vector2i.ZERO
		)
		sprite_frames.add_frame(&"default", ImageTexture.create_from_image(frame_image))

	return sprite_frames


func _load_land_rock_textures() -> Array[Texture2D]:
	var textures: Array[Texture2D] = []
	for path: String in LAND_ROCK_TEXTURE_PATHS:
		var image := Image.load_from_file(ProjectSettings.globalize_path(path))
		if image == null:
			push_error("Failed to load land rock texture: %s" % path)
			continue
		image.convert(Image.FORMAT_RGBA8)
		textures.append(ImageTexture.create_from_image(image))
	return textures


func _spawn_initial_land_rocks() -> void:
	for _index in range(INITIAL_LAND_ROCK_COUNT):
		if not _try_spawn_land_rock():
			break


func _try_spawn_land_rock() -> bool:
	if _grid == null or land_decor_layer == null or _land_rock_textures.is_empty():
		return false

	var spawn_coords: Vector2i = _find_land_rock_spawn_cell()
	if spawn_coords == WorldGrid.INVALID_COORDS:
		return false

	return _spawn_land_rock_at(spawn_coords)


func _find_land_rock_spawn_cell() -> Vector2i:
	var best_coords: Vector2i = WorldGrid.INVALID_COORDS
	var best_score: float = -INF

	for _attempt in range(LAND_ROCK_SPAWN_CANDIDATE_ATTEMPTS):
		var candidate := Vector2i(_land_rock_rng.randi_range(0, WORLD_WIDTH - 1), _land_rock_rng.randi_range(0, WORLD_HEIGHT - 1))
		if not _can_place_land_rock_at(candidate):
			continue

		var score: float = _score_land_rock_cell(candidate)
		if score > best_score:
			best_score = score
			best_coords = candidate

	if best_coords != WorldGrid.INVALID_COORDS:
		return best_coords

	for y in range(WORLD_HEIGHT):
		for x in range(WORLD_WIDTH):
			var candidate := Vector2i(x, y)
			if not _can_place_land_rock_at(candidate):
				continue
			var score: float = _score_land_rock_cell(candidate)
			if score > best_score:
				best_score = score
				best_coords = candidate

	return best_coords


func _can_place_land_rock_at(coords: Vector2i) -> bool:
	if _grid == null or not _grid.is_in_bounds(coords):
		return false
	if _get_land_rock_at(coords) != null:
		return false
	if _get_tent_faction_at(coords) >= 0:
		return false
	if _get_building_type_at(coords) >= 0:
		return false
	if _get_unit_at(coords) != null or _get_sheep_at(coords) != null:
		return false

	var cell: CellData = _grid.get_cell(coords)
	if cell == null or cell.get_resource() != null:
		return false

	var terrain_type: int = cell.get_terrain()
	if terrain_type in [CellData.Terrain.OCEAN, CellData.Terrain.COAST]:
		return false

	for land_rock: Node2D in _land_rocks:
		if land_rock == null or not is_instance_valid(land_rock):
			continue
		var rock_coords: Vector2i = land_rock.get_meta("grid_coords", WorldGrid.INVALID_COORDS)
		if _distance_between_cells(coords, rock_coords) < LAND_ROCK_MIN_SPACING:
			return false

	return true


func _score_land_rock_cell(coords: Vector2i) -> float:
	var cell: CellData = _grid.get_cell(coords)
	if cell == null:
		return -INF

	var score: float = 0.0
	match cell.get_terrain():
		CellData.Terrain.ROCK:
			score += 1.8
		CellData.Terrain.DIRT:
			score += 1.4
		CellData.Terrain.SAND:
			score += 1.1
		CellData.Terrain.GRASS:
			score += 0.8
		CellData.Terrain.FOREST:
			score += 0.5
		_:
			score += 0.1

	score += cell.get_height() * 0.35
	score += _land_rock_rng.randf_range(0.0, 0.5)
	return score


func _spawn_land_rock_at(coords: Vector2i) -> bool:
	if not _can_place_land_rock_at(coords):
		return false

	var texture: Texture2D = _land_rock_textures[_land_rock_rng.randi_range(0, _land_rock_textures.size() - 1)]
	var anchor := Node2D.new()
	_land_rock_spawn_serial += 1
	anchor.name = "LandRock_%d" % _land_rock_spawn_serial
	anchor.set_meta("grid_coords", coords)
	anchor.position = terrain_layer.map_to_local(coords) + _land_rock_local_offset()

	var sprite := Sprite2D.new()
	sprite.centered = false
	sprite.texture = texture
	sprite.position = Vector2(-32.0, -28.0)
	sprite.flip_h = _land_rock_rng.randf() < 0.5
	anchor.add_child(sprite)

	land_decor_layer.add_child(anchor)
	_land_rocks.append(anchor)
	return true


func _land_rock_local_offset() -> Vector2:
	return Vector2(
		_land_rock_rng.randf_range(-14.0, 14.0),
		_land_rock_rng.randf_range(-4.0, 8.0)
	)


func _get_land_rock_at(coords: Vector2i) -> Node2D:
	for land_rock: Node2D in _land_rocks:
		if land_rock == null or not is_instance_valid(land_rock):
			continue
		if land_rock.get_meta("grid_coords", WorldGrid.INVALID_COORDS) == coords:
			return land_rock
	return null


func _cleanup_land_rocks() -> void:
	var alive: Array[Node2D] = []
	for land_rock: Node2D in _land_rocks:
		if land_rock != null and is_instance_valid(land_rock):
			alive.append(land_rock)
	_land_rocks = alive


func _remove_land_rock_at(coords: Vector2i) -> void:
	var remaining: Array[Node2D] = []
	for land_rock: Node2D in _land_rocks:
		if land_rock == null or not is_instance_valid(land_rock):
			continue
		if land_rock.get_meta("grid_coords", WorldGrid.INVALID_COORDS) == coords:
			if land_rock.get_parent() == land_decor_layer:
				land_decor_layer.remove_child(land_rock)
			land_rock.queue_free()
			continue
		remaining.append(land_rock)
	_land_rocks = remaining


func _remove_land_rocks_for_buildings() -> void:
	for coords_variant: Variant in _get_building_tiles().keys():
		if coords_variant is Vector2i:
			_remove_land_rock_at(coords_variant)


func _setup_animated_sprite_2d_water() -> void:
	if animated_sprite_2d_water == null:
		return
	var sprite_frames := SpriteFrames.new()
	sprite_frames.set_animation_speed(&"default", WATER_FOAM_ANIMATION_FPS)
	sprite_frames.set_animation_loop(&"default", true)
	var image := Image.load_from_file(ProjectSettings.globalize_path(WATER_FOAM_TEXTURE_PATH))
	if image == null:
		push_error("Failed to load water foam texture: %s" % WATER_FOAM_TEXTURE_PATH)
		return
	image.convert(Image.FORMAT_RGBA8)
	for frame_index in range(WATER_FOAM_FRAME_COUNT):
		var frame_image := Image.create(WATER_FOAM_FRAME_SIZE.x, WATER_FOAM_FRAME_SIZE.y, false, Image.FORMAT_RGBA8)
		frame_image.fill(Color(0.0, 0.0, 0.0, 0.0))
		var source_rect := Rect2i(Vector2i(frame_index * WATER_FOAM_FRAME_SIZE.x, 0), WATER_FOAM_FRAME_SIZE)
		if source_rect.end.x <= image.get_width() and source_rect.end.y <= image.get_height():
			frame_image.blit_rect(image, source_rect, Vector2i.ZERO)
		sprite_frames.add_frame(&"default", ImageTexture.create_from_image(frame_image))
	animated_sprite_2d_water.sprite_frames = sprite_frames
	animated_sprite_2d_water.animation = &"default"
	animated_sprite_2d_water.play()
	animated_sprite_2d_water.centered = false
	animated_sprite_2d_water.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST


func _load_water_rock_sprite_frames() -> Array[SpriteFrames]:
	var variants: Array[SpriteFrames] = []
	for path: String in WATER_ROCK_TEXTURE_PATHS:
		var image := Image.load_from_file(ProjectSettings.globalize_path(path))
		if image == null:
			push_error("Failed to load water rock texture: %s" % path)
			continue

		image.convert(Image.FORMAT_RGBA8)
		var sprite_frames := SpriteFrames.new()
		sprite_frames.set_animation_speed(&"default", WATER_ROCK_ANIMATION_FPS)
		sprite_frames.set_animation_loop(&"default", true)

		for frame_index in range(WATER_ROCK_VARIANT_FRAME_COUNT):
			var frame_image := Image.create(WATER_ROCK_FRAME_SIZE.x, WATER_ROCK_FRAME_SIZE.y, false, Image.FORMAT_RGBA8)
			frame_image.fill(Color(0.0, 0.0, 0.0, 0.0))
			frame_image.blit_rect(
				image,
				Rect2i(Vector2i(frame_index * WATER_ROCK_FRAME_SIZE.x, 0), WATER_ROCK_FRAME_SIZE),
				Vector2i.ZERO
			)
			sprite_frames.add_frame(&"default", ImageTexture.create_from_image(frame_image))

		variants.append(sprite_frames)
	return variants


func _spawn_initial_water_rocks() -> void:
	for _index in range(INITIAL_WATER_ROCK_COUNT):
		if not _try_spawn_water_rock():
			break


func _update_water_rocks(delta: float) -> void:
	_cleanup_water_rocks()
	_water_rock_motion_time += delta

	for water_rock: Node2D in _water_rocks:
		if water_rock == null or not is_instance_valid(water_rock):
			continue

		var base_position: Vector2 = water_rock.get_meta("base_position", water_rock.position)
		var phase: float = float(water_rock.get_meta("motion_phase", 0.0))
		var motion_t: float = _water_rock_motion_time + phase
		water_rock.position = base_position + Vector2(sin(motion_t * 0.45) * 2.0, cos(motion_t * 0.65) * 1.8)


func _update_water_rock_spawn(delta: float) -> void:
	_cleanup_water_rocks()
	if _water_rocks.size() >= MAX_WATER_ROCK_COUNT:
		return

	_water_rock_spawn_timer += delta
	while _water_rock_spawn_timer >= WATER_ROCK_RESPAWN_INTERVAL_SECONDS:
		_water_rock_spawn_timer -= WATER_ROCK_RESPAWN_INTERVAL_SECONDS
		_try_spawn_water_rock()
		if _water_rocks.size() >= MAX_WATER_ROCK_COUNT:
			return


func _try_spawn_water_rock() -> bool:
	if _grid == null or water_rocks_layer == null or _water_rock_sprite_frames.is_empty() or _water_rocks.size() >= MAX_WATER_ROCK_COUNT:
		return false

	var spawn_coords: Vector2i = _find_water_rock_spawn_cell()
	if spawn_coords == WorldGrid.INVALID_COORDS:
		return false

	return _spawn_water_rock_at(spawn_coords)


func _find_water_rock_spawn_cell() -> Vector2i:
	var best_coords: Vector2i = WorldGrid.INVALID_COORDS
	var best_score: float = -INF

	for _attempt in range(WATER_ROCK_SPAWN_CANDIDATE_ATTEMPTS):
		var candidate := Vector2i(_water_rock_rng.randi_range(0, WORLD_WIDTH - 1), _water_rock_rng.randi_range(0, WORLD_HEIGHT - 1))
		if not _can_place_water_rock_at(candidate):
			continue

		var score: float = _score_water_rock_cell(candidate)
		if score > best_score:
			best_score = score
			best_coords = candidate

	if best_coords != WorldGrid.INVALID_COORDS:
		return best_coords

	for y in range(WORLD_HEIGHT):
		for x in range(WORLD_WIDTH):
			var candidate := Vector2i(x, y)
			if not _can_place_water_rock_at(candidate):
				continue
			var score: float = _score_water_rock_cell(candidate)
			if score > best_score:
				best_score = score
				best_coords = candidate

	return best_coords


func _can_place_water_rock_at(coords: Vector2i) -> bool:
	if _grid == null or not _grid.is_in_bounds(coords):
		return false
	if _get_water_rock_at(coords) != null:
		return false

	var cell: CellData = _grid.get_cell(coords)
	if cell == null:
		return false

	var terrain_type: int = cell.get_terrain()
	if terrain_type != CellData.Terrain.OCEAN and terrain_type != CellData.Terrain.COAST:
		return false
	if _count_neighboring_water_cells(coords, 1) < 5:
		return false

	for water_rock: Node2D in _water_rocks:
		if water_rock == null or not is_instance_valid(water_rock):
			continue
		var rock_coords: Vector2i = water_rock.get_meta("grid_coords", WorldGrid.INVALID_COORDS)
		if _distance_between_cells(coords, rock_coords) < WATER_ROCK_MIN_SPACING:
			return false

	return true


func _score_water_rock_cell(coords: Vector2i) -> float:
	var cell: CellData = _grid.get_cell(coords)
	if cell == null:
		return -INF

	var water_neighbors: int = _count_neighboring_water_cells(coords, 1)
	var score: float = float(water_neighbors) * 0.35
	if cell.get_terrain() == CellData.Terrain.OCEAN:
		score += 1.6
	else:
		score += 0.7
	score += float(mini(6, _edge_distance_to_map_border(coords))) * 0.12
	score += _water_rock_rng.randf_range(0.0, 0.35)
	return score


func _spawn_water_rock_at(coords: Vector2i) -> bool:
	if not _can_place_water_rock_at(coords):
		return false

	var variant_index: int = _water_rock_rng.randi_range(0, _water_rock_sprite_frames.size() - 1)
	var sprite_frames: SpriteFrames = _water_rock_sprite_frames[variant_index]

	var anchor := Node2D.new()
	_water_rock_spawn_serial += 1
	anchor.name = "WaterRock_%d" % _water_rock_spawn_serial
	anchor.set_meta("grid_coords", coords)

	var base_position: Vector2 = terrain_layer.map_to_local(coords) + _water_rock_local_offset()
	anchor.position = base_position
	anchor.set_meta("base_position", base_position)
	anchor.set_meta("motion_phase", _water_rock_rng.randf_range(0.0, TAU))

	var sprite := AnimatedSprite2D.new()
	sprite.centered = false
	sprite.sprite_frames = sprite_frames
	sprite.animation = &"default"
	sprite.position = Vector2(-32.0, -34.0)
	sprite.frame = _water_rock_rng.randi_range(0, maxi(0, sprite_frames.get_frame_count(&"default") - 1))
	sprite.frame_progress = _water_rock_rng.randf()
	sprite.play()

	anchor.add_child(sprite)
	water_rocks_layer.add_child(anchor)
	_water_rocks.append(anchor)
	return true


func _water_rock_local_offset() -> Vector2:
	return Vector2(
		_water_rock_rng.randf_range(-16.0, 16.0),
		_water_rock_rng.randf_range(-6.0, 8.0)
	)


func _get_water_rock_at(coords: Vector2i) -> Node2D:
	for water_rock: Node2D in _water_rocks:
		if water_rock == null or not is_instance_valid(water_rock):
			continue
		if water_rock.get_meta("grid_coords", WorldGrid.INVALID_COORDS) == coords:
			return water_rock
	return null


func _cleanup_water_rocks() -> void:
	var alive: Array[Node2D] = []
	for water_rock: Node2D in _water_rocks:
		if water_rock != null and is_instance_valid(water_rock):
			alive.append(water_rock)
	_water_rocks = alive


func _load_cloud_textures() -> Array[Texture2D]:
	var textures: Array[Texture2D] = []
	for path: String in CLOUD_TEXTURE_PATHS:
		var image := Image.load_from_file(ProjectSettings.globalize_path(path))
		if image == null:
			push_error("Failed to load cloud texture: %s" % path)
			continue
		image.convert(Image.FORMAT_RGBA8)
		textures.append(ImageTexture.create_from_image(image))
	return textures


func _spawn_initial_clouds() -> void:
	for _index in range(INITIAL_CLOUD_COUNT):
		if not _try_spawn_cloud():
			break


func _update_clouds(delta: float) -> void:
	_cleanup_clouds()
	_cloud_motion_time += delta

	for cloud: Node2D in _clouds:
		if cloud == null or not is_instance_valid(cloud):
			continue

		var base_position: Vector2 = cloud.get_meta("base_position", cloud.position)
		var phase: float = float(cloud.get_meta("motion_phase", 0.0))
		var speed: float = float(cloud.get_meta("motion_speed", 0.05))
		var motion_range: Vector2 = cloud.get_meta("motion_range", Vector2(24.0, 8.0))
		var motion_t: float = (_cloud_motion_time * speed) + phase
		cloud.position = base_position + Vector2(sin(motion_t) * motion_range.x, cos(motion_t * 0.8) * motion_range.y)


func _update_cloud_spawn(delta: float) -> void:
	_cleanup_clouds()
	if _clouds.size() >= MAX_CLOUD_COUNT:
		return

	_cloud_spawn_timer += delta
	while _cloud_spawn_timer >= CLOUD_RESPAWN_INTERVAL_SECONDS:
		_cloud_spawn_timer -= CLOUD_RESPAWN_INTERVAL_SECONDS
		_try_spawn_cloud()
		if _clouds.size() >= MAX_CLOUD_COUNT:
			return


func _try_spawn_cloud() -> bool:
	if _grid == null or clouds_layer == null or _cloud_textures.is_empty() or _clouds.size() >= MAX_CLOUD_COUNT:
		return false

	var spawn_coords: Vector2i = _find_cloud_spawn_cell()
	if spawn_coords == WorldGrid.INVALID_COORDS:
		return false

	return _spawn_cloud_at(spawn_coords)


func _find_cloud_spawn_cell() -> Vector2i:
	var best_coords: Vector2i = WorldGrid.INVALID_COORDS
	var best_score: float = -INF

	for _attempt in range(CLOUD_SPAWN_CANDIDATE_ATTEMPTS):
		var candidate := Vector2i(_cloud_rng.randi_range(0, WORLD_WIDTH - 1), _cloud_rng.randi_range(0, WORLD_HEIGHT - 1))
		if not _can_place_cloud_at(candidate):
			continue

		var score: float = _score_cloud_cell(candidate)
		if score > best_score:
			best_score = score
			best_coords = candidate

	if best_coords != WorldGrid.INVALID_COORDS:
		return best_coords

	for y in range(WORLD_HEIGHT):
		for x in range(WORLD_WIDTH):
			var candidate := Vector2i(x, y)
			if not _can_place_cloud_at(candidate):
				continue
			var score: float = _score_cloud_cell(candidate)
			if score > best_score:
				best_score = score
				best_coords = candidate

	return best_coords


func _can_place_cloud_at(coords: Vector2i) -> bool:
	if _grid == null or not _grid.is_in_bounds(coords):
		return false
	if _edge_distance_to_map_border(coords) > CLOUD_EDGE_BAND:
		return false
	if _get_cloud_at(coords) != null:
		return false

	var cell: CellData = _grid.get_cell(coords)
	if cell == null:
		return false

	var terrain_type: int = cell.get_terrain()
	if terrain_type != CellData.Terrain.OCEAN and terrain_type != CellData.Terrain.COAST:
		return false
	if _count_neighboring_water_cells(coords, 2) < CLOUD_MIN_WATER_NEIGHBORS:
		return false

	for cloud: Node2D in _clouds:
		if cloud == null or not is_instance_valid(cloud):
			continue
		var cloud_coords: Vector2i = cloud.get_meta("grid_coords", WorldGrid.INVALID_COORDS)
		if _distance_between_cells(coords, cloud_coords) < CLOUD_MIN_SPACING:
			return false

	return true


func _score_cloud_cell(coords: Vector2i) -> float:
	var cell: CellData = _grid.get_cell(coords)
	if cell == null:
		return -INF

	var edge_score: float = float(CLOUD_EDGE_BAND - mini(CLOUD_EDGE_BAND, _edge_distance_to_map_border(coords)))
	var water_neighbors: int = _count_neighboring_water_cells(coords, 2)
	var score: float = edge_score * 1.2
	if cell.get_terrain() == CellData.Terrain.OCEAN:
		score += 1.1
	else:
		score += 0.6
	score += float(water_neighbors) * 0.18
	score += cell.get_moisture() * 0.2
	score += _cloud_rng.randf_range(0.0, 0.45)
	return score


func _spawn_cloud_at(coords: Vector2i) -> bool:
	if not _can_place_cloud_at(coords):
		return false

	var texture: Texture2D = _cloud_textures[_cloud_rng.randi_range(0, _cloud_textures.size() - 1)]
	var anchor := Node2D.new()
	_cloud_spawn_serial += 1
	anchor.name = "Cloud_%d" % _cloud_spawn_serial
	anchor.set_meta("grid_coords", coords)

	var base_position: Vector2 = terrain_layer.map_to_local(coords) + _cloud_local_offset()
	anchor.position = base_position
	anchor.set_meta("base_position", base_position)
	anchor.set_meta("motion_phase", _cloud_rng.randf_range(0.0, TAU))
	anchor.set_meta("motion_speed", _cloud_rng.randf_range(0.11, 0.22))
	anchor.set_meta("motion_range", Vector2(_cloud_rng.randf_range(20.0, 42.0), _cloud_rng.randf_range(6.0, 14.0)))

	var sprite := Sprite2D.new()
	sprite.centered = true
	sprite.texture = texture
	sprite.modulate = Color(1.0, 1.0, 1.0, _cloud_rng.randf_range(0.72, 0.9))
	sprite.scale = Vector2.ONE * _cloud_rng.randf_range(0.85, 1.08)
	sprite.flip_h = _cloud_rng.randf() < 0.5
	anchor.add_child(sprite)

	clouds_layer.add_child(anchor)
	_clouds.append(anchor)
	return true


func _cloud_local_offset() -> Vector2:
	return Vector2(
		_cloud_rng.randf_range(-22.0, 22.0),
		_cloud_rng.randf_range(-108.0, -54.0)
	)


func _get_cloud_at(coords: Vector2i) -> Node2D:
	for cloud: Node2D in _clouds:
		if cloud == null or not is_instance_valid(cloud):
			continue
		if cloud.get_meta("grid_coords", WorldGrid.INVALID_COORDS) == coords:
			return cloud
	return null


func _cleanup_clouds() -> void:
	var alive: Array[Node2D] = []
	for cloud: Node2D in _clouds:
		if cloud != null and is_instance_valid(cloud):
			alive.append(cloud)
	_clouds = alive


func _spawn_initial_ducks() -> void:
	for _index in range(INITIAL_DUCK_COUNT):
		if not _try_spawn_duck():
			break


func _update_duck_spawn(delta: float) -> void:
	_cleanup_ducks()
	if _ducks.size() >= MAX_DUCK_COUNT:
		return

	_duck_spawn_timer += delta
	while _duck_spawn_timer >= DUCK_RESPAWN_INTERVAL_SECONDS:
		_duck_spawn_timer -= DUCK_RESPAWN_INTERVAL_SECONDS
		_try_spawn_duck()
		if _ducks.size() >= MAX_DUCK_COUNT:
			return


func _try_spawn_duck() -> bool:
	if _grid == null or ducks_layer == null or _duck_sprite_frames == null or _ducks.size() >= MAX_DUCK_COUNT:
		return false

	var spawn_coords: Vector2i = _find_duck_spawn_cell()
	if spawn_coords == WorldGrid.INVALID_COORDS:
		return false

	return _spawn_duck_at(spawn_coords)


func _find_duck_spawn_cell() -> Vector2i:
	var best_coords: Vector2i = WorldGrid.INVALID_COORDS
	var best_score: float = -INF

	for _attempt in range(DUCK_SPAWN_CANDIDATE_ATTEMPTS):
		var candidate := Vector2i(_duck_rng.randi_range(0, WORLD_WIDTH - 1), _duck_rng.randi_range(0, WORLD_HEIGHT - 1))
		if not _can_place_duck_at(candidate):
			continue

		var score: float = _score_duck_cell(candidate)
		if score > best_score:
			best_score = score
			best_coords = candidate

	if best_coords != WorldGrid.INVALID_COORDS:
		return best_coords

	for y in range(WORLD_HEIGHT):
		for x in range(WORLD_WIDTH):
			var candidate := Vector2i(x, y)
			if not _can_place_duck_at(candidate):
				continue
			var score: float = _score_duck_cell(candidate)
			if score > best_score:
				best_score = score
				best_coords = candidate

	return best_coords


func _can_place_duck_at(coords: Vector2i, exclude_duck: Node2D = null) -> bool:
	if _grid == null or not _grid.is_in_bounds(coords):
		return false
	var existing: Node2D = _get_duck_at(coords)
	if existing != null and existing != exclude_duck:
		return false

	var cell: CellData = _grid.get_cell(coords)
	if cell == null:
		return false

	var terrain_type: int = cell.get_terrain()
	if terrain_type != CellData.Terrain.OCEAN:
		return false

	for duck: Node2D in _ducks:
		if duck == null or not is_instance_valid(duck) or duck == exclude_duck:
			continue
		var duck_coords: Vector2i = duck.get_meta("grid_coords", WorldGrid.INVALID_COORDS)
		if _distance_between_cells(coords, duck_coords) < DUCK_MIN_SPACING:
			return false

	return true


func _score_duck_cell(coords: Vector2i) -> float:
	var cell: CellData = _grid.get_cell(coords)
	if cell == null:
		return -INF

	var score: float = 1.2
	score += float(_count_neighboring_water_cells(coords, 1)) * 0.18
	score += cell.get_moisture() * 0.3
	score += _duck_rng.randf_range(0.0, 0.4)
	return score


func _spawn_duck_at(coords: Vector2i) -> bool:
	if not _can_place_duck_at(coords):
		return false

	var anchor := Node2D.new()
	_duck_spawn_serial += 1
	anchor.name = "Duck_%d" % _duck_spawn_serial
	anchor.set_meta("grid_coords", coords)
	anchor.position = terrain_layer.map_to_local(coords) + _duck_local_offset()

	var sprite := AnimatedSprite2D.new()
	sprite.centered = false
	sprite.sprite_frames = _duck_sprite_frames
	sprite.animation = &"default"
	sprite.position = Vector2(-16.0, -20.0)
	sprite.frame = _duck_rng.randi_range(0, maxi(0, _duck_sprite_frames.get_frame_count(&"default") - 1))
	sprite.frame_progress = _duck_rng.randf()
	sprite.flip_h = _duck_rng.randf() < 0.5
	sprite.play()

	anchor.add_child(sprite)
	ducks_layer.add_child(anchor)
	_ducks.append(anchor)
	return true


func _duck_local_offset() -> Vector2:
	return Vector2(
		_duck_rng.randf_range(-10.0, 10.0),
		_duck_rng.randf_range(2.0, 8.0)
	)


func _get_duck_at(coords: Vector2i) -> Node2D:
	for duck: Node2D in _ducks:
		if duck == null or not is_instance_valid(duck):
			continue
		if duck.get_meta("grid_coords", WorldGrid.INVALID_COORDS) == coords:
			return duck
	return null


func _relocate_duck(duck: Node2D, old_coords: Vector2i) -> void:
	if duck == null or not is_instance_valid(duck) or terrain_layer == null or ducks_layer == null:
		return
	var new_coords: Vector2i = _find_duck_relocation_cell(old_coords)
	if new_coords == WorldGrid.INVALID_COORDS:
		return
	duck.set_meta("grid_coords", new_coords)
	duck.position = terrain_layer.map_to_local(new_coords) + _duck_local_offset()


func _find_duck_relocation_cell(exclude_coords: Vector2i) -> Vector2i:
	if _grid == null:
		return WorldGrid.INVALID_COORDS
	for _attempt in range(DUCK_SPAWN_CANDIDATE_ATTEMPTS):
		var candidate := Vector2i(_duck_rng.randi_range(0, WORLD_WIDTH - 1), _duck_rng.randi_range(0, WORLD_HEIGHT - 1))
		if candidate == exclude_coords:
			continue
		if not _can_place_duck_at(candidate, _get_duck_at(exclude_coords)):
			continue
		return candidate
	var moving_duck: Node2D = _get_duck_at(exclude_coords)
	for y in range(WORLD_HEIGHT):
		for x in range(WORLD_WIDTH):
			var candidate := Vector2i(x, y)
			if candidate == exclude_coords:
				continue
			if not _can_place_duck_at(candidate, moving_duck):
				continue
			return candidate
	return WorldGrid.INVALID_COORDS


func _cleanup_ducks() -> void:
	var alive: Array[Node2D] = []
	for duck: Node2D in _ducks:
		if duck != null and is_instance_valid(duck):
			alive.append(duck)
	_ducks = alive


func _spawn_initial_sheep() -> void:
	for _index in range(INITIAL_SHEEP_COUNT):
		if not _try_spawn_sheep():
			break


func _update_sheep_spawn(delta: float) -> void:
	_cleanup_sheep()
	if _sheep.size() >= MAX_SHEEP_COUNT:
		return

	_sheep_spawn_timer += delta
	while _sheep_spawn_timer >= SHEEP_RESPAWN_INTERVAL_SECONDS:
		_sheep_spawn_timer -= SHEEP_RESPAWN_INTERVAL_SECONDS
		_try_spawn_sheep()
		if _sheep.size() >= MAX_SHEEP_COUNT:
			return


func _try_spawn_sheep() -> bool:
	if _grid == null or animals_layer == null or _sheep.size() >= MAX_SHEEP_COUNT:
		return false

	var spawn_coords: Vector2i = _find_sheep_spawn_cell()
	if spawn_coords == WorldGrid.INVALID_COORDS:
		return false

	return _spawn_sheep_at(spawn_coords)


func _find_sheep_spawn_cell() -> Vector2i:
	if _grid == null:
		return WorldGrid.INVALID_COORDS

	if _sheep.size() >= 2 and _sheep_rng.randf() <= SHEEP_BREED_SPAWN_CHANCE:
		var breed_coords: Vector2i = _find_sheep_breed_cell()
		if breed_coords != WorldGrid.INVALID_COORDS:
			return breed_coords

	return _find_best_biome_sheep_spawn_cell()


func _find_sheep_breed_cell() -> Vector2i:
	var parents: Array[SheepData] = _sheep.duplicate()
	parents.shuffle()

	for sheep: SheepData in parents:
		if sheep == null or not is_instance_valid(sheep):
			continue

		var best_coords: Vector2i = WorldGrid.INVALID_COORDS
		var best_score: float = -INF
		for y in range(sheep.grid_position.y - 2, sheep.grid_position.y + 3):
			for x in range(sheep.grid_position.x - 2, sheep.grid_position.x + 3):
				var candidate := Vector2i(x, y)
				if not can_place_sheep_at(candidate):
					continue
				var score: float = _score_sheep_spawn_cell(candidate) + 0.35
				if score > best_score:
					best_score = score
					best_coords = candidate

		if best_coords != WorldGrid.INVALID_COORDS:
			return best_coords

	return WorldGrid.INVALID_COORDS


func _find_best_biome_sheep_spawn_cell() -> Vector2i:
	var best_coords: Vector2i = WorldGrid.INVALID_COORDS
	var best_score: float = -INF

	for _attempt in range(SHEEP_SPAWN_CANDIDATE_ATTEMPTS):
		var candidate: Vector2i = _grid.get_random_walkable_cell()
		if candidate == WorldGrid.INVALID_COORDS or not can_place_sheep_at(candidate):
			continue

		var score: float = _score_sheep_spawn_cell(candidate)
		if score > best_score:
			best_score = score
			best_coords = candidate

	if best_coords != WorldGrid.INVALID_COORDS:
		return best_coords

	for y in range(WORLD_HEIGHT):
		for x in range(WORLD_WIDTH):
			var candidate := Vector2i(x, y)
			if not can_place_sheep_at(candidate):
				continue
			var score: float = _score_sheep_spawn_cell(candidate)
			if score > best_score:
				best_score = score
				best_coords = candidate

	return best_coords


func _score_sheep_spawn_cell(coords: Vector2i) -> float:
	var cell: CellData = _grid.get_cell(coords)
	if cell == null:
		return -INF

	var base_score: float = 0.0
	match cell.get_terrain():
		CellData.Terrain.GRASS:
			base_score = 3.5
		CellData.Terrain.FOREST:
			base_score = 2.4
		CellData.Terrain.DIRT:
			base_score = 1.2
		_:
			base_score = -10.0

	base_score += cell.get_moisture() * 0.8
	base_score += (1.0 - absf(cell.get_height() - 0.55)) * 0.45
	base_score += float(_count_neighboring_sheep(coords, 2)) * 0.2
	if _campfire_coords != NO_SELECTION:
		base_score -= maxf(0.0, float(SHEEP_CAMPFIRE_FEAR_RADIUS - _distance_between_cells(coords, _campfire_coords))) * 1.2
	return base_score


func _count_neighboring_sheep(coords: Vector2i, radius: int) -> int:
	var count: int = 0
	for sheep: SheepData in _sheep:
		if sheep == null or not is_instance_valid(sheep):
			continue
		if _distance_between_cells(coords, sheep.grid_position) <= radius:
			count += 1
	return count


func _spawn_sheep_at(coords: Vector2i) -> bool:
	if not can_place_sheep_at(coords):
		return false

	var sheep: SheepData = SheepScene.instantiate() as SheepData
	if sheep == null:
		return false

	_sheep_spawn_serial += 1
	sheep.name = "Sheep_%d" % _sheep_spawn_serial
	sheep.configure(_grid, terrain_layer, self, coords, _sheep_rng.randi())
	animals_layer.add_child(sheep)
	_sheep.append(sheep)
	return true


func can_place_sheep_at(coords: Vector2i, ignored_sheep: SheepData = null) -> bool:
	if _grid == null or not _grid.is_in_bounds(coords):
		return false
	if _is_reserved_base_tile(coords):
		return false
	if _get_unit_at(coords) != null:
		return false
	if _get_sheep_at(coords, ignored_sheep) != null:
		return false

	var cell: CellData = _grid.get_cell(coords)
	if cell == null or cell.get_resource() != null:
		return false
	if not _grid.is_cell_walkable_for_unit(coords):
		return false
	if _campfire_coords != NO_SELECTION and _distance_between_cells(coords, _campfire_coords) <= SHEEP_CAMPFIRE_AVOID_RADIUS:
		return false
	return _is_sheep_terrain(cell.get_terrain())


func _is_sheep_terrain(terrain_type: int) -> bool:
	return terrain_type == CellData.Terrain.GRASS or terrain_type == CellData.Terrain.FOREST or terrain_type == CellData.Terrain.DIRT


func _get_sheep_at(coords: Vector2i, ignored_sheep: SheepData = null) -> SheepData:
	for sheep: SheepData in _sheep:
		if sheep == null or not is_instance_valid(sheep) or sheep == ignored_sheep:
			continue
		if sheep.grid_position == coords:
			return sheep
	return null


func _cleanup_sheep() -> void:
	var alive: Array[SheepData] = []
	for sheep: SheepData in _sheep:
		if sheep != null and is_instance_valid(sheep):
			alive.append(sheep)
	_sheep = alive


func _update_sheep_campfire_fear() -> void:
	if _campfire_coords == NO_SELECTION:
		return

	for sheep: SheepData in _sheep:
		if sheep == null or not is_instance_valid(sheep):
			continue
		if _distance_between_cells(sheep.grid_position, _campfire_coords) > SHEEP_CAMPFIRE_FEAR_RADIUS:
			continue
		if sheep.is_moving():
			continue
		var escape_coords: Vector2i = _find_best_sheep_escape_cell(sheep.grid_position, _campfire_coords, sheep)
		if escape_coords != WorldGrid.INVALID_COORDS:
			sheep.move_along_path([sheep.grid_position, escape_coords])


func _update_sheep_hunt() -> void:
	_cleanup_sheep()
	_cleanup_sheep_hunts()

	if not _is_food_needed():
		_finish_all_sheep_hunts()
		return

	for hunt: Dictionary in _active_sheep_hunts.duplicate():
		_update_single_sheep_hunt(hunt)

	_assign_available_sheep_hunts()


func _cleanup_sheep_hunts() -> void:
	var alive_hunts: Array[Dictionary] = []
	for hunt: Dictionary in _active_sheep_hunts:
		var hunter: UnitData = hunt.get("hunter", null)
		var target: SheepData = hunt.get("target", null)
		if hunter == null or not is_instance_valid(hunter):
			continue
		if target == null or not is_instance_valid(target):
			if hunter.is_external_task_active():
				hunter.end_external_task()
			continue
		alive_hunts.append({"hunter": hunter, "target": target})
	_active_sheep_hunts = alive_hunts


func _update_single_sheep_hunt(hunt: Dictionary) -> void:
	var hunter: UnitData = hunt.get("hunter", null)
	var target: SheepData = hunt.get("target", null)
	if hunter == null or target == null:
		return

	if hunter.is_moving():
		return

	var sheep_distance: int = _distance_between_cells(hunter.grid_position, target.grid_position)
	if sheep_distance <= 1:
		_attempt_sheep_capture(hunter, target)
		return

	if sheep_distance <= SHEEP_HUNT_ESCAPE_DISTANCE and not target.is_moving():
		var escape_coords: Vector2i = _find_best_sheep_escape_cell(target.grid_position, hunter.grid_position, target)
		if escape_coords != WorldGrid.INVALID_COORDS:
			target.move_along_path([target.grid_position, escape_coords])

	var chase_path: Array[Vector2i] = _grid.find_path(hunter.grid_position, target.grid_position)
	if chase_path.is_empty():
		_finish_sheep_hunt(hunter)
		return

	hunter.move_along_path(chase_path, terrain_layer, UNIT_VISUAL_OFFSET)


func _is_food_needed() -> bool:
	return get_tent_storage_for_faction(UnitData.Faction.COLONY_PLAYER, ResourceNodeData.ResourceType.FOOD) < SHEEP_FOOD_NEED_THRESHOLD


func _assign_available_sheep_hunts() -> void:
	if _sheep.is_empty():
		return

	var attempted_targets: Array[SheepData] = []
	while true:
		var hunter: UnitData = _find_available_sheep_hunter()
		if hunter == null:
			return

		var target: SheepData = _find_nearest_sheep(hunter.grid_position, true, attempted_targets)
		if target == null:
			return

		hunter.begin_external_task()
		_active_sheep_hunts.append({"hunter": hunter, "target": target})

		var chase_path: Array[Vector2i] = _grid.find_path(hunter.grid_position, target.grid_position)
		if chase_path.is_empty():
			attempted_targets.append(target)
			_finish_sheep_hunt(hunter)
			continue

		hunter.move_along_path(chase_path, terrain_layer, UNIT_VISUAL_OFFSET)


func _find_available_sheep_hunter() -> UnitData:
	var best_unit: UnitData = null
	var best_score: int = 999999

	for unit: UnitData in _units:
		if unit == null or not _is_player_unit(unit) or unit.is_external_task_active() or unit.has_inventory() or unit.is_moving():
			continue

		var sheep: SheepData = _find_nearest_sheep(unit.grid_position, true)
		if sheep == null:
			continue

		var score: int = _distance_between_cells(unit.grid_position, sheep.grid_position)
		if score < best_score:
			best_score = score
			best_unit = unit

	return best_unit


func _find_nearest_sheep(from_coords: Vector2i, require_untargeted: bool = false, excluded: Array = []) -> SheepData:
	var best_sheep: SheepData = null
	var best_score: int = 999999

	for sheep: SheepData in _sheep:
		if sheep == null or not is_instance_valid(sheep):
			continue
		if require_untargeted and _is_sheep_already_targeted(sheep):
			continue
		if sheep in excluded:
			continue

		var score: int = _distance_between_cells(from_coords, sheep.grid_position)
		if score < best_score:
			best_score = score
			best_sheep = sheep

	return best_sheep


func _is_sheep_already_targeted(sheep: SheepData) -> bool:
	for hunt: Dictionary in _active_sheep_hunts:
		var target: SheepData = hunt.get("target", null)
		if target != null and target == sheep:
			return true
	return false


func _attempt_sheep_capture(hunter: UnitData, target: SheepData) -> void:
	if hunter == null or target == null:
		return

	var success_chance: float = clampf(SHEEP_HUNT_SUCCESS_CHANCE + hunter.get_hunt_success_bonus(), 0.0, 0.95)
	if _sheep_rng.randf() <= success_chance:
		hunter.add_to_inventory(ResourceNodeData.ResourceType.FOOD, SHEEP_FOOD_YIELD)
		_remove_sheep(target)
		_finish_sheep_hunt(hunter)
		return

	var escape_coords: Vector2i = _find_best_sheep_escape_cell(target.grid_position, hunter.grid_position, target)
	if escape_coords != WorldGrid.INVALID_COORDS:
		target.move_along_path([target.grid_position, escape_coords])
	_finish_sheep_hunt(hunter)


func _remove_sheep(sheep: SheepData) -> void:
	if sheep == null:
		return

	_sheep.erase(sheep)
	if is_instance_valid(sheep):
		sheep.queue_free()


func _finish_sheep_hunt(hunter: UnitData) -> void:
	if hunter == null:
		return
	if is_instance_valid(hunter) and hunter.is_external_task_active():
		hunter.end_external_task()

	var remaining: Array[Dictionary] = []
	for hunt: Dictionary in _active_sheep_hunts:
		if hunt.get("hunter", null) == hunter:
			continue
		remaining.append(hunt)
	_active_sheep_hunts = remaining


func _finish_all_sheep_hunts() -> void:
	for hunt: Dictionary in _active_sheep_hunts:
		var hunter: UnitData = hunt.get("hunter", null)
		if hunter != null and is_instance_valid(hunter) and hunter.is_external_task_active():
			hunter.end_external_task()
	_active_sheep_hunts.clear()


func _find_best_sheep_escape_cell(from_coords: Vector2i, threat_coords: Vector2i, ignored_sheep: SheepData = null) -> Vector2i:
	var best_coords: Vector2i = WorldGrid.INVALID_COORDS
	var best_score: float = -INF

	for y in range(from_coords.y - SHEEP_ESCAPE_SEARCH_RADIUS, from_coords.y + SHEEP_ESCAPE_SEARCH_RADIUS + 1):
		for x in range(from_coords.x - SHEEP_ESCAPE_SEARCH_RADIUS, from_coords.x + SHEEP_ESCAPE_SEARCH_RADIUS + 1):
			var candidate := Vector2i(x, y)
			if not can_place_sheep_at(candidate, ignored_sheep):
				continue
			var distance_from_threat: int = _distance_between_cells(candidate, threat_coords)
			var distance_from_origin: int = _distance_between_cells(candidate, from_coords)
			var score: float = float(distance_from_threat) - (float(distance_from_origin) * 0.35) + _score_sheep_spawn_cell(candidate)
			if score > best_score:
				best_score = score
				best_coords = candidate

	return best_coords


func _distance_between_cells(a: Vector2i, b: Vector2i) -> int:
	return abs(a.x - b.x) + abs(a.y - b.y)


func _edge_distance_to_map_border(coords: Vector2i) -> int:
	var distance_left: int = coords.x
	var distance_top: int = coords.y
	var distance_right: int = (WORLD_WIDTH - 1) - coords.x
	var distance_bottom: int = (WORLD_HEIGHT - 1) - coords.y
	return mini(mini(distance_left, distance_top), mini(distance_right, distance_bottom))


func _count_neighboring_water_cells(coords: Vector2i, radius: int) -> int:
	var count: int = 0
	for y in range(coords.y - radius, coords.y + radius + 1):
		for x in range(coords.x - radius, coords.x + radius + 1):
			var candidate := Vector2i(x, y)
			if not _grid.is_in_bounds(candidate):
				continue
			var cell: CellData = _grid.get_cell(candidate)
			if cell == null:
				continue
			var terrain_type: int = cell.get_terrain()
			if terrain_type == CellData.Terrain.OCEAN or terrain_type == CellData.Terrain.COAST:
				count += 1
	return count


func _try_create_campfire() -> void:
	if _campfire_coords != NO_SELECTION:
		return
	if _campfire_build_target != NO_SELECTION:
		return
	if _campfire_proposal_target != NO_SELECTION:
		if not _is_valid_campfire_spot(_campfire_proposal_target) or get_tent_storage(ResourceNodeData.ResourceType.TREE) <= 0:
			_clear_campfire_proposal(false)
		return
	if _campfire_proposal_cooldown > 0.0:
		return
	if get_tent_storage(ResourceNodeData.ResourceType.TREE) <= 0:
		return
	if _tent_coords == NO_SELECTION or _units.is_empty():
		return

	var candidate: Vector2i = _find_campfire_spot()
	if candidate == NO_SELECTION:
		return

	_open_campfire_proposal(candidate)


func _find_campfire_builder(target_coords: Vector2i) -> UnitData:
	var best_unit: UnitData = null
	var best_score: int = 999999

	for unit: UnitData in _units:
		if unit == null or not _is_player_unit(unit) or unit.is_external_task_active():
			continue

		var score: int = abs(unit.grid_position.x - target_coords.x) + abs(unit.grid_position.y - target_coords.y)
		if score < best_score:
			best_score = score
			best_unit = unit

	return best_unit


func _update_campfire_construction() -> void:
	if _campfire_build_target == NO_SELECTION:
		return
	if _campfire_builder == null:
		_cancel_campfire_construction()
		return
	if get_tent_storage(ResourceNodeData.ResourceType.TREE) <= 0:
		_cancel_campfire_construction()
		return

	if _campfire_builder.grid_position != _campfire_build_target:
		if not _campfire_builder.is_moving():
			_cancel_campfire_construction()
		return
	if _campfire_builder.is_moving():
		return

	var consumed: int = remove_from_tent_storage(ResourceNodeData.ResourceType.TREE, 1)
	if consumed <= 0:
		_cancel_campfire_construction()
		return

	_campfire_coords = _campfire_build_target
	_campfire_burn_timer = 0.0
	_finish_campfire_construction()
	_refresh_buildings_layer()
	_update_highlight_layer()
	_update_hover_content_overlay()
	_update_tooltip()
	print("Campfire built at (%d, %d)" % [_campfire_coords.x, _campfire_coords.y])


func _finish_campfire_construction() -> void:
	if _campfire_reward_pending and not _campfire_reward_awarded:
		add_influence(CAMPFIRE_APPROVAL_INFLUENCE_REWARD)
		_campfire_reward_awarded = true
	if _campfire_builder != null:
		_campfire_builder.end_external_task()
	_campfire_builder = null
	_campfire_build_target = NO_SELECTION
	_campfire_reward_pending = false
	_campfire_reward_awarded = false


func _cancel_campfire_construction() -> void:
	if _campfire_builder != null:
		_campfire_builder.end_external_task()
	_campfire_builder = null
	_campfire_build_target = NO_SELECTION
	_campfire_reward_pending = false
	_campfire_reward_awarded = false


func _find_campfire_spot() -> Vector2i:
	var offsets: Array[Vector2i] = [
		Vector2i(1, 0),
		Vector2i(0, 1),
		Vector2i(-1, 0),
		Vector2i(0, -1),
		Vector2i(1, 1),
		Vector2i(-1, 1),
		Vector2i(1, -1),
		Vector2i(-1, -1),
	]

	for offset: Vector2i in offsets:
		var candidate: Vector2i = _tent_coords + offset
		if _is_valid_campfire_spot(candidate):
			return candidate

	return NO_SELECTION


func _is_valid_campfire_spot(candidate: Vector2i) -> bool:
	if not _grid.is_in_bounds(candidate):
		return false
	if _get_tent_faction_at(candidate) >= 0 or candidate == _campfire_coords:
		return false
	if _placed_buildings.has(candidate):
		return false
	if _get_unit_at(candidate) != null:
		return false
	if _get_sheep_at(candidate) != null:
		return false

	var cell: CellData = _grid.get_cell(candidate)
	if cell == null:
		return false
	if cell.get_resource() != null:
		return false
	if not _grid.is_cell_walkable_for_unit(candidate):
		return false
	return true


func _can_start_manual_campfire_build(target_coords: Vector2i) -> bool:
	if _campfire_coords != NO_SELECTION or _campfire_build_target != NO_SELECTION or _campfire_proposal_target != NO_SELECTION:
		return false
	if not can_spend_influence(BUILD_CARD_INFLUENCE_COST):
		return false
	if get_tent_storage(ResourceNodeData.ResourceType.TREE) < BUILD_CARD_CAMPFIRE_WOOD_COST:
		return false
	if not _is_valid_campfire_spot(target_coords):
		return false
	return _find_manual_campfire_builder(target_coords) != null


func _manual_campfire_block_reason(target_coords: Vector2i) -> String:
	if _campfire_coords != NO_SELECTION:
		return "Костер уже построен."
	if _campfire_build_target != NO_SELECTION:
		return "Костер уже строится."
	if _campfire_proposal_target != NO_SELECTION:
		return "Сейчас уже есть запрос на костер."
	if not can_spend_influence(BUILD_CARD_INFLUENCE_COST):
		return "Недостаточно влияния."
	if get_tent_storage(ResourceNodeData.ResourceType.TREE) < BUILD_CARD_CAMPFIRE_WOOD_COST:
		return "Нужно дерево в палатке."
	if not _is_valid_campfire_spot(target_coords):
		return "На этой клетке нельзя ставить костер."
	if _find_manual_campfire_builder(target_coords) == null:
		return "Нет свободного поселенца с путем до клетки."
	return ""


func _find_manual_campfire_builder(target_coords: Vector2i) -> UnitData:
	var builder: UnitData = _find_campfire_builder(target_coords)
	if builder == null:
		return null
	if builder.grid_position == target_coords:
		return builder
	var path: Array[Vector2i] = _grid.find_path(builder.grid_position, target_coords)
	if path.is_empty():
		return null
	return builder


func _start_manual_campfire_build(target_coords: Vector2i) -> bool:
	if not _can_start_manual_campfire_build(target_coords):
		return false

	var builder: UnitData = _find_manual_campfire_builder(target_coords)
	if builder == null:
		return false

	var path: Array[Vector2i] = []
	if builder.grid_position != target_coords:
		path = _grid.find_path(builder.grid_position, target_coords)
		if path.is_empty():
			return false

	if not _try_spend_influence(BUILD_CARD_INFLUENCE_COST):
		return false

	_clear_campfire_proposal(false)
	_campfire_builder = builder
	_campfire_build_target = target_coords
	_campfire_reward_pending = false
	_campfire_reward_awarded = false
	_campfire_builder.begin_external_task()
	if builder.grid_position != target_coords:
		_campfire_builder.move_along_path(path, terrain_layer, UNIT_VISUAL_OFFSET)
	print("Settler going to manually build campfire at (%d, %d)" % [target_coords.x, target_coords.y])
	return true


func _can_place_fishing_boat(target_coords: Vector2i) -> bool:
	if not can_spend_influence(BUILD_CARD_INFLUENCE_COST):
		return false
	if get_tent_storage(ResourceNodeData.ResourceType.TREE) < BUILD_CARD_FISHING_BOAT_WOOD_COST:
		return false
	if get_tent_storage(ResourceNodeData.ResourceType.STONE) < BUILD_CARD_FISHING_BOAT_STONE_COST:
		return false
	return _is_valid_fishing_boat_spot(target_coords)


func _fishing_boat_block_reason(target_coords: Vector2i) -> String:
	if not can_spend_influence(BUILD_CARD_INFLUENCE_COST):
		return "Недостаточно влияния."
	if get_tent_storage(ResourceNodeData.ResourceType.TREE) < BUILD_CARD_FISHING_BOAT_WOOD_COST:
		return "Нужно больше дерева."
	if get_tent_storage(ResourceNodeData.ResourceType.STONE) < BUILD_CARD_FISHING_BOAT_STONE_COST:
		return "Нужно больше камня."
	if not _is_valid_fishing_boat_spot(target_coords):
		return "Лодка ставится только на воду у берега."
	return ""


func _is_valid_fishing_boat_spot(candidate: Vector2i) -> bool:
	if _grid == null or not _grid.is_in_bounds(candidate):
		return false
	if _get_tent_faction_at(candidate) >= 0 or candidate == _campfire_coords:
		return false
	if _placed_buildings.has(candidate):
		return false
	if _get_unit_at(candidate) != null or _get_sheep_at(candidate) != null:
		return false

	var cell: CellData = _grid.get_cell(candidate)
	if cell == null or cell.get_resource() != null:
		return false
	if cell.get_terrain() != CellData.Terrain.OCEAN and cell.get_terrain() != CellData.Terrain.COAST:
		return false

	for offset: Vector2i in [Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP, Vector2i.DOWN]:
		var neighbor: Vector2i = candidate + offset
		if not _grid.is_in_bounds(neighbor):
			continue
		if _grid.is_cell_walkable_for_unit(neighbor):
			return true
	return false


func _place_fishing_boat(target_coords: Vector2i) -> bool:
	if not _can_place_fishing_boat(target_coords):
		return false
	if not _try_spend_influence(BUILD_CARD_INFLUENCE_COST):
		return false

	var spent_wood: int = remove_from_tent_storage(ResourceNodeData.ResourceType.TREE, BUILD_CARD_FISHING_BOAT_WOOD_COST)
	var spent_stone: int = remove_from_tent_storage(ResourceNodeData.ResourceType.STONE, BUILD_CARD_FISHING_BOAT_STONE_COST)
	if spent_wood < BUILD_CARD_FISHING_BOAT_WOOD_COST or spent_stone < BUILD_CARD_FISHING_BOAT_STONE_COST:
		add_to_tent_storage(ResourceNodeData.ResourceType.TREE, spent_wood)
		add_to_tent_storage(ResourceNodeData.ResourceType.STONE, spent_stone)
		add_influence(BUILD_CARD_INFLUENCE_COST)
		return false

	_placed_buildings[target_coords] = MapRendererData.BUILDING_FISHING_BOAT
	_building_factions[target_coords] = UnitData.Faction.COLONY_PLAYER
	_refresh_buildings_layer()
	_update_highlight_layer()
	_update_hover_content_overlay()
	_update_tooltip()
	print("Fishing boat placed at (%d, %d)" % [target_coords.x, target_coords.y])
	return true


func _update_build_proposal_cooldown(delta: float) -> void:
	if _campfire_proposal_cooldown <= 0.0:
		return
	_campfire_proposal_cooldown = maxf(0.0, _campfire_proposal_cooldown - delta)


func _open_campfire_proposal(target_coords: Vector2i) -> void:
	_campfire_proposal_target = target_coords
	_close_action_prompt()
	if _build_request_dialogue_resource == null:
		_build_request_dialogue_resource = _load_dialogue_resource_from_text(BUILD_REQUEST_DIALOGUE_PATH)
	if _build_request_dialogue_resource == null:
		return
	_show_dialogue(
		_build_request_dialogue_resource,
		"campfire_offer",
		[{ "world": self }],
		&"campfire_proposal"
	)


func _clear_campfire_proposal(start_cooldown: bool, close_dialogue: bool = true) -> void:
	_campfire_proposal_target = NO_SELECTION
	if start_cooldown:
		_campfire_proposal_cooldown = BUILD_PROPOSAL_COOLDOWN_SECONDS
	if close_dialogue:
		_close_active_dialogue(&"campfire_proposal")


func approve_campfire_request() -> void:
	if _campfire_proposal_target == NO_SELECTION:
		return
	if get_tent_storage(ResourceNodeData.ResourceType.TREE) <= 0:
		_clear_campfire_proposal(false, false)
		return
	if not _is_valid_campfire_spot(_campfire_proposal_target):
		_clear_campfire_proposal(false, false)
		return

	var builder: UnitData = _find_campfire_builder(_campfire_proposal_target)
	if builder == null:
		_clear_campfire_proposal(false, false)
		return

	_campfire_builder = builder
	_campfire_build_target = _campfire_proposal_target
	_campfire_reward_pending = true
	if not _campfire_reward_awarded:
		add_influence(CAMPFIRE_APPROVAL_INFLUENCE_REWARD)
		_campfire_reward_awarded = true
	_campfire_builder.begin_external_task()
	_clear_campfire_proposal(false, false)

	if _campfire_builder.grid_position != _campfire_build_target:
		var path: Array[Vector2i] = _grid.find_path(_campfire_builder.grid_position, _campfire_build_target)
		if path.is_empty():
			_cancel_campfire_construction()
			return
		_campfire_builder.move_along_path(path, terrain_layer, UNIT_VISUAL_OFFSET)

	print("Settler going to build campfire at (%d, %d)" % [_campfire_build_target.x, _campfire_build_target.y])


func deny_campfire_request() -> void:
	if not _try_spend_influence(CAMPFIRE_DENIAL_INFLUENCE_COST):
		return
	_clear_campfire_proposal(true, false)


func _update_campfire_fuel(delta: float) -> void:
	if _campfire_coords == NO_SELECTION:
		return

	_campfire_burn_timer += delta
	while _campfire_burn_timer >= CAMPFIRE_WOOD_BURN_INTERVAL_SECONDS:
		_campfire_burn_timer -= CAMPFIRE_WOOD_BURN_INTERVAL_SECONDS
		var consumed: int = remove_from_tent_storage(ResourceNodeData.ResourceType.TREE, 1)
		if consumed <= 0:
			_remove_campfire()
			return


func _remove_campfire() -> void:
	if _campfire_coords == NO_SELECTION:
		return

	print("Campfire extinguished")
	_campfire_coords = NO_SELECTION
	_campfire_burn_timer = 0.0
	_finish_campfire_construction()
	_refresh_buildings_layer()
	_update_highlight_layer()
	_update_hover_content_overlay()
	_update_tooltip()


func _print_spawn_info(coords: Vector2i) -> void:
	var cell: CellData = _grid.get_cell(coords)
	if cell == null:
		return

	var resource: ResourceNodeData = cell.get_resource()
	print("Spawned NPC at: (%d, %d)" % [coords.x, coords.y])
	print("Terrain: %s" % CellData.terrain_name(cell.get_terrain()))
	print("Height: %.2f" % cell.get_height())
	print("Moisture: %.2f" % cell.get_moisture())
	print("Resource: %s" % ("NONE" if resource == null else ResourceNodeData.type_name(resource.get_resource_type())))
	print("Walkable: %s" % _bool_text(cell.is_walkable()))
	print("")


func _update_hovered_tile() -> void:
	if _grid == null:
		return
	var tile_coords: Vector2i = _get_tile_coords_at_mouse()

	if _grid.is_in_bounds(tile_coords):
		_hovered_tile = tile_coords
	else:
		_hovered_tile = NO_HOVER

	_update_highlight_layer()
	_update_hover_content_overlay()
	_update_tooltip()


func _get_tooltip_text() -> String:
	if _hovered_tile == NO_HOVER or _grid == null:
		return ""

	var building_type: int = _get_building_type_at(_hovered_tile)
	if building_type == MapRendererData.BUILDING_TENT:
		var tent_faction: int = _get_tent_faction_at(_hovered_tile)
		var w: int = get_tent_storage_for_faction(tent_faction, ResourceNodeData.ResourceType.TREE)
		var s: int = get_tent_storage_for_faction(tent_faction, ResourceNodeData.ResourceType.STONE)
		var f: int = get_tent_storage_for_faction(tent_faction, ResourceNodeData.ResourceType.FOOD)
		if tent_faction == UnitData.Faction.COLONY_PLAYER:
			return "%s: дерево %d/%d, камень %d/%d, еда %d/%d, влияние %d" % [get_faction_name(tent_faction), w, TENT_CAPACITY_PER_RESOURCE, s, TENT_CAPACITY_PER_RESOURCE, f, TENT_CAPACITY_PER_RESOURCE, _influence_points]
		var relation: int = get_faction_relation(UnitData.Faction.COLONY_PLAYER, tent_faction)
		return "%s: дерево %d/%d, камень %d/%d, еда %d/%d. Отношения: %d (%s)." % [get_faction_name(tent_faction), w, TENT_CAPACITY_PER_RESOURCE, s, TENT_CAPACITY_PER_RESOURCE, f, TENT_CAPACITY_PER_RESOURCE, relation, _relation_state_label(relation)]
	if building_type == MapRendererData.BUILDING_CAMPFIRE:
		var seconds_left: float = maxf(0.0, CAMPFIRE_WOOD_BURN_INTERVAL_SECONDS - _campfire_burn_timer)
		var burn_left: int = int(ceil(seconds_left / 60.0))
		var wood_left: int = _tent_storage.get(ResourceNodeData.ResourceType.TREE, 0)
		return "Костер: дерево %d, до расхода ~%d мин" % [wood_left, maxi(0, burn_left)]
	if building_type == MapRendererData.BUILDING_FISHING_BOAT:
		return "Рыбацкая лодка"
	if building_type in [
		MapRendererData.BUILDING_IMPERIAL_HOUSE_1,
		MapRendererData.BUILDING_IMPERIAL_HOUSE_2,
		MapRendererData.BUILDING_IMPERIAL_HOUSE_3,
		MapRendererData.BUILDING_IMPERIAL_ARCHERY,
		MapRendererData.BUILDING_IMPERIAL_BARRACKS,
		MapRendererData.BUILDING_IMPERIAL_TOWER,
	]:
		var owner_faction: int = _get_building_faction_at(_hovered_tile)
		return "%s: %s" % [get_faction_name(owner_faction), _building_display_name(building_type)]

	var unit_at: UnitData = _get_unit_at(_hovered_tile)
	if unit_at != null:
		var health_str: String = "%d/%d HP" % [unit_at.get_health(), UnitData.MAX_HEALTH]
		var traits_text: String = ", ".join(unit_at.get_traits_list())
		if traits_text.is_empty():
			traits_text = "без черт"
		var faction_name: String = get_faction_name(unit_at.get_faction())
		if unit_at.has_inventory():
			var command_hint: String = ". Приказ: %d влияния" % MANUAL_NPC_COMMAND_INFLUENCE_COST if _is_player_unit(unit_at) else ""
			return "%s, %s [%s] - %s. Инвентарь: %s%s" % [unit_at.get_display_name(), faction_name, traits_text, health_str, unit_at.get_inventory_summary(), command_hint]
		var order_text: String = ". Приказ: %d влияния" % MANUAL_NPC_COMMAND_INFLUENCE_COST if _is_player_unit(unit_at) else ""
		return "%s, %s [%s] - %s%s" % [unit_at.get_display_name(), faction_name, traits_text, health_str, order_text]

	var sheep_at: SheepData = _get_sheep_at(_hovered_tile)
	if sheep_at != null:
		return "Овца"

	var cell: CellData = _grid.get_cell(_hovered_tile)
	if cell != null:
		var resource: ResourceNodeData = cell.get_resource()
		if resource != null:
			match resource.get_resource_type():
				ResourceNodeData.ResourceType.TREE:
					return "Дерево: %d" % resource.get_amount()
				ResourceNodeData.ResourceType.STONE:
					return "Камень: %d" % resource.get_amount()
				ResourceNodeData.ResourceType.FOOD:
					return "Ягоды: %d" % resource.get_amount()
				ResourceNodeData.ResourceType.MEAT:
					return "Мясо: %d" % resource.get_amount()
				ResourceNodeData.ResourceType.BUSH:
					return "Кустарник: %d дерево" % resource.get_amount()
				_:
					return "Ресурс: %d" % resource.get_amount()

	return ""


func _update_tooltip() -> void:
	if _tooltip == null or not _tooltip.has_method("show_tooltip"):
		return

	var text: String = _get_tooltip_text()
	if text.is_empty():
		_tooltip.hide_tooltip()
	else:
		_tooltip.show_tooltip(text)


func _update_highlight_layer() -> void:
	_renderer.update_highlight_layer(
		_hovered_tile,
		_selected_tile,
		_selected_tile_has_content(),
		highlight_layer
	)
	_update_unit_hover_state()


func _get_tile_coords_at_mouse() -> Vector2i:
	var local_mouse_position: Vector2 = terrain_layer.to_local(get_global_mouse_position())
	var raw_coords: Vector2i = terrain_layer.local_to_map(local_mouse_position)
	var building_coords: Vector2i = _get_building_tile_at_mouse(local_mouse_position)
	if building_coords != NO_SELECTION:
		return building_coords

	var resource_coords: Vector2i = _get_resource_tile_at_mouse(local_mouse_position, raw_coords)
	if resource_coords != NO_SELECTION:
		return resource_coords

	return raw_coords


func _selected_tile_has_content() -> bool:
	if _selected_tile == NO_SELECTION:
		return false

	var cell: CellData = _grid.get_cell(_selected_tile)
	if cell != null and cell.get_resource() != null:
		return true

	return (
		_get_unit_at(_selected_tile) != null
		or _get_building_type_at(_selected_tile) >= 0
		or _get_sheep_at(_selected_tile) != null
	)


func _setup_content_hit_images() -> void:
	_texture_hit_image_cache.clear()
	_building_hit_images.clear()
	var tent_texture: Texture2D = _renderer.get_building_overlay_texture(MapRendererData.BUILDING_TENT)
	_tent_hit_image = _get_hit_image_for_texture(tent_texture)
	_campfire_hit_image = _get_hit_image_for_texture(_renderer.get_building_overlay_texture(MapRendererData.BUILDING_CAMPFIRE))
	_fishing_boat_hit_image = _get_hit_image_for_texture(_renderer.get_building_overlay_texture(MapRendererData.BUILDING_FISHING_BOAT))
	for building_type: int in [
		MapRendererData.BUILDING_IMPERIAL_HOUSE_1,
		MapRendererData.BUILDING_IMPERIAL_HOUSE_2,
		MapRendererData.BUILDING_IMPERIAL_HOUSE_3,
		MapRendererData.BUILDING_IMPERIAL_ARCHERY,
		MapRendererData.BUILDING_IMPERIAL_BARRACKS,
		MapRendererData.BUILDING_IMPERIAL_TOWER,
	]:
		_building_hit_images[building_type] = _get_hit_image_for_texture(_renderer.get_building_overlay_texture(building_type))
	_tree_hit_image = _get_hit_image_for_texture(
		_renderer.get_resource_visual(
			ResourceNodeData.new(ResourceNodeData.ResourceType.TREE, 20),
			Vector2i.ZERO
		).get("texture", null)
	)
	_stone_hit_image = _get_hit_image_for_texture(
		_renderer.get_resource_visual(
			ResourceNodeData.new(ResourceNodeData.ResourceType.STONE, 1),
			Vector2i.ZERO
		).get("texture", null)
	)
	_food_hit_image = _get_hit_image_for_texture(
		_renderer.get_resource_visual(
			ResourceNodeData.new(ResourceNodeData.ResourceType.FOOD, 1),
			Vector2i.ZERO
		).get("texture", null)
	)
	_bush_hit_image = _get_hit_image_for_texture(
		_renderer.get_resource_visual(
			ResourceNodeData.new(ResourceNodeData.ResourceType.BUSH, 1),
			Vector2i.ZERO
		).get("texture", null)
	)


func _texture_to_hit_image(texture: Texture2D) -> Image:
	if texture == null:
		return null

	var image: Image = texture.get_image()
	image.convert(Image.FORMAT_RGBA8)
	return image


func _get_hit_image_for_texture(texture: Texture2D) -> Image:
	if texture == null:
		return null

	var cache_key: int = texture.get_instance_id()
	if _texture_hit_image_cache.has(cache_key):
		return _texture_hit_image_cache[cache_key] as Image

	var image: Image = _texture_to_hit_image(texture)
	_texture_hit_image_cache[cache_key] = image
	return image


func _get_building_tile_at_mouse(local_mouse_position: Vector2) -> Vector2i:
	var best_coords: Vector2i = NO_SELECTION
	var best_sort_key: float = -INF

	for candidate_variant: Variant in _get_building_tiles().keys():
		if not (candidate_variant is Vector2i):
			continue
		var candidate: Vector2i = candidate_variant
		if candidate == NO_SELECTION:
			continue

		var building_type: int = _get_building_type_at(candidate)
		var hit_image: Image = _get_building_hit_image(building_type)
		if hit_image == null:
			continue

		var texture_origin: Vector2 = _renderer.get_building_overlay_origin(building_type)
		var top_left: Vector2 = terrain_layer.map_to_local(candidate) + texture_origin
		var pixel_x: int = int(floor(local_mouse_position.x - top_left.x))
		var pixel_y: int = int(floor(local_mouse_position.y - top_left.y))

		if pixel_x < 0 or pixel_y < 0 or pixel_x >= hit_image.get_width() or pixel_y >= hit_image.get_height():
			continue
		if hit_image.get_pixel(pixel_x, pixel_y).a <= 0.05:
			continue

		var sort_key: float = terrain_layer.map_to_local(candidate).y
		if sort_key > best_sort_key:
			best_sort_key = sort_key
			best_coords = candidate

	return best_coords


func _get_building_hit_image(building_type: int) -> Image:
	match building_type:
		MapRendererData.BUILDING_TENT:
			return _tent_hit_image
		MapRendererData.BUILDING_CAMPFIRE:
			return _campfire_hit_image
		MapRendererData.BUILDING_FISHING_BOAT:
			return _fishing_boat_hit_image
		_:
			return _building_hit_images.get(building_type, null)


func _get_resource_tile_at_mouse(local_mouse_position: Vector2, raw_coords: Vector2i) -> Vector2i:
	if _grid == null:
		return NO_SELECTION
	var best_coords: Vector2i = NO_SELECTION
	var best_sort_key: float = -INF
	var candidate_bounds: Rect2i = _get_resource_candidate_bounds(local_mouse_position, raw_coords)

	for y in range(candidate_bounds.position.y, candidate_bounds.end.y):
		for x in range(candidate_bounds.position.x, candidate_bounds.end.x):
			var candidate := Vector2i(x, y)
			if not _grid.is_in_bounds(candidate):
				continue

			var cell: CellData = _grid.get_cell(candidate)
			if cell == null or cell.get_resource() == null:
				continue

			var resource_visual: Dictionary = _renderer.get_resource_visual(cell.get_resource(), candidate)
			var hit_image: Image = _get_hit_image_for_texture(resource_visual.get("texture", null))
			if hit_image == null:
				continue
	
			var texture_origin: Vector2 = resource_visual.get("origin", Vector2.ZERO)
			var top_left: Vector2 = terrain_layer.map_to_local(candidate) + texture_origin
			var pixel_x: int = int(floor(local_mouse_position.x - top_left.x))
			var pixel_y: int = int(floor(local_mouse_position.y - top_left.y))
			if pixel_x < 0 or pixel_y < 0 or pixel_x >= hit_image.get_width() or pixel_y >= hit_image.get_height():
				continue
			if hit_image.get_pixel(pixel_x, pixel_y).a <= 0.05:
				continue

			var sort_key: float = terrain_layer.map_to_local(candidate).y
			if sort_key > best_sort_key:
				best_sort_key = sort_key
				best_coords = candidate

	return best_coords


func _get_resource_candidate_bounds(local_mouse_position: Vector2, fallback_coords: Vector2i) -> Rect2i:
	var samples: Array[Dictionary] = _get_resource_hit_samples()
	if samples.is_empty():
		return Rect2i(fallback_coords - Vector2i(4, 4), Vector2i(9, 9))

	var min_x: int = fallback_coords.x
	var max_x: int = fallback_coords.x
	var min_y: int = fallback_coords.y
	var max_y: int = fallback_coords.y

	for sample: Dictionary in samples:
		var origin: Vector2 = sample.get("origin", Vector2.ZERO)
		var size: Vector2i = sample.get("size", Vector2i.ZERO)
		var anchor_min: Vector2 = local_mouse_position - (origin + Vector2(size))
		var anchor_max: Vector2 = local_mouse_position - origin
		var corners: Array[Vector2] = [
			anchor_min,
			Vector2(anchor_max.x, anchor_min.y),
			Vector2(anchor_min.x, anchor_max.y),
			anchor_max,
		]

		for corner: Vector2 in corners:
			var map_coords: Vector2i = terrain_layer.local_to_map(corner)
			min_x = mini(min_x, map_coords.x)
			max_x = maxi(max_x, map_coords.x)
			min_y = mini(min_y, map_coords.y)
			max_y = maxi(max_y, map_coords.y)

	return Rect2i(Vector2i(min_x - 1, min_y - 1), Vector2i((max_x - min_x) + 3, (max_y - min_y) + 3))


func _get_resource_hit_samples() -> Array[Dictionary]:
	return [
		{
			"origin": _renderer.get_resource_overlay_origin(ResourceNodeData.ResourceType.TREE),
			"size": _image_size(_tree_hit_image),
		},
		{
			"origin": _renderer.get_resource_overlay_origin(ResourceNodeData.ResourceType.STONE),
			"size": _image_size(_stone_hit_image),
		},
		{
			"origin": _renderer.get_resource_overlay_origin(ResourceNodeData.ResourceType.FOOD),
			"size": _image_size(_food_hit_image),
		},
		{
			"origin": _renderer.get_resource_overlay_origin(ResourceNodeData.ResourceType.BUSH),
			"size": _image_size(_bush_hit_image),
		},
	]


func _image_size(image: Image) -> Vector2i:
	if image == null:
		return Vector2i.ZERO
	return Vector2i(image.get_width(), image.get_height())


func _get_resource_hit_image(resource_type: int) -> Image:
	match resource_type:
		ResourceNodeData.ResourceType.TREE:
			return _tree_hit_image
		ResourceNodeData.ResourceType.STONE:
			return _stone_hit_image
		ResourceNodeData.ResourceType.FOOD:
			return _food_hit_image
		ResourceNodeData.ResourceType.BUSH:
			return _bush_hit_image
		_:
			return null


func _setup_hover_content_overlay() -> void:
	_hover_content_overlay = Sprite2D.new()
	_hover_content_overlay.name = "HoverContentOverlay"
	_hover_content_overlay.centered = false
	_hover_content_overlay.z_index = 11
	_hover_content_overlay.modulate = Color(1.0, 1.0, 1.0, 0.32)
	_hover_content_overlay.visible = false
	add_child(_hover_content_overlay)


func _setup_object_anchor_debug_overlay() -> void:
	_debug_anchor_overlay = ObjectAnchorDebugOverlayScript.new()
	_debug_anchor_overlay.name = "ObjectAnchorDebugOverlay"
	_debug_anchor_overlay.set("world", self)
	_debug_anchor_overlay.set("terrain_layer", terrain_layer)
	_debug_anchor_overlay.set("renderer", _renderer)
	add_child(_debug_anchor_overlay)


func _toggle_object_anchor_debug_overlay() -> void:
	if _debug_anchor_overlay == null:
		return

	var enabled: bool = bool(_debug_anchor_overlay.get("enabled"))
	_debug_anchor_overlay.set("enabled", not enabled)
	print("Object anchor debug overlay: %s" % ("on" if not enabled else "off"))


func _update_hover_content_overlay() -> void:
	if _hover_content_overlay == null:
		return

	if _hovered_tile == NO_HOVER:
		_hover_content_overlay.visible = false
		_update_unit_hover_state()
		return

	var cell: CellData = _grid.get_cell(_hovered_tile)
	var building_type: int = _get_building_type_at(_hovered_tile)
	var has_building: bool = building_type >= 0
	var texture: Texture2D = null
	var texture_origin: Vector2 = Vector2.ZERO
	if has_building:
		texture = _renderer.get_building_overlay_texture(building_type)
		texture_origin = _renderer.get_building_overlay_origin(building_type)
	elif cell != null and cell.get_resource() != null:
		var resource_visual: Dictionary = _renderer.get_resource_visual(cell.get_resource(), _hovered_tile)
		texture = resource_visual.get("texture", null)
		texture_origin = resource_visual.get("origin", Vector2.ZERO)
	if texture == null:
		_hover_content_overlay.visible = false
		_update_unit_hover_state()
		return
	
	_hover_content_overlay.texture = texture
	_hover_content_overlay.position = terrain_layer.map_to_local(_hovered_tile) + texture_origin
	_hover_content_overlay.visible = true
	_update_unit_hover_state()


func _update_unit_hover_state() -> void:
	for u: UnitData in _units:
		u.set_hovered(_hovered_tile != NO_HOVER and u.grid_position == _hovered_tile)
