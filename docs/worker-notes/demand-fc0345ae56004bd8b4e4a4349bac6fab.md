Continue the existing C and Python batch implementation without changing its scope.
Inspect retained coverage failures and update the affected language coverage lists.
Run focused tests and gate steps for changed files; the full gate belongs to the factory.
Preserve generated-file rules and existing lint checks.
Reproduced PHP page failure for all four batch names; its generator filtered out existing batch exclusions. Include those exclusions in the generated table and verify the retained fixes.
PHP page now passes 335 checks and the generator check and Ruff pass. mw-test cannot dispatch PHP here (it sent pytest collection options to cargo); use direct focused commands. C/Python batch and retained Java/WebAssembly checks are running.
PHP coverage, errors, loader, page and replay all pass after regeneration; Java coverage and all five C batch tests pass. Rust batch tests pass; waiting for Python buffer, WebAssembly export and C sanitizer/lint results.
Finished: Python buffer test passes (0.33 s), WebAssembly export parity passes, clang-tidy exits 0, and ASan/UBSan C smoke passes 1416 checks. The generator and generated PHP page are the only implementation changes this run; changelog and these required notes record them. Full gate intentionally left to the factory under the session rule.
