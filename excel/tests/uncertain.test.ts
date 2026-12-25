import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/dimensional.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import * as uncertainFunctions from "../src/uncertain_functions.ts";

type Row = (number | string | Error)[];
type Plain = (...args: number[]) => number;
type Uncertain = (...args: number[]) => Row[];

const built = new URL(
  "../../target/wasm32-unknown-unknown/release/ricemath_dimensional_wasm.wasm",
  import.meta.url,
);
const wasm = process.env.RICEMATH_DIMENSIONAL_WASM ?? built;
setEngine(await load(readFileSync(wasm)));
const plain = functions as unknown as Record<string, Plain | undefined>;
const twins = uncertainFunctions as unknown as Record<string, Uncertain | undefined>;
const reference = readFileSync(
  new URL("../../tests/data/uncertain_reference.tsv", import.meta.url),
  "utf8",
)
  .split("\n")
  .filter((line): boolean => line !== "" && !line.startsWith("#"));

await test("Given the reference table, when the _U functions run, then value and std_dev agree", (): void => {
  let checked = 0;
  for (const line of reference) {
    const [name = "", values = "", spreads = "", correlation = "", , expected = "", rtol = ""] =
      line.split("\t");
    const member = name.split("::")[1] ?? "";
    const twin = twins[`${member}_u`];
    // The _U functions take independent inputs; correlated rows have no cell form.
    if (!twin || Number(correlation) !== 0) continue;
    const nominal = values.split(",").map(Number);
    const row = twin(...nominal, ...spreads.split(",").map(Number))[0] ?? [];
    const [value, stdDev, note] = row;
    assert.equal(note, "", `${member}: no warning`);
    assert.ok(typeof stdDev === "number", member);
    assert.ok(
      Math.abs(stdDev - Number(expected)) <= Number(rtol) * Math.abs(Number(expected)),
      `${member}: std_dev ${String(stdDev)} against ${expected}`,
    );
    assert.ok(Object.is(value, plain[member]?.(...nominal)), `${member}: value has the plain bits`);
    checked++;
  }
  assert.ok(checked > 40, `checked ${String(checked)} reference rows`);
});

await test("Given every _U function, when its twin exists, then the arguments are inputs then deviations", (): void => {
  for (const [name, member] of Object.entries(twins)) {
    const twin = plain[name.replace(/_u$/, "")];
    assert.ok(twin && member, name);
    assert.equal(member.length, twin.length * 2, name);
  }
  assert.equal(Object.keys(twins).length, 42);
});

await test("Given an empty deviation cell, when called, then it counts as 0 and the result is exact", (): void => {
  const row = uncertainFunctions.reynolds_u(2, 3, 4, 2, 0, 0, 0, 0)[0] ?? [];
  assert.deepEqual(row, [functions.reynolds(2, 3, 4, 2), 0, ""]);
  const reynoldsU = twins.reynolds_u;
  assert.ok(reynoldsU);
  const empty = reynoldsU(2, 3, 4, 2)[0] ?? [];
  assert.deepEqual(empty, row);
});

await test("Given a deviation that is negative, infinite or NaN, when called, then the bad input error names std_dev", (): void => {
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws(
      (): unknown => uncertainFunctions.mach_u(2, 3, 0, bad),
      /^Error: #NUM!: invalid_input \(c\): std_dev of input c is negative, infinite or NaN$/,
    );
  }
});

await test("Given an interval that leaves the range, when called, then the note names the input", (): void => {
  const row = uncertainFunctions.mach_u(2, 3, 1.5, 0)[0] ?? [];
  assert.equal(row[2], "near_limit: v");
  assert.equal(row[0], functions.mach(2, 3));
});

await test("Given a plain call, when the _U twins exist, then the plain result is unchanged", (): void => {
  assert.equal(functions.mach(2, 3), 2 / 3);
  assert.throws((): unknown => functions.mach(2, 0), /^Error: #NUM!/);
});
