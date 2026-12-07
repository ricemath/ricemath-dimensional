# @ricemath/dimensional

Dimensional analysis and named dimensionless numbers in JavaScript: the WebAssembly module of the Rust
crate `ricemath-dimensional` with a thin wrapper. The wrapper computes nothing; every result comes
from the module.

## Install

```sh
npm install @ricemath/dimensional
```

## Example (Node 22 or later)

```js
import {load, DimensionalError} from "@ricemath/dimensional";

const m = await load(); // loads dimensional.wasm from the package
console.log(m.version);
console.log(m.f64.reynolds(2, 3, 5, 2));
try {
  m.f64.reynolds(1, 1, 1, 0);
} catch (e) {
  if (e instanceof DimensionalError) console.log(e.code, e.reason);
}
```

`load(bytes)` still accepts the module bytes or a compiled `WebAssembly.Module`. In a browser,
`load()` fetches `dimensional.wasm` next to `dimensional.js`.

The full API, the status codes and the error fields are in
[docs/wasm.md](https://github.com/ricemath/ricemath-dimensional-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
