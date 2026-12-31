"""Fetch and build the pinned family page writer for the bridge site.

The writer is `src/page.rs` of alacripose/orchestration-devkit at the pin in
tools/page_writer/PIN.json, the page writer the Basement Chat PWA uses. Nothing from the
writer is copied into this repository. Each run downloads the pinned file, verifies its LF
SHA-256 and line count, writes a small wrapper crate under artifacts/page-writer, and builds
the page route with the small Rust profile and one shared target directory.

    python tools/fetch_page_writer.py --build
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import pathlib
import shutil
import subprocess
import sys
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[1]
PIN = ROOT / "tools" / "page_writer" / "PIN.json"
WRAPPER = ROOT / "tools" / "page_writer" / "main.rs"
CRATE = ROOT / "artifacts" / "page-writer"
TARGET = ROOT / "target"


def pin() -> dict:
    return json.loads(PIN.read_text(encoding="utf-8"))


def fetch(info: dict) -> bytes:
    url = (f"https://raw.githubusercontent.com/alacripose/orchestration-devkit/"
           f"{info['commit']}/{info['file']}")
    request = urllib.request.Request(url, headers={"User-Agent": "bridge-page-writer"})
    with urllib.request.urlopen(request, timeout=60) as answer:
        source = answer.read()
    normalized = source.replace(b"\r\n", b"\n")
    digest = hashlib.sha256(normalized).hexdigest()
    if digest != info["sha256_lf"]:
        raise SystemExit(f"page-writer-pin-refused: sha256 {digest} does not match {info['sha256_lf']}")
    lines = len(normalized.decode("utf-8").splitlines())
    if lines != info["lines"]:
        raise SystemExit(f"page-writer-pin-refused: {lines} lines does not match {info['lines']}")
    return normalized


def prepare() -> pathlib.Path:
    info = pin()
    source = fetch(info)
    (CRATE / "src").mkdir(parents=True, exist_ok=True)
    (CRATE / "src" / "page.rs").write_bytes(source)
    shutil.copyfile(WRAPPER, CRATE / "src" / "main.rs")
    (CRATE / "Cargo.toml").write_text(
        "[package]\n"
        "name = \"page-writer\"\n"
        "version = \"0.1.0\"\n"
        "edition = \"2021\"\n"
        "description = \"Pinned family page writer source from alacripose/orchestration-devkit, with the page route only\"\n"
        "license = \"MIT\"\n\n"
        "[[bin]]\n"
        "name = \"page-writer\"\n"
        "path = \"src/main.rs\"\n\n"
        "[dependencies]\n"
        "serde_json = \"1\"\n"
        "blake3 = \"1\"\n\n"
        "[profile.release]\n"
        "opt-level = 2\n"
        "debug = 0\n"
        "strip = \"symbols\"\n"
        "incremental = false\n",
        encoding="utf-8",
    )
    print(f"page writer source: {info['repository']} @ {info['commit']} {info['file']} sha256 {info['sha256_lf']}")
    print(f"prepared {CRATE.relative_to(ROOT).as_posix()}")
    return CRATE / "Cargo.toml"


def build() -> pathlib.Path:
    manifest = prepare()
    env = dict(os.environ)
    env.update({
        "CARGO_PROFILE_RELEASE_DEBUG": "0",
        "CARGO_PROFILE_RELEASE_STRIP": "symbols",
        "CARGO_INCREMENTAL": "0",
        "CARGO_TARGET_DIR": str(TARGET),
    })
    result = subprocess.run(
        ["cargo", "build", "--release", "--manifest-path", str(manifest)],
        cwd=ROOT, env=env, check=False,
    )
    if result.returncode != 0:
        raise SystemExit(f"page-writer-build-refused: cargo exited {result.returncode}")
    binary = TARGET / "release" / ("page-writer.exe" if os.name == "nt" else "page-writer")
    print(f"page writer binary: {binary}")
    return binary


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--build", action="store_true", help="build the page writer after fetching")
    args = parser.parse_args(argv)
    if args.build:
        build()
    else:
        prepare()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
