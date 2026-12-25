// Write the Uncertainty section of docs/excel.md. Each _U example is the plain example of the page,
// with a standard deviation of 0.01 for each input; its text is computed by the add-in code.
// Run: node --experimental-strip-types tools/gen_excel_uncertain_docs.mjs
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { load } from "../wasm/js/dimensional.js";
import { setEngine } from "../excel/src/engine.ts";
import { evaluateCell } from "../excel/tests/cell_eval.ts";

const repo = resolve(fileURLToPath(new URL("../", import.meta.url)));
const page = resolve(repo, "docs/excel.md");
const wasm = resolve(repo, "target/wasm32-unknown-unknown/release/ricemath_dimensional_wasm.wasm");
setEngine(await load(readFileSync(wasm)));
const metadata = JSON.parse(readFileSync(resolve(repo, "excel/generated/functions.json"), "utf8"));
const twins = metadata.functions.filter((f) => f.id.endsWith("_U"));
let text = readFileSync(page, "utf8");
const start = "<!-- uncertain-start -->";
const end = "<!-- uncertain-end -->";
if (text.includes(start)) text = text.slice(0, text.indexOf(start)) + text.slice(text.indexOf(end) + end.length + 1);

const plainExample = (id) => {
  const heading = text.indexOf(`### \`${id.toLowerCase()}\`\n`);
  const found = /<!-- checked cell example -->\n```excel\n=DIMENSIONAL\.\w+\((.*)\)\n```/.exec(text.slice(heading));
  if (!found) throw new Error(`no example for ${id}`);
  return found[1];
};
const lines = [
  start,
  "## Uncertainty",
  "",
  "Existing formulas do not change: a formula such as `=DIMENSIONAL.REYNOLDS(2,3,4,2)` gives the same number as before.",
  "",
  "Each function that has measured inputs has a twin with `_U` at the end of its name. The same name cannot work, because one cell holds one number. The twin gives a row of three cells that spill to the right: the value, its standard deviation (std_dev) and a note.",
  "",
  "- The arguments are the inputs in the same order as the plain function, then one standard deviation for each input in the same order. A standard deviation has the unit of its input; for a temperature it is a difference.",
  "- An empty standard deviation cell counts as 0, which means that the input is exact. If all inputs are exact, the std_dev is 0.",
  "- The value is the same number as the plain formula gives.",
  "- The note cell is empty, or it has the text `near_limit: <input>` when the input, plus or minus 2 standard deviations, leaves its range. The result is still complete.",
  "- If no valid std_dev exists for the result, the first two cells show `#N/A` and the note cell gives the reason.",
  "- A standard deviation that is negative, infinite or not a number shows `#NUM!`, like any other bad input. The hover text names std_dev.",
  "",
  "Plain and uncertain formula side by side:",
  "",
  "| Plain | With standard deviations |",
  "|---|---|",
  "| `=DIMENSIONAL.REYNOLDS(2,3,4,2)` | `=DIMENSIONAL.REYNOLDS_U(2,3,4,2,0.01,0.01,0.01,0.01)` |",
  "",
  "Every function of the table above has a `_U` twin. All of them are in scope, so no function is missing. The functions that take a range (`RANK`, `PRODUCT_DIMENSION`, `FORMAT_DIMENSION`, `PARSE_DIMENSION`, `NULLSPACE_BASIS`, `DEFAULT_REPEATING`, `REPEATING_BY_PREFERENCE`, `IS_REPEATING_SET`, `PI_GROUPS`, `PI_VALUE`, `PROTOTYPE_VALUE`) and `CATALOG` and `FIND` have no `_U` twin, because they have no measured inputs.",
  "",
];
const reference = readFileSync(resolve(repo, "docs/pages/functions.md"), "utf8");
const plainWords = (id) => {
  const at = reference.indexOf(`\n### ${id.toLowerCase()}\n`);
  const found = /\*\*In plain words:\*\*[ \t]*\n?([^\n]+(?:\n(?!\n|\*\*)[^\n]+)*)/.exec(reference.slice(at + 1));
  if (at < 0 || !found) throw new Error(`no plain words for ${id}`);
  return found[1].trim();
};
for (const f of twins) {
  const plain = plainExample(f.id.replace(/_U$/, ""));
  const args = plain.split(",");
  const formula = `=DIMENSIONAL.${f.id}(${[...args, ...args.map(() => "0.01")].join(",")})`;
  lines.push(`### \`${f.id.toLowerCase()}\``, "", `- **In plain words:** ${plainWords(f.id)}`, "", `- **Name:** \`DIMENSIONAL.${f.id}\``, "", `- **Call:** \`=DIMENSIONAL.${f.id}(${f.parameters.map((p) => p.name).join(", ")})\``, "", "- **Example:**", "", "<!-- checked cell example -->", "```excel", formula, "```", "", "```text", evaluateCell(formula).text, "```", "");
}
lines.push(end, "");
const at = text.indexOf("## Errors\n");
text = text.slice(0, at) + lines.join("\n") + "\n" + text.slice(at);
writeFileSync(page, text);
console.log(`wrote ${twins.length} examples`);
