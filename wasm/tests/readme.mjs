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
  "# @ricemath/dimensional", "## Install", "## Example (Node)", "## Example (browser)", "## Functions",
  "## Errors", "## Numbers and accuracy", "## Documentation", "## Licence",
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

/** The first js code block after the heading "## Example (Node)". @param {string} text */
function nodeExample(text) {
  const start = text.indexOf("\n## Example (Node)\n");
  assert.ok(start >= 0, "no Example (Node) section");
  const match = /```js\n([\s\S]*?)\n```/.exec(text.slice(start));
  assert.ok(match, "no js block in Example (Node)");
  return match[1];
}

test("Given the built package, when the first Node example runs, then it prints the output of its comments", () => {
  const text = readFileSync(readmePath, "utf8");
  execFileSync("bash", [join(root, "wasm/build-npm.sh")], {cwd: root, stdio: ["ignore", "ignore", "inherit"]});
  const code = nodeExample(text);
  const marker = "// prints: ";
  const expected = code.split("\n").filter((l) => l.startsWith(marker)).map((l) => l.slice(marker.length));
  assert.ok(expected.length >= 3, "the example gives too few expected lines");
  const local = pathToFileURL(join(root, "wasm/js/dimensional.js")).href;
  const patched = code.replace('"@ricemath/dimensional"', JSON.stringify(local));
  assert.notEqual(patched, code, "the example does not import the package");
  const file = join(work, "example.mjs");
  writeFileSync(file, patched);
  const actual = execFileSync("node", [file], {cwd: work, encoding: "utf8"}).trimEnd().split("\n");
  assert.deepEqual(actual, expected);
});

test("Given wasm/js/README.md, then the sections are in order", () => {
  assert.deepEqual(headings(readFileSync(readmePath, "utf8")), sections);
});

test("Given wasm/js/README.md, then every link starts with https://", () => {
  const text = readFileSync(readmePath, "utf8");
  const targets = [...text.matchAll(/\]\(([^)]*)\)/g)].map((m) => m[1]);
  const bare = [...text.matchAll(/\b(?:https?|ftp):\/\/[^\s)>`]+/g)].map((m) => m[0]);
  assert.ok(bare.length > 0, "no link");
  for (const link of [...targets, ...bare]) assert.ok(link.startsWith("https://"), `link ${link}`);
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
