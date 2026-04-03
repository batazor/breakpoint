# Description Solver with OR-Tools

Uses Google OR-Tools to generate optimal narrative element combinations for diverse descriptions.

Supports **NPC mood** to influence narrative tone and element selection.

## Features

✅ **Constraint Optimization** - Combines narrative elements with constraints:
- Maximum length
- Tone preference (neutral, heroic, epic, dark)
- Required keywords
- Element category ordering
- **Mood-based filtering** (NPC mood -100 to +100)

✅ **Diverse Variations** - Different combinations each generation:
- Variation seed support for deterministic variations
- Multiple tone options
- Category-based element selection
- Mood-aware tone selection

✅ **Narrative Elements** - Structured text fragments with:
- Opening phrases
- Trait descriptors (mood-conditional)
- Action phrases (mood-dependent)
- Character descriptions
- Historical narratives (mood-aware)
- **Mood ranges** per element (-100 to +100)

✅ **NPC Mood Integration** - Automatic tone adjustment:
- `-100` (very sad) → `dark` tone
- `-50 to -20` (sad) → `neutral` tone
- `-20 to +20` (neutral) → `neutral` tone
- `+20 to +50` (happy) → `heroic` tone
- `+50 to +100` (very happy) → `epic` tone

## Installation

```bash
uv pip install --system ortools
```

## Usage

### Basic

```python
from description_solver import DescriptionSolver

solver = DescriptionSolver()

# Generate NPC description
desc = solver.generate(
    entity_type="npc",
    entity_name="Ivar",
    traits=["skilled", "brave"],
    preferences={"tone": "heroic", "max_length": 150}
)
print(desc)
# Output: "Ivar — опытный боец, обладает мастерством, известен своей отвагой..."

# Generate faction description
desc = solver.generate(
    entity_type="faction",
    entity_name="Northwatch",
    preferences={"tone": "epic", "max_length": 150}
)
print(desc)
# Output: "Фракция 'Northwatch' — мощная сила..."
```

### With Faction AI Service

**Enable solver in Faction AI:**
```bash
export FACTION_AI_USE_SOLVER=true
export FACTION_AI_DESCRIPTION_BACKEND=programmatic
cd services/faction_ai
python -m faction_ai.main
```

**Game calls POST `/describe`:**
```json
{
  "subject_type": "npc",
  "subject_name": "Ivar",
  "traits": ["skilled", "brave"],
  "faction_name": "Northwatch"
}
```

**Response uses OR-Tools optimized combination:**
```json
{
  "description": "Ivar — опытный боец, обладает мастерством...",
  "model": "programmatic-tracery"
}
```

## How It Works

### 1. Element Generation
Creates narrative elements with properties:
```python
NarrativeElement(
    id=0,
    text="Ivar — опытный боец",
    category="opening",
    tone="neutral",
    keywords={"npc", "ivar"},
    length=25,
    priority=2
)
```

### 2. Constraint Definition
- **Length**: Total text length ≤ max_length
- **Structure**: Must have opening (1), max 3 elements total
- **Tone**: Prefer elements matching requested tone

### 3. Optimization
Maximizes: `Σ(priority_weight × tone_match × selected_element)`

Subject to constraints using CP-SAT solver.

### 4. Combination
Orders selected elements by category:
1. Opening
2. Traits/Character
3. Actions
4. Narratives
5. Closing

Combines with natural punctuation.

## Narrative Elements by Type

### NPC Elements
- **Opening**: Introduction (name + type)
- **Trait**: Individual qualities (skilled, brave, strong, etc.)
- **Action**: What they do (serves with honor, fights well, etc.)

### Faction Elements
- **Opening**: Faction introduction
- **Character**: Faction description (organized, fierce, etc.)
- **Narrative**: Historical/lore context
- **Power**: Capability statements

## Tones

- `neutral` - Factual, straightforward
- `heroic` - Brave, bold, courageous
- `dark` - Ominous, threatening, grim
- `humorous` - Witty, ironic, funny
- `epic` - Grand, legendary, powerful

## Customization

### Add New Narrative Elements

Edit `_get_npc_elements()` or `_get_faction_elements()`:

```python
elements.append(NarrativeElement(
    id=new_id,
    text="Your narrative fragment",
    category="opening",  # or "trait", "action", etc.
    tone="heroic",
    keywords={"keyword1", "keyword2"},
    length=len("Your narrative fragment"),
    priority=1
))
```

### Add New Traits

In `_get_npc_elements()`, expand `trait_phrases`:

```python
trait_phrases = {
    "skilled": "обладает мастерством",
    "your_trait": "your_description",
    # ...
}
```

## Variations

Generate different descriptions with variation seed:

```python
# Same parameters, different seed = different combination
desc1 = solver.generate(..., variation_seed=0)
desc2 = solver.generate(..., variation_seed=1)
desc3 = solver.generate(..., variation_seed=2)
```

Each seed produces different OR-Tools optimization constraints, yielding diverse results.

## Performance

- **Time**: <10ms per description (OR-Tools is fast)
- **Memory**: Minimal (no ML models)
- **Cost**: Free (no API calls)

## Debugging

Check if solver is available:

```python
solver = DescriptionSolver()
print(f"OR-Tools available: {solver.available}")
```

Fallback (without OR-Tools):

```python
desc = solver.generate(...)  # Automatically falls back to simple generation
```

## Integration Points

1. **Faction AI Service**: Automatic integration via env var
2. **Game HTTP endpoint**: `/describe` calls service
3. **Variation support**: Multiple combinations per entity
4. **Tone matching**: Context-aware narrative

## Advanced: Custom Constraint Model

Override `_solve_with_ortools()` for custom optimization logic.

Example: Enforce specific narrative flow, add weighted objectives, etc.
