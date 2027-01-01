Implement the exact-number lexical check and its in-memory self-tests without changing library sources.
Read repository rules, then record the initially failing self-test before implementing the checker.
Generate the sorted scope from tracked hand-written Rust files and add the prescribed gate step and rule.
Run focused self-tests, scope checks, and Ruff; leave the full gate to the factory as instructed.
The initial in-memory self-test failed on 0.3333333333333333 with the placeholder checker; implementing lexical masking and exact Fraction checks next.
Required self-tests pass and Ruff is clean; all 18 tracked hand-written Rust files pass unchanged and are in the sorted scope. Added the prescribed gate step, two AGENTS lines, and changelog part.
Expanded in-memory edge cases for strings, byte/character literals, nested comments, lifetimes, integer suffixes, multiline tuple fields, expired marks, and precise line diagnostics; self-test and scope check pass. Verifying CLI behavior and isolated gate step next.
