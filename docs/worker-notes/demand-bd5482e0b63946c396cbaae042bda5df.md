I will resolve the three reported Python typing errors in the existing number forms work.
I will inspect repository rules and the affected tests before editing.
I will preserve runtime behavior and verify focused tests and applicable lint commands.
The full gate is reserved for factory merge checks by this task's run instructions.
Fixed the intentional invalid-input call, wrapper metadata access, and nullable AST return annotation; checking types and focused runtime behavior next.
Pyright passed, but ruff rejected constant getattr calls; replaced them with an explicit callable cast for invalid input and vars for wrapper metadata. mw-test routed Python paths to cargo and failed, so running the named Python tests directly.
