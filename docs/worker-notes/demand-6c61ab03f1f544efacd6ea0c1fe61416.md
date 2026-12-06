Will reproduce the reported TS2345 finding in wasm/js/dimensional.js.
Will keep runtime behavior and public signatures unchanged and edit only the required code and this task record.
Will run focused lint and replay checks, then tools/gate.sh, and record results here.
Initial focused tsc check passes with TypeScript 5.9.3; no dimensional.js baseline entry exists. Checking the gate toolchain before deciding whether the reported site is already clear.
Direct checking of dimensional.js reproduces TS2345 at WebAssembly.compile; the project check selects the sibling declaration file. Added an ArrayBuffer JSDoc assertion at the existing view construction, with no runtime change.
Focused direct JavaScript type check now passes; project tsc and node --check also pass. Gate has passed clippy, lint policy, Rust fixture tests in both modes, C smoke tests, and is building WebAssembly.
