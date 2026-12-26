# Worker notes: DIMEN-GITHUB-GATE-RUNS-ONLY-FOR-SHARED-BRANCHES

- ci.yml already has the new `on:` / `concurrency:` text (from base branch commit bbffff5d).
- Review failure: gate-prerequisites.mjs still asserted the old `on: [push, pull_request]` line, so the prerequisite test failed.
- Fix: changed that one assertion to match the new text in ci.yml.
- Ran `node --test .github/workflows/gate-prerequisites.mjs` -> 108 pass, 0 fail.
- Not run: whole tools/gate.sh (too slow for this session; factory runs it).
- Last line: committed the assertion fix; CHANGELOG line already present.
