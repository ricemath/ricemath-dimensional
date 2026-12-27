import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  chmodSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { after, test } from "node:test";

const temporaryRoots = [];
function temporaryRoot(prefix) {
  const root = mkdtempSync(join(tmpdir(), prefix));
  temporaryRoots.push(root);
  return root;
}
after(() => {
  for (const root of temporaryRoots)
    rmSync(root, { recursive: true, force: true });
});

const gate = resolve("tools/gate.sh");
const source = readFileSync(gate, "utf8");
function wheelWorkflowErrors(text) {
  const jobs = text.split(/^  (?=[a-z][a-z-]*:\s*$)/m).slice(1);
  const errors = [];
  for (const job of jobs) {
    if (!/maturin build/.test(job)) continue;
    const name = job.split(":", 1)[0];
    const steps = job.split(/^      - (?=name:|uses:)/m);
    for (const step of steps) {
      if (
        /maturin build/.test(step) &&
        !/tools\/python\/stage_licences\.sh/.test(step)
      ) {
        errors.push(`${name}: maturin build step does not stage licence files`);
      }
    }
    const check = job.indexOf("tools/python/check_wheel_licences.py");
    const upload = job.indexOf("actions/upload-artifact@");
    if (check === -1 || (upload !== -1 && check > upload)) {
      errors.push(`${name}: wheel licence check must run before upload`);
    }
  }
  return errors;
}

const tools = `c++ cargo cc clang-tidy cppcheck dotnet g++ gcc go gofumpt goimports
  golangci-lint java javac javadoc mh_lint mh_metric mh_style mkoctfile nm node octave perl
  perlcritic perltidy podchecker prove python3 ruff rustup staticcheck tsc
  wine x86_64-w64-mingw32-gcc R Rscript`.split(/\s+/);
const targets = [
  "thumbv7em-none-eabihf",
  "wasm32-unknown-unknown",
  "x86_64-pc-windows-gnu",
];

function runGate({
  missingTool,
  missingTarget,
  rustupFails,
  module,
  component,
} = {}) {
  const root = temporaryRoot("gate-prerequisites-");
  const bin = join(root, "bin");
  mkdirSync(bin);
  symlinkSync("/usr/bin/dirname", join(bin, "dirname"));
  for (const tool of tools) {
    if (tool === missingTool) continue;
    let body = "exit 0";
    if (tool === "rustup") {
      body = rustupFails
        ? "exit 9"
        : `printf '%s\\n' ${targets.filter((t) => t !== missingTarget).join(" ")}`;
    } else if (tool === "cargo") {
      body = `if [ "$2" = --version ]; then\n  [ "$1" != "${component ?? ""}" ]\n  exit $?\nfi\necho 'unexpected cargo invocation' >&2\nexit 73`;
    } else if (tool === module) {
      body = "exit 9";
    }
    const path = join(bin, tool);
    writeFileSync(path, `#!/bin/bash\n${body}\n`);
    chmodSync(path, 0o755);
  }
  return spawnSync("/bin/bash", [gate], {
    encoding: "utf8",
    timeout: 5000,
    env: { HOME: root, PATH: bin, RICEMATH_JS_TOOLS: join(root, "js-tools") },
  });
}

function expectFailure(result, message) {
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(
    result.stdout + result.stderr,
    /SKIPPED|GATE GREEN|unexpected cargo invocation/,
  );
}

for (const tool of tools) {
  test(`Given no ${tool}, when the gate runs, then it fails before cargo`, () => {
    expectFailure(
      runGate({ missingTool: tool }),
      `required tool ${tool} is not installed`,
    );
  });
}
for (const target of targets) {
  test(`Given no ${target}, when the gate runs, then it fails before cargo`, () => {
    expectFailure(
      runGate({ missingTarget: target }),
      `required Rust target ${target} is not installed (rustup target add ${target})`,
    );
  });
}
test("Given rustup fails, when the gate runs, then it reports the target listing failure", () => {
  expectFailure(
    runGate({ rustupFails: true }),
    "cannot list installed Rust targets",
  );
});
for (const [module, name] of [
  ["perl", "Perl module Test2::V0"],
  ["python3", "Python module pytest"],
  ["Rscript", "R package testthat"],
]) {
  test(`Given no ${name}, when the gate runs, then it fails before cargo`, () => {
    expectFailure(runGate({ module }), `required ${name} is missing`);
  });
}
for (const [component, name] of [
  ["fmt", "rustfmt"],
  ["clippy", "clippy"],
]) {
  test(`Given no ${name}, when the gate runs, then it reports the missing component`, () => {
    expectFailure(
      runGate({ component }),
      `required Rust component ${name} is not installed`,
    );
  });
}

test("Given all prerequisites, when the gate runs, then it reaches the build checks", () => {
  const result = runGate();
  assert.ifError(result.error);
  assert.equal(result.status, 73);
  assert.match(result.stderr, /unexpected cargo invocation/);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
});

function runStep(name, root, env = process.env) {
  const marker = `step "${name}"`;
  const start = source.indexOf(marker);
  assert.notEqual(start, -1, `gate must include ${name}`);
  const end = source.indexOf("\nstep ", start + marker.length);
  assert.notEqual(end, -1);
  return spawnSync(
    "/bin/bash",
    [
      "-eu",
      "-c",
      `step() { :; }\nfail() { echo "gate: ERROR: $*" >&2; exit 1; }\nrequire_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }\n${source.slice(start, end)}`,
    ],
    {
      cwd: root,
      encoding: "utf8",
      timeout: 5000,
      env,
    },
  );
}

function checkWorkflow(contents) {
  const root = temporaryRoot("gate-workflow-");
  mkdirSync(join(root, ".github/workflows"), { recursive: true });
  if (contents !== undefined)
    writeFileSync(join(root, ".github/workflows/ci.yml"), contents);
  return runStep("workflow actions are pinned by full commit hash", root);
}
test("Given no workflow, when action pins are checked, then the check passes", () => {
  assert.equal(checkWorkflow().status, 0);
});
test("Given an unpinned action, when action pins are checked, then the check fails", () => {
  const result = checkWorkflow("steps:\n  - uses: actions/checkout@v4\n");
  assert.equal(result.status, 1);
  assert.match(result.stderr, /ci\.yml:2/);
});
test("Given a full hash and tag, when action pins are checked, then the check passes", () => {
  assert.equal(
    checkWorkflow(`steps:\n  - uses: actions/checkout@${"a".repeat(40)} # v4\n`)
      .status,
    0,
  );
});
for (const action of [
  `actions/checkout@${"a".repeat(39)} # v4`,
  `actions/checkout@${"z".repeat(40)} # v4`,
  `actions/checkout@${"a".repeat(40)}`,
]) {
  test(`Given invalid action ${action}, when pins are checked, then the check fails`, () => {
    assert.equal(checkWorkflow(`  - uses: ${action}\n`).status, 1);
  });
}
test("Given the gate source, when tool guards are inspected, then only repository file skips remain", () => {
  assert.doesNotMatch(source, /\bhave(?:_go|_xll)?\b|CGO_ENABLED=0 go test/);
  for (const line of source
    .split("\n")
    .filter((line) => line.includes("SKIPPED:"))) {
    assert.match(
      line,
      /SKIPPED: (?:no C files|no JavaScript files|excel\/(?:manifest\.xml|tools\/addin\.mjs) is not present)/,
    );
  }
});

test("Given no workflow folder, when pins are checked, then the check passes", () => {
  assert.equal(
    runStep(
      "workflow actions are pinned by full commit hash",
      temporaryRoot("gate-no-workflow-"),
    ).status,
    0,
  );
});
for (const name of ["eslint", "prettier", "@types/node", "typescript-eslint"]) {
  test(`Given no ${name}, when its Excel check runs, then it fails without skipping`, () => {
    const root = temporaryRoot("gate-excel-");
    const bin = join(root, "bin");
    mkdirSync(bin);
    for (const tool of ["eslint", "prettier", "tsc", "python3"]) {
      if (tool === name) continue;
      const path = join(bin, tool);
      writeFileSync(path, "#!/bin/bash\nexit 0\n");
      chmodSync(path, 0o755);
    }
    if (name === "typescript-eslint")
      mkdirSync(join(root, "node_modules/@types/node"), { recursive: true });
    const step =
      name === "@types/node"
        ? "Excel: tsc --strict --noEmit"
        : "Excel: eslint (typescript-eslint strict) and prettier --check";
    const kind = ["eslint", "prettier"].includes(name)
      ? "tool"
      : "JavaScript package";
    expectFailure(
      runStep(step, root, { PATH: bin, JS_TOOLS: root }),
      `required ${kind} ${name} is not installed`,
    );
  });
}

function expectReleaseFailure(result) {
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(
    result.stderr,
    /gate: ERROR: release files: CITATION\.cff and \.zenodo\.json/,
  );
  assert.match(result.stderr, /doi is not empty/);
  assert.doesNotMatch(result.stdout + result.stderr, /GATE GREEN/);
}

test("Given CITATION.cff and .zenodo.json, when the release-file step runs, then it passes", () => {
  const result = runStep(
    "release files: CITATION.cff and .zenodo.json",
    resolve("."),
  );
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test("Given a filled doi in .zenodo.json, when the release-file step runs, then it fails", () => {
  const root = temporaryRoot("gate-release-zenodo-");
  const zenodo = JSON.parse(readFileSync(".zenodo.json", "utf8"));
  zenodo.doi = "10.0000/filled";
  writeFileSync(
    join(root, ".zenodo.json"),
    `${JSON.stringify(zenodo, null, 2)}\n`,
  );
  writeFileSync(join(root, "CITATION.cff"), readFileSync("CITATION.cff"));
  expectReleaseFailure(
    runStep("release files: CITATION.cff and .zenodo.json", root),
  );
});

test("Given a filled doi in CITATION.cff, when the release-file step runs, then it fails", () => {
  const root = temporaryRoot("gate-release-citation-");
  writeFileSync(join(root, ".zenodo.json"), readFileSync(".zenodo.json"));
  const citation = readFileSync("CITATION.cff", "utf8").replace(/\s*$/, "\n");
  writeFileSync(
    join(root, "CITATION.cff"),
    `${citation}doi: "10.0000/filled"\n`,
  );
  expectReleaseFailure(
    runStep("release files: CITATION.cff and .zenodo.json", root),
  );
});

test("Given empty owner fields in CITATION.cff, when the release-file step runs, then it passes", () => {
  const root = temporaryRoot("gate-release-empty-");
  writeFileSync(join(root, ".zenodo.json"), readFileSync(".zenodo.json"));
  const citation = readFileSync("CITATION.cff", "utf8").replace(/\s*$/, "\n");
  writeFileSync(
    join(root, "CITATION.cff"),
    `${citation}doi: ""\norcid: ""\ndate-released: ""\n`,
  );
  const result = runStep("release files: CITATION.cff and .zenodo.json", root);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test("Given wheels.yml, when wheel steps are read, then each stages and checks licences", () => {
  const workflowPaths = [".github/workflows/wheels.yml"];
  const platformWorkflow = ".github/workflows/platform-wheels.yml";
  if (existsSync(platformWorkflow)) workflowPaths.push(platformWorkflow);
  const workflows = workflowPaths.map((path) => readFileSync(path, "utf8"));
  for (const workflow of workflows) {
    assert.deepEqual(wheelWorkflowErrors(workflow), []);
  }

  const workflow = workflows[0];
  const changedCopy = workflow.replace(
    "bash tools/python/stage_licences.sh",
    "bash tools/python/missing_stage_licences.sh",
  );
  assert.ok(changedCopy !== workflow);
  assert.match(
    wheelWorkflowErrors(changedCopy).join("\n"),
    /maturin build step does not stage licence files/,
  );

  const changedCheck = workflow.replaceAll(
    "tools/python/check_wheel_licences.py",
    "tools/python/missing_check_wheel_licences.py",
  );
  assert.ok(changedCheck !== workflow);
  assert.match(
    wheelWorkflowErrors(changedCheck).join("\n"),
    /wheel licence check must run before upload/,
  );
});

test("Given ci.yml, when it is read, then push and pull request run the pinned gate", () => {
  const text = readFileSync(".github/workflows/ci.yml", "utf8");
  assert.match(text, /^name: gate$/m);
  assert.match(text, /^on:\n {2}push:\n {4}branches: \[main, 'dev-\*', 'release\/\*\*'\]\n {4}tags: \['\*\*'\]\n {2}pull_request:\n/m);
  assert.match(text, /^permissions:\n {2}contents: read$/m);
  assert.match(text, /runs-on: ubuntu-24\.04/);
  const rustup = text.indexOf(
    "rustup toolchain install 1.100.1 --profile minimal --component clippy,rustfmt",
  );
  const rustDefault = text.indexOf("rustup default 1.100.1");
  const setup = text.indexOf("bash .github/workflows/gate-setup.sh");
  const prerequisites = text.indexOf(
    "node --test .github/workflows/gate-prerequisites.mjs",
  );
  const gateRun = text.indexOf("nice -n 10 tools/gate.sh");
  assert.ok(rustup !== -1 && rustDefault !== -1);
  assert.ok(setup !== -1 && prerequisites !== -1 && gateRun !== -1);
  assert.ok(
    rustup < rustDefault &&
      rustDefault < setup &&
      setup < prerequisites &&
      prerequisites < gateRun,
  );
  assert.match(text, /node-version: 22/);
  assert.match(text, /go-version: '1\.26\.11'/);
  assert.match(text, /cache: false/);
  assert.doesNotMatch(text, /dtolnay\/rust-toolchain/);
  const uses = text.split("\n").filter((line) => /^\s*- uses:/.test(line));
  assert.deepEqual(
    uses.map((line) => line.trim()),
    [
      "- uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1",
      "- uses: actions/setup-node@8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce # v7.2.0",
      "- uses: actions/setup-go@d8cbb8045d7f43706b9177cceb36c1f91a6644d5 # v7.1.0",
    ],
  );
  for (const line of uses) assert.match(line, /@[a-f0-9]{40} # \S+$/);
});

const packageStep = "crates.io package: file list and size";
let repositoryList;
function packageList() {
  if (repositoryList === undefined) {
    const listing = spawnSync(
      "cargo",
      ["package", "--list", "--allow-dirty", "--offline"],
      { encoding: "utf8", timeout: 50000 },
    );
    assert.ifError(listing.error);
    assert.equal(listing.status, 0, listing.stderr);
    repositoryList = listing.stdout.split("\n").filter((line) => line !== "");
  }
  return repositoryList;
}
function runPackageStep(root, paths, exitCode = 0) {
  const bin = join(temporaryRoot("gate-package-bin-"), "bin");
  mkdirSync(bin);
  writeFileSync(join(bin, "list.txt"), `${paths.join("\n")}\n`);
  writeFileSync(
    join(bin, "cargo"),
    `#!/bin/bash\ncat "${join(bin, "list.txt")}"\nexit ${exitCode}\n`,
  );
  chmodSync(join(bin, "cargo"), 0o755);
  return runStep(packageStep, root, {
    ...process.env,
    PATH: `${bin}:${process.env.PATH}`,
  });
}
function expectPackageFailure(result, message) {
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(
    result.stderr,
    /gate: ERROR: crates\.io package: file list and size/,
  );
  assert.match(result.stderr, message);
  assert.doesNotMatch(result.stdout + result.stderr, /GATE GREEN/);
}

test("Given the package list of this repository, when the package step runs, then it passes", () => {
  const result = runPackageStep(resolve("."), packageList());
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(
    result.stdout,
    new RegExp(
      `crates\\.io package: ${packageList().length} files, archive \\d+ bytes`,
    ),
  );
});
test("Given an extra path tools/gate.sh, when the package step runs, then it fails and names it", () => {
  expectPackageFailure(
    runPackageStep(temporaryRoot("gate-package-extra-"), [
      ...packageList(),
      "tools/gate.sh",
    ]),
    /not allowed in the crates\.io package: tools\/gate\.sh/,
  );
});
test("Given no LICENSE-MIT, when the package step runs, then it fails", () => {
  expectPackageFailure(
    runPackageStep(
      temporaryRoot("gate-package-licence-"),
      packageList().filter((path) => path !== "LICENSE-MIT"),
    ),
    /missing from the crates\.io package: LICENSE-MIT/,
  );
});
test("Given cargo exits 1, when the package step runs, then it fails", () => {
  expectPackageFailure(
    runPackageStep(temporaryRoot("gate-package-cargo-"), packageList(), 1),
    /cargo package --list failed with exit code 1/,
  );
});

function checkReleaseWorkflow(text) {
  assert.match(text, /^name: release$/m);
  assert.match(text, /^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n\n/m);
  assert.equal(text.match(/^on:/gm).length, 1);
  assert.doesNotMatch(text, /pull_request|schedule|branches:/);
  assert.match(text, /^permissions:\n {2}contents: read$/m);
  assert.equal((text.match(/id-token: write/g) ?? []).length, 1);
  assert.doesNotMatch(text, /secrets\./);
  assert.equal((text.match(/CARGO_REGISTRY_TOKEN/g) ?? []).length, 1);
  const publish = text.indexOf("\n  publish-crate:\n");
  const start = text.indexOf("\n  check:\n");
  assert.ok(start !== -1 && publish > start);
  const check = text.slice(start, publish);
  const crate = text.slice(publish);
  assert.match(crate, /^ {4}needs: check$/m);
  assert.match(crate, /^ {4}if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(crate, /^ {4}environment: crates-io$/m);
  assert.match(crate, /^ {6}id-token: write$/m);
  assert.doesNotMatch(check, /id-token|environment:/);
  assert.match(crate, /id: exists/);
  assert.match(crate, /found=true/);
  assert.match(crate, /found=false/);
  assert.match(crate, /uses: rust-lang\/crates-io-auth-action@[a-f0-9]{40} # v1\.0\.6/);
  const stepStart = crate.indexOf("\n      - run: cargo publish --locked\n");
  assert.notEqual(stepStart, -1);
  const step = crate.slice(stepStart);
  assert.match(step, /^ {8}if: steps\.exists\.outputs\.found == 'false'$/m);
  assert.match(
    step,
    /^ {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/m,
  );
  assert.equal((text.match(/cargo publish --locked/g) ?? []).length, 1);
  assert.match(check, /cargo fetch --locked/);
  assert.match(check, /cargo test --workspace --locked --release/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /cargo package --locked/);
  assert.doesNotMatch(check, /tools\/gate\.sh|gate-setup/);
  const uses = text.split("\n").filter((line) => /^\s*- uses:/.test(line));
  assert.ok(uses.length > 0);
  for (const line of uses) assert.match(line, /@[a-f0-9]{40} # \S+$/);
}

test("Given release.yml, when it is read, then it publishes from a v* tag with trusted publishing and no stored secret", () => {
  checkReleaseWorkflow(readFileSync(".github/workflows/release.yml", "utf8"));
});

test("Given release.yml with a secrets. token, when it is checked, then the check fails", () => {
  const text = readFileSync(".github/workflows/release.yml", "utf8");
  const tokenLine = "CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}";
  assert.ok(text.includes(tokenLine));
  const stored = text.replace(tokenLine, "CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}");
  assert.notEqual(stored, text);
  assert.throws(() => checkReleaseWorkflow(stored));
});

test("Given release.yml with id-token: write in the check job, when it is checked, then the check fails", () => {
  const text = readFileSync(".github/workflows/release.yml", "utf8");
  const checkHead = "  check:\n    runs-on: ubuntu-24.04\n";
  assert.ok(text.includes(checkHead));
  const moved = text
    .replace(checkHead, `${checkHead}    permissions:\n      id-token: write\n`)
    .replace("      contents: read\n      id-token: write\n", "      contents: read\n");
  assert.notEqual(moved, text);
  assert.throws(() => checkReleaseWorkflow(moved));
});

test("Given release.yml without the crates-io environment, when it is checked, then the check fails", () => {
  const text = readFileSync(".github/workflows/release.yml", "utf8");
  const noEnvironment = text.replace("    environment: crates-io\n", "");
  assert.notEqual(noEnvironment, text);
  assert.throws(() => checkReleaseWorkflow(noEnvironment));
});

const setupSource = readFileSync(resolve(".github/workflows/gate-setup.sh"), "utf8");
const ciSource = readFileSync(resolve(".github/workflows/ci.yml"), "utf8");
// Where a gate tool comes from: a package, a pip or npm or go install, or the toolchain.
const toolSetup = {
  "c++": "build-essential", cargo: "rustup", cc: "build-essential",
  "clang-tidy": "clang-tidy", cppcheck: "cppcheck", "g++": "build-essential",
  gcc: "build-essential", go: "setup-go", gofumpt: "gofumpt",
  goimports: "goimports", "golangci-lint": "golangci-lint",
  mh_lint: "miss_hit", mh_metric: "miss_hit", mh_style: "miss_hit",
  mkoctfile: "octave-dev", nm: "binutils", node: "setup-node", octave: "octave",
  perl: "libtest2-suite-perl", perlcritic: "libperl-critic-perl",
  perltidy: "Perl-Tidy", podchecker: "libtest2-suite-perl", prove: "libtest2-suite-perl",
  python3: "pytest", ruff: "ruff", rustup: "rustup", staticcheck: "staticcheck",
  R: "r-base", Rscript: "r-base",
  dotnet: "dotnet-sdk-10.0", java: "openjdk-22-jdk", javac: "openjdk-22-jdk", javadoc: "openjdk-22-jdk",
  tsc: "typescript", wine: "wine", "x86_64-w64-mingw32-gcc": "gcc-mingw-w64-x86-64",
};
const ciAndSetup = setupSource + ciSource;
for (const tool of tools) {
  test(`Given the setup, when ${tool} is looked up, then the setup installs it`, () => {
    assert.ok(toolSetup[tool], `no setup entry listed for tool ${tool}`);
    assert.ok(
      ciAndSetup.includes(toolSetup[tool]),
      `setup does not install ${tool} (${toolSetup[tool]})`,
    );
  });
}
test("Given the setup, when Perl::Tidy is read, then one fixed version is used in setup and gate step", () => {
  assert.doesNotMatch(setupSource, /apt-get[^]*\bperltidy\b/);
  assert.match(setupSource, /Perl-Tidy-\$\{PERL_TIDY_VERSION\}/);
  const pins = ciSource.match(/PERL_TIDY_VERSION: '(\d{8})'/g) ?? [];
  assert.equal(pins.length, 2);
  assert.equal(new Set(pins).size, 1);
  assert.match(setupSource, /PERL_TIDY_VERSION:-\d{8}/);
});
