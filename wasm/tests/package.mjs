// The npm package @ricemath/dimensional: build its content, pack it, install the tarball offline in a
// temporary folder, and check load() with and without bytes against the recorded fixture results.
// Run: node --test wasm/tests/package.mjs (from any folder; needs cargo, npm and the wasm32 target).
import assert from "node:assert/strict";
import {execFileSync} from "node:child_process";
import {existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {after, before, test} from "node:test";
import {fileURLToPath, pathToFileURL} from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const packageDir = join(root, "wasm/js");
const manifest = JSON.parse(readFileSync(join(packageDir, "package.json"), "utf8"));
const work = mkdtempSync(join(tmpdir(), "ricemath-npm-"));
const env = {...process.env, npm_config_cache: join(work, "cache"), npm_config_update_notifier: "false"};
/** @type {string[]} */
let packed = [];
/** @type {string} */
let installed = "";
/** Folder with the extracted tarball; its files live under "package/". @type {string} */
let unpacked = "";

/** @param {string} command @param {string[]} args @param {string} cwd */
const run = (command, args, cwd) => execFileSync(command, args, {cwd, env, encoding: "utf8", stdio: ["ignore", "pipe", "inherit"]});
/** @param {string} hex */
const fromBits = (hex) => new Float64Array(new BigUint64Array([BigInt(`0x${hex}`)]).buffer)[0];
/** @param {number} value */
const toBits = (value) => new BigUint64Array(new Float64Array([value]).buffer)[0].toString(16).padStart(16, "0");

before(() => {
  run("bash", [join(root, "wasm/build-npm.sh")], root);
  const [info] = JSON.parse(run("npm", ["pack", "--json", "--pack-destination", work], packageDir));
  packed = info.files.map((/** @type {{path: string}} */ file) => file.path).sort();
  unpacked = join(work, "unpacked");
  mkdirSync(unpacked);
  run("tar", ["-xzf", join(work, info.filename), "-C", unpacked], work);
  const consumer = join(work, "consumer");
  mkdirSync(consumer);
  writeFileSync(join(consumer, "package.json"), JSON.stringify({name: "consumer", private: true, type: "module"}));
  run("npm", ["install", "--offline", "--no-audit", "--no-fund", "--no-package-lock", join(work, info.filename)], consumer);
  installed = join(consumer, "node_modules/@ricemath/dimensional");
  writeFileSync(join(consumer, "entry.mjs"), 'export * from "@ricemath/dimensional";\n');
});

after(() => rmSync(work, {recursive: true, force: true}));

/** The first recorded f64 reynolds row with status 0, from the native replay of the fixtures. */
function recorded() {
  const results = run("cargo", ["run", "--locked", "--quiet", "-p", "ricemath-dimensional-wasm", "--example", "fixture_results"], root);
  const line = results.split("\n").find((row) => row.startsWith("R\tf64\treynolds\t") && row.split("\t")[6] === "0");
  assert.ok(line, "no recorded reynolds row");
  const [, , name, , args, values] = line.split("\t");
  return {name, args: args.split(",").map(fromBits), values: values.split(",")};
}

test("Given wasm/js/package.json, then it is public, versioned as the crate, and lists the package files", () => {
  assert.equal("private" in manifest, false);
  const cargo = readFileSync(join(root, "Cargo.toml"), "utf8");
  const version = /^\[package\][^[]*?^version\s*=\s*"([^"]+)"/m.exec(cargo);
  assert.ok(version, "no version in the root Cargo.toml");
  assert.equal(manifest.version, version[1]);
  for (const file of ["dimensional.js", "dimensional.d.ts", "dimensional.wasm", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert.ok(manifest.files.includes(file), file);
  }
  assert.equal(manifest.name, "@ricemath/dimensional");
  assert.deepEqual(manifest.publishConfig, {access: "public"});
});

test("Given wasm/build-npm.sh ran, then the module and licence files are in wasm/js and git-ignored", () => {
  const copied = ["dimensional.wasm", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"].map((file) => `wasm/js/${file}`);
  for (const file of copied) assert.ok(existsSync(join(root, file)), file);
  assert.equal(run("git", ["check-ignore", ...copied], root).trim().split("\n").length, copied.length);
  assert.equal(run("git", ["ls-files", "--", ...copied], root).trim(), "");
});

/** The root Cargo.toml text, read once for the metadata checks. */
const rootCargo = readFileSync(join(root, "Cargo.toml"), "utf8");

test("Given the root Cargo.toml, then repository is the renamed GitHub repository", () => {
  const repository = /^repository\s*=\s*"([^"]+)"/m.exec(rootCargo);
  assert.ok(repository, "no repository in the root Cargo.toml");
  assert.equal(repository[1], "https://github.com/ricemath/ricemath-dimensional", "Cargo.toml repository");
});

test("Given wasm/js/package.json, then repository.url and directory name the renamed repository", () => {
  const repository = /^repository\s*=\s*"([^"]+)"/m.exec(rootCargo);
  assert.ok(repository, "no repository in the root Cargo.toml");
  assert.equal(manifest.repository?.url, `git+${repository[1]}.git`, "repository.url");
  assert.equal(manifest.repository?.directory, "wasm/js", "repository.directory");
});

test("Given wasm/js/package.json, then homepage and bugs.url start with the repository, and keywords are set", () => {
  const repository = /^repository\s*=\s*"([^"]+)"/m.exec(rootCargo);
  assert.ok(repository, "no repository in the root Cargo.toml");
  assert.ok(typeof manifest.homepage === "string" && manifest.homepage.startsWith(repository[1]), "homepage");
  assert.ok(typeof manifest.bugs?.url === "string" && manifest.bugs.url.startsWith(repository[1]), "bugs.url");
  assert.ok(Array.isArray(manifest.keywords) && manifest.keywords.length > 0, "keywords");
  for (const word of ["webassembly", "wasm"]) assert.ok(manifest.keywords.includes(word), `keywords must include ${word}`);
});

test("Given wasm/js/package.json and the root Cargo.toml, then version matches the crate version", () => {
  const version = /^\[package\][^[]*?^version\s*=\s*"([^"]+)"/m.exec(rootCargo);
  assert.ok(version, "no version in the root Cargo.toml");
  assert.equal(manifest.version, version[1], "version");
});

test("Given the packed tarball, then no file contains ricemath-dimensional-rust", () => {
  for (const file of packed) {
    const text = readFileSync(join(unpacked, "package", file), "latin1");
    assert.ok(!text.includes("ricemath-dimensional-rust"), `${file} names ricemath-dimensional-rust`);
  }
});

test("Given npm pack, then the tarball holds the .wasm file and nothing outside the files list", () => {
  assert.ok(packed.includes("dimensional.wasm"));
  assert.deepEqual(packed, [...manifest.files, "package.json"].sort());
});

test("Given the installed tarball, when load() has no argument, then it loads the packaged module", async () => {
  const {load} = await import(pathToFileURL(join(installed, "../../../entry.mjs")).href);
  const m = await load();
  const row = recorded();
  assert.deepEqual(m.f64.call(row.name, row.args).map(toBits), row.values);
  assert.equal(m.f64.reynolds(...row.args), fromBits(row.values[0]));
});

test("Given the installed tarball, when load(bytes) gets the module bytes, then it works unchanged", async () => {
  const {load} = await import(pathToFileURL(join(installed, "../../../entry.mjs")).href);
  const m = await load(readFileSync(join(installed, "dimensional.wasm")));
  const row = recorded();
  assert.deepEqual(m.f64.call(row.name, row.args).map(toBits), row.values);
  assert.ok(m.functionNames.includes("reynolds"));
});
