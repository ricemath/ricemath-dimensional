# Release checklist: ricemath-dimensional 0.1.0

For the owner. Nothing is published, pushed or tagged by the row that wrote this file.

## Owner steps for the first publish

1. Confirm the name `ricemath-dimensional` and the scope of release 0.1 (`PLAN.md`; the plan note is
   "Esoteric-useful, education").
2. Remove `publish = false` (and its comment) from `Cargo.toml`, and commit that change.
3. Run `nice -n 10 tools/gate.sh`. The last line must be `GATE GREEN`.
4. Run `cargo package --offline --locked --list`. Compare it with the list below. Decide if the package
   holds the fixtures (see "Fixtures and tools").
5. Run `cargo publish --dry-run`.
6. Run `cargo publish`.
7. Tag the published commit `v0.1.0`.

## Package file list

**NOT CARGO OUTPUT.** `cargo package --offline --locked --list --allow-dirty` was not run: the session
that wrote this file was refused permission for the command. The list below was made by hand from
`git ls-files` plus this checklist, on the assumption that Cargo takes every tracked file because
`Cargo.toml` has no `include` or `exclude`. Run the command (step 4) and replace this list with its output
before you rely on it. Cargo is expected to add files of its own (for example `Cargo.toml.orig`). Any
tracked files under `docs/worker-notes/` are not listed here; check the real output for them.

```text
.cargo/config.toml
.gitignore
AGENTS.md
CHANGELOG.md
CITATION.cff
CLAUDE.md
Cargo.lock
Cargo.toml
LICENSE-APACHE
LICENSE-MIT
NOTICE
PLAN.md
PROVENANCE.md
README.md
deny.toml
docs/release-checklist-0.1.md
docs/validation-report.json
examples/validation_report.rs
rust-toolchain.toml
spec/catalog.yaml
spec/convection.yaml
spec/flow.yaml
spec/forces.yaml
spec/heat.yaml
spec/mass.yaml
spec/matrix.yaml
spec/notation.yaml
spec/nullspace.yaml
spec/pi.yaml
src/catalog.rs
src/convection.rs
src/dimension.rs
src/error.rs
src/float.rs
src/flow.rs
src/forces.rs
src/heat.rs
src/lib.rs
src/mass.rs
src/matrix.rs
src/notation.rs
src/nullspace.rs
src/pi.rs
src/rational.rs
src/scaled.rs
tests/catalog.rs
tests/common/mod.rs
tests/convection.rs
tests/fixtures.rs
tests/fixtures/MANIFEST
tests/fixtures/exact.tsv
tests/fixtures/values.tsv
tests/fixtures/values_f32.tsv
tests/flow.rs
tests/forces.rs
tests/heat.rs
tests/mass.rs
tests/matrix.rs
tests/notation.rs
tests/nullspace.rs
tests/pi.rs
tests/replay_guard.rs
tools/check_fixtures.py
tools/check_specs.py
tools/gate.sh
tools/lint/baseline.txt
tools/lint/check_lints.py
tools/lint/clang-tidy.yaml
tools/lint/clippy.toml
tools/lint/ruff-baseline.toml
tools/lint/ruff.toml
tools/lint/tsconfig.lint.json
tools/oracle/README.md
tools/oracle/formulas.py
tools/oracle/gen_fixtures.py
tools/oracle/mirror.py
```

## Fixtures and tools

The list above (an expectation, see the warning) has `tests/fixtures/` and `tools/` in the package. This
is not yet confirmed by Cargo.

Size of the fixture files in bytes (measured):

| File | Bytes |
|---|---|
| `tests/fixtures/MANIFEST` | 632 |
| `tests/fixtures/exact.tsv` | 105402 |
| `tests/fixtures/values.tsv` | 55859 |
| `tests/fixtures/values_f32.tsv` | 71841 |
| Total | 233734 |

The owner decides if the package holds them. To leave files out, add `exclude` to `Cargo.toml`. Note that
the tests and `examples/validation_report.rs` read the fixtures and `tests/common/`.

## Open points

From `PLAN.md`, "Not measured or not done in the seed", still open:

- No book or paper was read: every citation is `read: none` with locator `missing`.
- sympy (system Python) was not used: the oracle environment has no sympy; route S of the exact part is
  the integer determinant route instead.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.

Closed since the seed: the point that no crate code met the tolerances of the stub functions. The
functions are written, and the tests replay the fixtures.

Open from this release row:

- The package file list above is not the output of Cargo (see the warning).
