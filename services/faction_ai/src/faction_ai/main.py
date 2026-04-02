from __future__ import annotations

from fastapi import Depends, FastAPI, HTTPException
from fastapi.responses import StreamingResponse

from .description_generator import (
    DescriptionGenerator,
    DescriptionModelUnavailable,
    get_description_generator,
)
from .models import (
    DescriptionRequest,
    DescriptionResponse,
    FactionSnapshot,
    PlanResponse,
    SchedulePlanResponse,
)
from .planner import build_plan, build_schedule_plan

app = FastAPI(
    title="breakpoint-2d faction AI",
    version="0.1.0",
    description="OR-Tools backed faction-level planning service.",
)


@app.get("/health")
def health(generator: DescriptionGenerator = Depends(get_description_generator)) -> dict[str, str | bool]:
    return {"status": "ok", "description_model_loaded": generator.is_loaded()}


@app.post("/plan", response_model=PlanResponse)
def plan(snapshot: FactionSnapshot) -> PlanResponse:
    return build_plan(snapshot)


@app.post("/schedule_plan", response_model=SchedulePlanResponse)
def schedule_plan(snapshot: FactionSnapshot) -> SchedulePlanResponse:
    return build_schedule_plan(snapshot)


@app.post("/describe", response_model=DescriptionResponse)
def describe(
    payload: DescriptionRequest,
    generator: DescriptionGenerator = Depends(get_description_generator),
) -> DescriptionResponse:
    try:
        return generator.describe(payload)
    except DescriptionModelUnavailable as exc:
        raise HTTPException(status_code=503, detail=str(exc)) from exc


@app.post("/describe_stream")
def describe_stream(
    payload: DescriptionRequest,
    generator: DescriptionGenerator = Depends(get_description_generator),
) -> StreamingResponse:
    try:
        stream = generator.stream_describe(payload)
    except DescriptionModelUnavailable as exc:
        raise HTTPException(status_code=503, detail=str(exc)) from exc
    return StreamingResponse(stream, media_type="application/x-ndjson")
