I will inspect the existing Python number dispatch, generator, and coverage against the number forms catalog.
I will preserve existing plain float behavior and implement only missing forms or fixes.
I will run focused Python, generator, and lint checks; the factory runs the full gate.
The base already has number forms; I found missing dispatch type hints and weak example/coverage checks. I added regression tests before fixing the dispatch and generator.
The C library built offline. The new regressions are queued with mw-test; I implemented exact mixed-int conversion checks, strict i64 input validation, and generated same-name ratio hints. Lint exposed existing issues in the forms code, which I am fixing next.
mw-test selected Cargo for the Python paths and collected zero tests; I switched to the declared gate's focused pytest command. The first focused number-form run passes; generated formatting and catalog-driven coverage are next.
Expanded tests now execute all scalar examples with numpy.float32, independently check exact formulas, retain integer checks after exact overflow, and cover list examples. Workspace fmt and clippy pass. The broader run found old assumptions about two overloads and native-only names; I am updating those tests with explicit C-form coverage.
Focused ctypes tests pass: 349 passed, 3 skipped in 3.98 seconds. The skips require an installed wheel. Lint standard v1 passes; I am checking the same number-form and replay tests with pyo3 loaded before final review.
