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
  The section "crates.io package" below replaces it: the `include` list and the gate step.

## crates.io package

`Cargo.toml` has an `include` list: `src/`, `tests/`, `examples/` and the release files. The gate step
`crates.io package: file list and size` checks the output of `cargo package --list --allow-dirty --offline`.

Output line of the gate step:

```text
crates.io package: 66 files, archive 130799 bytes
```

Extra paths (the tuple `EXTRA` of the gate step): none. The tests of the packed crate read only files under
`tests/` (`tests/fixtures/`, `tests/data/`, `tests/common/`).

Left out of the package (`!` entries at the end of `include`; these test the repository, not the crate):

- `tests/doc_examples.rs`: reads `docs/metadata.toml` and the pages of `docs/guide/`.
- `tests/fn_docs.rs`: embeds `tools/gate.sh` and runs the Python tools of the repository.
- `tests/lint_standard.rs`: embeds `tools/gate.sh` and `tools/lint/baseline.txt`, and runs the lint tools.
- `tests/sverif.rs`: reads `go/`, `spec/`, `docs/sverif/` and `docs/guide/`.
- `examples/validation_report.rs`: embeds `docs/validation-report.json`.

The gate still builds and runs all of them in the repository.

### Trusted publishing (owner steps, after the first publish by hand)

1. crates.io: open the crate settings of `ricemath-dimensional`, section Trusted Publishing. Add a
   GitHub publisher: repository `ricemath/ricemath-dimensional-rust`, workflow `release.yml`, environment
   `crates-io`.
2. GitHub: in the repository settings, add the environment `crates-io` with required reviewers.
3. `.github/workflows/release.yml` runs on a pushed tag `v*`. It runs a light check: the tests, a check that the tag is
   `v` plus the version of `Cargo.toml`, and `cargo package --locked`. Then the trusted publishing job
   `publish-crate` gets a short-lived token from crates.io and runs `cargo publish --locked`. It
   publishes nothing when the version is on crates.io already. No token is stored.

### Proof of the packed crate (run once, not a gate step)

`cargo package --allow-dirty --offline` passed. Last line:

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.27s
```

The folder `package/ricemath-dimensional-0.1.0/` of the cargo target folder was copied to a new temporary
folder outside the repository. `cargo test --offline` passed there (all test files of the package, the
unit tests and the doc tests). Last line:

```text
all doctests ran in 0.84s; merged doctests compilation took 0.74s
```

The temporary folder was removed.
