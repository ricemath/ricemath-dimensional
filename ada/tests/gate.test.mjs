import assert from "node:assert/strict";
import { chmodSync, mkdirSync, mkdtempSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";

const gate = resolve("ada/gate.sh");
const tools = ["gprbuild", "gnatformat", "gnatcheck", "gnatprove"];

function runGate({ missing = [], fail = "", noAunit = false } = {}) {
  const root = mkdtempSync(join(tmpdir(), "dimensional-ada-gate-"));
  const bin = join(root, "bin");
  mkdirSync(bin);
  symlinkSync("/usr/bin/mkdir", join(bin, "mkdir"));
  mkdirSync(join(root, "ada/tests"), { recursive: true });
  mkdirSync(join(root, "target/ada/tests"), { recursive: true });
  const bodies = {
    gnat: "exit 0",
    gprls: noAunit ? "exit 1" : "exit 0",
    gprbuild: `printf 'BUILD %s\\n' "$*"; exit ${fail === "gprbuild" ? 9 : 0}`,
    gnatformat: `exit ${fail === "gnatformat" ? 9 : 0}`,
    gnatcheck: `exit ${fail === "gnatcheck" ? 9 : 0}`,
    gnatprove: `exit ${fail === "gnatprove" ? 9 : 0}`,
  };
  for (const [tool, body] of Object.entries(bodies)) {
    if (missing.includes(tool)) continue;
    const path = join(bin, tool);
    writeFileSync(path, `#!/bin/bash\n${body}\n`);
    chmodSync(path, 0o755);
  }
  const runner = join(root, "target/ada/tests/test_runner");
  writeFileSync(runner, `#!/bin/bash\nexit ${fail === "aunit" ? 9 : 0}\n`);
  chmodSync(runner, 0o755);
  for (const extra of ["literal_calls", "measured_tests"]) {
    const path = join(root, "target/ada/tests", extra);
    writeFileSync(path, "#!/bin/bash\nexit 0\n");
    chmodSync(path, 0o755);
  }
  return spawnSync("/bin/bash", [gate], {
    cwd: root,
    env: { PATH: bin },
    encoding: "utf8",
    timeout: 30000,
  });
}

test("Given no Ada tools, when the Ada gate runs, then all five steps skip", () => {
  const result = runGate({ missing: [...tools, "gnat", "gprls"] });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(result.stdout.match(/^SKIPPED: .*$/gm), [
    "SKIPPED: gprbuild",
    "SKIPPED: gnatformat",
    "SKIPPED: gnatcheck",
    "SKIPPED: gnatprove",
    "SKIPPED: gprbuild",
  ]);
});

test("Given no gprbuild, when the Ada gate runs, then every Ada step skips", () => {
  const result = runGate({ missing: ["gprbuild"] });
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout.match(/^SKIPPED: /gm)?.length, 5);
  assert.doesNotMatch(result.stdout, /BUILD/);
});

test("Given all Ada tools, when the gate runs, then build and AUnit run", () => {
  const result = runGate();
  assert.equal(result.status, 0, result.stderr);
  assert.doesNotMatch(result.stdout, /SKIPPED/);
  assert.match(result.stdout, /BUILD -P ricemath_dimensional.gpr -p -q -j2/);
  assert.match(result.stdout, /BUILD -P ricemath_dimensional_tests.gpr/);
});

test("Given no AUnit project, when the gate runs, then only AUnit skips", () => {
  const result = runGate({ noAunit: true });
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(result.stdout.match(/^SKIPPED: .*$/gm), ["SKIPPED: aunit"]);
});

for (const tool of [...tools, "aunit"]) {
  test(`Given a failing ${tool}, when the Ada gate runs, then it fails`, () => {
    const result = runGate({ fail: tool });
    assert.ifError(result.error);
    assert.notEqual(result.status, 0);
    assert.doesNotMatch(result.stdout, /SKIPPED/);
  });
}
