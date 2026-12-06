import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/dimensional.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const path = process.env.RICEMATH_DIMENSIONAL_WASM;
assert.ok(path, "RICEMATH_DIMENSIONAL_WASM must name the wasm module");
const wrapper = await load(await readFile(path));
setEngine(wrapper);
const w = wrapper.f64;
const vars = [
  [0, 2, 0, 0, 0, 0, 0],
  [0, 1, 0, 0, 0, 0, 0],
  [0, 0, 1, 0, 0, 0, 0],
];
const group: [number, number][] = [
  [1, 1],
  [-1, 2],
];
const cases: [(...args: number[]) => number, (...args: number[]) => number, number[], number[]][] =
  [
    [f.stanton, w.stanton.bind(w), [3, 2, 1, 4], [0, 2, 3, 4]],
    [f.fourier, w.fourier.bind(w), [2, 3, 4], [2, 0, 4]],
    [f.jakob, w.jakob.bind(w), [2, 3, 4], [2, -3, 4]],
    [f.stefan, w.stefan.bind(w), [2, 3, 4], [2, -3, 4]],
    [f.graetz, w.graetz.bind(w), [2, 4, 8, 2], [0, 4, 8, 2]],
    [f.boiling, w.boiling.bind(w), [8, 2, 4], [0, 2, 4]],
    [f.schmidt, w.schmidt.bind(w), [2, 4], [8, 2]],
    [f.sherwood, w.sherwood.bind(w), [3, 2, 4], [0, 2, 4]],
    [f.lewis, w.lewis.bind(w), [2, 4], [8, 2]],
    [f.mass_peclet, w.massPeclet.bind(w), [3, 2, 4], [0, 2, 4]],
    [f.damkohler, w.damkohler.bind(w), [3, 2, 4], [0, 2, 4]],
    [f.thiele_modulus, w.thieleModulus.bind(w), [2, 3, 4], [2, 0, 4]],
    [f.mass_stanton, w.massStanton.bind(w), [2, 4], [0, 4]],
    [f.mass_biot, w.massBiot.bind(w), [3, 2, 4], [0, 2, 4]],
  ];
await test("Given two valid inputs per float function, when called, then wrapper bits match", (): void => {
  for (const [name, member, ...inputs] of cases) {
    for (const args of inputs) {
      assert.equal(name(...args), member(...args), String(name));
    }
  }
});
await test("Given exact functions and two valid inputs, when called, then wrapper results match", (): void => {
  for (const dims of [vars, [vars[1] ?? []]]) {
    const ds = dims.map((exponents) => ({ exponents }));
    const rep = Array.from(w.defaultRepeating(ds));
    const order = dims.map((_, i) => i).reverse();
    const powers = dims.map(() => 2);
    const pairs = [
      [f.rank(dims), w.rank(ds)],
      [f.product_dimension(dims, [powers]), [w.productDimension(ds, powers).exponents]],
      [f.nullspace_basis(dims), w.nullspaceBasis(ds)],
      [f.default_repeating(dims), rep.map((x) => [x])],
      [
        f.repeating_by_preference(dims, [order]),
        w.repeatingByPreference(ds, order).map((x) => [x]),
      ],
      [f.is_repeating_set(dims, [rep]), w.isRepeatingSet(ds, rep)],
      [
        f.pi_groups(dims, [rep]),
        w.piGroups(ds, rep).map((row) => row.flatMap((r) => [Number(r.num), Number(r.den)])),
      ],
    ];
    for (const [actual, expected] of pairs) assert.deepEqual(actual, expected);
  }
  for (const text of ["L^2 T^-1", "Theta"]) {
    const dimension = w.parseDimension(text);
    assert.deepEqual(f.parse_dimension(text), [dimension.exponents]);
    assert.equal(
      f.format_dimension([Array.from(dimension.exponents)], 140),
      w.formatDimension(dimension, 140),
    );
  }
  for (const values of [
    [2, 4],
    [8, 16],
  ]) {
    const rational = group.map(([num, den]) => ({ num, den }));
    assert.equal(f.pi_value(group, [values]), w.piValue(rational, values));
    assert.equal(
      f.prototype_value(group, [values], [[1, 8]], 0),
      w.prototypeValue(rational, values, [1, 8], 0),
    );
  }
});
await test("Given one invalid input per module, when called, then Excel errors match", (): void => {
  for (const invoke of [
    (): number => f.stanton(1, 0, 1, 1),
    (): number => f.schmidt(1, 0),
    (): number => f.rank([[0, 17, 0, 0, 0, 0, 0]]),
    (): number[][] => f.parse_dimension("invalid"),
    (): number[][] => f.nullspace_basis([]),
    (): number => f.pi_value(group, [[0, 1]]),
  ])
    assert.throws(invoke, /#NUM!/);
});
