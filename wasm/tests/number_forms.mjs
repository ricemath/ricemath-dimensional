// Number forms are checked against the shared index, not the generated wrapper inventory.
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {test} from "node:test";
import {load, DimensionalError} from "../js/dimensional.js";

const root = new URL("../../", import.meta.url);
const path = process.env.RICEMATH_WASM ?? new URL("target/wasm32-unknown-unknown/release/ricemath_dimensional_wasm.wasm", root);
const m = await load(readFileSync(path));
const lines = readFileSync(new URL("docs/number-forms.tsv", root), "utf8").trim().split("\n");
const columns = lines.shift().split("\t");
const rows = lines.map((line) => Object.fromEntries(line.split("\t").map((value, i) => [columns[i], value])));
const member = (name) => name.replace(/_(\w)/g, (_, c) => c.toUpperCase());

const declarations = readFileSync(new URL("wasm/js/number_forms.d.ts", root), "utf8");
const close = (a, b) => assert.ok(Math.abs(a - b) <= 1e-12 * Math.abs(b) + Number.MIN_VALUE, `${a} != ${b}`);

function ratio(text) {
  const [mantissa, exponent = "0"] = text.replace("_f64", "").trim().toLowerCase().split("e");
  const digits = mantissa.split(".");
  const shift = Number(exponent) - (digits[1]?.length ?? 0);
  return {num: BigInt(digits.join("")) * 10n ** BigInt(Math.max(shift, 0)), den: 10n ** BigInt(Math.max(-shift, 0))};
}

test("Given the index, when coverage and examples run, then every form exists or the page gives its reason", () => {
  let exercised = 0;
  for (const row of rows) {
    if (row.f64 !== "yes") continue;
    const name = member(row.function);
    const scalar = !row.example.includes("&[");
    for (const [column, suffix] of [["f32", "F32"], ["ratio", "Ratio"], ["integer", "I64"]]) {
      if (row[column] === "-") {
        assert.equal(m.f64[name + suffix], undefined, name + suffix);
        continue;
      }
      if (!scalar) {
        assert.equal(typeof m.f64[name + suffix], "function", name + suffix);
        assert.ok(declarations.includes(`${name}${suffix}(`), name + suffix);
        const args = name === "piValue" ? [[{num: -1n, den: 1n}], [4]] : [[{num: 1n, den: 1n}], [4], [1], 0];
        assert.equal(m.f64[name + suffix](...args), m.f32[name](...args));
        assert.equal(m.f32[name + suffix](...args), m.f32[name](...args));
        continue;
      }
      assert.equal(typeof m.f64[name + suffix], "function", name + suffix);
      assert.ok(declarations.includes(`${name}${suffix}(`), name + suffix);
      const ratios = row.example.split(",").map(ratio);
      const values = ratios.map(({num, den}) => Number(num) / Number(den));
      if (column === "f32") {
        const expected = m.f32[name](...values.map(Math.fround));
        assert.equal(m.f64[name + suffix](...values), expected);
        assert.equal(m.f32[name + suffix](...values), expected);
        assert.equal(Math.fround(expected), expected);
        assert.throws(() => m.f64[name + suffix](1e40, ...values.slice(1)), DimensionalError);
      } else {
        const inputs = column === "integer" ? ratios.map(({num}) => num) : ratios;
        const expected = m.f64[name](...inputs.map((v) => typeof v === "bigint" ? Number(v) : Number(v.num) / Number(v.den)));
        const result = m.f64[name + suffix](...inputs);
        assert.equal(typeof result, row.ratio === "exact" ? "object" : "number");
        close(typeof result === "number" ? result : Number(result.num) / Number(result.den), expected);
        if (column === "ratio") {
          const mixed = ratios.map((q) => q.den === 1n ? q.num : q);
          assert.deepEqual(m.f64[name + suffix](...mixed), result);
          assert.throws(() => m.f64[name + suffix]({num: 1n, den: 0n}, ...inputs.slice(1)), DimensionalError);
        }
        assert.throws(() => m.f64[name + suffix](1n << 63n, ...inputs.slice(1)), DimensionalError);
        const big = [9007199254740993n, ...inputs.slice(1).map(() => 1n)];
        if (row.ratio === "rounded") assert.throws(() => m.f64[name + suffix](...big), DimensionalError);
        else assert.equal(typeof m.f64[name + suffix](...big).num, "bigint");
      }
      exercised += 1;
    }
  }
  assert.ok(exercised > 100);
});

test("Given exact and rounded inputs, when transported, then integers are exact or rejected", () => {
  assert.deepEqual(m.f64.machRatio(9007199254740993n, 1n), {num: 9007199254740993n, den: 1n});
  assert.deepEqual(m.f64.machRatio({num: -2n, den: -4n}, 1n), {num: 1n, den: 2n});
  assert.deepEqual(m.f64.eulerRatio(-(1n << 63n), 1n, 1n), {num: -(1n << 63n), den: 1n});
  assert.deepEqual(m.f64.machRatio(1n << 62n, {num: 1n, den: 4n}), {num: 1n << 64n, den: 1n});
  assert.throws(() => m.f64.froudeRatio(9007199254740993n, 1n, 1n), DimensionalError);
  assert.throws(() => m.f64.froudeRatio({num: 9007199254740993n, den: 1n}, 1n, 1n), DimensionalError);
  assert.throws(() => m.f64.machRatio(1, 1n), DimensionalError);
  assert.throws(() => m.f64.machRatio(1n), DimensionalError);
  assert.equal(m.f64.machF32(1.00000006, 3.0000002), m.f32.mach(Math.fround(1.00000006), Math.fround(3.0000002)));
});


test("Given the plain bindings, when f64 and f32 fixtures replay, then results and errors keep their expected values", () => {
  let count = 0;
  for (const [file, group, eps, tiny] of [["values.tsv", m.f64, 2 ** -52, 2 ** -1022], ["values_f32.tsv", m.f32, 2 ** -23, 2 ** -126]]) {
    const lines = readFileSync(new URL(`tests/fixtures/${file}`, root), "utf8").split("\n").filter((line) => line && !line.startsWith("#"));
    for (const line of lines.slice(1)) {
      const [name, args, error, oracle, scale, k] = line.split("\t");
      const values = args.split(",").map(Number);
      if (error !== "-") {
        const [kind, field] = error.split(":");
        assert.throws(() => group.call(name, values), (e) => e instanceof DimensionalError && e.code === (kind === "NoValue" ? "no_value" : "invalid_input") && (!field || e.input === field));
      } else {
        const [actual] = group.call(name, values);
        assert.ok(Math.abs(actual - Number(oracle)) <= Number(k) * (eps * Number(scale) + tiny), `${file}: ${name}`);
      }
      count += 1;
    }
  }
  assert.ok(count > 1000);
});
