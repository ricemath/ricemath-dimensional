#!/usr/bin/env python3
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

import re
import sys

TAG_CONDITION = "github.ref_type == 'tag'"
JOB_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
STEP_RE = re.compile(r"^      - ")
USES_RE = re.compile(r"^\s*(?:-\s*)?uses:\s*(\S+)")
SHA_RE = re.compile(r"@[0-9a-f]{40}$")


def job_spans(lines):
    """Return (name, first_line_index, last_line_index_exclusive) for each job."""
    spans = []
    try:
        jobs_at = lines.index("jobs:")
    except ValueError:
        return spans
    starts = []
    for i in range(jobs_at + 1, len(lines)):
        match = JOB_RE.match(lines[i])
        if match:
            starts.append((match.group(1), i))
    for k, (name, start) in enumerate(starts):
        end = starts[k + 1][1] if k + 1 < len(starts) else len(lines)
        spans.append((name, start, end))
    return spans


def step_span(lines, index, job_end):
    """Return the (start, end) line indexes of the step that holds line `index`."""
    start = index
    while start > 0 and not STEP_RE.match(lines[start]):
        start -= 1
    end = start + 1
    while end < job_end and not STEP_RE.match(lines[end]):
        if lines[end].strip() and not lines[end].startswith(" " * 8) and not lines[end].startswith("        "):
            break
        end += 1
    return start, end


def check_text(text, path="npm.yml"):
    """Return a list of (line_number_or_0, message). Empty list means the file passes."""
    lines = text.split("\n")
    errors = []

    # Rule 3: push tag pattern.
    tag_values = None
    for i, line in enumerate(lines):
        match = re.match(r"^\s*tags:\s*\[(.*)\]\s*$", line)
        if match:
            tag_values = [v.strip().strip("'\"") for v in match.group(1).split(",") if v.strip()]
            tag_line = i + 1
            break
    if tag_values != ["npm-v*"]:
        errors.append((tag_line if tag_values is not None else 0,
                       "rule 3: the push tag pattern is not npm-v* (on.push.tags)"))

    # Rule 4: tag/version check.
    has_check = (
        any("package.json" in line for line in lines)
        and any(re.search(r'expected="npm-v\$\(', line) for line in lines)
        and any("!=" in line and "GITHUB_REF_NAME" in line for line in lines)
    )
    if not has_check:
        errors.append((0, "rule 4: the tag/version check is missing "
                          "(npm-v + wasm/js/package.json version)"))

    # Rule 5: pinned actions.
    for i, line in enumerate(lines):
        match = USES_RE.match(line)
        if match and not SHA_RE.search(match.group(1)):
            errors.append((i + 1, "rule 5: action is not pinned by a full 40-character commit sha"))

    # Rules 1 and 2: publish steps.
    spans = job_spans(lines)
    for name, job_start, job_end in spans:
        job_if = ""
        for line in lines[job_start:job_end]:
            if re.match(r"^    if:", line):
                job_if = line
                break
        job_has_env = any(re.match(r"^    environment:\s*npm\s*$", line)
                          for line in lines[job_start:job_end])
        for i in range(job_start, job_end):
            line = lines[i]
            if line.lstrip().startswith("#") or "npm publish" not in line or "--dry-run" in line:
                continue
            step_start, step_end = step_span(lines, i, job_end)
            step_if = ""
            for step_line in lines[step_start:step_end]:
                if re.match(r"^        if:", step_line):
                    step_if = step_line
                    break
            if TAG_CONDITION not in job_if and TAG_CONDITION not in step_if:
                errors.append((i + 1, "rule 1: npm publish without --dry-run can run on "
                                      "workflow_dispatch (job or step needs "
                                      "if: github.ref_type == 'tag')"))
            if not job_has_env:
                errors.append((i + 1, f"rule 2: the publish job '{name}' has no environment: npm"))
    return errors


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


def self_test():
    failures = []

    def expect(label, text, rule):
        found = check_text(text)
        if rule is None:
            if found:
                failures.append(f"{label}: expected no error, got {found}")
        elif not any(rule in message for _, message in found):
            failures.append(f"{label}: expected rule '{rule}', got {found}")
        elif rule is not None and not any(line > 0 for line, message in found if rule in message):
            failures.append(f"{label}: rule '{rule}' has no line number")

    def variant(old, new):
        if old not in GOOD:
            raise AssertionError(f"self-test fixture text not found: {old!r}")
        return GOOD.replace(old, new, 1)

    expect("good file", GOOD, None)
    # Publish step can run on workflow_dispatch: the publish job loses its tag condition.
    expect("dispatch publish",
           variant("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""),
           "rule 1")
    # Publish job without environment npm.
    expect("no environment", variant("    environment: npm\n", ""), "rule 2")
    # Wrong tag pattern.
    expect("tag pattern", variant("tags: ['npm-v*']", "tags: ['v*']"), "rule 3")
    # Tag/version check removed.
    expect("missing tag check",
           variant('          expected="npm-v$(node -p "require(\'./wasm/js/package.json\').version")"\n', ""),
           "rule 4")
    # Action not pinned by sha.
    expect("unpinned action",
           variant("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
                   "actions/checkout@v4"),
           "rule 5")
    if failures:
        for failure in failures:
            print(f"check_npm_workflow self-test FAILED: {failure}", file=sys.stderr)
        return 1
    print("check_npm_workflow self-test: OK")
    return 0


def main(argv):
    if argv[1:] == ["--self-test"]:
        return self_test()
    if len(argv) != 2:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = argv[1]
    with open(path, encoding="utf-8") as handle:
        text = handle.read()
    errors = check_text(text, path)
    for line, message in errors:
        location = f"{path}:{line}" if line else path
        print(f"{location}: {message}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
