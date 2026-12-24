#!/usr/bin/env bash
# Run from the repository root. Keep all build products under target/ada.
set -euo pipefail
export RICEMATH_ADA_OBJ="$PWD/target/ada"
step() { printf '\n== %s\n' "$*"; }
skip() { printf 'SKIPPED: %s\n' "$1"; }

build_ready=false
if command -v gprbuild >/dev/null 2>&1 && command -v gnat >/dev/null 2>&1; then
  build_ready=true
fi

step "Ada: build with warnings as errors (ada/)"
if "$build_ready"; then
  (cd ada && gprbuild -P ricemath_dimensional.gpr -p -q -j2)
else skip gprbuild; fi

step "Ada: gnatformat --check"
if "$build_ready" && command -v gnatformat >/dev/null 2>&1; then
  (cd ada && gnatformat --check -P ricemath_dimensional.gpr)
  gnatformat --no-project --check ada/tests/test_runner.adb
else skip gnatformat; fi

step "Ada: gnatcheck"
if "$build_ready" && command -v gnatcheck >/dev/null 2>&1; then
  (cd ada && gnatcheck -P ricemath_dimensional.gpr)
else skip gnatcheck; fi

step "Ada: gnatprove level 2, silver, on the SPARK units"
if "$build_ready" && command -v gnatprove >/dev/null 2>&1; then
  (cd ada && gnatprove -P ricemath_dimensional.gpr --level=2 --mode=prove -j2 --warnings=error)
else skip gnatprove; fi

step "Ada: AUnit tests for Float and Long_Float"
if ! "$build_ready"; then
  skip gprbuild
else
  mkdir -p "$RICEMATH_ADA_OBJ/tests"
  if ! command -v gprls >/dev/null 2>&1 ||
     ! gprls -s -U -P ada/tests/ricemath_dimensional_tests.gpr >/dev/null 2>&1; then
    skip aunit
    exit 0
  fi
  (cd ada/tests && gprbuild -P ricemath_dimensional_tests.gpr -p -q -j2)
  (cd ada && "$RICEMATH_ADA_OBJ/tests/test_runner")
  (cd ada && "$RICEMATH_ADA_OBJ/tests/literal_calls")
  (cd ada && "$RICEMATH_ADA_OBJ/tests/measured_tests")
fi
