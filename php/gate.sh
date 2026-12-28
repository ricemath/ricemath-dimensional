#!/usr/bin/env bash
# Gate of the PHP package: generator check, build of the C library, lint of each file,
# the test programs and the example of php/README.md.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

echo "== PHP: version and FFI extension"
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')" >&2; exit 1; }
php -d ffi.enable=1 -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo 'the PHP extension ffi is not loaded' >&2; exit 1; }

echo "== PHP: generated files are current"
python3 -I tools/gen_php.py --check
if command -v ruff >/dev/null 2>&1; then
  ruff check --no-cache --config tools/lint/ruff.toml tools/gen_php.py
fi

echo "== PHP: build of the C library"
nice -n 10 cargo build --release --offline --locked -p ricemath-dimensional-capi -j 2
OUT=target/php
mkdir -p "$OUT/vendor"
export RICEMATH_DIMENSIONAL_LIB="$PWD/target/release/libricemath_dimensional_capi.so"
test -f "$RICEMATH_DIMENSIONAL_LIB"

echo "== PHP: syntax of each file"
while IFS= read -r file; do
  php -l "$file" >/dev/null
done < <(find php -name '*.php' | sort)

echo "== PHP: tests"
PHP_RUN=(php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=stderr)
for t in coverage errors loader page replay; do
  "${PHP_RUN[@]}" "php/tests/$t.php"
done

echo "== PHP: the example of php/README.md"
printf '<?php\nrequire %s;\n' "'$PWD/php/tests/bootstrap.php'" > "$OUT/vendor/autoload.php"
awk '/^<!-- example of php\/README.md -->$/ { m=1; next } m && /^```php$/ { b=1; next } b && /^```$/ { exit } b { print }' php/README.md > "$OUT/example.php"
awk '/^<!-- expected output of the example of php\/README.md -->$/ { m=1; next } m && /^```text$/ { b=1; next } b && /^```$/ { exit } b { print }' php/README.md > "$OUT/example.expected"
test -s "$OUT/example.php"
test -s "$OUT/example.expected"
"${PHP_RUN[@]}" "$OUT/example.php" > "$OUT/example.actual"
diff -u "$OUT/example.expected" "$OUT/example.actual"
echo "PHP: gate green"
