#!/usr/bin/env bash
# Gate of the Swift package: generator check, build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
fail() { echo "swift/gate.sh: $*" >&2; exit 1; }

OUT=$PWD/target/swift
LIBDIR=$PWD/target/release
LINK=(-Xlinker -L -Xlinker "$LIBDIR" -Xlinker -rpath -Xlinker "$LIBDIR")
mkdir -p "$OUT"

echo "== Swift: the generated files agree with tools/gen_swift.py"
python3 -I tools/gen_swift.py --check

echo "== Swift: build the C library"
nice -n 10 cargo build --release --offline --locked -p ricemath-dimensional-capi
test -f "$LIBDIR/libricemath_dimensional_capi.so" || fail "the C library was not built"

# The replay data is in tests/fixtures/ in the repository, the same files that the Java test reads.
test -s tests/fixtures/values.tsv || fail "tests/fixtures/values.tsv is missing"
test -s tests/fixtures/values_f32.tsv || fail "tests/fixtures/values_f32.tsv is missing"
test -s tests/fixtures/exact.tsv || fail "tests/fixtures/exact.tsv is missing"

echo "== Swift: build with warnings as errors"
swift build --package-path swift --scratch-path "$OUT" -Xswiftc -warnings-as-errors "${LINK[@]}"

echo "== Swift: tests"
swift test --package-path swift --scratch-path "$OUT" -Xswiftc -warnings-as-errors "${LINK[@]}" 2>&1 | tee "$OUT/test.log"
COUNT=$(grep -E '^[[:space:]]*Executed [0-9]+ tests?, with' "$OUT/test.log" | tail -n 1 | sed -E 's/^[[:space:]]*Executed ([0-9]+) tests?.*/\1/')
test -n "$COUNT" || fail "no XCTest line 'Executed N tests' in the test output"
test "$COUNT" -gt 0 || fail "no test was executed"
if grep -Eq 'Executed [0-9]+ tests?, with [0-9]+ tests? skipped' "$OUT/test.log"; then fail "a test was skipped"; fi
if grep -Eq 'with [1-9][0-9]* failures?' "$OUT/test.log"; then fail "a test failed"; fi
grep -q "error:" "$OUT/test.log" && fail "the test output has an error"
echo "Swift: $COUNT tests executed"

echo "== Swift: the example of swift/README.md"
swift run --package-path swift --scratch-path "$OUT" -Xswiftc -warnings-as-errors "${LINK[@]}" RiceMathDimensionalExample > "$OUT/example.actual"
awk '/^<!-- expected output of swift\/examples\/main.swift -->$/ { marker=1; next } marker && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' swift/README.md > "$OUT/example.expected"
test -s "$OUT/example.expected" || fail "the page has no expected output of the example"
diff -u "$OUT/example.expected" "$OUT/example.actual"
EXAMPLE_ON_PAGE=$(awk '/^## Quick start$/ { quick_start=1; next } quick_start && /^```swift$/ { block=1; next } block && /^```$/ { exit } block { print }' swift/README.md)
test "$EXAMPLE_ON_PAGE" = "$(cat swift/examples/main.swift)" || fail "the example on the page differs from swift/examples/main.swift"
echo "Swift gate passed"
