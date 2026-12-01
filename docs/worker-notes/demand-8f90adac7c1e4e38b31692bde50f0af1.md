Implement the named-number catalog from its repository stub and specification.
Write replay and dimension/lookup property tests first and confirm the missing API fails.
Keep changes to the catalog module, its Rust tests and spec, plus these required notes.
Run focused tests and the declared project gate; preserve all generated fixtures.
Added replay and property tests; confirmed failure from missing catalog/find imports. Implemented the static catalog and exact lookup from the stub, and marked the spec implemented; next run focused checks.
Focused catalog tests pass (6 tests, 52 fixture rows); full gate has passed fixture, spec, lint, and std test checks and is checking no_std and documentation.
Final verification: all catalog replay/property tests, std and no_std suites, lint, docs, and microcontroller build passed; gate ended GATE GREEN. No fixture or shared-code changes; implementation complete.
