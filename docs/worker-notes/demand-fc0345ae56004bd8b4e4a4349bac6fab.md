Continue the existing C and Python batch implementation without changing its scope.
Inspect retained coverage failures and update the affected language coverage lists.
Run focused tests and gate steps for changed files; the full gate belongs to the factory.
Preserve generated-file rules and existing lint checks.
Reproduced PHP page failure for all four batch names; its generator filtered out existing batch exclusions. Include those exclusions in the generated table and verify the retained fixes.
PHP page now passes 335 checks and the generator check and Ruff pass. mw-test cannot dispatch PHP here (it sent pytest collection options to cargo); use direct focused commands. C/Python batch and retained Java/WebAssembly checks are running.
