import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/dimensional.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtures, numbers, results } from "./lib/fixtures.ts";

// Unsupported engine dispatches are documented in docs/language-coverage.md and checked by coverage.test.ts.
const unsupportedDispatches = new Set([
  "call",
  "echelonForm",
  "dimensionProduct",
  "dimensionQuotient",
  "dimensionPower",
  "rationalNew",
  "rationalCheckedAdd",
  "rationalCheckedSub",
  "rationalCheckedMul",
  "rationalCheckedDiv",
  "rationalCheckedNeg",
]);

function inventory(members: readonly string[], available: object): Set<string> {
  const assigned = new Set<string>();
  for (const member of members) {
    // Excel cells cannot carry BigInt ratios; F32 suffixes duplicate the existing numeric functions.
    if (/(?:F32|Ratio|I64)$/.test(member) || unsupportedDispatches.has(member)) continue;
    const name = member.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`);
    assert.ok(Object.hasOwn(available, name), `missing custom function: ${member}`);
    assigned.add(name);
  }
  return assigned;
}

await test("Given an assigned wrapper member without a custom function, when inventoried, then it fails and names the member", async (): Promise<void> => {
  const path = process.env.RICEMATH_DIMENSIONAL_WASM;
  assert.ok(path, "RICEMATH_DIMENSIONAL_WASM must name the wasm module");
  const wrapper = await load(await readFile(path));
  const members = Object.keys(wrapper.f64);
  const assigned = inventory(members, functions);
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  for (const name of assigned) {
    assert.equal(source.split(`@customfunction ${name.toUpperCase()}\n`).length - 1, 1, name);
    const remaining = Object.fromEntries(Object.entries(functions).filter(([key]) => key !== name));
    assert.throws(() => inventory(members, remaining), {
      message: `missing custom function: ${name.replace(/_([a-z])/g, (_, letter: string) => letter.toUpperCase())}`,
    });
  }
  assert.deepEqual(new Set(Object.keys(functions)), assigned);
});

function flatten(value: unknown): number[] {
  if (typeof value === "number") return [value];
  if (typeof value === "boolean") return [Number(value)];
  if (typeof value === "string") return Array.from(new TextEncoder().encode(value));
  assert.ok(Array.isArray(value));
  return value.flatMap(flatten);
}
function decode(name: string, args: number[], text: string): unknown[] {
  if (name === "find" || name === "parse_dimension") return [text];
  if (name === "format_dimension") return [[args.slice(0, 7)], args[7]];
  if (["pi_value", "prototype_value"].includes(name)) {
    const n = args[0] ?? 0;
    const group = Array.from({ length: n }, (_, i) => args.slice(1 + 2 * i, 3 + 2 * i));
    const rest = args.slice(1 + 2 * n);
    return name === "pi_value"
      ? [group, [rest]]
      : [group, [rest.slice(0, n)], [rest.slice(n, 2 * n)], rest[2 * n]];
  }
  const counted = ["product_dimension", "pi_groups", "repeating_by_preference", "is_repeating_set"];
  if (!["rank", "nullspace_basis", "default_repeating", ...counted].includes(name)) return args;
  const n = counted.includes(name) ? (args.shift() ?? 0) : args.length / 7;
  const vars = Array.from({ length: n }, (_, i) => args.slice(7 * i, 7 * i + 7));
  return counted.includes(name) ? [vars, [args.slice(7 * n)]] : [vars];
}

await test("Given no results path, when replay runs, then it fails without skipping", (): void => {
  const env = { ...process.env };
  delete env.RICEMATH_DIMENSIONAL_RESULTS;
  delete env.NODE_TEST_CONTEXT;
  const replay = spawnSync(
    process.execPath,
    [
      "--experimental-strip-types",
      "--test",
      "--test-name-pattern=native results",
      fileURLToPath(import.meta.url),
    ],
    { env, encoding: "utf8", timeout: 10_000 },
  );
  assert.ifError(replay.error);
  assert.equal(replay.status, 1);
  assert.match(replay.stdout + replay.stderr, /RICEMATH_DIMENSIONAL_RESULTS must name/);
});

await test("Given bit fields, when decoded, then none, signed zero and nonfinite values survive", (): void => {
  assert.deepEqual(numbers("-"), []);
  for (const value of [0, -0, Infinity, -Infinity, NaN, Number.MIN_VALUE, Number.MAX_VALUE]) {
    assert.ok(Object.is(numbers(bits(value))[0], value));
  }
});

await test("Given native results, when Excel functions replay fixtures, then bits and errors match", async (context): Promise<void> => {
  const rows = await results();
  assert.ok(rows.length > 0);
  const path = process.env.RICEMATH_DIMENSIONAL_WASM;
  assert.ok(path, "RICEMATH_DIMENSIONAL_WASM must name the wasm module");
  const wrapper = await load(await readFile(path));
  const assigned = inventory(Object.keys(wrapper.f64), functions);
  setEngine(wrapper);
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  const source = await fixtures();
  const seen = new Set<string>();
  let replayed = 0;
  for (const row of rows) {
    const [, , name, id, args, expected, status, field] = row;
    assert.ok(name && id && args && expected && status && field, "complete R line");
    if (!assigned.has(name)) continue;
    const fixture = source.get(id);
    assert.ok(fixture, id);
    assert.equal(fixture[0], name, id);
    const fn = Object.entries(functions).find(([key]) => key === name)?.[1];
    assert.ok(fn, `missing custom function: ${name}`);
    const invoke = (): number[] =>
      flatten(Reflect.apply(fn, null, decode(name, numbers(args), fixture[1] ?? "")));
    if (status === "0") assert.equal(invoke().map(bits).join(",") || "-", expected, id);
    else {
      const kind = Number(status) & 255;
      const code = kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!";
      assert.throws(
        invoke,
        (error: unknown): boolean =>
          error instanceof Error &&
          error.message.startsWith(`${code}:`) &&
          (field === "-" || error.message.includes(`(${field})`)),
        id,
      );
    }
    seen.add(name);
    replayed += 1;
  }
  for (const name of Object.keys(functions)) assert.ok(seen.has(name), `replayed ${name}`);
  assert.equal(replayed, rows.filter((row) => assigned.has(row[2] ?? "")).length);
  context.diagnostic(`Replayed ${String(replayed)} f64 R lines`);
});
