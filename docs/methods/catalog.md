# Methods of the catalog module (src/catalog.rs). Written from the code.

## catalog

What it calculates: the table of named dimensionless numbers (symbol, name, function name, definition text, denominator and the factors with their dimension and exponent). Step: return a reference to the static table `NUMBERS`, which is typed from the stub doc and compared with the fixture rows by a test. No calculation. The table text was not taken from a read source (the spec citation is read: none), so this function stays in the gap list.

## find

What it calculates: the entry with a given symbol. Step: scan the table in order and return the first entry whose `symbol` equals the argument; if none, `Error::InvalidInput` naming `symbol`. A linear search; a definition-level lookup.
