# Bibliography register

Every public function shows its sources and its method. A gap stays visible until it is closed.
`python3 -I tools/bibliography.py --check` (in `tools/gate.sh`) checks the files below; `--write` makes the
generated files: `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, a
`**Sources:**` line for each function in `docs/pages/functions.md`, and one line in `README.md`.

- `works.toml`: one table for each work, key = first author and year. Fields: `kind` (paper, book, standard,
  report, dataset, web, code), `authors` (list), `title`, `year`, and when they exist `container`, `volume`,
  `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where and when the data were checked, or
  "no". A field that nobody checked is written "unknown", never guessed.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers
  the plain accessors of a type. Keys: `kind` (published, textbook, derived, definition, algorithm,
  constants, same-as), `method` = `docs/methods/<module>.md#<heading>` (heading in lower case, without
  punctuation other than `_` and `-`), `refs` = list of `{work, locator, read, via, role}`, `note`.
  `read` is direct, via (then `via` = the key of the work that was read) or none. `role` is formula,
  algorithm, constants, range or see-also. A same-as entry has `of` = the plain function and no refs.
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the
  equation, the steps the code does, the valid range and errors, the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
  `first-gaps.txt` (this folder): the names at the start; it only gets shorter.
- A spec citation of a publication has `work: <key>`; its `read` may not say more than the register.

A function is complete when it is: definition or derived, with the definition or a full derivation from stated
starting equations in its section; or another kind with one ref that is not see-also, has a locator and
`read` direct or via; or same-as a complete function. Fitted coefficients cannot be derived.
