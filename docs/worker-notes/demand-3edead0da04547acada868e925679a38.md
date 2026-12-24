start: gate fails at cobc: gmp.h missing. Plan: inspect COBOL gate step, find gmp.h or make step handle include path.
- 2026-12-24T23:40:34Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-3edead0da04547acada868e925679a38.md, java/README.md, java/examples/UncertainExample.java, java/src/test/java/com/ricemath/dimensional/PlainCompatTest.java, tests/dimensional_java.rs, tools/gate.sh.
added gmp.h probe to gate COBOL step; running cobol/tests/run.sh to verify
