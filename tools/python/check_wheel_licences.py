#!/usr/bin/env python3
"""Check that wheels contain the three root licence files."""

from __future__ import annotations

import sys
import zipfile
from pathlib import Path

LICENCE_FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normalized_line_ends(contents: bytes) -> bytes:
    """Convert CRLF and CR line endings to LF."""
    return contents.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def check_wheels(folder: Path) -> list[str]:
    """Return errors for wheels missing or changing root licence files."""
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        return [f"no .whl files found in {folder}"]

    root_files = {name: normalized_line_ends(Path(name).read_bytes()) for name in LICENCE_FILES}
    errors = []
    for wheel_path in wheels:
        try:
            with zipfile.ZipFile(wheel_path) as wheel:
                members = wheel.namelist()
                for name in LICENCE_FILES:
                    suffix = f".dist-info/licenses/{name}"
                    matches = [member for member in members if member.endswith(suffix)]
                    if len(matches) != 1:
                        errors.append(f"{wheel_path}: expected one {suffix}, found {len(matches)}")
                    elif normalized_line_ends(wheel.read(matches[0])) != root_files[name]:
                        errors.append(f"{wheel_path}: {name} differs from root file")
        except (OSError, zipfile.BadZipFile) as error:
            errors.append(f"{wheel_path}: cannot read wheel: {error}")
    return errors


def main(argv: list[str]) -> int:
    """Run the wheel licence check for one folder argument."""
    if len(argv) != 2:
        print(f"usage: {argv[0]} FOLDER", file=sys.stderr)
        return 2
    errors = check_wheels(Path(argv[1]))
    if errors:
        for error in errors:
            print(error, file=sys.stderr)
        return 1
    print(f"checked wheels in {argv[1]}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
