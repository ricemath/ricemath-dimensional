I will inspect the Ada API and replay tests for the eleven reported language gaps.
I will preserve existing Ada names and record justified mappings rather than duplicate functions.
I will regenerate the language gap list and run focused Ada and parity checks.
The full project gate is deferred to the factory as required by the session budget.
Inspection found five existing equivalents and six missing operations; next I will add failing Ada tests before implementation.
The new Ada tests failed on all six absent operations as expected. Implemented checked operations and existing-name mappings; compiling and formatting next.
Ada build succeeds with warnings as errors; added README and function-page links. The regenerated list removes exactly the eleven task names; running AUnit and Rust Ada coverage tests.
All 26 AUnit tests pass. mw-test cannot run Rust tests because it injects the unsupported --collect-only option into Cargo; using the equivalent focused cargo test command instead.
