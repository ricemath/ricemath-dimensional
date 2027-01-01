I will resolve the three reported Python typing errors in the existing number forms work.
I will inspect repository rules and the affected tests before editing.
I will preserve runtime behavior and verify focused tests and applicable lint commands.
The full gate is reserved for factory merge checks by this task's run instructions.
Fixed the intentional invalid-input call, wrapper metadata access, and nullable AST return annotation; checking types and focused runtime behavior next.
Pyright passed, but ruff rejected constant getattr calls; replaced them with an explicit callable cast for invalid input and vars for wrapper metadata. mw-test routed Python paths to cargo and failed, so running the named Python tests directly.
Focused tests passed: 162 passed, 3 skipped in 0.82 s. Generator checks, language coverage, cargo fmt and workspace clippy passed; package verifytypes scored 100%. Final ruff syntax fixes are complete; rerunning the final tests and type check.
Final Python run: 162 passed, 3 skipped in 0.73 s; pyright has zero findings, both ruff checks pass, lint-standard checks pass. No full gate was run, per run instructions; factory must verify criterion 4 on the complete head.
mw-test also failed on the Rust selector by injecting --collect-only into cargo. Direct cargo test --offline --locked -j 2 --test python_number_forms passed all three tests. All requested typing fixes are finished; full gate remains with the factory.
