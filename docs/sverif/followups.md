KEY_TAIL: SVERIF-FIX-R2-1-WASM-GO-PY-ERROR-WITNESS
TITLE: Dimensional SVERIF fix R2-1: named witnesses for the wasm, Go and Python binding statements
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md (D5.4 to D5.6, D5.9, D5.10, D5.12, D5.14). No test is ignored for it; the statements are SKIPPED because no test names them. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `cargo test --offline --test sverif` passes and tools/gate.sh exits 0 with last line GATE GREEN.
CRITERIA:
1. Given the wasm export list of wasm/src/lib.rs, when a test reads it, then it names each export of D5.4 and a malformed call is reported as BAD_CALL.
2. Given the Go and Python error types, when a test runs the existing binding tests, then InvalidInput and NoValue stay distinct with field and reason.
3. Given tools/gate.sh, when it runs, then it exits 0 and the last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R2-2-DOCS-AND-VALIDATION-AUDIT
TITLE: Dimensional SVERIF fix R2-2: audit the documentation and validation statements
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md (D6.1 to D6.7, D7.2 to D7.5). Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `cargo test --offline --test sverif` passes and tools/gate.sh exits 0 with last line GATE GREEN.
CRITERIA:
1. Given each public item, when a test reads its rustdoc, then the sections of D6.1 and D6.2 exist or the item is listed in the report.
2. Given a result perturbed beyond its bound, when the replay arithmetic runs, then it is rejected (D7.3, D7.4).
3. Given every test marked ignore, when the inventory runs, then each has a concrete reason (D7.5).
4. Given tools/gate.sh, when it runs, then it exits 0 and the last line is GATE GREEN.
