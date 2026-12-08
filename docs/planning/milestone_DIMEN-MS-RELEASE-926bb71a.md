# Milestone DIMEN-MS-RELEASE-926bb71a: Release: the next version

- DIMEN-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB | npm package @ricemath/dimensional: ship the .wasm, load() with no argument, npm publish job (trusted publishing) | fff51e132a061c9a740c21d7ff3b25459927045a
- DIMEN-PYTHON-PYO3-PYRMATHDIMENSIONAL | Python pyrmathdimensional by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - DIMEN-PYTHON-PYO3-PYRMATHDIMENSIONAL-1 | pyrmathdimensional pyo3 (a): Cargo package python/pyo3 and the exception classes | 84975f9fc9be0c58fb4152ed90e11e519a64dceb
    - DIMEN-PYTHON-WHEEL-PYRMATHDIMENSIONAL | Python wheel pyrmathdimensional: the Rust C library inside a platform wheel, import package pyrmathdimensional, gate step, wheel workflow | 6c700b0d7561867675a927450c8d18ba820f972f
  - DIMEN-PYTHON-PYO3-PYRMATHDIMENSIONAL-2 | pyrmathdimensional pyo3 (b): every public function by source module, with signature parity and stubs | e2306e11c9bc86859d4348469cbcfc6b5bb81827
  - DIMEN-PYTHON-PYO3-PYRMATHDIMENSIONAL-3 | pyrmathdimensional pyo3 (c): replay through pyo3, maturin wheel switch, gate wheel step and docs | cc40561c91e6e0bccaf1462ebe7a922c3874543b
