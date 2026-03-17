class_name FactionNameLibrary
extends RefCounted

const PREFIXES: Array[String] = [
	"Ясн",
	"Бурн",
	"Камен",
	"Лесн",
	"Злат",
	"Северн",
	"Вольн",
	"Тих",
	"Речн",
	"Сол",
	"Дальн",
	"Медн",
]

const SUFFIXES: Array[String] = [
	"ый Очаг",
	"ая Заводь",
	"ая Варта",
	"ый Берег",
	"ый Холм",
	"ая Долина",
	"ый Приют",
	"ая Гавань",
	"ая Тропа",
	"ый Дозор",
]

const NOUNS: Array[String] = [
	"Колония",
	"Лагерь",
	"Поселение",
]


func generate_unique_names(count: int, rng: RandomNumberGenerator) -> Array[String]:
	var names: Array[String] = []
	var seen: Dictionary = {}
	var attempts: int = maxi(12, count * 12)

	for _attempt in range(attempts):
		if names.size() >= count:
			break

		var name: String = generate_name(rng)
		if seen.has(name):
			continue
		seen[name] = true
		names.append(name)

	while names.size() < count:
		names.append("Колония %d" % (names.size() + 1))

	return names


func generate_name(rng: RandomNumberGenerator) -> String:
	var prefix: String = PREFIXES[rng.randi_range(0, PREFIXES.size() - 1)]
	var suffix: String = SUFFIXES[rng.randi_range(0, SUFFIXES.size() - 1)]
	var noun: String = NOUNS[rng.randi_range(0, NOUNS.size() - 1)]
	return "%s %s%s" % [noun, prefix, suffix]
