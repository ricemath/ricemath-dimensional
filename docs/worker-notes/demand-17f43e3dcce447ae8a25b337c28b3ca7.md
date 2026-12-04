Implement the XLL user guide and a harness check of its function list and example.
Read the XLL exports and existing binding guides; keep changes within the named task files.
Write the C check before the document, prove missing/mismatched documentation fails, then run the project gate.
The CodeGraph index has no indexed symbols; direct source reads supply the XLL context. Wine and the windows-gnu toolchain are installed; include docs.c in the existing one-unit harness.
Added docs.c first and wired it into the harness. Preparing a focused XLL build to demonstrate the missing-guide failure before writing the guide.
