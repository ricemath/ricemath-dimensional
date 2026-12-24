// Checks the npm page wasm/js/README.md: the first Node example runs on the built package and prints what its
// comments say, the sections are in order, every link is absolute, and no line names the old repository.
// Run: node --test wasm/tests/readme.mjs (from any folder; needs cargo and the wasm32 target).
import assert from "node:assert/strict";
import {execFileSync} from "node:child_process";
import {mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {after, test} from "node:test";
import {fileURLToPath, pathToFileURL} from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const readmePath = join(root, "wasm/js/README.md");
const work = mkdtempSync(join(tmpdir(), "ricemath-readme-"));
after(() => rmSync(work, {recursive: true, force: true}));

const sections = [
  "# @ricemath/dimensional, for JavaScript and TypeScript", "## Install", "## Quick start", "## Functions",
  "## Errors", "## Number types", "## Measured inputs", "## Accuracy", "## Release notes", "## Help", "## Technical notes",
];
const oldName = "ricemath-dimensional-rust";

/** Lines of README text that name the old repository, as "line N: text". @param {string} text */
function oldNameLines(text) {
  return text.split("\n").flatMap((line, i) => (line.includes(oldName) ? [`line ${i + 1}: ${line}`] : []));
}

/** Headings outside code blocks. @param {string} text */
function headings(text) {
  let inCode = false;
  /** @type {string[]} */
  const found = [];
  for (const line of text.split("\n")) {
    if (line.startsWith("```")) inCode = !inCode;
    else if (!inCode && /^#{1,2} /.test(line)) found.push(line);
  }
  return found;
}

/** Pairs of a js block and the text block after "Printed result:". @param {string} text */
function examples(text) {
  const re = /```js\n((?:(?!```)[\s\S])*?)\n```\n\nPrinted result:\n\n```text\n([\s\S]*?)\n```/g;
  return [...text.matchAll(re)].map((m) => ({code: m[1], expected: m[2].split("\n")}));
}

test("Given the built package, when each example runs, then it prints the result shown after it", () => {
  const text = readFileSync(readmePath, "utf8");
  execFileSync("bash", [join(root, "wasm/build-npm.sh")], {cwd: root, stdio: ["ignore", "ignore", "inherit"]});
  const found = examples(text);
  assert.ok(found.length >= 60, "too few examples");
  const local = JSON.stringify(pathToFileURL(join(root, "wasm/js/dimensional.js")).href);
  found.forEach(({code, expected}, i) => {
    const full = code.includes('from "@ricemath/dimensional"')
      ? code.replace('"@ricemath/dimensional"', local)
      : `import {load} from ${local};\nconst m = await load();\n${code}`;
    const file = join(work, `example${i}.mjs`);
    writeFileSync(file, full);
    const actual = execFileSync("node", [file], {cwd: work, encoding: "utf8"}).trimEnd().split("\n");
    assert.deepEqual(actual, expected, `example ${i + 1}: ${code}`);
  });
});

test("Given wasm/js/README.md, then the sections are in order", () => {
  assert.deepEqual(headings(readFileSync(readmePath, "utf8")), sections);
});

test("Given wasm/js/README.md, then every link starts with https://", () => {
  const text = readFileSync(readmePath, "utf8");
  const targets = [...text.matchAll(/\]\(([^)]*)\)/g)].map((m) => m[1]);
  const bare = [...text.matchAll(/\b(?:https?|ftp):\/\/[^\s)>`]+/g)].map((m) => m[0]);
  assert.ok(bare.length > 0, "no link");
  for (const link of [...targets, ...bare]) assert.ok(link.startsWith("https://") || link.startsWith("#"), `link ${link}`);
});

test("Given wasm/js/README.md, then no line names ricemath-dimensional-rust", () => {
  const lines = oldNameLines(readFileSync(readmePath, "utf8"));
  assert.deepEqual(lines, [], `README names ${oldName}: ${lines.join("; ")}`);
});

test("Given a line that names ricemath-dimensional-rust, then the check finds it and names the line", () => {
  const found = oldNameLines(`a\nsee https://x/${oldName}/y\nb`);
  assert.equal(found.length, 1);
  assert.ok(found[0].startsWith("line 2:"));
});
