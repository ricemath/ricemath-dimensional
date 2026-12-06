Will reproduce the reported TS2345 finding in wasm/js/dimensional.js.
Will keep runtime behavior and public signatures unchanged and edit only the required code and this task record.
Will run focused lint and replay checks, then tools/gate.sh, and record results here.
Initial focused tsc check passes with TypeScript 5.9.3; no dimensional.js baseline entry exists. Checking the gate toolchain before deciding whether the reported site is already clear.
Direct checking of dimensional.js reproduces TS2345 at WebAssembly.compile; the project check selects the sibling declaration file. Added an ArrayBuffer JSDoc assertion at the existing view construction, with no runtime change.
Focused direct JavaScript type check now passes; project tsc and node --check also pass. Gate has passed clippy, lint policy, Rust fixture tests in both modes, C smoke tests, and is building WebAssembly.
Gate stopped in unrelated Go compilation: disk quota exceeded in the default temporary directory. Checking available storage and trying a task-local temporary directory if possible.
Retry with TMPDIR in target/task-tmp has passed the earlier Go storage failure and reached Go static analysis. An inline Node test passed all six load forms: ArrayBuffer, Uint8Array, DataView, offset typed view, offset DataView, and WebAssembly.Module, in f64 and f32.
Go lint and race tests passed. Gate is running Go cross builds; the source change remains one JSDoc assertion, with the public declarations and exception baseline unchanged.
Gate retry stopped at Go Windows cross compilation: the installed Go standard library lacks internal/runtime/syscall/windows and internal/syscall/windows packages. No repository fix is appropriate; running the downstream JavaScript fixture replay directly.
Downstream JavaScript replay matched 1394 f64 fixture lines. Its first full-suite attempt hit the same default temporary-directory quota in add-in setup; retry uses the working task-local TMPDIR and the gate JavaScript tool path.
Finished: all 26 downstream Node tests pass, including 1394 bit-identical fixture lines; direct JavaScript tsc, configured tsc, node syntax, clippy, lint policy, Rust tests and C checks pass. Full gate cannot reach GATE GREEN because the installed Go Windows standard library is incomplete. No matching baseline entry existed to remove; runtime expressions and public signatures are unchanged.
