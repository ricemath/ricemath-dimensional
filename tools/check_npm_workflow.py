"""Check .github/workflows/npm.yml (standard library only).

Rules:
  1. A step that runs `npm publish` without `--dry-run` must sit in a job or step whose
     condition requires github.ref_type == 'tag', so it cannot run on workflow_dispatch.
  2. The job that publishes must name `environment: npm`.
  3. The push tag pattern must be exactly npm-v*.
  4. A tag/version check must compare the tag with npm-v + the wasm/js/package.json version.
  5. Every `uses:` action must pin a full 40-character commit sha.

Usage:
  python3 -I tools/check_npm_workflow.py FILE
  python3 -I tools/check_npm_workflow.py --self-test
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

TAG_CONDITION = "github.ref_type == 'tag'"
PUBLISH_RE = re.compile(r"\bnpm publish\b")
JOB_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
STEP_RE = re.compile(r"^      - ")
TAGS_RE = re.compile(r"^\s*tags:\s*\[(.*)\]\s*$")
USES_RE = re.compile(r"^\s*(?:-\s*)?uses:\s*(\S+)")
SHA_RE = re.compile(r"@[0-9a-f]{40}$")
VERSION_LINE_RE = re.compile(r'expected="npm-v\$\(')

Finding = tuple[int, str]


def _job_spans(lines: list[str]) -> list[tuple[str, int, int]]:
    """Return (name, first line, end line) for each job under jobs:."""
    if "jobs:" not in lines:
        return []
    first = lines.index("jobs:") + 1
    starts = []
    for index in range(first, len(lines)):
        match = JOB_RE.match(lines[index])
        if match:
            starts.append((match.group(1), index))
    spans = []
    for position, (name, start) in enumerate(starts):
        end = starts[position + 1][1] if position + 1 < len(starts) else len(lines)
        spans.append((name, start, end))
    return spans


def _step_start(lines: list[str], index: int, job_start: int) -> int:
    """Return the line index where the step that holds `index` starts."""
    current = index
    while current > job_start and not STEP_RE.match(lines[current]):
        current -= 1
    return current


def _step_end(lines: list[str], index: int, job_end: int) -> int:
    """Return the line index where the step that holds `index` ends."""
    for current in range(index + 1, job_end):
        if STEP_RE.match(lines[current]):
            return current
    return job_end


def _tag_pattern_errors(lines: list[str]) -> list[Finding]:
    """Rule 3: the push tag pattern must be exactly npm-v*."""
    for index, line in enumerate(lines):
        match = TAGS_RE.match(line)
        if match:
            values = [v.strip().strip("'\"") for v in match.group(1).split(",") if v.strip()]
            if values == ["npm-v*"]:
                return []
            return [(index + 1, "rule 3: the push tag pattern is not npm-v* (on.push.tags)")]
    return [(0, "rule 3: no push tag pattern found (on.push.tags)")]


def _version_check_errors(lines: list[str]) -> list[Finding]:
    """Rule 4: the tag must be compared with npm-v + the package.json version."""
    has_check = (
        any("package.json" in line for line in lines)
        and any(VERSION_LINE_RE.search(line) for line in lines)
        and any("!=" in line and "GITHUB_REF_NAME" in line for line in lines)
    )
    if has_check:
        return []
    message = "rule 4: the tag/version check is missing (npm-v + wasm/js/package.json version)"
    return [(0, message)]


def _pin_errors(lines: list[str]) -> list[Finding]:
    """Rule 5: every uses: action must pin a full 40-character commit sha."""
    errors = []
    for index, line in enumerate(lines):
        match = USES_RE.match(line)
        if match and not SHA_RE.search(match.group(1)):
            message = "rule 5: action is not pinned by a full 40-character commit sha"
            errors.append((index + 1, message))
    return errors


def _publish_errors(lines: list[str]) -> list[Finding]:
    """Rules 1 and 2: each npm publish needs a tag gate and the npm environment."""
    errors = []
    for name, job_start, job_end in _job_spans(lines):
        job_block = lines[job_start:job_end]
        job_gated = any(
            line.startswith("    if:") and TAG_CONDITION in line for line in job_block
        )
        job_has_env = any(line.rstrip() == "    environment: npm" for line in job_block)
        for index in range(job_start, job_end):
            line = lines[index]
            if line.lstrip().startswith("#") or not PUBLISH_RE.search(line):
                continue
            if "--dry-run" in line:
                continue
            start = _step_start(lines, index, job_start)
            end = _step_end(lines, index, job_end)
            step_gated = any(
                line_in_step.startswith("        if:") and TAG_CONDITION in line_in_step
                for line_in_step in lines[start:end]
            )
            if not job_gated and not step_gated:
                message = (
                    "rule 1: npm publish without --dry-run can run on workflow_dispatch "
                    "(job or step needs if: github.ref_type == 'tag')"
                )
                errors.append((index + 1, message))
            if not job_has_env:
                message = f"rule 2: the publish job '{name}' has no environment: npm"
                errors.append((index + 1, message))
    return errors


def check_text(text: str) -> list[Finding]:
    """Return (line, message) findings. An empty list means the file passes."""
    lines = text.split("\n")
    return (
        _tag_pattern_errors(lines)
        + _version_check_errors(lines)
        + _pin_errors(lines)
        + _publish_errors(lines)
    )


GOOD = """name: npm

on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:

permissions:
  contents: read

jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag matches the package version
        if: github.ref_type == 'tag'
        run: |
          expected="npm-v$(node -p "require('./wasm/js/package.json').version")"
          if [ "$GITHUB_REF_NAME" != "$expected" ]; then
            exit 1
          fi
      - name: Dry run (manual run only)
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public

  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag matches the package version
        run: |
          expected="npm-v$(node -p "require('./wasm/js/package.json').version")"
          if [ "$GITHUB_REF_NAME" != "$expected" ]; then
            exit 1
          fi
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""

# Each case: (label, text to replace, replacement, rule that must fire; None = no finding).
CASES = [
    ("dispatch publish",
     "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", "",
     "rule 1"),
    ("no environment", "    environment: npm\n", "", "rule 2"),
    ("tag pattern", "tags: ['npm-v*']", "tags: ['v*']", "rule 3"),
    ("missing tag check",
     '          expected="npm-v$(node -p "require(\'./wasm/js/package.json\').version")"\n',
     "", "rule 4"),
    ("unpinned action",
     "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
     "actions/checkout@v4", "rule 5"),
]


def _variant(old: str, new: str) -> str:
    """Return GOOD with one replacement; fail loudly if the fixture text moved."""
    if old not in GOOD:
        message = f"self-test fixture text not found: {old!r}"
        raise AssertionError(message)
    return GOOD.replace(old, new)


def self_test() -> int:
    """Check the good file passes and each rule fails on its own bad variant."""
    failures = []
    good_found = check_text(GOOD)
    if good_found:
        failures.append(f"good file: expected no error, got {good_found}")
    for label, old, new, rule in CASES:
        found = check_text(_variant(old, new))
        if not any(rule in message for _, message in found):
            failures.append(f"{label}: expected rule '{rule}', got {found}")
    if failures:
        for failure in failures:
            print(f"check_npm_workflow self-test FAILED: {failure}", file=sys.stderr)
        return 1
    print("check_npm_workflow self-test: OK")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test, or check the workflow file named on the command line."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    if len(argv) != 2:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = argv[1]
    text = Path(path).read_text(encoding="utf-8")
    errors = check_text(text)
    for line, message in errors:
        location = f"{path}:{line}" if line else path
        print(f"{location}: {message}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
