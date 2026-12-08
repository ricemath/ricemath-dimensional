# Releasing pyrmathdimensional to PyPI

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a
`py-v*` tag is pushed. It uses PyPI trusted publishing: no token and no secret.

## Version

The Python package version follows the crate version: `version` in `python/pyproject.toml` equals
`version` in the root `Cargo.toml`, and `tools/gate.sh` fails when they differ. The first PyPI release
is 0.1.1, and its tag is `py-v0.1.1`.

## Release steps

1. Bump `version` in `python/pyproject.toml` together with the crate version.
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1`.
4. The `publish` job checks that the version equals the tag, then uploads the wheels.

## Trusted publisher (set up once on PyPI)

The trusted publisher must exist before the first tag is pushed. Its fields:

- PyPI project: `pyrmathdimensional`
- Owner: `ricemath`
- Repository: `ricemath-dimensional`
- Workflow: `wheels.yml`
- Environment: `pypi`
