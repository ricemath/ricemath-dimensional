KEY_TAIL: SVERIF-FIX-R4-1-TYPE-CONSTANT-EXAMPLES
TITLE: Dimensional SVERIF fix R4-1: compiled rustdoc examples for the public types and constants
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 of docs/sverif/report.md (D6.3). No test is ignored for it; the test `d6_3_public_items_have_compiled_examples` passes only through the D6.3 gaps line, and it fails for each listed item that gets an example until the item is removed from that line. Files it may change: the rustdoc of the items on the D6.3 gaps line in src/lib.rs, src/dimension.rs, src/error.rs, src/float.rs, src/matrix.rs, src/rational.rs, src/catalog.rs; docs/sverif/report.md. Pass when: `cargo test --offline --test sverif` passes and tools/gate.sh exits 0 with last line GATE GREEN.
CRITERIA:
1. Given each type and constant on the D6.3 gaps line, when its rustdoc is read, then it has a fenced example under `# Examples`.
2. Given the new examples, when `cargo test --offline --doc` runs, then every example compiles and passes.
3. Given docs/sverif/report.md, when the D6.3 gaps line is read, then it is removed and D6.3 is yes.
4. Given tools/gate.sh, when it runs, then it exits 0 and the last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-2-SCOPE-DOCS-NAME-SPECS
TITLE: Dimensional SVERIF fix R4-2: README and PLAN name every function of the current specs
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 of docs/sverif/report.md (D6.5) and the PLAN.md note of F5. No test is ignored for it; the test `d6_5_scope_docs_name_every_spec_and_binding` passes only through the D6.5 gaps line (`forces2`, `forces3`, `heat2`, `mass2`, `repeating`, `similarity`). PLAN.md lists Archimedes, Galilei, Morton, Dean, Damkohler, Graetz, Jakob and Stefan under Later, but current specs cover them. Files it may change: README.md, PLAN.md, docs/sverif/report.md. Pass when: `cargo test --offline --test sverif` passes and tools/gate.sh exits 0 with last line GATE GREEN.
CRITERIA:
1. Given each spec on the D6.5 gaps line, when README.md and PLAN.md are read, then every function of the spec is named.
2. Given the Later section of PLAN.md, when it is read, then it no longer lists numbers that a current spec covers.
3. Given docs/sverif/report.md, when the D6.5 gaps line is read, then it is removed and D6.5 is yes.
4. Given tools/gate.sh, when it runs, then it exits 0 and the last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-3-BINDING-DOCS-ERROR-ORDER
TITLE: Dimensional SVERIF fix R4-3: binding docs state the error order and f32 argument overflow
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 of docs/sverif/report.md (D6.7). No test is ignored for it; the test `d6_7_error_order_and_f32_overflow_documented` passes only through the D6.7 gaps line. Files it may change: docs/c-api.md, docs/wasm.md, docs/python.md, docs/matlab.md, docs/excel-xll.md, README.md, docs/sverif/report.md. Pass when: `cargo test --offline --test sverif` passes and tools/gate.sh exits 0 with last line GATE GREEN.
CRITERIA:
1. Given each binding doc on the D6.7 gaps line, when it is read, then it states that the first invalid argument in signature order is reported.
2. Given README.md or a binding doc, when it is read, then it states that an f32 argument overflow gives InvalidInput.
3. Given docs/sverif/report.md, when the D6.7 gaps line is read, then it is removed and D6.7 is yes.
4. Given tools/gate.sh, when it runs, then it exits 0 and the last line is GATE GREEN.
