KEY_TAIL: SVERIF-FIX-R3-1-F32-DOC-SENTENCE
TITLE: Dimensional SVERIF fix R3-1: add the f32 rule sentence to 18 float functions
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md (D6.2). No test is ignored for it; the D6.2 test passes only through the gaps line. Files it may change: the rustdoc of the 18 functions named on the D6.2 gaps line in src/, docs/sverif/report.md. Pass when: `cargo test --offline --test sverif` passes and tools/gate.sh exits 0 with last line GATE GREEN.
CRITERIA:
1. Given each function of the D6.2 gaps line, when its rustdoc is read, then it states the f32 calculation rule.
2. Given the report, when the D6.2 gaps line is read, then it is empty or removed and D6.2 is yes.
3. Given tools/gate.sh, when it runs, then it exits 0 and the last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R3-2-DOCS-SCOPE-WITNESSES
TITLE: Dimensional SVERIF fix R3-2: named witness tests for D6.3 to D6.7 and D7.2
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 of docs/sverif/report.md (D6.3 to D6.7, D7.2). No test is ignored for it; the statements are SKIPPED because no test names them. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `cargo test --offline --test sverif` passes and tools/gate.sh exits 0 with last line GATE GREEN.
CRITERIA:
1. Given the public items of src/, when a test scans the rustdoc, then each has a compiled example (D6.3).
2. Given the guides and rustdoc, when a test reads them, then integer dimension exponents and half-integer pi exponents are distinguished (D6.4).
3. Given the examples and catalog text, when a test scans them, then no unit conversion factor or property table appears (D6.6).
4. Given the fresh points and fixtures, when a test counts rows by route, function and type, then every O, X and P obligation has a nonzero count or a named unavailable-X case (D7.2).
5. Given tools/gate.sh, when it runs, then it exits 0 and the last line is GATE GREEN.
