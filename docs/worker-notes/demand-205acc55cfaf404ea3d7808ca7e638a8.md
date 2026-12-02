Review attempt: reduce the prior documentation/example change below the 400-line budget.
Preserve all five examples, API coverage, and document drift checks.
Run focused Go tests and the declared project gate; leave git writes to the launcher.
Grouped API mappings and reused the existing must helper; examples and drift assertions remain intact. Next: focused tests and budget check.
Focused tests started. Further grouped mappings by module and related type methods to fit the total added-line budget.
All five examples and both docs tests pass; output mutation fails at the changed line. Gate needs writable staticcheck cache; retrying with temporary cache paths.
Complete: gate ended GATE GREEN with writable temporary caches; five examples, both docs tests, mutation rejection, and cross builds passed. Total task additions: 392 lines including notes.
