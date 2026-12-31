# Language coverage

Each language folder of this library should have each function of the C header. A function can have
another name in a language, for example with an ending such as `_u` written as `Uncertain`. When a
function cannot be in a language, this page gives the technical reason. The list
`tools/language_gaps.txt` has the functions that are not written yet. `tools/check_language_functions.py`
checks the folders, the header and this table, and the gate runs it.

| language | function | reason |
| --- | --- | --- |
