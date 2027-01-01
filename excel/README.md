# Excel Office.js add-in

The add-in exposes worksheet formulas in the `DIMENSIONAL` namespace through the
WebAssembly engine. See [installation, formulas and examples](../docs/excel.md).
`src/functions.ts` contains the plain worksheet functions; `tests/replay.test.ts`
replays their native reference results from the generated fixture data.

`DIMENSIONAL.CATALOG()` (TypeScript `catalog`) returns the catalog count. This is
this binding's name for the C header function `catalog_len`; it takes no index.
The count is checked against the generated catalog fixture rows.

The following C functions have no callable implementation in the WebAssembly
engine that Office.js uses. Their names are advertised by that engine, but even
valid inputs return `BAD_CALL`. Adding worksheet adapters would therefore produce
errors for all inputs. These are technical exclusions in
[language coverage](../docs/language-coverage.md), checked with valid inputs in
`tests/coverage.test.ts`:

| C header function      | Office.js limitation                     |
| ---------------------- | ---------------------------------------- |
| `dimension_power`      | WebAssembly dispatch returns `BAD_CALL`. |
| `dimension_product`    | WebAssembly dispatch returns `BAD_CALL`. |
| `dimension_quotient`   | WebAssembly dispatch returns `BAD_CALL`. |
| `echelon_form`         | WebAssembly dispatch returns `BAD_CALL`. |
| `rational_checked_add` | WebAssembly dispatch returns `BAD_CALL`. |
| `rational_checked_div` | WebAssembly dispatch returns `BAD_CALL`. |
| `rational_checked_mul` | WebAssembly dispatch returns `BAD_CALL`. |
| `rational_checked_neg` | WebAssembly dispatch returns `BAD_CALL`. |
| `rational_checked_sub` | WebAssembly dispatch returns `BAD_CALL`. |
| `rational_new`         | WebAssembly dispatch returns `BAD_CALL`. |

The dimension functions above differ from the available `PRODUCT_DIMENSION`
worksheet formula, which computes the dimension of a product of variables raised
to supplied powers. `PI_GROUPS` already spills rational exponent pairs; worksheet
arrays can represent fractions, so cell shape is not the reason for exclusion.
