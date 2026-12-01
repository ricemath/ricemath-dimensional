Implement the public-function rustdoc section check and add it to the project gate.
Add Rust integration coverage for missing sections, Result errors, and valid documentation.
Keep fixture data and runtime behavior unchanged; use only Python standard library.
Run focused tests first, then the complete gate including strict rustdoc link checks.

The gate already runs strict rustdoc. The graph index is empty, so direct reads are required. Public const methods need sections too.
Added Rust regression tests first; checking the expected failures before implementing the checker.
Checker tests now pass except the crate audit, which correctly finds seven undocumented const methods. Added their sections and executable examples.
Focused Rust tests pass in 0.19 seconds; Ruff needs no baseline changes. Full gate is running with the new check.
Full gate reached GATE GREEN. Final review reproduced two parser edge cases (nested comments and function-type bounds); adding their fixes and rerunning the gate.
Complete: both parser edge cases are fixed and covered; five focused tests pass, all 56 doctests pass, and the final full gate ends GATE GREEN. Diff whitespace check passes; no lint exceptions added.
