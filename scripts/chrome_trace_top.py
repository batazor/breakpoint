#!/usr/bin/env python3
"""Топ по длительности из Chrome tracing JSON (Bevy `TRACE_CHROME`, Perfetto)."""
from __future__ import annotations

import json
import sys
from pathlib import Path


def main() -> None:
    path = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("target/breakpoint_chrome_trace.json")
    raw = json.loads(path.read_text())
    if isinstance(raw, dict) and "traceEvents" in raw:
        events = raw["traceEvents"]
    elif isinstance(raw, list):
        events = raw
    else:
        print("Unknown trace format", file=sys.stderr)
        sys.exit(1)

    spans: list[tuple[float, str]] = []
    for e in events:
        if e.get("ph") != "X":
            continue
        dur = e.get("dur")
        if dur is None:
            continue
        name = e.get("name", "?")
        spans.append((float(dur), str(name)))

    spans.sort(reverse=True)
    print(f"# {path} — top {min(50, len(spans))} spans by duration (µs)")
    for dur, name in spans[:50]:
        print(f"{dur / 1000.0:8.2f} ms\t{name}")


if __name__ == "__main__":
    main()
