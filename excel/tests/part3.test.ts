import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/dimensional.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.env.RICEMATH_DIMENSIONAL_WASM;
assert.ok(path, "RICEMATH_DIMENSIONAL_WASM must name the wasm module");
const wrapper = await load(await readFile(path));
setEngine(wrapper);
const vars = [
  [0, 2, 0, 0, 0, 0, 0],
  [0, 1, 0, 0, 0, 0, 0],
  [0, 0, 1, 0, 0, 0, 0],
];
const group = [
  [1, 1],
  [-1, 2],
];
const cases = [
  ["stanton", "stanton", [3, 2, 1, 4], [0, 2, 3, 4]],
  ["fourier", "fourier", [2, 3, 4], [2, 0, 4]],
  ["jakob", "jakob", [2, 3, 4], [2, -3, 4]],
  ["stefan", "stefan", [2, 3, 4], [2, -3, 4]],
  ["graetz", "graetz", [2, 4, 8, 2], [0, 4, 8, 2]],
  ["boiling", "boiling", [8, 2, 4], [0, 2, 4]],
  ["schmidt", "schmidt", [2, 4], [8, 2]],
  ["sherwood", "sherwood", [3, 2, 4], [0, 2, 4]],
  ["lewis", "lewis", [2, 4], [8, 2]],
  ["mass_peclet", "massPeclet", [3, 2, 4], [0, 2, 4]],
  ["damkohler", "damkohler", [3, 2, 4], [0, 2, 4]],
  ["thiele_modulus", "thieleModulus", [2, 3, 4], [2, 0, 4]],
  ["mass_stanton", "massStanton", [2, 4], [0, 4]],
  ["mass_biot", "massBiot", [3, 2, 4], [0, 2, 4]],
];
await test("Given two valid inputs per float function, when called, then wrapper bits match", (): void => {
  for (const [name, member, ...inputs] of cases) {
    for (const args of inputs) {
      assert.equal(
        Reflect.apply(Reflect.get(functions, name), null, args),
        Reflect.apply(Reflect.get(wrapper.f64, member), null, args),
        String(name),
      );
    }
  }
});
await test("Given exact functions and two valid inputs, when called, then wrapper results match", (): void => {
  for (const dimensions of [vars, [vars[1]]]) {
    const ds = dimensions.map((exponents) => ({ exponents }));
    assert.equal(functions.rank(dimensions), wrapper.f64.rank(ds));
    assert.deepEqual(functions.product_dimension(dimensions, [dimensions.map(() => 2)]), [
      wrapper.f64.productDimension(
        ds,
        dimensions.map(() => 2),
      ).exponents,
    ]);
    assert.deepEqual(functions.nullspace_basis(dimensions), wrapper.f64.nullspaceBasis(ds));
    const repeating = wrapper.f64.defaultRepeating(ds);
    assert.deepEqual(
      functions.default_repeating(dimensions),
      repeating.map((x) => [x]),
    );
    const order = dimensions.map((_, i) => i).reverse();
    assert.deepEqual(
      functions.repeating_by_preference(dimensions, [order]),
      wrapper.f64.repeatingByPreference(ds, order).map((x) => [x]),
    );
    assert.equal(
      functions.is_repeating_set(dimensions, [repeating]),
      wrapper.f64.isRepeatingSet(ds, repeating),
    );
    assert.deepEqual(
      functions.pi_groups(dimensions, [repeating]),
      wrapper.f64
        .piGroups(ds, repeating)
        .map((row) => row.flatMap((r) => [Number(r.num), Number(r.den)])),
    );
  }
  for (const text of ["L^2 T^-1", "Theta"]) {
    const dimension = wrapper.f64.parseDimension(text);
    assert.deepEqual(functions.parse_dimension(text), [dimension.exponents]);
    assert.equal(
      functions.format_dimension([Array.from(dimension.exponents)], 140),
      wrapper.f64.formatDimension(dimension, 140),
    );
  }
  for (const values of [
    [2, 4],
    [8, 16],
  ]) {
    const rational = group.map(([num, den]) => ({ num, den }));
    assert.equal(functions.pi_value(group, [values]), wrapper.f64.piValue(rational, values));
    assert.equal(
      functions.prototype_value(group, [values], [[1, 8]], 0),
      wrapper.f64.prototypeValue(rational, values, [1, 8], 0),
    );
  }
});
await test("Given one invalid input per module, when called, then Excel errors match", (): void => {
  for (const invoke of [
    () => functions.stanton(1, 0, 1, 1),
    () => functions.schmidt(1, 0),
    () => functions.rank([[0, 17, 0, 0, 0, 0, 0]]),
    () => functions.parse_dimension("invalid"),
    () => functions.nullspace_basis([]),
    () => functions.pi_value(group, [[0, 1]]),
  ])
    assert.throws(invoke, /#NUM!/);
});
