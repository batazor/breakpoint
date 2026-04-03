from __future__ import annotations

import os
import re
from pathlib import Path
from threading import Lock
from typing import Iterator

from .models import DescriptionRequest, DescriptionResponse, DescriptionStreamDelta, DescriptionStreamFinal

DEFAULT_MODEL_REPO = "Qwen/Qwen2.5-0.5B-Instruct-GGUF"
DEFAULT_MODEL_FILE = "qwen2.5-0.5b-instruct-q5_k_m.gguf"
DEFAULT_SYSTEM_PROMPT = (
    "Ты пишешь короткие внутриигровые описания для фракций и NPC. "
    "Опирайся на переданные характеристики, черты, отношения и историю событий. "
    "Не выдумывай факты, оставайся в рамках входных данных и отвечай только на русском языке. "
    "Пиши образно, но лаконично."
)

# По умолчанию LLM и huggingface_hub не используются. Включить: FACTION_AI_DESCRIPTION_BACKEND=llm (+ uv sync --extra llm).
DESCRIPTION_BACKEND = os.getenv("FACTION_AI_DESCRIPTION_BACKEND", "programmatic").lower()

_MORPH = None
_BAD_TERMINAL_POS = {"CONJ", "PREP", "PRCL", "INTJ"}
_SENTENCE_END_RE = re.compile(r"[.!?…]+(?:[\"»”']|\)|\])?$")
_LAST_WORD_RE = re.compile(r"[A-Za-zА-Яа-яЁё-]+", re.UNICODE)


class DescriptionModelUnavailable(RuntimeError):
    pass


class ProgrammaticDescriptionGenerator:
    """Tracery-based programmatic description generator (fast, no LLM needed)."""

    def __init__(self):
        try:
            # Import Tracery generators from scripts
            import sys
            from pathlib import Path

            # Add scripts directory to path
            scripts_dir = Path(__file__).parent.parent.parent.parent.parent / "scripts"
            if scripts_dir.exists():
                sys.path.insert(0, str(scripts_dir))

            from description_generator import (
                NpcKind,
                FactionKind,
                Language,
                generate_npc_description,
                generate_faction_description,
                generate_npc_role,
                generate_faction_strengths,
            )

            self.NpcKind = NpcKind
            self.FactionKind = FactionKind
            self.Language = Language
            self.generate_npc_description = generate_npc_description
            self.generate_faction_description = generate_faction_description
            self.generate_npc_role = generate_npc_role
            self.generate_faction_strengths = generate_faction_strengths
            self.available = True
        except ImportError:
            self.available = False

    def describe(self, request: DescriptionRequest) -> DescriptionResponse:
        """Generate description using Tracery grammar."""
        if not self.available:
            raise DescriptionModelUnavailable("Tracery generators not available")

        try:
            # Generate description based on subject type
            if request.subject_type == "npc":
                desc = self._generate_npc_description(request)
            elif request.subject_type == "faction":
                desc = self._generate_faction_description(request)
            else:
                desc = f"{request.subject_name} — неизвестный тип объекта."

            return DescriptionResponse(description=desc, model="programmatic-tracery")
        except Exception as e:
            raise DescriptionModelUnavailable(f"Failed to generate description: {str(e)}")

    def stream_describe(self, request: DescriptionRequest) -> Iterator[str]:
        """Stream description (for compatibility, returns all at once)."""
        response = self.describe(request)
        yield DescriptionStreamDelta(delta=response.description).model_dump_json() + "\n"
        yield DescriptionStreamFinal(
            description=response.description,
            model=response.model,
        ).model_dump_json() + "\n"

    def is_loaded(self) -> bool:
        return self.available

    def _generate_npc_description(self, request: DescriptionRequest) -> str:
        """Generate NPC description based on traits, stats and mood."""
        traits = request.traits or []

        # Try to use OR-Tools solver if available
        if self._use_solver():
            try:
                from description_solver import DescriptionSolver
                solver = DescriptionSolver()
                if solver.available:
                    desc = solver.generate(
                        entity_type="npc",
                        entity_name=request.subject_name,
                        traits=traits,
                        preferences={"max_length": 150},
                        mood=request.mood,  # Mood affects tone selection
                    )
                    return desc
            except ImportError:
                pass

        # Fallback: simple generation
        npc_descriptions = {
            "archer": "Стреляет точнее чем думает",
            "warrior": "Знает как выжить в бою",
            "monk": "Лечит даже когда сам весь в синяках",
            "settler": "Валит дрова и ловит зверя",
            "goblin": "Делает то же что поселенец, но злее",
        }

        base_desc = npc_descriptions.get(
            request.subject_name.lower(),
            f"{request.subject_name} — умеет выживать"
        )

        # Add traits if present
        if traits:
            traits_str = ", ".join(traits)
            return f"{base_desc}. Имеет такие качества: {traits_str}."

        return f"{base_desc}."

    def _generate_faction_description(self, request: DescriptionRequest) -> str:
        """Generate faction description based on context and mood."""
        faction_name = request.subject_name
        faction_kind = (request.faction_kind or "unknown").lower()

        # Try to use OR-Tools solver if available
        if self._use_solver():
            try:
                from description_solver import DescriptionSolver
                solver = DescriptionSolver()
                if solver.available:
                    desc = solver.generate(
                        entity_type="faction",
                        entity_name=faction_name,
                        preferences={"max_length": 150},
                        mood=request.mood,  # Mood affects tone selection
                    )
                    return desc
            except ImportError:
                pass

        # Fallback: simple generation
        kind_desc = {
            "human": "дружная и тактичная",
            "orc": "жестокая и беспощадная",
        }.get(faction_kind, "непредсказуемая")

        return (
            f"'{faction_name}' — {kind_desc} группа выживших. "
            f"Выстояли когда многие сломались."
        )

    def _use_solver(self) -> bool:
        """Check if we should use OR-Tools solver."""
        import os
        return os.getenv("FACTION_AI_USE_SOLVER", "false").lower() == "true"


class DescriptionGenerator:
    def __init__(
        self,
        model_repo: str = DEFAULT_MODEL_REPO,
        model_file: str = DEFAULT_MODEL_FILE,
    ) -> None:
        self.model_repo = model_repo
        self.model_file = model_file
        self.model_id = f"{model_repo}/{model_file}"
        self._lock = Lock()
        self._model = None

    def describe(self, request: DescriptionRequest) -> DescriptionResponse:
        model = self._ensure_model_loaded()
        prompt = self._build_user_prompt(request)
        completion = model(
            _chatml_prompt(DEFAULT_SYSTEM_PROMPT, prompt),
            max_tokens=request.max_new_tokens,
            temperature=0.8,
            top_p=0.9,
            stop=["<|im_end|>"],
        )
        description = _postprocess_description(completion["choices"][0]["text"])
        return DescriptionResponse(description=description, model=self.model_id)

    def stream_describe(self, request: DescriptionRequest) -> Iterator[str]:
        model = self._ensure_model_loaded()
        prompt = self._build_user_prompt(request)
        raw_text = ""
        stream = model(
            _chatml_prompt(DEFAULT_SYSTEM_PROMPT, prompt),
            max_tokens=request.max_new_tokens,
            temperature=0.8,
            top_p=0.9,
            stop=["<|im_end|>"],
            stream=True,
        )
        for chunk in stream:
            delta = chunk["choices"][0]["text"]
            if not delta:
                continue
            raw_text += delta
            yield DescriptionStreamDelta(delta=delta).model_dump_json() + "\n"

        yield (
            DescriptionStreamFinal(
                description=_postprocess_description(raw_text),
                model=self.model_id,
            ).model_dump_json()
            + "\n"
        )

    def is_loaded(self) -> bool:
        return self._model is not None

    def _ensure_model_loaded(self):
        if self._model is not None:
            return self._model

        with self._lock:
            if self._model is not None:
                return self._model

            try:
                from huggingface_hub import hf_hub_download
                from llama_cpp import Llama
            except ImportError as exc:
                raise DescriptionModelUnavailable(
                    "Description model backend is unavailable. Install the service with "
                    "the optional GGUF inference stack."
                ) from exc

            try:
                model_path = _resolve_model_path(
                    hf_hub_download=hf_hub_download,
                    model_repo=self.model_repo,
                    model_file=self.model_file,
                )
                model = Llama(
                    model_path=str(model_path),
                    n_ctx=int(os.getenv("FACTION_AI_DESCRIPTION_N_CTX", "4096")),
                    n_threads=int(os.getenv("FACTION_AI_DESCRIPTION_THREADS", str(max(os.cpu_count() or 1, 1)))),
                    n_threads_batch=int(
                        os.getenv("FACTION_AI_DESCRIPTION_THREADS_BATCH", str(max(os.cpu_count() or 1, 1)))
                    ),
                    n_batch=int(os.getenv("FACTION_AI_DESCRIPTION_N_BATCH", "512")),
                    verbose=False,
                )
            except Exception as exc:
                raise DescriptionModelUnavailable(
                    f"Failed to load GGUF description model '{self.model_id}'."
                ) from exc

            self._model = model
            return model

    def _build_user_prompt(self, request: DescriptionRequest) -> str:
        style_line = {
            "brief": "Напиши 2-3 предложения на русском языке.",
            "flavor": "Напиши один короткий атмосферный абзац на русском языке.",
            "report": "Напиши один короткий абзац в стиле сухого отчёта на русском языке.",
        }[request.writing_style]
        lines = [
            f"Тип субъекта: {request.subject_type}",
            f"Имя субъекта: {request.subject_name}",
        ]
        if request.faction_name:
            lines.append(f"Название фракции: {request.faction_name}")
        if request.faction_kind:
            lines.append(f"Тип фракции: {request.faction_kind}")
        if request.traits:
            lines.append(f"Черты: {', '.join(request.traits)}")
        if request.stats:
            lines.append("Характеристики:")
            for key, value in sorted(request.stats.items()):
                lines.append(f"- {key}: {value}")
        if request.relationships:
            lines.append("Отношения:")
            for key, value in sorted(request.relationships.items()):
                lines.append(f"- {key}: {value}")
        if request.history_events:
            lines.append("История:")
            for event in request.history_events:
                tick_label = f"тик {event.tick}" if event.tick is not None else "тик неизвестен"
                lines.append(f"- {tick_label}: {event.title} [{event.impact}] - {event.details}")
        lines.append(style_line)
        lines.append(
            "Сфокусируйся на том, каким стал этот персонаж или эта фракция из-за перечисленных фактов. Ответь на русском языке."
        )
        return "\n".join(lines)


def _create_generator():
    """Create the appropriate description generator based on environment."""
    if DESCRIPTION_BACKEND == "programmatic":
        return ProgrammaticDescriptionGenerator()
    else:
        # Default to LLM
        return DescriptionGenerator(
            model_repo=os.getenv("FACTION_AI_DESCRIPTION_MODEL_REPO", DEFAULT_MODEL_REPO),
            model_file=os.getenv("FACTION_AI_DESCRIPTION_MODEL_FILE", DEFAULT_MODEL_FILE),
        )


_generator = _create_generator()


def get_description_generator():
    return _generator


def _resolve_model_path(*, hf_hub_download, model_repo: str, model_file: str) -> Path:
    configured_path = os.getenv("FACTION_AI_DESCRIPTION_MODEL_PATH")
    if configured_path:
        return Path(configured_path).expanduser().resolve()
    return Path(
        hf_hub_download(
            repo_id=model_repo,
            filename=model_file,
        )
    )


def _chatml_prompt(system_prompt: str, user_prompt: str) -> str:
    return (
        f"<|im_start|>system\n{system_prompt}<|im_end|>\n"
        f"<|im_start|>user\n{user_prompt}<|im_end|>\n"
        "<|im_start|>assistant\n"
    )


def _postprocess_description(text: str) -> str:
    text = " ".join(text.split()).strip(" \n\t,;:-")
    if not text:
        return text
    if _SENTENCE_END_RE.search(text):
        return text

    trimmed_tail = _trim_dangling_tail(text)
    if trimmed_tail != f"{text}.":
        return trimmed_tail

    trimmed_to_sentence = _trim_to_last_complete_sentence(text)
    if trimmed_to_sentence:
        return trimmed_to_sentence

    return trimmed_tail


def _trim_to_last_complete_sentence(text: str) -> str | None:
    last_end = max(text.rfind("."), text.rfind("!"), text.rfind("?"), text.rfind("…"))
    if last_end >= 0:
        candidate = text[: last_end + 1].strip()
        if candidate:
            return candidate
    return None


def _trim_dangling_tail(text: str) -> str:
    candidate = text
    trimmed = False
    while True:
        last_word_match = None
        for match in _LAST_WORD_RE.finditer(candidate):
            last_word_match = match
        if last_word_match is None:
            break
        last_word = last_word_match.group(0).lower()
        if not _is_bad_terminal_word(last_word):
            break
        candidate = candidate[: last_word_match.start()].rstrip(" ,;:-")
        trimmed = True

    if trimmed:
        if candidate:
            if _SENTENCE_END_RE.search(candidate):
                return candidate
            return f"{candidate}."
        trimmed_to_sentence = _trim_to_last_complete_sentence(candidate)
        if trimmed_to_sentence:
            return trimmed_to_sentence
    return f"{text}."


def _is_bad_terminal_word(word: str) -> bool:
    morph = _get_morph()
    if morph is None:
        return False
    best = morph.parse(word)[0]
    return best.tag.POS in _BAD_TERMINAL_POS


def _get_morph():
    global _MORPH
    if _MORPH is not None:
        return _MORPH
    try:
        from pymorphy3 import MorphAnalyzer
    except ImportError:
        return None
    _MORPH = MorphAnalyzer()
    return _MORPH
