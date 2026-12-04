Implement the MATLAB/Octave documentation and temporary package workflow within the named paths.
Read the repository plan, provenance and current binding before writing tests that fail on missing deliverables.
Keep examples checked against the document and verify package installation without writing generated state into the checkout.
Run the focused MATLAB tests and the declared project gate; leave git writes to the launcher.
Added documentation and isolated-package tests first; running them before implementation to confirm missing deliverables fail.
Both initial tests failed as expected on missing document/builder. Added staging builder, metadata and example; installed Octave manual confirms COPYING and INDEX requirements.
Builder and example are written; checking their lint and obtaining the example output directly from the built MEX.
