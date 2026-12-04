#!/usr/bin/env python3
"""Vendor beUI components into the Astro app.

beUI ships its components through the shadcn registry, so the source is copied
into the project instead of installed as a package. This script follows the
registry format documented at https://beui.dev/docs/ai-agents: fetch
https://beui.dev/r/<slug>, then write every file it lists.

Usage:
    python3 scripts/install-beui.py            # fetch + write
    python3 scripts/install-beui.py --check    # report missing files only

Only the components the landing page actually uses are vendored. Preview files
(`components/previews/**`) belong to the beUI website and are skipped.
"""

from __future__ import annotations

import json
import sys
import urllib.request
from pathlib import Path

SLUGS = ["button-base", "tabs", "tooltip", "bouncy-accordion", "animated-number"]

ROOT = Path(__file__).resolve().parent.parent  # web/
SRC = ROOT / "src"

SKIP_PREFIXES = ("components/previews/",)


def fetch(slug: str) -> dict:
    with urllib.request.urlopen(f"https://beui.dev/r/{slug}", timeout=30) as res:
        return json.load(res)


def main() -> int:
    check_only = "--check" in sys.argv
    missing: list[str] = []

    for slug in SLUGS:
        try:
            item = fetch(slug)
        except Exception as error:  # offline: keep what is already vendored
            print(f"! {slug}: cannot reach registry ({error})")
            continue

        for file in item.get("files", []):
            path = file.get("path", "")
            if not path or path.startswith(SKIP_PREFIXES):
                continue
            target = SRC / path
            if target.exists():
                continue
            if check_only:
                missing.append(path)
                continue
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(file.get("content") or "", encoding="utf-8")
            print(f"+ src/{path}")

        deps = item.get("dependencies") or []
        if deps:
            print(f"  {slug} needs: {' '.join(deps)}")

    if check_only and missing:
        print("missing:", *missing, sep="\n  ")
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
