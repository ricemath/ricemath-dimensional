# MATLAB and Octave

The `ricemath.dimensional` package calls the C library through the MEX gateway.
See [the MATLAB and Octave guide](../docs/matlab.md) for installation and the API.

`ricemath.dimensional.catalog_len()` returns the catalog entry count as a `uint64`
scalar. The optional second output is empty. The call takes no inputs.
Use `ricemath.dimensional.catalog(uint64(index))` with zero-based indices from
zero through `ricemath.dimensional.catalog_len() - uint64(1)` to read entries.

The catalog count is checked against the generated catalog fixture rows in
`tests/test_catalog_len.m` and the native fixture replay in `tests/test_replay.m`.
