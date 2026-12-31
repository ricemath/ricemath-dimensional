import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { DimensionalError, load, STATUS } from "../../wasm/js/dimensional.js";
import { setEngine } from "../src/engine.ts";
import { catalog } from "../src/functions.ts";
import { fixtures } from "./lib/fixtures.ts";

const coverage = readFileSync(new URL("../../docs/language-coverage.md", import.meta.url), "utf8");
const built = new URL(
  "../../target/wasm32-unknown-unknown/release/ricemath_dimensional_wasm.wasm",
  import.meta.url,
);
const wrapper = await load(readFileSync(process.env.RICEMATH_DIMENSIONAL_WASM ?? built));
setEngine(wrapper);

await test("Given the catalog fixtures, when CATALOG runs, then catalog_len has the existing count alias", async (): Promise<void> => {
  const rows = [...(await fixtures()).values()].filter((row) => row[0] === "catalog");
  assert.ok(rows.length > 0);
  assert.equal(catalog(), rows.length);
  assert.match(coverage, /\| excel \| catalog_len \| the name is CATALOG /);
});

await test("Given valid exact inputs, when the wasm dispatch runs, then each Excel exclusion reports BAD_CALL", (): void => {
  const dimension = [0, 1, 0, 0, 0, 0, 0];
  const cases: [string, number[]][] = [
    ["dimension_product", [...dimension, ...dimension]],
    ["dimension_quotient", [...dimension, ...dimension]],
    ["dimension_power", [...dimension, 2]],
    ["echelon_form", dimension],
    ["rational_new", [2, 3]],
    ["rational_checked_add", [2, 3, 3, 4]],
    ["rational_checked_sub", [2, 3, 3, 4]],
    ["rational_checked_mul", [2, 3, 3, 4]],
    ["rational_checked_div", [2, 3, 3, 4]],
    ["rational_checked_neg", [2, 3]],
  ];
  for (const [name, args] of cases) {
    assert.ok(wrapper.functionNames.includes(name), `${name}: advertised by wasm`);
    assert.throws(
      () => wrapper.f64.call(name, args),
      (error: unknown): boolean =>
        error instanceof DimensionalError &&
        error.status === STATUS.BAD_CALL &&
        error.code === "bad_call",
      name,
    );
    const row = coverage.split("\n").find((line) => line.startsWith(`| excel | ${name} |`));
    assert.ok(row, `${name}: technical reason is documented`);
    assert.ok(row.includes("WebAssembly") && row.includes("BAD_CALL"), name);
  }
});
