# Excel XLL add-in

The [XLL guide](../docs/excel-xll.md) covers installation, every registered function,
arguments, spill layouts, errors, and build commands. The add-in uses the C library
and supports 64-bit Windows desktop Excel.

The exact functions added to the existing numeric functions are:

| Worksheet function | Result |
| --- | --- |
| `DIMENSIONAL.DIMENSION_PRODUCT(a,b)` | Seven product exponents |
| `DIMENSIONAL.DIMENSION_QUOTIENT(a,b)` | Seven quotient exponents |
| `DIMENSIONAL.DIMENSION_POWER(a,k)` | Seven powered exponents |
| `DIMENSIONAL.ECHELON_FORM(vars)` | Rank, variable count, seven pivots, then seven rows of rational entries |
| `DIMENSIONAL.RATIONAL_NEW(num,den)` | Reduced numerator,denominator pair |
| `DIMENSIONAL.RATIONAL_CHECKED_ADD(a,b)` | Reduced sum pair |
| `DIMENSIONAL.RATIONAL_CHECKED_SUB(a,b)` | Reduced difference pair |
| `DIMENSIONAL.RATIONAL_CHECKED_MUL(a,b)` | Reduced product pair |
| `DIMENSIONAL.RATIONAL_CHECKED_DIV(a,b)` | Reduced quotient pair |
| `DIMENSIONAL.RATIONAL_CHECKED_NEG(a)` | Reduced negated pair |
| `DIMENSIONAL.VERSION()` | C library version text |

Dimensions contain seven i32 exponents in M, L, T, I, Θ, N, J order. Echelon
inputs have 1–16 dimensions with exponents in ±16. Pivots are zero-based with
−1 for unused entries. Echelon entries contain numerator,denominator pairs for
all seven rows and the input variable count. All results spill into one row.
Rational arguments and results must be safe integers (absolute value at most
9007199254740991). Invalid cells, zero denominators, integer overflow, and results
outside that range give `#NUM!`.

`tests/harness.c` checks registration, exports, documentation, generated fixture
replay (including binding records), and malformed-input cases. The project gate
cross-compiles it and runs it under Wine. No Excel SDK is required.
