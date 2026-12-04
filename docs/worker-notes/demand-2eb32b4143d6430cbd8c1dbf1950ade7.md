Implement the ten MATLAB slice and buffer wrappers through the existing generator and gateway.
Write shape and error tests first, then regenerate wrappers and run focused checks.
Keep changes within the named implementation files plus this required worker record.
Base generator skips thirteen functions; include echelon_form, parse_dimension, and find to meet the empty skipped-list criterion.
Added test_shapes.m first: all ten wrappers, float bits, column buffers, empty slices and invalid lengths.
- 2026-12-04T05:15:50Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: docs/worker-notes/demand-2eb32b4143d6430cbd8c1dbf1950ade7.md, matlab/tests/test_shapes.m.
Base shape tests fail 0/5 because wrappers do not exist. Generator now emits all slice forms; fixing Octave C type compatibility before lint.
The first implementation builds; focused Octave and MATLAB/Python lint checks are running. Preserve C indices as zero-based uint64 values.
Focused Octave shape tests pass 5/5. Refactored generator and MATLAB dispatcher to satisfy complexity limits without lint exceptions.
All five new Octave blocks pass; MATLAB style and complexity checks pass. Started the full gate and strict C analysis.
Strict gcc analysis passes after explicit Octave index casts. A direct Rust rlib probe could not link; checking recorded result bits through the Rust C exports instead.
Recorded f64/f32 pi and prototype bits through typed Rust C calls; they match the tests. Expanded buffer and malformed-input coverage; rerunning lint and shape tests before the gate.
MATLAB and Python lint checks pass without exceptions. Expanded shape tests now cover full-capacity buffers, missing struct fields and embedded-null text.
All seven shape blocks pass in 0.218 seconds. gcc, clang-tidy and cppcheck report no gateway findings; full gate rerun is in progress.
Full gate has passed workspace Rust tests and lint tests. Generator --check passes and --list-skipped emits zero bytes; waiting for the remaining gate steps.
Gate stopped at Go staticcheck because its default cache is outside writable roots. Rerun with XDG_CACHE_HOME, STATICCHECK_CACHE and GOLANGCI_LINT_CACHE under target/cache; no repository configuration changes.
Scope review against the actual checkout base finds only authorized MATLAB files, the generator and the required notes. Added lines outside generated files: 335, below 400.
Writable-cache rerun has passed Go static analysis (zero issues). Waiting for race tests and the MATLAB and Excel gate steps; implementation remains unchanged.
Go analysis, race tests and cross builds pass with writable caches. The full gate is now checking Perl before Python, MATLAB and Excel.
Finished: all thirteen previously skipped wrappers are generated, seven shape test blocks pass in 0.218 seconds, generator drift check passes, and the full gate exits 0 with last line GATE GREEN using writable build caches. No commit or push was run.
