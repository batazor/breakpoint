from __future__ import annotations

import os
from threading import Lock
from pathlib import Path

from .models import DescriptionRequest, DescriptionResponse

DEFAULT_MODEL_REPO = "Qwen/Qwen2.5-0.5B-Instruct-GGUF"
DEFAULT_MODEL_FILE = "qwen2.5-0.5b-instruct-q5_k_m.gguf"
DEFAULT_SYSTEM_PROMPT = (
    "You write compact in-game descriptions for factions and NPCs. "
    "Base the text on the supplied stats, traits, relationships, and event history. "
    "Stay grounded in the input, avoid inventing facts, and write in a vivid but concise style."
)


class DescriptionModelUnavailable(RuntimeError):
    pass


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
        description = completion["choices"][0]["text"].strip()
        return DescriptionResponse(description=description, model=self.model_id)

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
            "brief": "Write 2-3 sentences.",
            "flavor": "Write one short atmospheric paragraph.",
            "report": "Write a concise report-style paragraph.",
        }[request.writing_style]
        lines = [
            f"Subject type: {request.subject_type}",
            f"Subject name: {request.subject_name}",
        ]
        if request.faction_name:
            lines.append(f"Faction name: {request.faction_name}")
        if request.faction_kind:
            lines.append(f"Faction kind: {request.faction_kind}")
        if request.traits:
            lines.append(f"Traits: {', '.join(request.traits)}")
        if request.stats:
            lines.append("Stats:")
            for key, value in sorted(request.stats.items()):
                lines.append(f"- {key}: {value}")
        if request.relationships:
            lines.append("Relationships:")
            for key, value in sorted(request.relationships.items()):
                lines.append(f"- {key}: {value}")
        if request.history_events:
            lines.append("History:")
            for event in request.history_events:
                tick_label = f"tick {event.tick}" if event.tick is not None else "tick unknown"
                lines.append(f"- {tick_label}: {event.title} [{event.impact}] - {event.details}")
        lines.append(style_line)
        lines.append("Focus on what kind of character or faction this has become because of those facts.")
        return "\n".join(lines)


_generator = DescriptionGenerator(
    model_repo=os.getenv("FACTION_AI_DESCRIPTION_MODEL_REPO", DEFAULT_MODEL_REPO),
    model_file=os.getenv("FACTION_AI_DESCRIPTION_MODEL_FILE", DEFAULT_MODEL_FILE),
)


def get_description_generator() -> DescriptionGenerator:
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
