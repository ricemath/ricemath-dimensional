printf '\n== language gates fail when their required tool is missing\n'

BIN="$PWD/target/language-gate-tools/bin"
mkdir -p "$BIN"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$BIN/$name"
done

red=0
for pair in "kotlin/gate.sh:kotlinc" "php/gate.sh:php" "swift/gate.sh:swift" "vb/gate.sh:dotnet"; do
  script=${pair%%:*}
  tool=${pair#*:}
  if output=$(PATH="$BIN" bash "$script" 2>&1); then
    status=0
  else
    status=$?
  fi
  if [ "$status" -ne 1 ] || ! printf '%s\n' "$output" | grep -Fxq "MISSING TOOL: $tool"; then
    printf 'language gate check failed: %s (status %s)\n%s\n' "$script" "$status" "$output" >&2
    red=1
  fi
done

if grep -n 'S[K]IPPED' kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; then
  echo "language gate check failed: skipped-tool text remains" >&2
  red=1
fi

if [ "$red" -ne 0 ]; then
  exit 1
fi
echo "language gates correctly fail when required tools are missing"
