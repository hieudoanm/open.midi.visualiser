#!/usr/bin/env python3
"""Headless visual captures for Open MIDI Visualiser.

Rune's --snap renders the view tree offscreen, so this needs no windowing or
Screen Recording permission. Build first with `cargo build -p open-midi-visualiser`.
"""

import argparse
import os
import subprocess
import sys
from pathlib import Path

APP_DIR = Path(__file__).resolve().parent.parent
SHOTS = Path(__file__).resolve().parent / "screenshots"
REPO_ROOT = APP_DIR.parents[3]
BINARY = REPO_ROOT / "target" / "debug" / "open-midi-visualiser"
SIZE = "1100x680"


def run(binary: Path, theme: str) -> bool:
    env = dict(os.environ)
    env["RUNE_THEME"] = theme
    out = SHOTS / theme / "01-visualiser.png"
    out.parent.mkdir(parents=True, exist_ok=True)
    cmd = [str(binary), "--snap", str(out), "--at", "3", "--size", SIZE, "--scale", "2"]
    proc = subprocess.run(cmd, env=env, capture_output=True, text=True, timeout=120)
    if proc.returncode != 0 or not out.exists():
        print(f"FAIL {theme}: rc={proc.returncode}\n{proc.stderr[-1000:]}")
        return False
    print(f"shot {out}")
    return True


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--theme", choices=["light", "dark", "both"], default="both")
    args = parser.parse_args()
    if not BINARY.exists():
        sys.exit(f"error: no binary at {BINARY}; run `cargo build -p open-midi-visualiser` first")
    themes = ["light", "dark"] if args.theme == "both" else [args.theme]
    results = [run(BINARY, theme) for theme in themes]
    print(f"\n{'PASS' if all(results) else 'FAIL'}: {sum(results)}/{len(results)} captures")
    return 0 if all(results) else 1


if __name__ == "__main__":
    raise SystemExit(main())
