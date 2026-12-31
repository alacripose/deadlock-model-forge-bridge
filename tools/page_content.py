"""Bridge page content from the repository's own registers.

The bridge landing page is not authored by hand. This module reads the bridge registers and
returns the page pins that the pinned family page writer emits:

* `site/rows.json` carries the measured rows and their digests.
* `reports/guide-map.json` carries the porter steps and feature anchors.
* `reports/roster.json` carries the family roster count.
* `site/forge-status.json` carries the forge probe result.

The page pins go to `site/index.pins.json`; `tools/build_pages.py` starts the writer.
"""
from __future__ import annotations

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

PAGE_SCHEMA = "deadlock-model-forge-bridge.page/1"
THEME = "#0c0e11"
STYLES = ["contour-theme.css", "controls.css", "bridge.css"]
SCRIPTS = [
    {"src": "contour.js", "module": True},
    {"src": "contour-boot.js", "module": True},
    {"src": "contour-audit.js", "module": True},
    {"src": "forge-gate.js", "module": True},
    {"src": "app.js", "module": True},
]
FORGE_URL = "https://github.com/alacripose/deadlock-model-forge"
BRIDGE_URL = "https://github.com/alacripose/deadlock-model-forge-bridge"


def _register(relative: str) -> dict:
    return json.loads((ROOT / relative).read_text(encoding="utf-8"))


def measured_items() -> list[str]:
    rows = _register("site/rows.json").get("rows", [])
    return [f"{row.get('label', '')} {row.get('value', '')}" for row in rows]


def guide_counts() -> tuple[int, int]:
    guide = _register("reports/guide-map.json")
    return len(guide.get("steps", [])), len(guide.get("features", []))


def roster_counts() -> tuple[int, int]:
    roster = _register("reports/roster.json")
    return int(roster.get("rows", 0)), int(roster.get("absent", 0))


def forge_code() -> str:
    return str(_register("site/forge-status.json").get("code", "forge status unread"))


def copy_strings(pins: dict) -> list[str]:
    """Every drawn copy string the pins carry, in page order, for `prose-requests.json`."""
    strings: list[str] = []

    def add(value) -> None:
        if isinstance(value, str) and value.strip():
            text = value.strip()
            if text not in strings:
                strings.append(text)

    add(pins.get("title"))
    header = pins.get("header", {})
    add(header.get("title"))
    add(header.get("state"))
    for action in header.get("actions", []):
        add(action.get("label"))
        add(action.get("title"))
    for block in pins.get("blocks", []):
        kind = block.get("type")
        if kind in ("paragraph", "heading", "noscript"):
            add(block.get("text"))
        elif kind == "identity":
            add(block.get("heading"))
            for value in block.get("ids", []):
                add(value)
        elif kind == "steps":
            add(block.get("heading"))
            for value in block.get("items", []):
                add(value)
        elif kind == "actions":
            for item in block.get("items", []):
                add(item.get("label"))
        elif kind == "footer":
            for span in block.get("spans", []):
                add(span.get("title"))
                add(span.get("text"))
    return strings


def landing_pins() -> dict:
    steps, features = guide_counts()
    roster_rows, roster_absent = roster_counts()
    return {
        "schema": PAGE_SCHEMA,
        "title": "Model Forge Bridge",
        "theme": THEME,
        "links": [{"rel": "manifest", "href": "./manifest.webmanifest"}],
        "styles": STYLES,
        "header": {
            "title": "Model Forge Bridge",
            "state": "port not started",
            "actions": [
                {
                    "kind": "button",
                    "id": "run",
                    "class": "popit-button surface",
                    "title": "Start a port",
                    "label": "Start a port",
                }
            ],
        },
        "blocks": [
            {"type": "paragraph", "text": "Companion to the forge"},
            {"type": "paragraph", "text": "Requires the forge in the Blender instance"},
            {"type": "paragraph", "text": "Runs the game and the mod through Blender"},
            {
                "type": "identity",
                "heading": "Last run",
                "ids": ["rows"],
            },
            {"type": "paragraph", "text": f"Guide lists {steps} steps and {features} features"},
            {"type": "paragraph", "text": f"Roster holds {roster_rows} projects, {roster_absent} absent"},
            {"type": "paragraph", "text": f"Forge probe reads {forge_code()}"},
            {"type": "steps", "heading": "Measured rows", "items": measured_items()},
            {"type": "heading", "text": "Companion"},
            {"type": "paragraph", "text": "Needs the forge installed in Blender"},
            {
                "type": "actions",
                "items": [
                    {"label": "Forge", "href": FORGE_URL},
                    {"label": "Bridge", "href": BRIDGE_URL},
                ],
            },
            {"type": "footer", "spans": [
                {"id": "forge", "class": "mono", "title": "forge probe", "text": "forge status not read"},
                {"id": "digest", "class": "mono", "title": "digest source", "text": "digests in data"},
            ]},
            {"type": "noscript", "text": "Status needs a script"},
        ],
        "scripts": SCRIPTS,
    }
