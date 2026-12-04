import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/dimensional.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtures, numbers, results } from "./lib/fixtures.ts";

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
  const { find, ...numeric } = functions;
  const bound: Partial<Record<string, (...args: number[]) => number>> = numeric;
  const required =
    "richardson eckert reynolds reynolds_kinematic mach froude euler strouhal knudsen weber capillary bond archimedes galilei morton ohnesorge dean rossby ekman cauchy stokes_number hartmann prandtl nusselt biot peclet".split(
      " ",
    );
  for (const name of required) assert.equal(typeof bound[name], "function", name);
  const path = process.env.RICEMATH_DIMENSIONAL_WASM;
  assert.ok(path, "RICEMATH_DIMENSIONAL_WASM must name the wasm module");
  setEngine(await load(await readFile(path)));
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  const source = await fixtures();
  const unbound = new Map<string, number>();
  const seen = new Set<string>();
  let replayed = 0;
  for (const row of rows) {
    const [, , name, id, args, expected, status, field] = row;
    assert.ok(name && id && args && expected && status && field, "complete R line");
    const fixture = source.get(id);
    assert.ok(fixture, id);
    assert.equal(fixture[0], name, id);
    const fn = bound[name];
    if (!fn && name !== "find") {
      unbound.set(name, (unbound.get(name) ?? 0) + 1);
      continue;
    }
    const invoke = (): number => {
      if (name === "find") return find(fixture[1] ?? "");
      assert.ok(fn);
      return fn(...numbers(args));
    };
    if (status === "0") assert.equal(bits(invoke()), expected, id);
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
  assert.equal(replayed + [...unbound.values()].reduce((a, b): number => a + b, 0), rows.length);
  context.diagnostic(
    `Replayed ${String(replayed)} f64 R lines; unbound: ${JSON.stringify(Object.fromEntries(unbound))}`,
  );
});
