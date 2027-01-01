import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
const excel = fileURLToPath(new URL("../", import.meta.url));
const repo = resolve(excel, "..");
const read = (path) => readFileSync(resolve(excel, path), "utf8");
const generated = resolve(excel, "generated/functions.json");
const shape = (type) => {
  // A _U row mixes numbers, text and error values: the metadata type is "any".
  if (type === "Cell[][]") return { type: "any", dimensionality: "matrix" };
  if (!/^(number|string|boolean)(\[\]\[\])?$/.test(type))
    throw new Error(`Unsupported type ${type}`);
  return {
    type: type.replaceAll("[]", ""),
    dimensionality: type.endsWith("[][]") ? "matrix" : "scalar",
  };
};
function metadata() {
  const functions = [];
  for (const file of readdirSync(resolve(excel, "src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\s*\(([^)]*)\):\s*([\w[\]]+)/g,
    )) {
      const [, block, , args, result] = match;
      const doc = block
        .split("\n")
        .map((line) => line.replace(/^\s*\*?\s?/, "").trim())
        .join("\n");
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      if (!id) continue;
      const description = doc.split("@")[0].trim().replace(/\s+/g, " ");
      if (!description) throw new Error(`${id}: missing description`);
      const parameters = args
        .split(",")
        .map((arg) => arg.trim())
        .filter(Boolean)
        .map((arg) => {
          const [name, type] = arg.split(":").map((part) => part.trim());
          const text = new RegExp(`@param\\s+${name}(?:[ \\t]+([^\\n]+))?(?=\\n|$)`)
            .exec(doc)?.[1]
            ?.trim();
          if (!text) throw new Error(`${id}: missing @param ${name} text`);
          return { name, description: text, ...shape(type) };
        });
      if (functions.some((f) => f.id === id)) throw new Error(`Duplicate id ${id}`);
      functions.push({ id, name: id, description, parameters, result: shape(result) });
    }
  }
  return { functions };
}
function functionsJson(check) {
  const expected = `${JSON.stringify(metadata(), null, 2)}\n`;
  if (check) {
    const actual = existsSync(generated) ? readFileSync(generated, "utf8") : "";
    if (actual !== expected) {
      const lines = expected.split("\n");
      const actualLines = actual.split("\n");
      const difference = lines.findIndex((line, i) => line !== actualLines[i]);
      const index = difference < 0 ? lines.length : difference;
      const ids = [
        ...lines
          .slice(0, index + 1)
          .join("\n")
          .matchAll(/"id": "([^"]+)"/g),
      ];
      throw new Error(`${ids.at(-1)?.[1] ?? "functions.json"}: differs at line ${index + 1}`);
    }
  } else {
    mkdirSync(dirname(generated), { recursive: true });
    writeFileSync(generated, expected);
  }
}
// Parse the manifest's XML subset without a dependency; reject declarations with external entities.
function xmlElements(xml) {
  const clean = xml.replace(/<\?xml\s[^?]*\?>/, "").replace(/<!--[\s\S]*?-->/g, "");
  if ((clean.match(/<[^>]*>|[^<]+/g) ?? []).join("") !== clean) throw new Error("Malformed XML");
  if (/&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(clean)) throw new Error("XML entity");
  const stack = [],
    elements = [];
  let roots = 0;
  for (const token of clean.match(/<[^>]*>|[^<]+/g) ?? []) {
    if (!token.startsWith("<")) {
      if (!stack.length && token.trim()) throw new Error("XML text outside root");
      continue;
    }
    const tag = /^<(\/?)([A-Za-z_][\w:.-]*)([\s\S]*?)(\/?)>$/.exec(token);
    if (!tag) throw new Error("Malformed XML tag");
    const [, closing, name, body, empty] = tag;
    if (closing) {
      if (body.trim() || empty || stack.pop() !== name) throw new Error("Mismatched XML close");
    } else {
      if (!stack.length) roots++;
      const attrs = {};
      const rest = body.replace(
        /\s+([A-Za-z_][\w:.-]*)\s*=\s*("[^"<>]*"|'[^'<>]*')/g,
        (_, key, value) => {
          if (key in attrs) throw new Error("Duplicate XML attribute");
          attrs[key] = value.slice(1, -1);
          return "";
        },
      );
      if (rest.trim()) throw new Error("Malformed XML attribute");
      elements.push({ name, attrs });
      if (!empty) stack.push(name);
    }
  }
  if (stack.length || roots !== 1) throw new Error("Malformed XML document");
  return elements;
}
const assets = [
  "excel/src/functions.html",
  "excel/generated/functions.json",
  "excel/src/register.js",
];
function checkManifest() {
  const xml = read("manifest.xml");
  const elements = xmlElements(xml);
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(xml))
    throw new Error("Invalid Id GUID");
  if (!xml.includes(`<Version>${JSON.parse(read("package.json")).version}.0</Version>`))
    throw new Error("Version mismatch");
  if (
    !elements.some(
      (e) =>
        e.name === "bt:String" &&
        e.attrs.id === "Functions.Namespace" &&
        e.attrs.DefaultValue === "DIMENSIONAL",
    )
  )
    throw new Error("Namespace must be DIMENSIONAL");
  const resources = new Set(elements.map((e) => e.attrs.id).filter(Boolean));
  for (const { name, attrs } of elements) {
    if (attrs.resid && !resources.has(attrs.resid))
      throw new Error(`Missing resource ${attrs.resid}`);
    if (attrs.DefaultValue && (name === "bt:Url" || name === "SourceLocation")) {
      const value = attrs.DefaultValue;
      const url = new URL(value);
      if (url.origin !== "https://localhost:3000" || !assets.includes(url.pathname.slice(1)))
        throw new Error(`Missing build resource ${value}`);
    }
  }
  for (const path of assets) {
    const source = path.endsWith(".js") ? path.replace(/\.js$/, ".ts") : path;
    if (!existsSync(resolve(repo, source))) throw new Error(`Missing resource file ${source}`);
  }
}
function build(out) {
  checkManifest();
  functionsJson(true);
  const result = spawnSync(
    "tsc",
    ["-p", resolve(excel, "tsconfig.json"), "--rootDir", repo, "--outDir", out],
    { stdio: "inherit" },
  );
  if (result.error || result.status !== 0) throw new Error("tsc failed");
  const copy = (source, target = source) => {
    const path = resolve(out, target);
    mkdirSync(dirname(path), { recursive: true });
    copyFileSync(resolve(repo, source), path);
  };
  for (const path of [
    "wasm/js/dimensional.js",
    "wasm/js/install_number_forms.js",
    "wasm/js/number_forms_generated.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
  ])
    copy(path);
  copy("excel/manifest.xml", "manifest.xml");
  copy("excel/package.json");
  const wasm = "target/wasm/ricemath_dimensional_wasm.wasm";
  if (existsSync(resolve(repo, wasm))) copy(wasm, "excel/src/ricemath_dimensional_wasm.wasm");
  else console.log("SKIPPED: wasm module is not built; add-in build has no wasm module");
}
try {
  const [command, argument, ...extra] = process.argv.slice(2);
  if (extra.length) throw new Error("Unexpected arguments");
  if (command === "functions-json" && (!argument || argument === "--check"))
    functionsJson(argument === "--check");
  else if (command === "check-manifest" && !argument) checkManifest();
  else if (command === "build" && argument) build(resolve(argument));
  else throw new Error("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
