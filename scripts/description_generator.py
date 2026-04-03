"""
Building description generator using Tracery for natural language generation.
Generates programmatic descriptions for buildings when LLM is too expensive.

This module provides description generation functions that can be imported
and used by other modules (e.g., Faction AI Service).

Can use OR-Tools solver for optimized narrative element selection via:
    from description_solver import DescriptionSolver
"""

from enum import Enum
from typing import Dict, Optional

try:
    import tracery
except ImportError:
    tracery = None

try:
    import pymorphy3
    HAS_PYMORPHY = True
except ImportError:
    HAS_PYMORPHY = False

try:
    from description_solver import DescriptionSolver
    HAS_SOLVER = True
except ImportError:
    HAS_SOLVER = False


class BuildingKind(Enum):
    """Building types in the game."""
    Castle = "castle"
    House = "house"
    Tent = "tent"
    Bed = "bed"
    Campfire = "campfire"
    Garden = "garden"
    Archery = "archery"
    Barracks = "barracks"
    Tower = "tower"
    OrcTower = "orc_tower"
    OrcHouse = "orc_house"
    Monastery = "monastery"


class FactionKind(Enum):
    """Faction types in the game."""
    Human = "human"
    Orc = "orc"


class NpcKind(Enum):
    """NPC unit types in the game."""
    Settler = "settler"
    Archer = "archer"
    Lancer = "lancer"
    Monk = "monk"
    Pawn = "pawn"
    Goblin = "goblin"
    Warrior = "warrior"
    Barrel = "barrel"
    Tnt = "tnt"
    Torch = "torch"


class DescriptionMode(Enum):
    """Types of descriptions to generate."""
    Building = "building"  # Main description
    UpgradeBenefits = "upgrade_benefits"  # What upgrades provide
    StrategicRole = "strategic_role"  # How to use strategically
    CostRationale = "cost_rationale"  # Why costs what it does


class Language(Enum):
    """Supported languages."""
    English = "en"
    Russian = "ru"


def decline_russian(word: str, case: str = "nomn") -> str:
    """
    Decline Russian word to specified case.

    Cases: nomn, gent, datv, accs, ablt, loct, voct
    """
    if not HAS_PYMORPHY:
        return word

    morph = pymorphy3.MorphAnalyzer(lang="ru")
    parsed = morph.parse(word)[0]
    return parsed.inflect({case}).word


# Faction descriptions
FACTION_DESCRIPTIONS = {
    FactionKind.Human: {
        "en": "A civilization of humans seeking order and prosperity. Known for balanced building and organized settlements.",
        "ru": "Цивилизация людей, ищущих порядок и процветание. Известны сбалансированным строительством и организованными поселениями.",
    },
    FactionKind.Orc: {
        "en": "A fierce orcish horde driven by conquest. Masters of heavy weaponry and destructive tactics.",
        "ru": "Яростное орочье войско, движимое завоеванием. Мастера тяжелого вооружения и разрушительной тактики.",
    },
}

# NPC unit descriptions
NPC_DESCRIPTIONS = {
    NpcKind.Settler: {
        "en": "A hardworking settler. Excellent at gathering resources and maintaining buildings.",
        "ru": "Трудолюбивый поселенец. Отличен в сборе ресурсов и обслуживании зданий.",
    },
    NpcKind.Pawn: {
        "en": "A versatile worker with tools. Can gather, build, and perform basic tasks.",
        "ru": "Универсальный рабочий с инструментами. Может собирать, строить и выполнять базовые работы.",
    },
    NpcKind.Archer: {
        "en": "A trained ranged combatant. Deals damage from a distance with arrows.",
        "ru": "Обученный дальнобойный боец. Наносит урон стрелами издалека.",
    },
    NpcKind.Lancer: {
        "en": "A versatile melee fighter with a spear. Quick and reliable in close combat.",
        "ru": "Универсальный боец ближнего боя с копьем. Быстр и надежен в ближнем бою.",
    },
    NpcKind.Monk: {
        "en": "A spiritual healer. Restores allies' health and provides support in battle.",
        "ru": "Духовный целитель. Восстанавливает здоровье союзников и оказывает поддержку в бою.",
    },
    NpcKind.Goblin: {
        "en": "A basic orcish worker. Gathers resources but less efficient than settlers.",
        "ru": "Базовый орочий рабочий. Собирает ресурсы, но менее эффективен чем поселенцы.",
    },
    NpcKind.Warrior: {
        "en": "A heavily armored orc. Powerful melee attacker with high durability.",
        "ru": "Тяжело вооруженный орк. Мощный боец ближнего боя с высокой устойчивостью.",
    },
    NpcKind.Barrel: {
        "en": "An orcish explosive specialist in a barrel. Charges enemies and detonates on impact.",
        "ru": "Орочий специалист по взрывам в бочке. Атакует врагов и детонирует при ударе.",
    },
    NpcKind.Tnt: {
        "en": "A goblin carrying dynamite. Throws explosives for area damage.",
        "ru": "Гоблин с динамитом. Бросает взрывчатку для урона по площади.",
    },
    NpcKind.Torch: {
        "en": "A goblin with fire. Sets buildings ablaze and deals extra damage to structures.",
        "ru": "Гоблин с огнем. Поджигает здания и наносит дополнительный урон сооружениям.",
    },
}

# NPC strengths and weaknesses
NPC_COMBAT_PROFILE = {
    NpcKind.Settler: {"role": "Worker", "strength": "Efficiency", "weakness": "No combat ability"},
    NpcKind.Pawn: {"role": "Worker", "strength": "Versatility", "weakness": "Weak in combat"},
    NpcKind.Archer: {"role": "Ranged", "strength": "Distance advantage", "weakness": "Low armor"},
    NpcKind.Lancer: {"role": "Melee", "strength": "Balanced", "weakness": "No special ability"},
    NpcKind.Monk: {"role": "Support", "strength": "Healing", "weakness": "Low damage"},
    NpcKind.Goblin: {"role": "Worker", "strength": "Cheap", "weakness": "Slow"},
    NpcKind.Warrior: {"role": "Melee", "strength": "High HP", "weakness": "Slow"},
    NpcKind.Barrel: {"role": "Explosive", "strength": "Area damage", "weakness": "Limited ammo"},
    NpcKind.Tnt: {"role": "Explosive", "strength": "Range", "weakness": "Travel time"},
    NpcKind.Torch: {"role": "Special", "strength": "Building damage", "weakness": "Low unit damage"},
}

# Russian descriptions
RUSSIAN_GRAMMAR: Dict[str, list] = {
    "castle_building": [
        "Укрепленная цитадель в сердце вашего поселения",
        "Командный центр и главная твердыня",
        "Могучий замок, который командует вашим доменом",
    ],
    "castle_function": [
        "хранит вашу критическую кладовую и центр управления",
        "служит нервным центром операций",
        "действует как бастион вашей власти",
    ],
    "castle_description": [
        "#castle_building#. Эта структура #castle_function#. Потеря её означает потерю всего.",
        "#castle_building#, которая #castle_function#. Защищайте её любой ценой.",
    ],
    "house_capacity": [
        "уютное жилое пространство",
        "прочное жилище",
        "качественное убежище",
    ],
    "house_benefit": [
        "обеспечивает отличную регенерацию во время сна",
        "дает легкое восстановление HP",
        "повышает мораль благодаря комфортной жизни",
    ],
    "house_description": [
        "А #house_capacity# для ваших поселенцев. Это здание #house_benefit#.",
        "Хорошо построенное #house_capacity#, которое #house_benefit#.",
    ],
    "tent_speed": [
        "быстро развертываемое",
        "временное, но эффективное",
        "легкое и мобильное",
    ],
    "tent_tradeoff": [
        "меньший комфорт чем постоянные сооружения",
        "менее устойчивое чем дома",
        "пониженные удобства по сравнению с надлежащим жильем",
    ],
    "tent_description": [
        "А #tent_speed# убежище, подходящее для поселений. Оно обеспечивает базовое жилье, но с #tent_tradeoff#.",
        "Легкое жилище, которое можно быстро установить. Имейте в виду #tent_tradeoff#.",
    ],
    "bed_usage": [
        "компактное спальное место",
        "минимальное, но функциональное спальное место",
        "простое спальное помещение",
    ],
    "bed_capacity": [
        "вмещает до 2 жителей",
        "размещает ровно 2 спящих",
        "вмещает 2 человека",
    ],
    "bed_description": [
        "А #bed_usage# которое #bed_capacity#. Эффективно, но менее комфортно чем отдельное жилье.",
        "Простое спальное расположение с #bed_capacity#. Прагматичное решение для поселений с ограниченным пространством.",
    ],
    "campfire_light": [
        "обеспечивает теплый свет",
        "создает уверенный свет",
        "освещает область",
    ],
    "campfire_use": [
        "поддерживает готовку",
        "служит местом для сборок",
        "позволяет приготовление пищи",
    ],
    "campfire_description": [
        "Место сбора, которое #campfire_light# и #campfire_use#. Существенно для морали и пропитания.",
        "Сердце общественной жизни, этот костер #campfire_light# пока #campfire_use#.",
    ],
    "garden_slots": [
        "16 плодородных посадочных мест",
        "16 областей для выращивания",
        "16 участков для культур",
    ],
    "garden_activity": [
        "пересаживать побеги, собирать спелые культуры",
        "выращивать культуры и управлять циклами роста",
        "поддерживать непрерывное производство пищи",
    ],
    "garden_description": [
        "Возделанное поле с #garden_slots#. NPC могут #garden_activity#, обеспечивая постоянные продовольственные поставки.",
        "Сельскохозяйственная земля, включающая #garden_slots#. Здесь ваши поселенцы могут #garden_activity#.",
    ],
    "archery_unit": [
        "производство лучников",
        "тренировка воинов с луком",
        "мастерство дальнего боя",
    ],
    "archery_value": [
        "улучшает возможности дальнего боя",
        "обеспечивает преимущества на расстоянии",
        "доминирует издалека",
    ],
    "archery_description": [
        "Тренировочное сооружение, посвященное #archery_unit#. Это здание #archery_value# в боевых действиях.",
        "Эта специализированная площадка готовит #archery_unit# и значительно #archery_value#.",
    ],
    "barracks_unit": [
        "тренировку боевиков ближнего боя",
        "развитие наземных воинов",
        "подготовку к ближнему бою",
    ],
    "barracks_role": [
        "образует основу наземных сил",
        "производит стойких фронтовых боевиков",
        "строит вашу постоянную армию",
    ],
    "barracks_description": [
        "Военное сооружение для #barracks_unit#. Оно #barracks_role#.",
        "Тренировочная площадка для #barracks_unit#, это здание #barracks_role#.",
    ],
    "tower_height": [
        "высокая наблюдательная вышка",
        "возвышенная точка обзора",
        "командирующая высота",
    ],
    "tower_use": [
        "расквартировывать подразделения для тактического преимущества",
        "расширить видимость далеко и широко",
        "доминировать над окружающей местностью",
    ],
    "tower_description": [
        "А #tower_height# с оборонительной силой. Вы можете #tower_use#.",
        "Эта #tower_height# позволяет вам #tower_use#. Размещение имеет решающее значение.",
    ],
    "monastery_mystique": [
        "духовное святилище",
        "священный дом созерцания",
        "загадочный духовный центр",
    ],
    "monastery_cost": [
        "дорогая духовная инфраструктура",
        "редкое и ценное сооружение",
        "дорогостоящее обязательство духовности",
    ],
    "monastery_description": [
        "А #monastery_mystique# зарезервированная для будущей подготовки монахов. Это #monastery_cost#.",
        "Эксклюзивный #monastery_mystique#, который представляет #monastery_cost#.",
    ],
}


# Tracery grammar for building descriptions
TRACERY_GRAMMAR: Dict[str, list] = {
    "castle_building": [
        "The fortified stronghold at the heart of your settlement",
        "Your command center and primary stronghold",
        "The mighty keep that commands your domain",
    ],
    "castle_function": [
        "houses your critical stockpile and commands center",
        "serves as the nerve center of operations",
        "acts as the bastion of your power",
    ],
    "castle_description": [
        "#castle_building#. This structure #castle_function#. Losing it means losing everything.",
        "#castle_building# that #castle_function#. Protect it at all costs.",
    ],
    "house_capacity": [
        "comfortable residential space",
        "sturdy dwelling",
        "quality shelter",
    ],
    "house_benefit": [
        "provides excellent sleep regeneration",
        "grants light HP recovery",
        "improves morale through comfortable living",
    ],
    "house_description": [
        "A #house_capacity# for your settlers. This building #house_benefit#.",
        "A well-built #house_capacity# that #house_benefit#.",
    ],
    "tent_speed": [
        "quickly deployable",
        "temporary but effective",
        "lightweight and mobile",
    ],
    "tent_tradeoff": [
        "lower comfort than permanent structures",
        "less resilient than houses",
        "reduced amenities compared to proper housing",
    ],
    "tent_description": [
        "A #tent_speed# shelter suitable for settlements. It provides basic housing but with #tent_tradeoff#.",
        "A lightweight dwelling that can be set up rapidly. Be aware of #tent_tradeoff#.",
    ],
    "bed_usage": [
        "compact sleeping quarters",
        "minimal but functional bedding",
        "no-frills sleeping space",
    ],
    "bed_capacity": [
        "accommodates up to 2 residents",
        "houses exactly 2 sleepers",
        "fits 2 individuals",
    ],
    "bed_description": [
        "A #bed_usage# that #bed_capacity#. Efficient but less comfortable than dedicated housing.",
        "Simple bedding arrangement with #bed_capacity#. A pragmatic solution for space-constrained settlements.",
    ],
    "campfire_light": [
        "provides a warm glow",
        "casts a reassuring light",
        "illuminates the area",
    ],
    "campfire_use": [
        "supports cooking activities",
        "hosts gatherings",
        "enables food preparation",
    ],
    "campfire_description": [
        "A gathering place that #campfire_light# and #campfire_use#. Essential for morale and sustenance.",
        "The heart of community life, this fire #campfire_light# while #campfire_use#.",
    ],
    "garden_slots": [
        "16 fertile planting spots",
        "16 areas for cultivation",
        "16 plots for crops",
    ],
    "garden_activity": [
        "transplant sprouts, harvest mature crops",
        "cultivate crops and manage growth cycles",
        "maintain continuous food production",
    ],
    "garden_description": [
        "A cultivated field with #garden_slots#. NPCs can #garden_activity#, ensuring steady food supplies.",
        "Agricultural land featuring #garden_slots#. Here, your settlers can #garden_activity#.",
    ],
    "archery_unit": [
        "archer production",
        "bow-wielding warrior training",
        "ranged combat expertise",
    ],
    "archery_value": [
        "enhances ranged capabilities",
        "provides distance advantages",
        "dominates from afar",
    ],
    "archery_description": [
        "A training facility dedicated to #archery_unit#. This building #archery_value# in combat.",
        "This specialized ground trains #archery_unit# and significantly #archery_value#.",
    ],
    "barracks_unit": [
        "melee soldier training",
        "ground warrior development",
        "close-combat preparation",
    ],
    "barracks_role": [
        "forms the backbone of ground forces",
        "produces stalwart frontline fighters",
        "builds your standing army",
    ],
    "barracks_description": [
        "A military facility for #barracks_unit#. It #barracks_role#.",
        "The training ground for #barracks_unit#, this building #barracks_role#.",
    ],
    "tower_height": [
        "tall observation post",
        "elevated vantage point",
        "commanding height",
    ],
    "tower_use": [
        "garrison units for tactical advantage",
        "extend vision far and wide",
        "dominate surrounding terrain",
    ],
    "tower_description": [
        "A #tower_height# with defensive strength. You can #tower_use#.",
        "This #tower_height# allows you to #tower_use#. Placement is crucial.",
    ],
    "monastery_mystique": [
        "spiritual sanctuary",
        "sacred house of contemplation",
        "mysterious spiritual center",
    ],
    "monastery_cost": [
        "expensive spiritual infrastructure",
        "rare and valuable facility",
        "costly commitment to spirituality",
    ],
    "monastery_description": [
        "A #monastery_mystique# reserved for future monk training. This is #monastery_cost#.",
        "An exclusive #monastery_mystique# that represents #monastery_cost#.",
    ],
}

# Upgrade benefits grammar
UPGRADE_BENEFITS_GRAMMAR: Dict[str, list] = {
    "castle_upgrade": [
        "Upgrades expand storage per resource and unlock higher building caps",
        "Each level increases stockpile capacity and unlocks advanced construction",
        "Higher levels grant greater storage and construction freedom",
    ],
    "residential_upgrade": [
        "Improvements expand capacity and enhance rest quality",
        "Higher levels house more residents and improve regeneration",
        "Upgrades provide more space and better amenities",
    ],
    "military_upgrade": [
        "Advancements increase production speed and training cap",
        "Higher levels speed up unit training and increase force capacity",
        "Improvements enhance both quantity and quality of production",
    ],
    "production_upgrade": [
        "Enhanced versions improve efficiency and output",
        "Higher levels boost production rates and resource gathering",
        "Upgrades yield more per cycle with better efficiency",
    ],
    "defensive_upgrade": [
        "Improvements increase durability and protection range",
        "Higher levels grant better defense and greater coverage",
        "Upgrades enhance both strength and reach",
    ],
}

# Strategic role grammar
STRATEGIC_ROLE_GRAMMAR: Dict[str, list] = {
    "core_role": [
        "Core: #emphasis#. This is your command center and primary defense point.",
        "Critical: #emphasis#. Nothing matters if this falls.",
        "Foundation: #emphasis#. Your entire settlement depends on it.",
    ],
    "support_role": [
        "Support: #importance#. Build these early for rapid expansion.",
        "Essential: #importance#. Your settlement cannot thrive without them.",
        "Foundation: #importance#. Prioritize their construction.",
    ],
    "military_role": [
        "Military: #application#. Build according to your strategic doctrine.",
        "Combat: #application#. Their effectiveness depends on your tactics.",
        "Force: #application#. Deploy them wisely.",
    ],
    "defensive_role": [
        "Defensive: #value#. Strategic placement is crucial.",
        "Protection: #value#. Position them for maximum coverage.",
        "Fortification: #value#. Build them in key locations.",
    ],
    "economic_role": [
        "Economic: Critical for sustainability. #importance#.",
        "Production: #importance#. Long-term survival depends on consistent output.",
        "Resources: #importance#. Your empire runs on their output.",
    ],
    "emphasis": ["Protect at all costs", "Guard it fiercely", "Never abandon it"],
    "importance": ["Essential for population growth", "Fundamental to expansion", "Vital for survival"],
    "application": ["Build according to your needs", "Tailor to your strategy", "Plan their use carefully"],
    "value": ["Extends vision and provides defense", "Offers protection and insight", "Guards and observes"],
}

# Cost rationale grammar
COST_RATIONALE_GRAMMAR: Dict[str, list] = {
    "high_cost": [
        "High cost reflects its critical importance",
        "Significant expense due to essential role",
        "Steep price reflects strategic value",
    ],
    "moderate_cost": [
        "Reasonable cost for its capabilities",
        "Balanced price for solid value",
        "Fair cost for reliable function",
    ],
    "low_cost": [
        "Minimal investment for basic service",
        "Affordable and practical",
        "Budget-friendly option",
    ],
    "level_scaling": [
        "Each upgrade level increases expense proportionally",
        "Higher tiers cost more due to enhanced capabilities",
        "Progression costs rise with each level",
    ],
}


def create_building_grammar(kind: BuildingKind, language: Language = Language.English) -> Dict[str, list]:
    """Create tracery grammar for a specific building type."""
    grammar_dict = RUSSIAN_GRAMMAR if language == Language.Russian else TRACERY_GRAMMAR
    grammar = {**grammar_dict}

    if kind == BuildingKind.Castle:
        grammar["description"] = grammar["castle_description"]
    elif kind == BuildingKind.House:
        grammar["description"] = grammar["house_description"]
    elif kind == BuildingKind.Tent:
        grammar["description"] = grammar["tent_description"]
    elif kind == BuildingKind.Bed:
        grammar["description"] = grammar["bed_description"]
    elif kind == BuildingKind.Campfire:
        grammar["description"] = grammar["campfire_description"]
    elif kind == BuildingKind.Garden:
        grammar["description"] = grammar["garden_description"]
    elif kind == BuildingKind.Archery:
        grammar["description"] = grammar["archery_description"]
    elif kind == BuildingKind.Barracks:
        grammar["description"] = grammar["barracks_description"]
    elif kind == BuildingKind.Tower:
        grammar["description"] = grammar["tower_description"]
    elif kind == BuildingKind.Monastery:
        grammar["description"] = grammar["monastery_description"]
    elif kind == BuildingKind.OrcHouse:
        grammar["description"] = [
            "An orcish dwelling similar to human houses. It provides housing but leaves ruins when destroyed.",
            "Orcish residential structure that works like normal housing but with volatile destruction.",
        ]
    elif kind == BuildingKind.OrcTower:
        grammar["description"] = [
            "An orcish fortification with observation capabilities. Like towers but more destructive.",
            "Orcish defensive structure that enhances vision range but has unpredictable destruction.",
        ]

    return grammar


def generate_building_description(kind: BuildingKind, language: Language = Language.English, variation: int = 0) -> str:
    """Generate a description for a building."""
    grammar = create_building_grammar(kind, language)
    rules = tracery.Grammar(grammar)
    return rules.flatten("#description#")


def generate_upgrade_benefits(kind: BuildingKind, level: int = 1) -> str:
    """Generate upgrade benefits description."""
    grammar = {**UPGRADE_BENEFITS_GRAMMAR}

    # Categorize buildings by upgrade type
    if kind == BuildingKind.Castle:
        benefits = grammar["castle_upgrade"]
    elif kind in [BuildingKind.House, BuildingKind.Tent, BuildingKind.Bed]:
        benefits = grammar["residential_upgrade"]
    elif kind in [BuildingKind.Archery, BuildingKind.Barracks]:
        benefits = grammar["military_upgrade"]
    elif kind in [BuildingKind.Garden, BuildingKind.Campfire]:
        benefits = grammar["production_upgrade"]
    elif kind in [BuildingKind.Tower, BuildingKind.OrcTower]:
        benefits = grammar["defensive_upgrade"]
    else:
        benefits = ["Improvements enhance capabilities", "Higher levels improve performance"]

    return benefits[level % len(benefits)]


def generate_strategic_role(kind: BuildingKind) -> str:
    """Generate strategic role description."""
    grammar = {**STRATEGIC_ROLE_GRAMMAR}
    rules = tracery.Grammar(grammar)

    if kind == BuildingKind.Castle:
        return rules.flatten("#core_role#")
    elif kind in [BuildingKind.House, BuildingKind.Bed]:
        return rules.flatten("#support_role#")
    elif kind in [BuildingKind.Archery, BuildingKind.Barracks]:
        return rules.flatten("#military_role#")
    elif kind in [BuildingKind.Tower, BuildingKind.OrcTower]:
        return rules.flatten("#defensive_role#")
    else:
        return rules.flatten("#support_role#")


def generate_faction_description(kind: FactionKind, language: Language = Language.English) -> str:
    """Generate a description for a faction."""
    return FACTION_DESCRIPTIONS[kind][language.value]


def generate_faction_strengths(kind: FactionKind) -> str:
    """Generate faction strengths description."""
    if kind == FactionKind.Human:
        return "Balanced economy, efficient workers, well-organized settlements"
    else:  # Orc
        return "Powerful units, explosive tactics, destructive power"


def generate_faction_weaknesses(kind: FactionKind) -> str:
    """Generate faction weaknesses description."""
    if kind == FactionKind.Human:
        return "Slower military buildup, less damage output per unit"
    else:  # Orc
        return "Inefficient workers, higher building costs, harder expansion"


def generate_npc_description(kind: NpcKind, language: Language = Language.English) -> str:
    """Generate a description for an NPC unit."""
    return NPC_DESCRIPTIONS[kind][language.value]


def generate_npc_role(kind: NpcKind) -> str:
    """Generate NPC combat role description."""
    profile = NPC_COMBAT_PROFILE[kind]
    return f"{profile['role']}: Strength is {profile['strength']}, weakness is {profile['weakness']}"


def generate_npc_strategy(kind: NpcKind) -> str:
    """Generate strategic use description for an NPC."""
    strategies = {
        NpcKind.Settler: "Assign to resource gathering. Keep near stockpile for efficient delivery.",
        NpcKind.Pawn: "Versatile worker. Use for gathering, building, and light tasks.",
        NpcKind.Archer: "Position on elevated terrain or behind allies. Maintain distance from melee.",
        NpcKind.Lancer: "Frontline fighter. Good all-rounder for mixed combat situations.",
        NpcKind.Monk: "Support role. Keep behind the front line but within range of allies.",
        NpcKind.Goblin: "Basic gatherer. Use for cheap labor but expect lower efficiency.",
        NpcKind.Warrior: "Tank unit. Position to absorb damage while others attack.",
        NpcKind.Barrel: "Explosive assault. Use for breaching or area denial.",
        NpcKind.Tnt: "Ranged explosive. Devastating but requires setup time.",
        NpcKind.Torch: "Anti-building specialist. Use against enemy fortifications.",
    }
    return strategies[kind]


def generate_cost_rationale(kind: BuildingKind, level: int = 1) -> str:
    """Generate cost rationale description."""
    grammar = {**COST_RATIONALE_GRAMMAR}
    rules = tracery.Grammar(grammar)

    # Determine cost tier
    if kind == BuildingKind.Castle:
        base = rules.flatten("#high_cost#")
    elif kind in [BuildingKind.Archery, BuildingKind.Barracks, BuildingKind.Monastery]:
        base = rules.flatten("#high_cost#")
    elif kind in [BuildingKind.House, BuildingKind.Tower, BuildingKind.OrcTower]:
        base = rules.flatten("#moderate_cost#")
    else:
        base = rules.flatten("#low_cost#")

    if level > 1:
        base += f" {rules.flatten('#level_scaling#')}"

    return base


