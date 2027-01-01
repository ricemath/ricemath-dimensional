I will inspect the existing Python number dispatch, generator, and coverage against the number forms catalog.
I will preserve existing plain float behavior and implement only missing forms or fixes.
I will run focused Python, generator, and lint checks; the factory runs the full gate.
The base already has number forms; I found missing dispatch type hints and weak example/coverage checks. I added regression tests before fixing the dispatch and generator.
The C library built offline. The new regressions are queued with mw-test; I implemented exact mixed-int conversion checks, strict i64 input validation, and generated same-name ratio hints. Lint exposed existing issues in the forms code, which I am fixing next.
mw-test selected Cargo for the Python paths and collected zero tests; I switched to the declared gate's focused pytest command. The first focused number-form run passes; generated formatting and catalog-driven coverage are next.
