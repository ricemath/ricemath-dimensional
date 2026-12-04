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
const group: [number, number][] = [
  [1, 1],
  [-1, 2],
];
const cases: [(...args: number[]) => number, (...args: number[]) => number, number[], number[]][] =
  [
    [functions.stanton, wrapper.f64.stanton.bind(wrapper.f64), [3, 2, 1, 4], [0, 2, 3, 4]],
    [functions.fourier, wrapper.f64.fourier.bind(wrapper.f64), [2, 3, 4], [2, 0, 4]],
    [functions.jakob, wrapper.f64.jakob.bind(wrapper.f64), [2, 3, 4], [2, -3, 4]],
    [functions.stefan, wrapper.f64.stefan.bind(wrapper.f64), [2, 3, 4], [2, -3, 4]],
    [functions.graetz, wrapper.f64.graetz.bind(wrapper.f64), [2, 4, 8, 2], [0, 4, 8, 2]],
    [functions.boiling, wrapper.f64.boiling.bind(wrapper.f64), [8, 2, 4], [0, 2, 4]],
    [functions.schmidt, wrapper.f64.schmidt.bind(wrapper.f64), [2, 4], [8, 2]],
    [functions.sherwood, wrapper.f64.sherwood.bind(wrapper.f64), [3, 2, 4], [0, 2, 4]],
    [functions.lewis, wrapper.f64.lewis.bind(wrapper.f64), [2, 4], [8, 2]],
    [functions.mass_peclet, wrapper.f64.massPeclet.bind(wrapper.f64), [3, 2, 4], [0, 2, 4]],
    [functions.damkohler, wrapper.f64.damkohler.bind(wrapper.f64), [3, 2, 4], [0, 2, 4]],
    [functions.thiele_modulus, wrapper.f64.thieleModulus.bind(wrapper.f64), [2, 3, 4], [2, 0, 4]],
    [functions.mass_stanton, wrapper.f64.massStanton.bind(wrapper.f64), [2, 4], [0, 4]],
    [functions.mass_biot, wrapper.f64.massBiot.bind(wrapper.f64), [3, 2, 4], [0, 2, 4]],
  ];
await test("Given two valid inputs per float function, when called, then wrapper bits match", (): void => {
  for (const [name, member, ...inputs] of cases) {
    for (const args of inputs) {
      assert.equal(name(...args), member(...args), String(name));
    }
  }
});
await test("Given exact functions and two valid inputs, when called, then wrapper results match", (): void => {
  for (const dimensions of [vars, [vars[1] ?? []]]) {
    const ds = dimensions.map((exponents) => ({ exponents }));
    const repeating = Array.from(wrapper.f64.defaultRepeating(ds));
    const order = dimensions.map((_, i) => i).reverse();
    const powers = dimensions.map(() => 2);
    const pairs = [
      [functions.rank(dimensions), wrapper.f64.rank(ds)],
      [
        functions.product_dimension(dimensions, [powers]),
        [wrapper.f64.productDimension(ds, powers).exponents],
      ],
      [functions.nullspace_basis(dimensions), wrapper.f64.nullspaceBasis(ds)],
      [functions.default_repeating(dimensions), repeating.map((x) => [x])],
      [
        functions.repeating_by_preference(dimensions, [order]),
        wrapper.f64.repeatingByPreference(ds, order).map((x) => [x]),
      ],
      [
        functions.is_repeating_set(dimensions, [repeating]),
        wrapper.f64.isRepeatingSet(ds, repeating),
      ],
      [
        functions.pi_groups(dimensions, [repeating]),
        wrapper.f64
          .piGroups(ds, repeating)
          .map((row) => row.flatMap((r) => [Number(r.num), Number(r.den)])),
      ],
    ];
    for (const [actual, expected] of pairs) assert.deepEqual(actual, expected);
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
    (): number => functions.stanton(1, 0, 1, 1),
    (): number => functions.schmidt(1, 0),
    (): number => functions.rank([[0, 17, 0, 0, 0, 0, 0]]),
    (): number[][] => functions.parse_dimension("invalid"),
    (): number[][] => functions.nullspace_basis([]),
    (): number => functions.pi_value(group, [[0, 1]]),
  ])
    assert.throws(invoke, /#NUM!/);
});
