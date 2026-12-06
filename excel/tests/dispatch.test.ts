import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import type { SpawnSyncReturns } from "node:child_process";
import { mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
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
      new RegExp(`${expected}.*nu.*test reason`),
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

const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");

await test("Given lint exceptions, when checked, then missing rules or reasons name file and line", async (): Promise<void> => {
  const checker = gate.split("<<'EXCEL_LINT'\n")[1]?.split("\nEXCEL_LINT")[0];
  assert.ok(checker);
  await mkdir("target", { recursive: true });
  const directory = await mkdtemp("target/excel-lint-");
  await mkdir(join(directory, "excel"));
  const directive = ["eslint", "disable"].join("-");
  for (const comment of [
    `// ${directive}-next-line`,
    `// ${directive}-next-line -- explanation`,
    `// ${directive}-next-line some-rule`,
    `// ${directive}-next-line some-rule -- `,
    `/* ${directive} */`,
    `// ${directive}-next-line some-rule -- Test justification.`,
  ]) {
    await writeFile(join(directory, "excel/example.ts"), `${comment}\n`);
    const result: SpawnSyncReturns<string> = spawnSync("python3", ["-I", "-c", checker], {
      cwd: directory,
      encoding: "utf8",
    });
    if (comment.endsWith("Test justification.")) assert.equal(result.status, 0, result.stderr);
    else {
      assert.equal(result.status, 1, result.stderr);
      assert.match(result.stderr, /excel\/example.ts:1: lint exception needs/);
    }
  }
});

for (const dependency of ["@types/node", "eslint", "prettier", "typescript-eslint"]) {
  await test(`Given no ${dependency}, when Excel checks run, then the gate fails without skipping`, (): void => {
    const marker = dependency === "@types/node" ? 'step "Excel: tsc' : 'step "Excel: eslint';
    const checks = gate.slice(gate.indexOf(marker), gate.indexOf('step "Excel: manifest'));
    const script = `set -eu
step() { :; }
fail() { printf 'gate: ERROR: %s\\n' "$*" >&2; exit 1; }
require_tool() {
  [ "$1" != "${dependency}" ] || fail "required tool $1 is not installed"
}
tsc() { :; }
python3() { :; }
JS_TOOLS=/nonexistent
${checks}
printf '\\nGATE GREEN\\n'`;
    const result = spawnSync("bash", ["-c", script], { encoding: "utf8", timeout: 5000 });
    assert.equal(result.status, 1, result.stdout + result.stderr);
    const kind =
      dependency.includes("/") || dependency === "typescript-eslint"
        ? "JavaScript package"
        : "tool";
    assert.ok(
      result.stderr.includes(`gate: ERROR: required ${kind} ${dependency} is not installed`),
      result.stderr,
    );
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
  });
}
