"""Write the bridge page pins from the repository registers and run the pinned page writer.

    python tools/build_pages.py
    python tools/build_pages.py --writer target/release/page-writer --check --audit

The pins and the `prose-requests.json` copy register come from `tools/page_content.py`, which
reads the bridge registers. The page is emitted

The pins come from tools/page_content.py, which reads the bridge registers. The page is emitted
only by the pinned family page writer; `--check` refuses a page that is not the writer output of
those pins, and `--audit` checks the family contour contract on the emitted page.
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

from tools import page_content

PINS = ROOT / "site" / "index.pins.json"
PAGE = ROOT / "site" / "index.html"
REQUESTS = ROOT / "prose-requests.json"


def write_pins() -> Path:
    PINS.parent.mkdir(parents=True, exist_ok=True)
    # Byte-for-byte pins: LF on every host, because site/** is kept without text conversion.
    PINS.write_bytes((json.dumps(page_content.landing_pins(), indent=2) + "\n").encode("utf-8"))
    return PINS


def write_requests() -> Path:
    """The copy the page was asked to carry, from the same pins the writer emits."""
    pins = page_content.landing_pins()
    rows = [{"string": text, "source": "site/index.pins.json"} for text in page_content.copy_strings(pins)]
    data = {"schema": "popit.prose-requests/1", "requests": rows}
    REQUESTS.write_bytes((json.dumps(data, indent=2) + "\n").encode("utf-8"))
    return REQUESTS


def run_writer(writer: str, arguments: list[str]) -> bool:
    binary = Path(writer)
    if not binary.is_absolute():
        binary = (ROOT / binary).resolve()
    result = subprocess.run([str(binary), *arguments], capture_output=True, text=True)
    text = result.stdout.strip() or result.stderr.strip()
    try:
        payload = json.loads(text)
    except Exception:
        payload = {"held": False, "raw": text[:400]}
    print(json.dumps(payload, sort_keys=True), flush=True)
    return result.returncode == 0 and bool(payload.get("held"))


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--writer", default="", help="path to the pinned page writer binary")
    parser.add_argument("--check", action="store_true", help="refuse a page that is not the pins output")
    parser.add_argument("--audit", action="store_true", help="audit the emitted page for the family contour")
    args = parser.parse_args(argv)
    pins = write_pins()
    requests = write_requests()
    print(f"page pins: {pins.relative_to(ROOT).as_posix()}", flush=True)
    print(f"prose requests: {requests.relative_to(ROOT).as_posix()}", flush=True)
    if not args.writer:
        if args.check or args.audit:
            raise SystemExit("build-pages-needs-writer: pass --writer")
        return 0
    command = ["page", "--pins", str(pins), "--out", str(PAGE)]
    if args.check:
        command.append("--check")
    ok = run_writer(args.writer, command)
    if args.audit:
        ok = run_writer(args.writer, ["page", "--audit", str(PAGE)]) and ok
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
