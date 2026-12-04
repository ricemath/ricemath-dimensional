import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { DimensionalError, load, STATUS } from "../../wasm/js/dimensional.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { catalog, find, grashof, rayleigh } from "../src/functions.ts";

await test("Given no engine, when accessed, then initialization is required", (): void => {
  assert.throws((): unknown => engine(), /engine.*not.*set/i);
});

const path = process.env.RICEMATH_DIMENSIONAL_WASM;
assert.ok(path, "RICEMATH_DIMENSIONAL_WASM must name the wasm module");
const wrapper = await load(await readFile(path));
setEngine(wrapper);

await test("Given wasm, when dispatched, then all four functions equal f64 bit for bit", (): void => {
  assert.equal(engine(), wrapper);
  assert.equal(catalog(), wrapper.f64.catalog());
  for (const symbol of ["Re", "Gr", "Ra"]) assert.equal(find(symbol), wrapper.f64.find(symbol));
  for (const beta of [-0.5, 0, 0.5]) {
    assert.equal(grashof(2, beta, 4, 2, 2), wrapper.f64.grashof(2, beta, 4, 2, 2));
    assert.equal(rayleigh(2, beta, 4, 2, 2, 1), wrapper.f64.rayleigh(2, beta, 4, 2, 2, 1));
  }
});

await test("Given invalid input, when called, then NUM names the first input", (): void => {
  assert.throws((): number => grashof(0, 1, 1, 1, 1), /#NUM!.*g/);
  assert.throws((): number => find("unknown"), /#NUM!.*symbol/);
  assert.throws((): number => rayleigh(1, 1, 1, 1, 1, NaN), /#NUM!.*alpha/);
  assert.throws((): number => grashof(1, 1, 1, 1e300, 1), /#NUM!/);
});

await test("Given dimensional errors, when mapped, then factory receives code and detail", (): void => {
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  for (const [status, code, expected] of [
    [STATUS.INVALID_INPUT, "invalid_input", "#NUM!"],
    [STATUS.NO_VALUE, "no_value", "#NUM!"],
    [STATUS.BAD_CALL, "bad_call", "#VALUE!"],
    [STATUS.PANIC, "panic", "#VALUE!"],
  ] as const) {
    assert.throws(
      (): never =>
        call((): never => {
          throw new DimensionalError(status, code, "nu", "test reason");
        }),
      new RegExp(`${expected.replace("!", "!")}.*nu.*test reason`),
    );
  }
  const original = new TypeError("unrelated");
  assert.throws(
    (): never =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
  assert.equal(
    call((): number => 42),
    42,
  );
});
