#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

for tool in c++ cargo cc clang-tidy cppcheck g++ gcc dotnet go gofumpt goimports golangci-lint java javac javadoc \
  mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy podchecker \
  prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
require_tool R
require_tool Rscript
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
node --input-type=module <<'WORKFLOW_PINS'
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const directory = '.github/workflows';
const pin = /^\s*(?:-\s*)?uses:\s+[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)*@[a-fA-F0-9]{40} # \S+\s*$/;
if (existsSync(directory)) {
  for (const file of readdirSync(directory).filter((name) => name.endsWith('.yml'))) {
    const path = `${directory}/${file}`;
    for (const [index, line] of readFileSync(path, 'utf8').split('\n').entries()) {
      if (/^\s*(?:-\s*)?uses:/.test(line) && !pin.test(line)) {
        console.error(`gate: ERROR: ${path}:${index + 1}: action must use a full commit hash and # TAG`);
        process.exitCode = 1;
      }
    }
  }
}
WORKFLOW_PINS

step "workflow files name no retired macOS runner (macos-13, macos-14)"
node --input-type=module <<'RETIRED_RUNNERS'
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const directory = '.github/workflows';
const retired = /\bmacos-1[34]\b/;
if (existsSync(directory)) {
  for (const file of readdirSync(directory).filter((name) => name.endsWith('.yml'))) {
    const path = `${directory}/${file}`;
    for (const [index, line] of readFileSync(path, 'utf8').split('\n').entries()) {
      if (retired.test(line)) {
        console.error(`gate: ERROR: ${path}:${index + 1}: retired macOS runner macos-13 or macos-14 (use macos-15-intel or macos-15)`);
        process.exitCode = 1;
      }
    }
  }
}
RETIRED_RUNNERS

step "wheels workflow publishes on py-v tags with trusted publishing"
node --input-type=module <<'WHEELS_PUBLISH'
import { readFileSync } from 'node:fs';
const text = readFileSync('.github/workflows/wheels.yml', 'utf8');
const fail = (why) => { console.error(`gate: ERROR: wheels.yml: ${why}`); process.exitCode = 1; };
if (!/^\s*tags:\s*\['py-v\*'\]\s*$/m.test(text)) fail("trigger must be tags ['py-v*']");
if (/'v\*'/.test(text)) fail("the v* tag trigger must be removed");
if (!/^\s*workflow_dispatch:/m.test(text)) fail("workflow_dispatch trigger is missing");
const jobs = text.split(/^  (?=[a-z][a-z-]*:\s*$)/m).slice(1);
const publish = jobs.find((j) => j.startsWith('publish:'));
if (!publish) fail("job publish is missing");
else {
  if (!/needs:\s*wheels\b/.test(publish)) fail("publish must need the build job wheels");
  if (!/startsWith\(github\.ref, 'refs\/tags\/py-v'\)/.test(publish)) fail("publish must run only on refs/tags/py-v");
  if (!/name:\s*pypi\b/.test(publish) || !/url:\s*https:\/\/pypi\.org\/p\/pyrmathdimensional\b/.test(publish)) fail("publish environment must be pypi with the pyrmathdimensional url");
  if (!/python3 .*pyproject\.toml/.test(publish)) fail("publish must check the version in python/pyproject.toml");
  if (!/pypa\/gh-action-pypi-publish@/.test(publish)) fail("publish must use pypa/gh-action-pypi-publish");
  if (!/^\s*id-token:\s*write\b/m.test(publish)) fail("publish needs id-token: write");
}
for (const block of jobs) {
  const name = block.split(':')[0];
  if (name !== 'publish' && /id-token:\s*write/.test(block)) fail(`only publish may hold id-token: write (found in ${name})`);
}
WHEELS_PUBLISH

step "release files: CITATION.cff and .zenodo.json"
if ! python3 -I - <<'RELEASE_FILES'
import json
import re
import sys
from pathlib import Path

errors = []


def unquote(raw):
    text = raw.strip()
    if len(text) >= 2 and text[0] == text[-1] and text[0] in "\"'":
        if text[0] == '"':
            try:
                loaded = json.loads(text)
            except json.JSONDecodeError:
                return text[1:-1]
            if isinstance(loaded, str):
                return loaded
        return text[1:-1]
    return text


citation_path = Path("CITATION.cff")
if not citation_path.is_file():
    errors.append("missing CITATION.cff")
    title = ""
else:
    top = {}
    for line in citation_path.read_text(encoding="utf-8").splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        owner = re.match(r"^[ \t]*([A-Za-z0-9_-]+):\s*(.*)$", line)
        if owner and owner.group(1) in {"orcid", "doi", "date-released"}:
            if unquote(owner.group(2)) != "":
                errors.append(f"CITATION.cff {owner.group(1)} is not empty")
        head = re.match(r"^([A-Za-z0-9_-]+):\s*(.*)$", line)
        if head and head.group(1) not in top:
            top[head.group(1)] = head.group(2)
    if unquote(top.get("cff-version", "")) != "1.2.0":
        errors.append("CITATION.cff cff-version is not 1.2.0")
    title = unquote(top.get("title", ""))
    if title == "":
        errors.append("CITATION.cff title is missing")
    if unquote(top.get("license", "")) != "MIT OR Apache-2.0":
        errors.append("CITATION.cff license is not MIT OR Apache-2.0")

zenodo_path = Path(".zenodo.json")
if not zenodo_path.is_file():
    errors.append("missing .zenodo.json")
else:
    try:
        zenodo = json.loads(zenodo_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError:
        zenodo = None
        errors.append(".zenodo.json is not JSON")
    if isinstance(zenodo, dict):
        if title != "" and zenodo.get("title") != title:
            errors.append(".zenodo.json title does not match CITATION.cff")
        if zenodo.get("license") != "MIT OR Apache-2.0":
            errors.append(".zenodo.json license is not MIT OR Apache-2.0")
        for key in ("doi", "publication_date"):
            if zenodo.get(key) != "":
                errors.append(f".zenodo.json {key} is not empty")
        creators = zenodo.get("creators")
        if not isinstance(creators, list):
            errors.append(".zenodo.json creator orcid is not empty")
        else:
            for creator in creators:
                if not isinstance(creator, dict) or creator.get("orcid") != "":
                    errors.append(".zenodo.json creator orcid is not empty")
                    break
    elif zenodo is not None:
        errors.append(".zenodo.json is not JSON")

if errors:
    print("\n".join(errors), file=sys.stderr)
    sys.exit(1)
RELEASE_FILES
then
  fail "release files: CITATION.cff and .zenodo.json"
fi

step "the checked copy of the shared number crate matches its SNAPSHOT (standard-library check)"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py

step "crates.io package: file list and size"
if ! python3 -I - <<'CRATE_PACKAGE'
import os
import subprocess
import sys
import tarfile
import tempfile

# Extra paths of the Cargo.toml include list outside src/, tests/ and examples/.
EXTRA = ()
ALLOWED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json",
    "README.md", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md",
    "CHANGELOG.md", "CITATION.cff",
)
PREFIXES = ("src/", "tests/", "examples/", "benches/")
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def allowed(path):
    if path in ALLOWED or path.startswith(PREFIXES) or path in EXTRA:
        return True
    return any(path.startswith(extra.rstrip("/") + "/") for extra in EXTRA)


try:
    listing = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
except OSError as error:
    print(f"cargo package --list did not run: {error}", file=sys.stderr)
    sys.exit(1)
if listing.returncode != 0:
    print(listing.stderr, file=sys.stderr)
    print(f"cargo package --list failed with exit code {listing.returncode}", file=sys.stderr)
    sys.exit(1)
paths = [line.strip() for line in listing.stdout.splitlines() if line.strip()]
errors = [f"path not allowed in the crates.io package: {path}" for path in paths if not allowed(path)]
errors += [f"required path missing from the crates.io package: {path}" for path in REQUIRED if path not in paths]
if errors:
    print("\n".join(errors), file=sys.stderr)
    sys.exit(1)
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if os.path.isfile(path):
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.unlink(archive)
if size > LIMIT:
    print(f"crates.io package archive is {size} bytes, more than {LIMIT}", file=sys.stderr)
    sys.exit(1)
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
CRATE_PACKAGE
then
  fail "crates.io package: file list and size"
fi

step "crates.io package: tests of the unpacked package with no python3, node or git"
if ! python3 -I - <<'PACKAGE_TESTS'
import glob
import os
import re
import shutil
import subprocess
import sys
import tempfile

repo = os.getcwd()
work = tempfile.mkdtemp(prefix="package-test-")
# A new build folder for each run: a reused one keeps test binaries that name an old unpack folder.
target = os.path.join(work, "target")
code = 1


def patch_core(manifest):
    # The shared core 0.1.3 is not on crates.io yet, and the gate is offline: point it to the
    # checked copy. The user package has no such line; it takes the published crate.
    with open(manifest, "a") as handle:
        core = os.path.join(repo, "vendor", "generated", "num-core")
        handle.write(f'\n[patch.crates-io]\nricemath-core = {{ path = "{core}" }}\n')


def copy_from_list(dest):
    # Fallback when cargo package cannot resolve the unpublished core: the same file list.
    listed = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                            capture_output=True, text=True, check=True).stdout.split()
    os.makedirs(dest)
    for name in listed:
        if not os.path.isfile(os.path.join(repo, name)) or name in ("Cargo.toml.orig", "Cargo.lock"):
            continue
        target_file = os.path.join(dest, name)
        os.makedirs(os.path.dirname(target_file), exist_ok=True)
        shutil.copy(os.path.join(repo, name), target_file)
    manifest = os.path.join(dest, "Cargo.toml")
    with open(manifest) as handle:
        text = handle.read()
    text = text.split("\n[workspace]")[0]
    text = re.sub(r"\[patch\.crates-io\]\n(?:[^\[\n][^\n]*\n)*", "", text)
    text = text.replace("[lints]\nworkspace = true\n", "")
    with open(manifest, "w") as handle:
        handle.write(text)


try:
    packed = subprocess.run(
        ["cargo", "package", "--no-verify", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
    crates = glob.glob(os.path.join(repo, "target", "package", "ricemath-dimensional-*.crate"))
    if packed.returncode == 0:
        if len(crates) != 1:
            print(f"expected exactly one .crate file, found {len(crates)}", file=sys.stderr)
            sys.exit(1)
        subprocess.run(["tar", "-xzf", crates[0], "-C", work], check=True)
    else:
        print("cargo package failed (core not published?); using the cargo package file list")
        copy_from_list(os.path.join(work, "ricemath-dimensional-copy"))
    unpacked = glob.glob(os.path.join(work, "ricemath-dimensional-*"))
    if len(unpacked) != 1:
        print("the package did not unpack to one folder", file=sys.stderr)
        sys.exit(1)
    patch_core(os.path.join(unpacked[0], "Cargo.toml"))
    bin_dir = os.path.join(work, "bin")
    os.mkdir(bin_dir)
    for name in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(name)
        if found:
            os.symlink(found, os.path.join(bin_dir, name))
    for name in ("python3", "node", "git"):
        script = os.path.join(bin_dir, name)
        with open(script, "w") as handle:
            handle.write(f"#!/bin/sh\necho '{name} is not available in the package test' >&2\nexit 127\n")
        os.chmod(script, 0o755)
    env = {"PATH": bin_dir, "CARGO_TARGET_DIR": target,
           "HOME": os.environ.get("HOME", work), "CARGO_HOME": os.environ.get("CARGO_HOME", os.path.join(os.environ.get("HOME", work), ".cargo")),
           "RUSTUP_HOME": os.environ.get("RUSTUP_HOME", os.path.join(os.environ.get("HOME", work), ".rustup"))}
    for key in ("RUSTUP_TOOLCHAIN", "TMPDIR", "LANG"):
        if key in os.environ:
            env[key] = os.environ[key]
    ran = subprocess.run(["cargo", "test", "--offline"], cwd=unpacked[0], env=env,
                         capture_output=True, text=True, check=False)
    if ran.returncode != 0:
        print(ran.stdout)
        print(ran.stderr, file=sys.stderr)
        print(f"cargo test in the unpacked package failed with exit code {ran.returncode}", file=sys.stderr)
        sys.exit(1)
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", ran.stdout))
    print(f"package tests passed: {total}")
    if total == 0:
        print("no test ran in the unpacked package", file=sys.stderr)
        sys.exit(1)
    code = 0
finally:
    shutil.rmtree(work, ignore_errors=True)
sys.exit(code)
PACKAGE_TESTS
then
  fail "crates.io package: tests of the unpacked package"
fi

step "python/pyproject.toml version equals the root Cargo.toml version (standard-library check)"
python3 -I tools/check_versions.py --self-test
python3 -I tools/check_versions.py

step "workflow action pins are full commit shas, and not the missing pypi commit (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "npm workflow publishes only on npm-v tags from environment npm; a manual run is a dry run (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "third-party notices: NOTICE carries the licence texts of the compiled crates (standard-library check)"
python3 -I tools/third_party_notices.py --check

step "wheels workflow: before-script-linux changes the folder only inside a subshell (standard-library check)"
python3 -I tools/check_wheels_linux_cd.py --self-test
python3 -I tools/check_wheels_linux_cd.py

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "bibliography register: entries, method sections, gap lists, written files (standard-library check)"
python3 -I tools/bibliography.py --check

step "user pages: shared words and public function coverage"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"; fi
for f in $JS_FILES; do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "minimum Rust version (rust-version in Cargo.toml) builds the library"
MSRV=$(python3 -I -c "import re; print(re.search(r'^rust-version\\s*=\\s*\"([^\"]+)\"', open('Cargo.toml').read(), re.M).group(1))")
if RUSTUP_TOOLCHAIN="$MSRV" cargo --version >/dev/null 2>&1; then
  echo "running: RUSTUP_TOOLCHAIN=$MSRV CARGO_TARGET_DIR=target/msrv cargo check --offline --locked --release --workspace --lib"
  RUSTUP_TOOLCHAIN="$MSRV" CARGO_TARGET_DIR=target/msrv cargo check --offline --locked --release --workspace --lib
else
  if [ "${CI:-}" = "true" ]; then fail "minimum Rust toolchain $MSRV is not installed (CI=true)"; fi
  echo "MSRV check NOT RUN: Rust toolchain $MSRV is not installed"
fi

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches committed output"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-dimensional-capi
mkdir -p target/capi

step "C library: header is valid C99 and C++11"
printf '#include "ricemath_dimensional.h"\n' | cc -std=c99 -Wall -Wextra -Werror -pedantic -fsyntax-only -I capi/include -x c -
printf '#include "ricemath_dimensional.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-dimensional-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_dimensional_capi.a

step "C library: header names equal the exported symbols"
sed -nE 's/^(int32_t |size_t |const char \*)(rm_dimensional_[a-z0-9_]+)\(.*/\2/p' capi/include/ricemath_dimensional.h capi/include/ricemath_dimensional_uncertain.h | LC_ALL=C sort > target/capi/header-names.txt
test "$(wc -l < target/capi/header-names.txt)" -eq 239
nm -g --defined-only target/release/libricemath_dimensional_capi.a | sed -nE 's/^[0-9a-f]+ T (rm_dimensional_[a-z0-9_]+)$/\1/p' | LC_ALL=C sort > target/capi/symbols.txt
diff -u target/capi/header-names.txt target/capi/symbols.txt

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_dimensional_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_dimensional_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_dimensional_capi -lm -o target/capi/example-shared
awk '/^<!-- expected output of capi\/examples\/example.c -->$/ { marker=1; next } marker && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "R: build, install and test (r/)"
sh r/tools/run_tests.sh

step "WebAssembly: example of docs/wasm.md, output as in the document"
cargo build $J --release --target wasm32-unknown-unknown -p ricemath-dimensional-wasm
mkdir -p target/wasm-example
awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ { marker=1; next } marker && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' docs/wasm.md > target/wasm-example/example.expected
test -s target/wasm-example/example.expected
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_dimensional_wasm.wasm > target/wasm-example/example.actual
diff -u target/wasm-example/example.expected target/wasm-example/example.actual
node --test wasm/tests/readme.mjs
node --test wasm/tests/uncertain.mjs

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1
export STATICCHECK_CACHE="$PWD/target/staticcheck"
export GOLANGCI_LINT_CACHE="$PWD/target/golangci-lint"

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet ./...)
(cd go && go vet -tags ricemath_capi ./...)
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/${f##*/}" || fail "$f differs from tests/fixtures/${f##*/}"
done

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --allow-parallel-runners --build-tags ricemath_capi ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  os=${pair%/*}; arch=${pair#*/}
  (cd go && CGO_ENABLED=0 GOOS="$os" GOARCH="$arch" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
tar -cf - go | tar -xf - -C "$tmp"
(cd "$tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 && test "$(go list -m)" = ricemath.com/dimensional && go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
rm -rf "$tmp"

step "Java: compile with javac -Xlint:all -Werror (java/)"
JAVA_OUT=target/java
mkdir -p "$JAVA_OUT"
javac --release 22 -Xlint:all -Werror -d "$JAVA_OUT/classes" $(find java/src/main -name '*.java' | sort)
javac --release 22 -Xlint:all -Werror -cp "$JAVA_OUT/classes" -d "$JAVA_OUT/test-classes" $(find java/src/test -name '*.java' | sort)
javac --release 22 -Xlint:all -Werror -cp "$JAVA_OUT/classes" -d "$JAVA_OUT/examples" java/examples/Example.java java/examples/UncertainExample.java

step "Java: tests (coverage of the header, replay, errors, 4 threads) and the example of java/README.md"
JAVA_RUN="java --enable-native-access=ALL-UNNAMED -Dricemath.dimensional.lib=$PWD/target/release/libricemath_dimensional_capi.so"
for t in CoverageTest ReplayTest ErrorTest ThreadTest UncertainTypesTest UncertainPropagateTest PlainCompatTest; do
  $JAVA_RUN -cp "$JAVA_OUT/classes:$JAVA_OUT/test-classes" "com.ricemath.dimensional.$t"
done
$JAVA_RUN -cp "$JAVA_OUT/classes:$JAVA_OUT/examples" Example > "$JAVA_OUT/example.actual"
$JAVA_RUN -cp "$JAVA_OUT/classes:$JAVA_OUT/examples" UncertainExample > "$JAVA_OUT/uncertain_example.actual"
awk '/^<!-- expected output of java\/examples\/UncertainExample.java -->$/ { marker=1; next } marker && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' java/README.md > "$JAVA_OUT/uncertain_example.expected"
test -s "$JAVA_OUT/uncertain_example.expected"
diff -u "$JAVA_OUT/uncertain_example.expected" "$JAVA_OUT/uncertain_example.actual"
awk '/^<!-- expected output of java\/examples\/Example.java -->$/ { marker=1; next } marker && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' java/README.md > "$JAVA_OUT/example.expected"
test -s "$JAVA_OUT/example.expected"
diff -u "$JAVA_OUT/example.expected" "$JAVA_OUT/example.actual"

step "Java: jar with the C library of this platform, replay from the jar, pom.xml"
JAR_ROOT="$JAVA_OUT/jar-root"
rm -rf "$JAR_ROOT"
platform=$(java -cp "$JAVA_OUT/classes:$JAVA_OUT/test-classes" com.ricemath.dimensional.PlatformName)
mkdir -p "$JAR_ROOT/native/$platform"
cp target/release/libricemath_dimensional_capi.so "$JAR_ROOT/native/$platform/"
jar --create --file "$JAVA_OUT/ricemath-dimensional.jar" -C "$JAVA_OUT/classes" . -C "$JAR_ROOT" native
for t in CoverageTest ReplayTest ErrorTest ThreadTest UncertainTypesTest UncertainPropagateTest PlainCompatTest; do
  env -u RICEMATH_DIMENSIONAL_LIB java --enable-native-access=ALL-UNNAMED \
    -cp "$JAVA_OUT/ricemath-dimensional.jar:$JAVA_OUT/test-classes" "com.ricemath.dimensional.$t"
done
python3 -I - <<'PY'
import re
import xml.etree.ElementTree as ET

ns = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse("java/pom.xml").getroot()
for field in ("groupId", "artifactId", "version", "name", "description", "url"):
    assert root.findtext("m:" + field, namespaces=ns), "pom.xml lacks " + field
assert root.findtext("m:groupId", namespaces=ns) == "com.ricemath"
assert root.findtext("m:artifactId", namespaces=ns) == "ricemath-dimensional"
assert len(root.findall("m:licenses/m:license", ns)) == 2, "pom.xml needs both licences"
assert root.find("m:developers/m:developer", ns) is not None, "pom.xml lacks a developer"
assert root.findtext("m:scm/m:url", namespaces=ns), "pom.xml lacks scm"
assert not root.findall("m:dependencies/m:dependency", ns), "pom.xml names a dependency"
cargo = re.search(r'^version = "([^"]*)"', open("Cargo.toml").read(), re.M).group(1)
assert root.findtext("m:version", namespaces=ns) == cargo, "pom.xml version differs from Cargo.toml"
text = open(".github/workflows/maven.yml").read()
for line in text.splitlines():
    if "uses:" in line and not line.strip().startswith("#"):
        ref = line.split("uses:")[1].split("#")[0].strip()
        assert not ref.startswith("ricemath/"), "uses names another repository workflow"
        assert re.fullmatch(r"[^@]+@[0-9a-f]{40}", ref), "action without a full commit id: " + ref
assert text.count("startsWith(github.ref, 'refs/tags/v')") == 1 and "environment: maven-central" in text
PY

step "Java: javadoc -Xdoclint:all with no warning"
JAVADOC_LOG=$(javadoc -Xdoclint:all --release 22 -quiet -d "$JAVA_OUT/doc" $(find java/src/main -name '*.java' | sort) 2>&1) || { printf '%s\n' "$JAVADOC_LOG"; exit 1; }
if printf '%s\n' "$JAVADOC_LOG" | grep -Eq 'warning|error'; then printf '%s\n' "$JAVADOC_LOG"; fail "javadoc printed a warning"; fi

step "C#: dotnet build (restore with no package source, warnings are errors; csharp/)"
CS_OUT=target/csharp
mkdir -p "$CS_OUT/no-source"
for proj in csharp/src/RiceMath.Dimensional.csproj csharp/tests/RiceMath.Dimensional.Tests.csproj csharp/examples/Example/Example.csproj; do
  dotnet restore "$proj" --source "$PWD/$CS_OUT/no-source"
  dotnet build "$proj" --no-restore -warnaserror
  dotnet format "$proj" --verify-no-changes --no-restore
done

step "C#: tests (coverage of the header, replay, errors, 4 threads) and the example of csharp/README.md"
CS_LIB="$PWD/target/release/libricemath_dimensional_capi.so"
RICEMATH_DIMENSIONAL_LIB="$CS_LIB" dotnet "$CS_OUT/bin/RiceMath.Dimensional.Tests/RiceMath.Dimensional.Tests.dll" "$PWD"
RICEMATH_DIMENSIONAL_LIB="$CS_LIB" dotnet "$CS_OUT/bin/Example/Example.dll" > "$CS_OUT/example.actual"
awk '/^<!-- expected output of csharp\/examples\/Example\/Program.cs -->$/ { marker=1; next } marker && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' csharp/README.md > "$CS_OUT/example.expected"
test -s "$CS_OUT/example.expected"
diff -u "$CS_OUT/example.expected" "$CS_OUT/example.actual"
RICEMATH_DIMENSIONAL_LIB="$CS_LIB" dotnet "$CS_OUT/bin/Example/Example.dll" uncertain > "$CS_OUT/example-uncertain.actual"
awk '/^<!-- expected output of csharp\/examples\/Example\/Program.cs uncertain -->$/ { marker=1; next } marker && /^```text$/ { block=1; next } block && /^```$/ { exit } block { print }' csharp/README.md > "$CS_OUT/example-uncertain.expected"
test -s "$CS_OUT/example-uncertain.expected"
diff -u "$CS_OUT/example-uncertain.expected" "$CS_OUT/example-uncertain.actual"

step "C#: dotnet pack for this platform, then replay the tests from the package alone (no library variable)"
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) CS_RID=linux-x64 ;;
  Linux-aarch64 | Linux-arm64) CS_RID=linux-arm64 ;;
  Darwin-x86_64) CS_RID=osx-x64 ;;
  Darwin-arm64) CS_RID=osx-arm64 ;;
  *) fail "no C# runtime id for this platform" ;;
esac
CS_NATIVE="$PWD/$CS_OUT/native"
rm -rf "$CS_NATIVE" "$PWD/target/nuget" "$CS_OUT/pkgreplay" "$CS_OUT/pkgreplay-bin" "$CS_OUT/pkg-cache"
mkdir -p "$CS_NATIVE/$CS_RID"
cp target/release/libricemath_dimensional_capi.so "$CS_NATIVE/$CS_RID/"
dotnet pack csharp/src/RiceMath.Dimensional.csproj --no-restore -warnaserror -p:NativeDir="$CS_NATIVE" -o "$PWD/target/nuget"
python3 -I - "$CS_RID" <<'PY'
import re
import sys
import xml.etree.ElementTree as ET
import zipfile

cargo = re.search(r'^version = "([^"]*)"', open("Cargo.toml").read(), re.M).group(1)
pkg = zipfile.ZipFile("target/nuget/RiceMath.Dimensional." + cargo + ".nupkg")
names = pkg.namelist()
nuspec = [n for n in names if n.endswith(".nuspec")][0]
root = ET.fromstring(pkg.read(nuspec))
ns = {"n": root.tag.split("}")[0].strip("{")}
meta = root.find("n:metadata", ns)
assert meta.findtext("n:id", namespaces=ns) == "RiceMath.Dimensional", "package id"
assert meta.findtext("n:version", namespaces=ns) == cargo, "package version differs from Cargo.toml"
assert meta.findtext("n:license", namespaces=ns) == "MIT OR Apache-2.0", "package licence"
assert meta.findtext("n:readme", namespaces=ns) == "README.md", "package readme"
assert meta.findtext("n:projectUrl", namespaces=ns) in ("https://ricemath.com", "https://ricemath.com/"), "package project url"
assert meta.find("n:repository", ns).get("url"), "package repository"
assert not meta.findall(".//n:dependency", ns), "package names a dependency"
assert "README.md" in names, "readme is not in the package"
assert "runtimes/" + sys.argv[1] + "/native/libricemath_dimensional_capi.so" in names, "library is not in the package"
assert any(n.endswith(".xml") and n.startswith("lib/") for n in names), "XML documentation is not in the package"
text = open(".github/workflows/nuget.yml").read()
for line in text.splitlines():
    if "uses:" in line and not line.strip().startswith("#"):
        ref = line.split("uses:")[1].split("#")[0].strip()
        assert not ref.startswith("ricemath/"), "uses names another repository workflow"
        assert re.fullmatch(r"[^@]+@[0-9a-f]{40}", ref), "action without a full commit id: " + ref
assert text.count("startsWith(github.ref, 'refs/tags/v')") == 1 and "environment: nuget" in text
assert "NUGET_API_KEY is not set" in text and "already on NuGet" in text
PY
CS_PKG_PROJ="$CS_OUT/pkgreplay"
mkdir -p "$CS_PKG_PROJ"
CS_VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
cat > "$CS_PKG_PROJ/PkgReplay.csproj" <<XML
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net10.0</TargetFramework>
    <Nullable>enable</Nullable>
    <ImplicitUsings>enable</ImplicitUsings>
    <AssemblyName>PkgReplay</AssemblyName>
    <RootNamespace>RiceMath.Dimensional.Tests</RootNamespace>
    <NuGetAudit>false</NuGetAudit>
  </PropertyGroup>
  <ItemGroup>
    <Compile Include="$PWD/csharp/tests/*.cs" />
    <PackageReference Include="RiceMath.Dimensional" Version="$CS_VERSION" />
  </ItemGroup>
</Project>
XML
export NUGET_PACKAGES="$PWD/$CS_OUT/pkg-cache"
dotnet restore "$CS_PKG_PROJ/PkgReplay.csproj" --source "$PWD/target/nuget"
dotnet build "$CS_PKG_PROJ/PkgReplay.csproj" --no-restore -o "$PWD/$CS_OUT/pkgreplay-bin"
env -u RICEMATH_DIMENSIONAL_LIB dotnet "$CS_OUT/pkgreplay-bin/PkgReplay.dll" "$PWD"
unset NUGET_PACKAGES

step "Ada: gate regression tests"
node --test ada/tests/gate.test.mjs
bash ada/gate.sh

step "Fortran: fpm tests of fortran/ replay the fixtures against the C library"
export PATH="$HOME/.local/rlang/bin:$PATH"
require_tool fpm
require_tool gfortran
cargo build --offline --locked --release -p ricemath-dimensional-capi
(
  cd fortran
  RICEMATH_FIXTURES="$PWD/../tests/fixtures" \
    LIBRARY_PATH="$PWD/../target/release" \
    LD_LIBRARY_PATH="$PWD/../target/release" \
    fpm test --profile release
)

step "COBOL: cobc tests of cobol/ (replay, api, arrays, measured) against the C library"
require_tool cobc
# A subshell keeps the include and library paths of this step away from later steps (the mingw build).
(
# cobc emits C that includes gmp.h. A compiler without the multiarch include folder needs it added.
cobc_cc=$(cobc --info | sed -n 's/^COB_CC *: *//p')
cobc_cc=${cobc_cc:-cc}
if ! printf '#include <gmp.h>\n' | "$cobc_cc" -E -x c - >/dev/null 2>&1; then
  gmp_header=""
  for candidate in /usr/include/*/gmp.h /usr/local/include/gmp.h /opt/homebrew/include/gmp.h /usr/include/gmp.h; do
    if [[ -f "$candidate" ]]; then gmp_header="$candidate"; break; fi
  done
  if [[ -z "$gmp_header" ]]; then
    echo "gate: gmp.h not found: install the GMP development package (libgmp-dev)" >&2
    exit 1
  fi
  export C_INCLUDE_PATH="$(dirname "$gmp_header")${C_INCLUDE_PATH:+:$C_INCLUDE_PATH}"
  gmp_lib=$(ls -d /usr/lib/*/libgmp.so /usr/local/lib/libgmp.so 2>/dev/null | head -1 || true)
  if [[ -n "$gmp_lib" ]]; then
    export LIBRARY_PATH="$(dirname "$gmp_lib")${LIBRARY_PATH:+:$LIBRARY_PATH}"
  fi
fi
# The same holds for libcob.h: look in the GnuCOBOL install tree that the cobc binary names.
if ! printf '#include <libcob.h>\n' | "$cobc_cc" -E -x c - >/dev/null 2>&1; then
  cobc_real=$(readlink -f "$(command -v cobc)")
  cob_root=$(dirname "$(dirname "$cobc_real")")
  cob_rpath=$(cobc --info | sed -n 's/^COB_LDFLAGS *:.*-rpath,\([^ ]*\)\/lib.*/\1/p')
  cob_header=""
  for candidate in "$cob_root/include/libcob.h" "${cob_rpath:+$cob_rpath/include/libcob.h}" \
      /usr/local/include/libcob.h /opt/homebrew/include/libcob.h /usr/include/libcob.h; do
    if [[ -n "$candidate" && -f "$candidate" ]]; then cob_header="$candidate"; break; fi
  done
  if [[ -z "$cob_header" ]]; then
    echo "gate: libcob.h not found: install the GnuCOBOL development files" >&2
    exit 1
  fi
  export C_INCLUDE_PATH="$(dirname "$cob_header")${C_INCLUDE_PATH:+:$C_INCLUDE_PATH}"
  cob_libdir="$(dirname "$(dirname "$cob_header")")/lib"
  if [[ -d "$cob_libdir" ]]; then
    export LIBRARY_PATH="$cob_libdir${LIBRARY_PATH:+:$LIBRARY_PATH}"
  fi
fi
# A conda linker cannot resolve the GMP symbols of the system libcob.so: use the system tools and name the GMP folder.
for gmp_dir in /usr/lib/x86_64-linux-gnu /usr/lib64 /usr/lib; do
  if [[ -e "$gmp_dir/libgmp.so.10" || -e "$gmp_dir/libgmp.so" ]]; then
    export LIBRARY_PATH="$gmp_dir${LIBRARY_PATH:+:$LIBRARY_PATH}"
    export LD_LIBRARY_PATH="$gmp_dir${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
    break
  fi
done
PATH="/usr/bin:/bin:$PATH" sh cobol/tests/run.sh
)

step "Perl: perl -c and podchecker (perl/)"
mapfile -t PERL_FILES < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
for f in "${PERL_FILES[@]}"; do
  perl -Iperl/lib -c "$f"
done
for f in "${PERL_FILES[@]}"; do
  if [[ "$f" == *.pm ]]; then
    pod_output=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$pod_output"; exit 1; }
    if [[ "$pod_output" == *"*** WARNING"* || "$pod_output" == *"*** ERROR"* ]]; then
      printf '%s\n' "$pod_output"; exit 1
    fi
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perl -e '
  for my $file (@ARGV) {
    open my $fh, "<", $file or die "$file: $!\n";
    while (my $line = <$fh>) {
      if ($line =~ /##\s*no\s+critic\b/
          && $line !~ /## no critic \([A-Za-z]\w*(?:::\w+)+(?:\s*,\s*[A-Za-z]\w*(?:::\w+)+)*\) -- \S[^\r\n]*/) {
        die "$file:$.: lint exception needs named policies and a reason\n";
      }
    }
    close $fh or die "$file: $!\n";
  }
' "${PERL_FILES[@]}"
perlcritic --profile perl/.perlcriticrc "${PERL_FILES[@]}"

step "Perl: perltidy -st shows no change"
for f in "${PERL_FILES[@]}"; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests and standalone CPAN tarball smoke check under prove"
# t/21-dist.t copies perl/, builds and checks the dist, then tests a fresh unpack outside the repo.
prove -I perl/lib -r perl/t

step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python && ruff format --config tools/lint/ruff.toml --check python

step "Python pyo3: build, rustfmt, clippy with the copied lint tables and tests (python/pyo3)"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo build --offline --locked $J --manifest-path python/pyo3/Cargo.toml
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
cargo test --offline --locked $J --manifest-path python/pyo3/Cargo.toml
[ -f python/pyo3/target/debug/lib_native_pyo3.so ] || fail "the pyo3 build made no python/pyo3/target/debug/lib_native_pyo3.so"

step "Python: generated uncertain stubs are current"
python3 -I tools/gen_python_stubs.py --check

step "Python: every public name of the package has a complete type (pyright --verifytypes)"
command -v pyright >/dev/null 2>&1 || fail "required tool pyright is not installed (the type check does not run without it)"
PYTHONPATH=python pyright --verifytypes pyrmathdimensional --ignoreexternal

step "Python: package tests under pytest (ctypes over the C library; pyo3 parity)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-dimensional-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_DIMENSIONAL_LIB="$PWD/target/release/libricemath_dimensional_capi.so" RICEMATH_DIMENSIONAL_RESULTS="$PWD/target/python/fixture_results.tsv" RICEMATH_DIMENSIONAL_PYO3="$PWD/python/pyo3/target/debug/lib_native_pyo3.so" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: maturin wheel build (pyo3 module and ctypes layer), install and replay through pyo3"
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is missing"
{
  mkdir -p python/pyrmathdimensional/_lib target/wheels target/wheel-run
  cp target/release/libricemath_dimensional_capi.so python/pyrmathdimensional/_lib/
  bash tools/python/stage_licences.sh
  find target/wheels -name '*.whl' -delete
  (cd python && maturin build --offline --locked --release --quiet -o ../target/wheels)
  shopt -s nullglob
  WHEELS=(target/wheels/pyrmathdimensional-0.1.2-cp311-abi3-*.whl)
  ALL_WHEELS=(target/wheels/*.whl)
  shopt -u nullglob
  [ "${#WHEELS[@]}" -eq 1 ] && [ "${#ALL_WHEELS[@]}" -eq 1 ] || fail "expected exactly one pyrmathdimensional-0.1.2-cp311-abi3-*.whl, found: ${ALL_WHEELS[*]}"
  python3 -I tools/python/check_wheel_licences.py target/wheels || fail "wheel licence files differ from the root files"
  python3 -I -m zipfile -l "${WHEELS[0]}" | grep -q 'pyrmathdimensional/_native_pyo3\.' || fail "the wheel ${WHEELS[0]} holds no pyo3 module"
  python3 -I -m zipfile -l "${WHEELS[0]}" | grep -q 'pyrmathdimensional/_lib/libricemath_dimensional_capi' || fail "the wheel ${WHEELS[0]} holds no pyrmathdimensional/_lib/ C library"
  python3 -m venv --clear --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "${WHEELS[0]}"
  WHEEL="$PWD/${WHEELS[0]}"
  (
    cd target/wheel-run
    unset RICEMATH_DIMENSIONAL_LIB PYTHONPATH
    [ "$("$OLDPWD/target/wheel-venv/bin/python" -c 'import pyrmathdimensional; print(pyrmathdimensional.BACKEND)')" = pyo3 ] || fail "the installed wheel does not use pyrmathdimensional._native_pyo3"
    PYTHONDONTWRITEBYTECODE=1 RICEMATH_DIMENSIONAL_BACKEND=pyo3 RICEMATH_DIMENSIONAL_WHEEL="$WHEEL" RICEMATH_DIMENSIONAL_RESULTS="$OLDPWD/target/python/fixture_results.tsv" "$OLDPWD/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --rootdir=. "$OLDPWD/python/tests/test_replay.py" "$OLDPWD/python/tests/test_pyo3_wheel.py"
  )
}

step "Python: keep.rs lists every exported C function (tools/gen_keep.py --check)"
python3 -I tools/gen_keep.py --check

step "Python: source package holds the Rust sources and no built file; it installs with no C library and replays"
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is missing"
{
  SDIST_DIR="$PWD/target/sdist-gate"
  mkdir -p "$SDIST_DIR" target/licence-aside
  find "$SDIST_DIR" -name '*.tar.gz' -delete
  # maturin adds the licence files of the root crate; a copy in python/ would be added twice.
  for f in LICENSE-MIT LICENSE-APACHE NOTICE; do [ ! -e "python/$f" ] || mv "python/$f" target/licence-aside/; done
  sdist_status=0
  (cd python && maturin sdist --out "$SDIST_DIR") || sdist_status=$?
  for f in LICENSE-MIT LICENSE-APACHE NOTICE; do [ ! -e "target/licence-aside/$f" ] || mv "target/licence-aside/$f" python/; done
  [ "$sdist_status" -eq 0 ] || fail "maturin sdist failed"
  python3 -I - "$SDIST_DIR" <<'SDIST_CHECK' || fail "source package content"
import sys
import tarfile
from pathlib import Path

archives = list(Path(sys.argv[1]).glob("*.tar.gz"))
assert len(archives) == 1, archives
with tarfile.open(archives[0]) as tar:
    names = [name.split("/", 1)[1] for name in tar.getnames() if "/" in name]
required = ["src/lib.rs", "capi/Cargo.toml", "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock",
            "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs", "Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE"]
missing = [name for name in required if name not in names]
assert not missing, f"missing from the source package: {missing}"
assert any(n.startswith("capi/src/") and n.endswith(".rs") for n in names), "no capi Rust source"
built = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
assert not built, f"built files in the source package: {built}"
SDIST_CHECK
  mkdir -p target/python
  time bash tools/python/sdist_install_check.sh "$SDIST_DIR" "$PWD/target/python/fixture_results.tsv"
}

step "Python pyo3: cargo check of the free-threaded feature with the normal Python"
cargo check --offline --locked --no-default-features --features free-threaded --manifest-path python/pyo3/Cargo.toml

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
python3 -I - <<'PY_CHECK'
from pathlib import Path
import re
for path in Path("matlab").rglob("*.m"):
    for line in path.read_text().splitlines():
        if "mh:ignore_style" in line and not re.search(r"mh:ignore_style.* -- \S", line):
            raise SystemExit(f"{path}: style exception needs a reason")
        if "pragma Justify" in line and not re.search(r'Justify\([^,]+,[^,]+,\s*"[^"\s][^"]*"\)', line):
            raise SystemExit(f"{path}: metric exception needs a reason")
PY_CHECK
for tool in mh_style mh_lint mh_metric; do
  if [ "$tool" = mh_metric ]; then "$tool" --ci matlab/; else "$tool" matlab/; fi
done
step "MATLAB: MEX gateway C lint"
MATLAB_INC="$(mkoctfile -p OCTINCLUDEDIR)"
MATLAB_FLAGS=(-std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Imatlab/src -Imatlab/generated -isystem "$MATLAB_INC")
gcc "${MATLAB_FLAGS[@]}" -fanalyzer -fsyntax-only matlab/src/mex_core.c
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- "${MATLAB_FLAGS[@]}"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -i"$MATLAB_INC" matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-dimensional-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -O2 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_dimensional_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_dimensional_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-dimensional-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_DIMENSIONAL_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
  tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
else
  fail "required JavaScript package @types/node is not installed"
fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
require_tool eslint
require_tool prettier
python3 -I - <<'EXCEL_LINT'
from pathlib import Path
import re
for path in sorted(Path("excel").rglob("*")):
    if path.suffix not in {".ts", ".js", ".mjs"}:
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if re.search(r"eslint-disable\b", line) and not re.fullmatch(
            r"\s*// eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S.*", line
        ):
            raise SystemExit(f"{path}:{number}: lint exception needs named rules and -- <reason>")
EXCEL_LINT
if [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
else
  fail "required JavaScript package typescript-eslint is not installed"
fi
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: excel/manifest.xml is not present"
fi

step "Excel: custom functions under Node over the wasm module"
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_dimensional_wasm.wasm target/wasm/
cargo run --offline --locked $J --quiet -p ricemath-dimensional-wasm --example fixture_results > target/wasm/fixture_results.tsv
RICEMATH_DIMENSIONAL_WASM="$PWD/target/wasm/ricemath_dimensional_wasm.wasm" RICEMATH_DIMENSIONAL_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: excel/tools/addin.mjs is not present; Excel add-in build"
fi
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
XLL_START=$SECONDS
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-dimensional-capi
echo "XLL static library: $((SECONDS - XLL_START)) seconds"
step "XLL: cross build with -Werror"
XLL_START=$SECONDS
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-dimensional-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
NATIVE=$(printf '%s\n' "$NATIVE" | sed -n 's/.*native-static-libs: //p' | tail -1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_dimensional_capi.a"
$XLL_CC $XLL_FLAGS -fanalyzer -static-libgcc -Wl,--gc-sections -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_dimensional.xll
$XLL_CC $XLL_FLAGS -fanalyzer -static-libgcc -Wl,--gc-sections -Wl,--export-all-symbols excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
echo "XLL cross build: $((SECONDS - XLL_START)) seconds"
step "XLL: clang-tidy and cppcheck"
XLL_START=$SECONDS
# Let the target select its system headers without a second path to the same headers.
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 $XLL_FLAGS
cppcheck --platform=win64 --library=windows --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
echo "XLL lint: $((SECONDS - XLL_START)) seconds"
step "XLL: UDF harness under wine"
XLL_START=$SECONDS
cargo run --offline --locked $J --quiet -p ricemath-dimensional-wasm --example fixture_results > target/xll/fixture_results.tsv
mkdir -p target/xll/runtime
chmod 700 target/xll/runtime
XDG_RUNTIME_DIR="$PWD/target/xll/runtime" WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_dimensional.xll target/xll/fixture_results.tsv tests/data/uncertain_reference.tsv
echo "XLL wine harness: $((SECONDS - XLL_START)) seconds"
step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi
printf '\nGATE GREEN\n'
