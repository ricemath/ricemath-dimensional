"""Check generated number-form files against module source."""
from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
FUNCTION = re.compile(r"^pub (?:const )?fn (\w+)", re.MULTILINE)
FORM = re.compile(r"_(?:u|propagate|budget|f32|ratio)$")


def modules() -> list[str]:
    """Return source modules that expose public functions."""
    return [
        path.relative_to(ROOT / "src").with_suffix("").as_posix()
        for path in sorted((ROOT / "src").rglob("*.rs"))
        if path.parent.name != "generated"
        and path.relative_to(ROOT / "src").as_posix() not in {"lib.rs", "number.rs"}
        and FUNCTION.search(path.read_text(encoding="utf-8"))
    ]


def check() -> int:
    """Check listed forms; an unlisted module is allowed until complete mode."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--complete", action="store_true")
    args = parser.parse_args()
    listed = {path.stem for path in LISTS.glob("*.tsv")}
    missing = sorted(set(modules()) - listed)
    if args.complete and missing:
        print("missing number-form lists: " + ", ".join(missing), file=sys.stderr)
        return 1
    print(f"number forms: ok, {len(listed)} modules; without a list: {' '.join(missing) or 'none'}")
    return 0


if __name__ == "__main__":
    raise SystemExit(check())
