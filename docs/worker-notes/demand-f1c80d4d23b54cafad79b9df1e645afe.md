I will add focused regression tests for the eight missed mutations in pi, notation, and rational.
I will inspect the repository rules and existing exact arithmetic and fixture tests first.
I will document equivalent mutations and the gcd timeout without changing production code.
I will run focused tests, mutation checks available locally, and the declared project gate.
All eight original misses appear equivalent by input validation and loop bounds; added exact boundary tests to support that analysis. The initial mutation run is active with two workers to respect the repository CPU limit.
