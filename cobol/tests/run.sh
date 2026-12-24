#!/bin/sh
# Build the C library, then build and run every COBOL test of cobol/tests with cobc.
# The tests link the static library and then the shared library. Run from the repository root.
set -eu
cobc --version | head -1
cargo build --offline --locked --release -p ricemath-dimensional-capi
out=target/cobol
mkdir -p "$out"
python3 -I cobol/tools/gen_dispatch.py
python3 -I cobol/tools/make_cases.py f64 "$out/cases_f64.txt"
python3 -I cobol/tools/make_cases.py f32 "$out/cases_f32.txt"
python3 -I cobol/tools/make_array_cases.py "$out/cases_array.txt"
static_lib=target/release/libricemath_dimensional_capi.a
for test in replay api arrays; do
  cobc -x -free -Wall -I cobol/copy -I cobol/tests -o "$out/$test-static" "cobol/tests/$test.cob" \
    "$static_lib" -fstatic-call -ldl -lpthread -lm -Q -Wl,--export-dynamic
  cobc -x -free -Wall -I cobol/copy -I cobol/tests -o "$out/$test-shared" "cobol/tests/$test.cob" \
    -fstatic-call -L target/release -lricemath_dimensional_capi -lm
done
for program in cobol/tests/measured.cob cobol/examples/notes.cob cobol/examples/pigroup.cob; do
  cobc -x -free -Wall -I cobol/copy -I cobol/tests -o "$out/$(basename "$program" .cob)" "$program" \
    "$static_lib" -fstatic-call -ldl -lpthread -lm -Q -Wl,--export-dynamic
  "$out/$(basename "$program" .cob)"
done
for link in static shared; do
  export LD_LIBRARY_PATH=target/release
  "$out/replay-$link" f64 "$out/cases_f64.txt"
  "$out/replay-$link" f32 "$out/cases_f32.txt"
  "$out/api-$link"
  "$out/arrays-$link" "$out/cases_array.txt"
done
echo "COBOL tests passed"
