import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/dimensional.js";
import { setEngine } from "../src/engine.ts";
import { evaluateCell } from "./cell_eval.ts";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(document: string, language: string, after = ""): string {
  const start = document.indexOf(after);
  assert.notEqual(start, -1, `Missing ${after}`);
  const match = new RegExp("```" + language + "\\n([\\s\\S]*?)\\n```").exec(document.slice(start));
  assert.ok(match, `Missing ${language} block`);
  return match[1] ?? "";
}

function equalLines(actual: string, expected: string): void {
  const lines = actual.replace(/\n$/, "").split("\n");
  const expectedLines = expected.replace(/\n$/, "").split("\n");
  for (let index = 0; index < Math.max(lines.length, expectedLines.length); index++) {
    assert.equal(lines[index], expectedLines[index], `Example output line ${String(index + 1)}`);
  }
}

await test("Given the Excel document, when read, then the hand steps and all required sections exist", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`## ${section}\n`), section);
  }
  for (const part of ["How it works", "Lint and tests", "Steps for the Office add-in"])
    assert.ok(document.includes(`### ${part}\n`), part);
  assert.match(document, /Do these steps by hand/);
  assert.ok(!document.includes("TODO"));
  assert.match(document, /<!-- user-page -->/);
});

await test("Given functions.json, when reading the document, then every Excel id is listed", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions)
    assert.ok(document.includes(`\`DIMENSIONAL.${id}\``), id);
});

await test("Given the example source, when reading the ts block, then they are equal", (): void => {
  assert.equal(
    readFileSync(new URL("../examples/example.ts", import.meta.url), "utf8"),
    block(readFileSync(documentUrl, "utf8"), "ts", marker) + "\n",
  );
});

await test("Given wasm, when running the example, then output equals the documented table", (): void => {
  const wasm = process.env.RICEMATH_DIMENSIONAL_WASM;
  assert.ok(wasm, "RICEMATH_DIMENSIONAL_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    [
      "--experimental-strip-types",
      fileURLToPath(new URL("../examples/example.ts", import.meta.url)),
      wasm,
    ],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  equalLines(result.stdout, block(readFileSync(documentUrl, "utf8"), "text", marker));
});

await test("Given a changed output line, when compared, then failure names that line", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const expected = block(document, "text", marker);
  const changed = expected.split("\n");
  assert.ok(changed.length > 1);
  changed[1] = "changed output";
  const edited = document.replace(expected, changed.join("\n"));
  assert.throws((): void => {
    equalLines(expected, block(edited, "text", marker));
  }, /Example output line 2/);
});

await test("Given each checked cell example, when replayed through the wrapper code, then the output equals the page", async (): Promise<void> => {
  const wasm = process.env.RICEMATH_DIMENSIONAL_WASM;
  assert.ok(wasm, "RICEMATH_DIMENSIONAL_WASM must name the wasm module");
  setEngine(await load(readFileSync(wasm)));
  const document = readFileSync(documentUrl, "utf8");
  const pattern = /<!-- checked cell example -->\n```excel\n(.*)\n```\n\n```text\n([\s\S]*?)\n```/g;
  let count = 0;
  for (const [, formula = "", expected = ""] of document.matchAll(pattern)) {
    assert.equal(evaluateCell(formula).text, expected, formula);
    count++;
  }
  const ids = (
    JSON.parse(readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8")) as {
      functions: { id: string }[];
    }
  ).functions.length;
  assert.equal(count, ids, "one checked example for each function");
});
