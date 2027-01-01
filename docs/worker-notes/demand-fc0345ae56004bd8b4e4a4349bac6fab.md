Continue the existing C and Python batch implementation without changing its scope.
Inspect retained coverage failures and update the affected language coverage lists.
Run focused tests and gate steps for changed files; the full gate belongs to the factory.
Preserve generated-file rules and existing lint checks.
Reproduced PHP page failure for all four batch names; its generator filtered out existing batch exclusions. Include those exclusions in the generated table and verify the retained fixes.
