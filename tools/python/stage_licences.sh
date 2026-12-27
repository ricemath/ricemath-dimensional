#!/usr/bin/env bash
set -euo pipefail

for file in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [[ ! -f "$file" ]]; then
    printf 'missing root licence file: %s\n' "$file" >&2
    exit 1
  fi
done

cp LICENSE-MIT LICENSE-APACHE NOTICE python/
