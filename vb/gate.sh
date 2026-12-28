#!/usr/bin/env bash
# Gate of the Visual Basic package: build, tests and the example of vb/README.md.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

VB_OUT=target/vb
mkdir -p "$VB_OUT/nosrc"

echo "== Visual Basic: build the C library"
cargo build --release --offline --locked -p ricemath-dimensional-capi
VB_LIB="$PWD/target/release/libricemath_dimensional_capi.so"
test -f "$VB_LIB"

echo "== Visual Basic: restore with no package source, build with warnings as errors"
for proj in vb/example/Example.vbproj vb/tests/RiceMath.Dimensional.Vb.Tests.vbproj; do
  dotnet restore "$proj" -p:RestoreSources="$PWD/$VB_OUT/nosrc"
  dotnet build "$proj" -c Release --no-restore -warnaserror
done

echo "== Visual Basic: tests (replay data is read from the repository by the test program)"
RICEMATH_DIMENSIONAL_LIB="$VB_LIB" dotnet "$VB_OUT/bin/RiceMath.Dimensional.Vb.Tests/RiceMath.Dimensional.Vb.Tests.dll" "$PWD"

echo "== Visual Basic: the example of vb/README.md"
awk '/^<!-- expected output of vb\/example\/Program.vb -->$/ { marker=1; next } marker && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' vb/README.md > "$VB_OUT/example.expected"
test -s "$VB_OUT/example.expected"
awk '/^```vb$/ { block=1; next } block && /^```$/ { exit } block { print }' vb/README.md > "$VB_OUT/example.page.vb"
diff -u "$VB_OUT/example.page.vb" vb/example/Program.vb
RICEMATH_DIMENSIONAL_LIB="$VB_LIB" dotnet "$VB_OUT/bin/Example/Example.dll" > "$VB_OUT/example.actual"
diff -u "$VB_OUT/example.expected" "$VB_OUT/example.actual"
echo "Visual Basic: gate passed"
