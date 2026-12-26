"""Check the checked copy of the shared number crate against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT must match one file of the folder. A missing, extra,
changed or linked file (a symbolic link) is an error that names the file. Standard library only.
"""

import hashlib
import pathlib
import shutil
import sys

DEFAULT = "vendor/generated/num-core"
ROOT = pathlib.Path(__file__).resolve().parent.parent


def listed(snapshot: pathlib.Path) -> dict[str, str]:
    """Return {path: sha256} of the `file` lines of the SNAPSHOT text."""
    found: dict[str, str] = {}
    for line in snapshot.read_text(encoding="utf-8").splitlines():
        if not line.startswith("file "):
            continue
        parts = line.split(" ", 2)
        if len(parts) != 3:
            raise ValueError(f"bad SNAPSHOT line: {line}")
        found[parts[2]] = parts[1]
    return found


def check(folder: pathlib.Path) -> list[str]:
    """Return the list of errors of one folder (empty when it matches its SNAPSHOT)."""
    snapshot = folder / "SNAPSHOT"
    if not snapshot.is_file():
        return [f"{snapshot}: missing"]
    try:
        want = listed(snapshot)
    except ValueError as error:
        return [str(error)]
    errors: list[str] = []
    present: set[str] = set()
    for path in sorted(folder.rglob("*")):
        relative = path.relative_to(folder).as_posix()
        if path.is_symlink():
            errors.append(f"{relative}: linked file")
        elif path.is_file() and relative != "SNAPSHOT":
            present.add(relative)
    for name, digest in sorted(want.items()):
        path = folder / name
        if path.is_symlink():
            continue
        if not path.is_file():
            errors.append(f"{name}: missing")
        elif hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            errors.append(f"{name}: changed")
    for name in sorted(present - set(want)):
        errors.append(f"{name}: extra file")
    return errors


def self_test() -> int:
    """Check that a changed, missing, extra and linked file is refused, on copies below target/."""
    source = ROOT / DEFAULT
    work = ROOT / "target" / "check_core_snapshot"
    if work.exists():
        shutil.rmtree(work)
    work.mkdir(parents=True)
    failures: list[str] = []

    def fresh() -> pathlib.Path:
        copy = work / "copy"
        if copy.exists():
            shutil.rmtree(copy)
        shutil.copytree(source, copy)
        return copy

    def expect(label: str, folder: pathlib.Path, text: str) -> None:
        errors = check(folder)
        if not any(text in error for error in errors):
            failures.append(f"{label}: expected an error naming {text}, got {errors}")

    if check(fresh()):
        failures.append("an unchanged copy was refused")
    copy = fresh()
    target = copy / "src" / "fraction.rs"
    target.write_bytes(target.read_bytes() + b" ")
    expect("changed", copy, "src/fraction.rs: changed")
    copy = fresh()
    (copy / "src" / "rules.rs").unlink()
    expect("missing", copy, "src/rules.rs: missing")
    copy = fresh()
    (copy / "src" / "extra.rs").write_text("// extra\n", encoding="utf-8")
    expect("extra", copy, "src/extra.rs: extra file")
    copy = fresh()
    (copy / "src" / "float.rs").unlink()
    (copy / "src" / "float.rs").symlink_to(copy / "src" / "lib.rs")
    expect("linked", copy, "src/float.rs: linked file")
    shutil.rmtree(work)
    for failure in failures:
        print(f"self-test failed: {failure}", file=sys.stderr)
    return 1 if failures else 0


def main(argv: list[str]) -> int:
    """Run the check on a folder, or the self-test."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) > 1:
        print("usage: check_core_snapshot.py [folder | --self-test]", file=sys.stderr)
        return 2
    folder = pathlib.Path(argv[0]) if argv else ROOT / DEFAULT
    errors = check(folder)
    for error in errors:
        print(f"{folder}: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
