// Checks the measured inputs of the JavaScript wrapper against tests/data/uncertain_reference.tsv.
// Run: node --test wasm/tests/uncertain.mjs (needs the built module: cargo build --release --target wasm32-unknown-unknown -p ricemath-dimensional-wasm).
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {test} from "node:test";
import {fileURLToPath, pathToFileURL} from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const wasmPath = process.env.RICEMATH_WASM ?? `${root}target/wasm32-unknown-unknown/release/ricemath_dimensional_wasm.wasm`;
const {load, DimensionalError} = await import(pathToFileURL(`${root}wasm/js/dimensional.js`).href);
const dimensional = await load(readFileSync(wasmPath));
const f64 = dimensional.f64;

/** The member name of a Rust path such as `heat::stefan`. @param {string} path */
const member = (path) => (path.split("::")[1] ?? "").replace(/_(\w)/g, (_, c) => c.toUpperCase());
/** Rows with independent inputs. */
const rows = readFileSync(`${root}tests/data/uncertain_reference.tsv`, "utf8").split("\n")
  .filter((line) => line && !line.startsWith("#")).map((line) => line.split("\t"))
  .filter((f) => Number(f[3]) === 0 && f[0] !== undefined && typeof f64[member(f[0])] === "function")
  .map((f) => ({
    name: member(f[0] ?? ""), values: (f[1] ?? "").split(",").map(Number), spreads: (f[2] ?? "").split(",").map(Number),
    gradient: (f[4] ?? "").split(",").map(Number), deviation: Number(f[5]), rtol: Number(f[6]),
  }));
const close = (a, b, rtol) => Math.abs(a - b) <= rtol * Math.max(Math.abs(b), Number.MIN_VALUE) + 1e-300;

test("Plain JavaScript compatibility: numeric calls keep their bits and errors", () => {
  assert.equal(f64.reynolds(2, 3, 5, 2), 15);
  assert.throws(() => f64.reynolds(1, 1, 1, 0), DimensionalError);
  assert.throws(() => f64.reynolds(1, 1, 1), (e) => e.code === "bad_call");
  assert.equal(typeof f64.reynolds(2, 3, 5, 2), "number");
});

test("JavaScript reference results: every position and all positions", () => {
  assert.ok(rows.length > 30);
  for (const row of rows) {
    const plain = f64[row.name](...row.values);
    const all = f64[row.name](...row.values.map((value, i) => ({value, stdDev: row.spreads[i]})));
    assert.equal(Object.is(all.value, plain), true, `${row.name} nominal bits`);
    assert.ok(close(all.stdDev, row.deviation, row.rtol * 100), `${row.name} stdDev ${all.stdDev} vs ${row.deviation}`);
    row.gradient.forEach((g, i) => assert.ok(close(all.gradient[i], g, row.rtol * 100), `${row.name} gradient ${i}`));
    for (let k = 0; k < row.values.length; k += 1) {
      const mixed = f64[row.name](...row.values.map((value, i) => (i === k ? {value, stdDev: row.spreads[k]} : value)));
      assert.equal(Object.is(mixed.value, plain), true);
      assert.ok(close(mixed.stdDev, Math.abs(row.gradient[k]) * (row.spreads[k] ?? 0), 1e-6), `${row.name} position ${k}`);
    }
    const exact = f64[row.name](...row.values.map((value) => ({value, stdDev: 0})));
    assert.equal(exact.stdDev, 0);
    assert.equal(exact.warnings.length, 0);
  }
});

test("Independent JavaScript inputs: variance is the sum of squared contributions, also for dt", () => {
  const r = f64.jakob({value: 4, stdDev: 0.1}, {value: 2, stdDev: 0.05}, {value: 8, stdDev: 0.2});
  const g = r.gradient;
  const variance = (g[0] * 0.1) ** 2 + (g[1] * 0.05) ** 2 + (g[2] * 0.2) ** 2;
  assert.ok(close(r.stdDev ** 2, variance, 1e-12));
  assert.ok(close(g[1], 4 / 8, 1e-12));
});

test("Invalid JavaScript inputs: deviations, Uncertain objects and plain errors", () => {
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws(() => f64.mach({value: 1, stdDev: bad}, 1), (e) => e instanceof DimensionalError && /stdDev/.test(e.message) && e.input === "v");
  }
  class Uncertain { constructor() { this.value = 1; this.stdDev = 0.1; } }
  assert.throws(() => f64.mach(new Uncertain(), 1), (e) => /correlations/.test(e.message));
  assert.throws(() => f64.mach({value: 1, stdDev: 1}, 0), (e) => e instanceof DimensionalError && e.input === "c");
  assert.throws(() => f64.mach({value: 1, stdDev: 1}, -1), (e) => e instanceof DimensionalError && e.input === "c");
});

/** Run `body` with console.warn recorded. @param {() => any} body */
function warned(body) {
  const seen = [];
  const original = console.warn;
  console.warn = (...parts) => seen.push(parts.join(" "));
  try { return {result: body(), seen}; } finally { console.warn = original; }
}

test("JavaScript range warning: near_limit in both channels", () => {
  const {result, seen} = warned(() => f64.mach(1, {value: 1, stdDev: 0.6}));
  assert.deepEqual(result.warnings, [{kind: "near_limit", input: "c"}]);
  assert.deepEqual(seen, ["near_limit: c"]);
  const quiet = warned(() => f64.mach(1, {value: 100, stdDev: 0.6}));
  assert.equal(quiet.seen.length, 0);
});

test("JavaScript corners: a vertical tangent corner stays finite and is reported, never an error", () => {
  const r = f64.thieleModulus(1, {value: 0, stdDev: 0}, 1);
  assert.equal(Number.isFinite(r.value), true);
  assert.equal(r.value, f64.thieleModulus(1, 0, 1));
  assert.equal(r.stdDev === 0 || r.stdDev === null, true);
  const wide = f64.thieleModulus(1, {value: 0, stdDev: 0.1}, 1);
  assert.equal(Number.isFinite(wide.value), true);
  assert.equal(wide.stdDev === null || Number.isFinite(wide.stdDev), true);
});

test("JavaScript jumps: an excluded pole makes only the affected outputs null", () => {
  const {result} = warned(() => f64.eckert(1, 1, {value: 0.1, stdDev: 0.2}));
  assert.equal(result.stdDev, null);
  assert.equal(result.gradient, null);
  assert.equal(typeof result.unavailable.stdDev, "string");
  assert.equal(result.value, f64.eckert(1, 1, 0.1));
});

test("JavaScript release checks: f32 uses the same records", () => {
  const r = dimensional.f32.mach({value: 6, stdDev: 0.5}, 2);
  assert.equal(r.value, dimensional.f32.mach(6, 2));
});
