"""
Description solver using OR-Tools to select optimal narrative element combinations.

This module uses Google OR-Tools to:
1. Parse narrative elements (fragments from Tracery grammars)
2. Apply constraints (length, tone, keywords)
3. Find optimal combinations
4. Generate diverse variations

Usage:
    solver = DescriptionSolver()
    description = solver.generate(
        entity_type="npc",
        entity_name="Archer",
        traits=["skilled", "brave"],
        preferences={"tone": "heroic", "max_length": 150}
    )
"""

from dataclasses import dataclass
from typing import Dict, List, Optional, Set
from enum import Enum
import hashlib


@dataclass
class NarrativeElement:
    """A fragment of narrative text that can be combined."""
    id: int
    text: str
    category: str  # "opening", "action", "trait", "closing", etc.
    tone: str  # "neutral", "heroic", "dark", "humorous", "epic"
    keywords: Set[str]
    length: int
    priority: int = 1  # OR-Tools weight
    mood_range: tuple = (-100, 100)  # Min and max mood this element fits


class Tone(Enum):
    """Narrative tones."""
    Neutral = "neutral"
    Heroic = "heroic"
    Dark = "dark"
    Humorous = "humorous"
    Epic = "epic"


class DescriptionSolver:
    """Uses OR-Tools to generate diverse descriptions."""

    def __init__(self):
        try:
            from ortools.sat.python import cp_model
            self.cp_model = cp_model
            self.available = True
        except ImportError:
            self.available = False

    def generate(
        self,
        entity_type: str,
        entity_name: str,
        traits: Optional[List[str]] = None,
        preferences: Optional[Dict] = None,
        variation_seed: int = 0,
        mood: float = 0.0,
    ) -> str:
        """
        Generate a description using OR-Tools optimization.

        Args:
            entity_type: "npc" or "faction"
            entity_name: Name of the entity
            traits: List of trait strings
            preferences: Dict with tone, max_length, required_keywords, etc.
            variation_seed: For generating different variations
            mood: NPC mood (-100 sad to 100 happy), affects tone selection

        Returns:
            Generated description string
        """
        if not self.available:
            return self._generate_fallback(entity_type, entity_name, traits)

        preferences = preferences or {}

        # Determine tone based on mood if not explicitly set
        if "tone" not in preferences:
            tone = self._tone_from_mood(mood)
        else:
            tone = preferences.get("tone", "neutral")

        max_length = preferences.get("max_length", 200)
        required_keywords = set(preferences.get("required_keywords", []))

        # Get narrative elements for this entity type
        elements = self._get_narrative_elements(
            entity_type=entity_type,
            entity_name=entity_name,
            traits=traits,
            tone=tone,
            variation_seed=variation_seed,
            mood=mood,
        )

        if not elements:
            return self._generate_fallback(entity_type, entity_name, traits)

        # Solve using OR-Tools
        description_ids = self._solve_with_ortools(
            elements=elements,
            max_length=max_length,
            required_keywords=required_keywords,
            tone=tone,
        )

        # Combine selected elements
        if description_ids:
            selected = [e for e in elements if e.id in description_ids]
            selected.sort(key=lambda e: (
                self._category_order(e.category),
                e.id
            ))

            # Build description by combining elements naturally
            parts = []
            current_category = None
            for elem in selected:
                if elem.category != current_category:
                    if parts and elem.category not in ["opening"]:
                        # Add punctuation/conjunction
                        if elem.category in ["trait", "character"]:
                            parts[-1] += ","
                    current_category = elem.category

                parts.append(elem.text)

            # Join with appropriate punctuation
            description = " ".join(parts)
            # Ensure ends with period
            if not description.endswith((".", "!", "?")):
                description += "."

            return description.strip()

        return self._generate_fallback(entity_type, entity_name, traits)

    def _get_narrative_elements(
        self,
        entity_type: str,
        entity_name: str,
        traits: Optional[List[str]],
        tone: str,
        variation_seed: int,
        mood: float = 0.0,
    ) -> List[NarrativeElement]:
        """Get narrative elements for entity."""

        elements = []
        element_id = 0

        if entity_type == "npc":
            elements.extend(self._get_npc_elements(
                entity_name, traits, variation_seed, mood
            ))
        elif entity_type == "faction":
            elements.extend(self._get_faction_elements(
                entity_name, tone, variation_seed
            ))

        # Filter by tone if specified
        if tone != "neutral":
            elements = [e for e in elements if e.tone in ["neutral", tone]]

        # Filter by mood range
        elements = [e for e in elements if e.mood_range[0] <= mood <= e.mood_range[1]]

        return elements

    def _get_npc_elements(
        self,
        entity_name: str,
        traits: Optional[List[str]],
        variation_seed: int,
        mood: float = 0.0,
    ) -> List[NarrativeElement]:
        """Get narrative elements for NPC description."""
        elements = []
        idx = 0

        # Opening phrases (all moods)
        openings = [
            f"{entity_name} — знает как выжить",
            f"{entity_name} видел разное в боях",
            f"{entity_name} много раз был на волосок от смерти",
            f"{entity_name} редко паникует",
        ]
        for opening in openings:
            elements.append(NarrativeElement(
                id=idx,
                text=opening,
                category="opening",
                tone="neutral" if idx % 2 == 0 else "heroic",
                keywords={"npc", entity_name.lower()},
                length=len(opening),
                priority=2,
                mood_range=(-100, 100),  # All moods
            ))
            idx += 1

        # Trait descriptors
        if traits:
            trait_phrases = {
                "skilled": ("знает своё дело", -50, 100),
                "brave": ("не боится сложностей", 0, 100),
                "disciplined": ("слушает приказы без вопросов", -50, 100),
                "wary": ("все время оглядывается", -80, 50),
                "strong": ("может нести двойной груз", -30, 100),
                "agile": ("прыгает быстрее чем думает", -20, 100),
                "wise": ("учится на ошибках", -40, 100),
                "cunning": ("думает перед действием", -60, 100),
            }
            for trait in traits[:3]:  # Max 3 traits
                if trait in trait_phrases:
                    phrase, mood_min, mood_max = trait_phrases[trait]
                    elements.append(NarrativeElement(
                        id=idx,
                        text=f"{phrase}",
                        category="trait",
                        tone="neutral",
                        keywords={trait},
                        length=len(phrase),
                        priority=1,
                        mood_range=(mood_min, mood_max),
                    ))
                    idx += 1

        # Action phrases - mood-dependent
        positive_actions = [
            "Готов к бою в любой момент",
            "Качает боевой дух отряду",
            "Не сдаётся ни на шаг",
            "Остальные тянутся за ним",
        ]
        negative_actions = [
            "Справляется с прошлыми потрясениями",
            "Пытается быть полезным несмотря ни на что",
            "Тянет лямку вместе со всеми",
            "Ещё есть силы продолжать",
        ]

        actions = positive_actions if mood >= 0 else negative_actions

        for action in actions:
            mood_min = 0 if mood >= 0 else -100
            mood_max = 100 if mood >= 0 else 0
            elements.append(NarrativeElement(
                id=idx,
                text=action,
                category="action",
                tone="heroic" if idx % 2 == 0 else "neutral",
                keywords={"action", "combat"},
                length=len(action),
                priority=1,
                mood_range=(mood_min, mood_max),
            ))
            idx += 1

        return elements

    def _get_faction_elements(
        self,
        faction_name: str,
        tone: str,
        variation_seed: int,
    ) -> List[NarrativeElement]:
        """Get narrative elements for faction description."""
        elements = []
        idx = 0

        # Opening (all moods)
        openings = [
            f"'{faction_name}' — это отряд выживших",
            f"Под знаменем '{faction_name}' собрались те кто ещё держится",
            f"'{faction_name}' не сдаётся",
        ]
        for opening in openings:
            elements.append(NarrativeElement(
                id=idx,
                text=opening,
                category="opening",
                tone="neutral",
                keywords={"faction", faction_name.lower()},
                length=len(opening),
                priority=2,
                mood_range=(-100, 100),
            ))
            idx += 1

        # Character
        characters = [
            ("дружная и хорошо организованная", -50, 100),
            ("жестокая и беспощадная", -100, 50),
            ("расчётливая и хладнокровная", -20, 100),
            ("напористая и не сбавляет ход", -30, 100),
        ]
        for char, mood_min, mood_max in characters:
            elements.append(NarrativeElement(
                id=idx,
                text=char,
                category="character",
                tone="neutral" if "организ" in char else "heroic",
                keywords={"character"},
                length=len(char),
                priority=1,
                mood_range=(mood_min, mood_max),
            ))
            idx += 1

        # Narrative
        narratives = [
            ("Прошла через огонь и воду", -100, 100),
            ("Может быстро принять решение на поле боя", -30, 100),
            ("О них знают даже враги", -20, 100),
            ("Каждый день борется за выживание и побеждает", 0, 100),
        ]
        for narrative, mood_min, mood_max in narratives:
            elements.append(NarrativeElement(
                id=idx,
                text=narrative,
                category="narrative",
                tone="epic" if "известна" in narrative else "neutral",
                keywords={"history", "power"},
                length=len(narrative),
                priority=1,
                mood_range=(mood_min, mood_max),
            ))
            idx += 1

        return elements

    def _solve_with_ortools(
        self,
        elements: List[NarrativeElement],
        max_length: int,
        required_keywords: Set[str],
        tone: str,
    ) -> Set[int]:
        """Use OR-Tools CP-SAT to select optimal elements."""
        model = self.cp_model.CpModel()

        # Create binary variable for each element
        element_vars = {}
        for elem in elements:
            element_vars[elem.id] = model.NewBoolVar(f"elem_{elem.id}")

        # Constraint: total length <= max_length
        model.Add(sum(
            element_vars[elem.id] * elem.length
            for elem in elements
        ) <= max_length)

        # Constraint: must have at least one opening
        opening_vars = [
            element_vars[elem.id]
            for elem in elements if elem.category == "opening"
        ]
        if opening_vars:
            model.Add(sum(opening_vars) >= 1)

        # Constraint: can't have more than 2-3 elements
        model.Add(sum(element_vars.values()) >= 1)
        model.Add(sum(element_vars.values()) <= 3)

        # Objective: maximize priority + tone matching
        objective_terms = []
        for elem in elements:
            weight = elem.priority * 100  # Scale up for integer solving
            # Boost tone-matching elements
            if elem.tone == tone or elem.tone == "neutral":
                weight = int(weight * 1.5)
            objective_terms.append(element_vars[elem.id] * weight)

        if objective_terms:
            model.Maximize(sum(objective_terms))

        # Solve
        solver = self.cp_model.CpSolver()
        status = solver.Solve(model)

        selected_ids = set()
        if status in (self.cp_model.OPTIMAL, self.cp_model.FEASIBLE):
            for elem_id, var in element_vars.items():
                if solver.Value(var):
                    selected_ids.add(elem_id)

        return selected_ids

    def _tone_from_mood(self, mood: float) -> str:
        """Determine narrative tone based on NPC mood.

        mood range: -100 (very sad) to 100 (very happy)
        """
        if mood < -50:
            return "dark"
        elif mood < -20:
            return "neutral"
        elif mood < 20:
            return "neutral"
        elif mood < 50:
            return "heroic"
        else:
            return "epic"

    def _category_order(self, category: str) -> int:
        """Order for combining narrative elements."""
        order = {
            "opening": 0,
            "trait": 1,
            "character": 1,
            "action": 2,
            "narrative": 3,
            "closing": 4,
        }
        return order.get(category, 999)

    def _generate_fallback(
        self,
        entity_type: str,
        entity_name: str,
        traits: Optional[List[str]],
    ) -> str:
        """Generate simple description without OR-Tools."""
        if entity_type == "npc":
            if traits:
                traits_str = ", ".join(traits[:2])
                return f"{entity_name} — боец со следующими качествами: {traits_str}."
            return f"{entity_name} — опытный боец в рядах поселения."
        elif entity_type == "faction":
            return f"Фракция '{entity_name}' — мощная боевая сила, полная амбиций."
        return f"{entity_name} — участник великих событий."


if __name__ == "__main__":
    # Example usage
    solver = DescriptionSolver()

    if solver.available:
        print("=== NPC Description (Positive Mood: +80) ===")
        desc1 = solver.generate(
            entity_type="npc",
            entity_name="Ivar",
            traits=["skilled", "brave"],
            preferences={"max_length": 150},
            mood=80.0,
        )
        print(desc1)

        print("\n=== NPC Description (Negative Mood: -70) ===")
        desc2 = solver.generate(
            entity_type="npc",
            entity_name="Ivar",
            traits=["skilled", "brave"],
            preferences={"max_length": 150},
            mood=-70.0,
        )
        print(desc2)

        print("\n=== Faction Description (Neutral Mood) ===")
        desc3 = solver.generate(
            entity_type="faction",
            entity_name="Northwatch",
            preferences={"max_length": 150},
            mood=0.0,
        )
        print(desc3)
    else:
        print("OR-Tools not available. Install: uv pip install --system ortools")
