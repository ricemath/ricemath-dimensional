"""Check that a `before-script-linux` value does not leave the shell in another folder.

The maturin action runs the value in the folder given by `working-directory`. A `cd` that is
not inside a subshell `( ... )` changes that folder for the rest of the shell, so `maturin build`
then runs in the wrong folder. This check fails when a `cd` word of a `before-script-linux`
block stands outside every parenthesis.

Standard library only, no network. Usage:
  python3 -I tools/check_wheels_linux_cd.py [workflow.yml ...]   (default: .github/workflows/*.yml)
  python3 -I tools/check_wheels_linux_cd.py --self-test
"""

import pathlib
import re
import sys

KEY = re.compile(r"^(\s*)before-script-linux:\s*\|\s*$")
# A parenthesis, or a `cd` word that is not part of a longer word or path.
TOKEN = re.compile(r"[()]|(?<![\w$./-])cd(?=\s|$)")
WORKFLOW_DIR = pathlib.Path(".github/workflows")


def blocks(text: str) -> list[tuple[int, list[str]]]:
    """Return (line number of the key, dedented value lines) for each before-script-linux value."""
    lines = text.splitlines()
    found = []
    index = 0
    while index < len(lines):
        match = KEY.match(lines[index])
        if match is None:
            index += 1
            continue
        indent = len(match.group(1))
        start = index + 1
        end = start
        while end < len(lines) and (
            lines[end].strip() == "" or len(lines[end]) - len(lines[end].lstrip()) > indent
        ):
            end += 1
        found.append((index + 1, lines[start:end]))
        index = end
    return found


def cd_outside_subshell(value: list[str]) -> list[int]:
    """Return the 1-based line numbers within the value where a cd stands outside a subshell."""
    depth = 0
    bad = []
    for number, line in enumerate(value, start=1):
        for token in TOKEN.finditer(line):
            text = token.group(0)
            if text == "(":
                depth += 1
            elif text == ")":
                depth = max(0, depth - 1)
            elif depth == 0:
                bad.append(number)
    return bad


def check_text(name: str, text: str) -> list[str]:
    """Return one error per cd outside a subshell; each names the file and the line number."""
    errors = []
    for key_line, value in blocks(text):
        errors.extend(
            f"{name}:{key_line + number}: before-script-linux changes the folder with cd "
            "outside a subshell; wrap the commands in ( ... )"
            for number in cd_outside_subshell(value)
        )
    return errors


BAD = """\
jobs:
  wheels:
    steps:
      - name: build
        with:
          before-script-linux: |
            cd .. &&
            cargo build --locked -p capi --target ${{ matrix.target }} &&
            mkdir -p python/pyrmathdimensional/_lib &&
            cp target/${{ matrix.target }}/release/${{ matrix.library }} python/pyrmathdimensional/_lib/
"""

BAD_AFTER_SUBSHELL = """\
        with:
          before-script-linux: |
            ( true ) && cd ..
            cargo build
"""

GOOD = """\
        with:
          before-script-linux: |
            (
            cd .. &&
            cargo build --locked -p capi --target ${{ matrix.target }} &&
            mkdir -p python/pyrmathdimensional/_lib &&
            cp target/${{ matrix.target }}/release/${{ matrix.library }} python/pyrmathdimensional/_lib/
            )
        args: --release --locked --out ../wheelhouse
"""

NO_CD = """\
        with:
          before-script-linux: |
            cargo build --release
        args: --release
"""


def self_test() -> list[str]:
    """Run the built-in cases; return one message per case that gives the wrong answer."""
    problems = []
    if not check_text("bad.yml", BAD):
        problems.append("the bare cd in before-script-linux was not reported")
    if not check_text("bad2.yml", BAD_AFTER_SUBSHELL):
        problems.append("a cd after a closed subshell was not reported")
    if check_text("good.yml", GOOD):
        problems.append("a cd inside a subshell was reported")
    if check_text("nocd.yml", NO_CD):
        problems.append("a value without cd was reported")
    return problems


def main(argv: list[str]) -> int:
    """Run the self-test, or check the given workflow files (default: all of .github/workflows)."""
    if argv[1:2] == ["--self-test"]:
        problems = self_test()
        for problem in problems:
            print(f"check_wheels_linux_cd: self-test: {problem}", file=sys.stderr)
        if problems:
            return 1
        print("check_wheels_linux_cd: self-test ok")
        return 0
    paths = [pathlib.Path(arg) for arg in argv[1:]]
    if not paths:
        paths = sorted(WORKFLOW_DIR.glob("*.yml")) if WORKFLOW_DIR.is_dir() else []
    errors = []
    for path in paths:
        errors.extend(check_text(str(path), path.read_text(encoding="utf-8")))
    for error in errors:
        print(f"gate: ERROR: {error}", file=sys.stderr)
    if errors:
        return 1
    print("check_wheels_linux_cd: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
