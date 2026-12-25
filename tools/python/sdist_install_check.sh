#!/usr/bin/env bash
# Usage: sdist_install_check.sh <folder with the .tar.gz> <results file>
# Installs the source package in a new virtual environment with no built C library, then runs the replay.
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
sdist_dir="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
shopt -s nullglob
archives=("$sdist_dir"/*.tar.gz)
shopt -u nullglob
[ "${#archives[@]}" -eq 1 ] || { echo "expected one .tar.gz in $sdist_dir" >&2; exit 1; }
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
unset RICEMATH_DIMENSIONAL_LIB PYTHONPATH
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python"
if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "${archives[0]}"
else
  mkdir "$work/src"
  tar -xzf "${archives[0]}" -C "$work/src"
  (cd "$work/src"/*/ && maturin build --release --offline --out "$work/wheels")
  "$py" -m pip install --quiet --no-deps --no-index --find-links "$work/wheels" pyrmathdimensional
fi
mkdir "$work/run"
cd "$work/run"
package="$("$py" -c 'import importlib.util as u; print(u.find_spec("pyrmathdimensional").submodule_search_locations[0])')"
if [ -e "$package/_lib" ]; then echo "the install holds _lib/" >&2; exit 1; fi
"$py" - <<'PY'
import pyrmathdimensional
from pyrmathdimensional import _native
assert pyrmathdimensional.BACKEND == "pyo3", pyrmathdimensional.BACKEND
assert "_native_pyo3" in _native.LIB._name, _native.LIB._name
PY
RICEMATH_DIMENSIONAL_RESULTS="$results" PYTHONDONTWRITEBYTECODE=1 "$py" -m pytest -q -p no:cacheprovider --rootdir . "$root/python/tests/test_replay.py"
