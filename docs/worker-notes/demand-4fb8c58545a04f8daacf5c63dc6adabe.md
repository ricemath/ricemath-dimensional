Plan: rebuild README.md with a one-off generator (in /tmp, not committed) from docs/pages/functions.md and src signatures.
Examples: each README rust block gets a tested copy in tests/doc_examples.rs; a shadow println captures output and the test compares it with the text block after it.
Then update tests/readme_for_users.rs, add the citation table with a Read column to PROVENANCE.md, run tools/gate.sh.
- 2026-12-14T00:08:37Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-4fb8c58545a04f8daacf5c63dc6adabe.md.
- 2026-12-14T00:09:37Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-4fb8c58545a04f8daacf5c63dc6adabe.md.
- 2026-12-14T00:10:38Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-4fb8c58545a04f8daacf5c63dc6adabe.md.
