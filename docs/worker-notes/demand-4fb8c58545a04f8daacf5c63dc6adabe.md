Plan: rebuild README.md with a one-off generator (in /tmp, not committed) from docs/pages/functions.md and src signatures.
Examples: each README rust block gets a tested copy in tests/doc_examples.rs; a shadow println captures output and the test compares it with the text block after it.
Then update tests/readme_for_users.rs, add the citation table with a Read column to PROVENANCE.md, run tools/gate.sh.
