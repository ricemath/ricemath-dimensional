Continue the retained Perl Pi port and preserve its existing acceptance criteria.
Inspect the repository rules, Pi implementation, tests, and declared gate.
Resolve the retained formatting failure within the named Perl files.
Run focused replay tests and the full gate, recording evidence and remaining limits.
Confirmed the retained failure is perltidy layout in Pi::_invalid; applied the configured formatter. The focused Pi replay is running.
Focused prove passed in 16 seconds: 310 fixture rows plus Rust edge cases. Pi.pm perlcritic and POD checks pass; full gate has passed initial formatting and lint stages.
