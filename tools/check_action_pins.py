"""Check the action pins of the GitHub workflow files.

Two rules: no workflow may pin pypa/gh-action-pypi-publish to the commit aef6c9b6
(it does not exist in that repository), and every `uses: owner/repo@<ref>` line must pin a
40-character lowercase hex commit.
Standard library only, no network.
Run with --self-test to check that the bad pin, a short sha and a correct file are judged right.
"""

import pathlib
import re
import sys

BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*([^\s#]+)")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")
WORKFLOW_DIR = pathlib.Path(".github/workflows")


def check_text(name: str, text: str) -> list[str]:
    """Return one error per bad line; each names the file and the line number."""
    errors = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PYPI_PIN in line:
            errors.append(f"{name}:{number}: pins {BAD_PYPI_PIN}, a commit that does not exist")
        found = USES.match(line)
        if found is None or "@" not in found.group(1):
            continue
        ref = found.group(1).rsplit("@", 1)[1]
        if not FULL_SHA.match(ref):
            errors.append(
                f"{name}:{number}: action ref {ref!r} is not a 40-character lowercase sha"
            )
    return errors


def self_test() -> list[str]:
    """Return the failures of the built-in cases; an empty list means all pass."""
    failures = []
    bad = f"        uses: {BAD_PYPI_PIN} # v1.14.3\n"
    short = "      - uses: actions/checkout@3d3c42e5\n"
    good = (
        "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n"
        "        uses: pypa/gh-action-pypi-publish"
        "@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
    )
    if not check_text("bad.yml", bad):
        failures.append("the old pypi pin was not rejected")
    if not check_text("short.yml", short):
        failures.append("a short sha was not rejected")
    if check_text("good.yml", good):
        failures.append("a correct file was rejected")
    return failures


def main(argv: list[str]) -> int:
    """Run the self-test or check every workflow file under .github/workflows."""
    if "--self-test" in argv:
        failures = self_test()
        for failure in failures:
            print(f"check_action_pins: self-test: {failure}", file=sys.stderr)
        return 1 if failures else 0
    errors = []
    for path in sorted(WORKFLOW_DIR.glob("*.yml")) + sorted(WORKFLOW_DIR.glob("*.yaml")):
        errors += check_text(str(path), path.read_text(encoding="utf-8"))
    for error in errors:
        print(f"check_action_pins: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
