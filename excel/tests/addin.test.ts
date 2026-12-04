import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import * as functions from "../src/functions.ts";

const root = new URL("../", import.meta.url);
function sandbox(): string {
  const dir = mkdtempSync(join(tmpdir(), "dimensional-addin-"));
  const excel = join(dir, "excel");
  cpSync(root, excel, { recursive: true });
  return excel;
}
function run(dir: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(dir, "tools/addin.mjs"), ...args], { encoding: "utf8" });
}
function edit(dir: string, file: string, from: string, to: string): void {
  const path = join(dir, file);
  writeFileSync(path, readFileSync(path, "utf8").replace(from, to));
}
await test("Given JSDoc, when generated and checked, then 55 typed functions match", (): void => {
  const dir = sandbox();
  assert.equal(run(dir, "functions-json").status, 0);
  assert.equal(run(dir, "functions-json", "--check").status, 0);
  const metadata = JSON.parse(readFileSync(join(dir, "generated/functions.json"), "utf8")) as {
    functions: { id: string; parameters: { type: string; dimensionality: string }[] }[];
  };
  assert.equal(metadata.functions.length, 55);
  assert.equal(
    metadata.functions.find((f) => f.id === "RANK")?.parameters[0]?.dimensionality,
    "matrix",
  );
  assert.equal(metadata.functions.find((f) => f.id === "FIND")?.parameters[0]?.type, "string");
  edit(dir, "src/functions.ts", "@param symbol Case-sensitive", "@param symbol Changed");
  const changed = run(dir, "functions-json", "--check");
  assert.notEqual(changed.status, 0);
  assert.match(String(changed.stderr), /FIND.*line/);
});
await test("Given missing documentation, when generated, then the function is named", (): void => {
  for (const [from, to] of [
    ["Find the zero-based index of a named dimensionless number.", ""],
    [
      "@param symbol Case-sensitive catalog symbol (unitless; exact match, including spaces).",
      "@param symbol",
    ],
  ]) {
    const dir = sandbox();
    edit(dir, "src/functions.ts", from ?? "", to ?? "");
    const result = run(dir, "functions-json");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /FIND/);
  }
});
await test("Given a manifest, when checked, then invalid namespace, resource, XML and version fail", (): void => {
  const dir = sandbox();
  assert.equal(run(dir, "check-manifest").status, 0);
  for (const [from, to] of [
    ['"DIMENSIONAL"', '"WRONG"'],
    ["excel/generated/functions.json", "missing.json"],
    ["</OfficeApp>", "</Broken>"],
    ["0.1.0.0", "0.2.0.0"],
    ["https://localhost:3000/", "https://example.invalid/"],
    ["f52f0321-bc2f-4aae-96c8-e916351c93b0", "invalid-guid"],
  ]) {
    const path = join(dir, "manifest.xml");
    const original = readFileSync(path, "utf8");
    writeFileSync(path, original.replace(from ?? "", to ?? ""));
    assert.notEqual(run(dir, "check-manifest").status, 0);
    writeFileSync(path, original);
  }
});
await test("Given metadata, when registering, then the map contains every id exactly once", async (): Promise<void> => {
  const ids: string[] = [];
  let ready: (() => Promise<void>) | undefined;
  Object.assign(globalThis, {
    Office: {
      onReady: (callback: () => Promise<void>): void => {
        ready = callback;
      },
    },
    CustomFunctions: {
      Error,
      ErrorCode: { invalidNumber: "#NUM!", notAvailable: "#N/A", invalidValue: "#VALUE!" },
      associate: (id: string): void => {
        ids.push(id);
      },
    },
  });
  const { registrations } = await import("../src/register.ts");
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as {
    functions: { id: string }[];
  };
  assert.deepEqual(Object.keys(registrations).sort(), metadata.functions.map((f) => f.id).sort());
  assert.deepEqual(ids, []);
  assert.ok(ready);
  Object.assign(globalThis, { fetch: (): Response => new Response(null, { status: 503 }) });
  await assert.rejects(ready(), /Wasm fetch failed: 503/);
  assert.deepEqual(ids, []);
  const wasm = process.env.RICEMATH_DIMENSIONAL_WASM;
  if (wasm) {
    Object.assign(globalThis, { fetch: (): Response => new Response(readFileSync(wasm)) });
    await ready();
    assert.deepEqual(ids.sort(), Object.keys(registrations).sort());
    assert.equal(functions.reynolds(1, 2, 3, 4), 1.5);
    assert.throws((): number => functions.reynolds(1, 2, 3, 0), /#NUM!/);
  }
  for (const [id, member] of Object.entries(registrations)) {
    assert.equal(member, functions[id.toLowerCase() as keyof typeof functions]);
  }
});
