#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, build, four tests and the example of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { echo "kotlin/gate.sh: $*" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || fail "javac is not installed"
command -v java >/dev/null 2>&1 || fail "java is not installed"
KOTLINC_REAL=$(readlink -f "$(command -v kotlinc)")
STDLIB="$(dirname "$KOTLINC_REAL")/../lib/kotlin-stdlib.jar"
test -f "$STDLIB" || fail "kotlin-stdlib.jar is not in ../lib beside $KOTLINC_REAL"

OUT=target/kotlin
LIB=$PWD/target/release/libricemath_dimensional_capi.so
mkdir -p "$OUT"

echo "== Kotlin: the generated files agree with tools/gen_kotlin.py"
python3 -I tools/gen_kotlin.py --check

echo "== Kotlin: build the C library"
nice -n 10 cargo build --release --offline --locked -p ricemath-dimensional-capi
test -f "$LIB" || fail "the C library was not built"

echo "== Kotlin: compile the Java sources and the Kotlin package"
javac --release 22 -d "$OUT/java" $(find java/src/main -name '*.java' | sort)
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/classes" \
  $(find kotlin/src/main -name '*.kt' | sort)
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/classes" -d "$OUT/test-classes" \
  $(find kotlin/src/test -name '*.kt' | sort)
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/classes" -d "$OUT/example" kotlin/examples/Example.kt

CP="$OUT/java:$OUT/classes:$OUT/test-classes:$STDLIB"
JAVA_RUN="java --enable-native-access=ALL-UNNAMED -Dricemath.dimensional.lib=$LIB"

echo "== Kotlin: tests"
for t in coverage replay errors page; do
  $JAVA_RUN -cp "$CP" TestMainKt "$t" .
done

echo "== Kotlin: the example of kotlin/README.md"
$JAVA_RUN -cp "$OUT/java:$OUT/classes:$OUT/example:$STDLIB" ExampleKt > "$OUT/example.actual"
awk '/^<!-- expected output of kotlin\/examples\/Example.kt -->$/ { marker=1; next } marker && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' kotlin/README.md > "$OUT/example.expected"
test -s "$OUT/example.expected" || fail "the page has no expected output of the example"
diff -u "$OUT/example.expected" "$OUT/example.actual"
EXAMPLE_ON_PAGE=$(awk '/^```kotlin$/ { block=1; next } block && /^```$/ { exit } block { print }' kotlin/README.md)
test "$EXAMPLE_ON_PAGE" = "$(cat kotlin/examples/Example.kt)" || fail "the example on the page differs from kotlin/examples/Example.kt"
echo "Kotlin gate passed"
