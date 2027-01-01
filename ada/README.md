# Ada exact operations

The Ada 2022 port uses result records: read `Value` when `Ok` is true,
otherwise read `Err`. The [Ada library guide](../docs/ada.md) describes the
named numbers, installation and measured overloads.

These exact operations are in `Ricemath_Dimensional.Matrix`:

| C header function | Ada call | Result |
| --- | --- | --- |
| `dimension_product` | `Dimension_Product (A, B)` | Adds the seven base exponents. |
| `dimension_quotient` | `Dimension_Quotient (A, B)` | Subtracts the seven base exponents. |
| `dimension_power` | `Dimension_Power (A, K)` | Multiplies the seven base exponents by an integer. |
| `echelon_form` | `Make_Echelon (Vars)` | Reduced row echelon form, rank and pivots. |
| `rational_new` | `Reduce (Num, Den)` | Reduced fraction with a positive denominator. |
| `rational_checked_add` | `Checked_Add (A, B)` | Reduced sum. |
| `rational_checked_sub` | `Checked_Sub (A, B)` | Reduced difference. |
| `rational_checked_mul` | `Checked_Mul (A, B)` | Reduced product. |
| `rational_checked_div` | `Checked_Div (A, B)` | Reduced quotient. |
| `rational_checked_neg` | `Checked_Neg (A)` | Reduced opposite. |

`Ricemath_Dimensional.Catalog.Catalog'Length` gives `catalog_len`.
The existing catalog fixture replay checks this length and every entry.

Dimension operations accept the full `Integer` exponent range; they have no
matrix bound of 16. An exponent outside `Integer` gives `No_Value`.
`Make_Echelon` accepts 1 to 16 variables with base exponents from -16 to 16.
Rational arithmetic takes reduced `Rational` records with positive
`Long_Long_Integer` denominators. Intermediate arithmetic uses `Matrix.Wide`;
results are reduced before narrowing to `Long_Long_Integer`. A result that
does not fit gives `No_Value`. A zero denominator or divisor gives
`Invalid_Input` with the name `divisor`.

`ada/tests/exact_tests.adb` replays generated `tests/data/repeating.tsv` rows
through the echelon, dimension and rational operations. It also checks zero,
negative powers, cancellation and integer overflow. Existing exact fixture
and catalog replay tests remain in the AUnit suite. Run the focused Ada steps
from the repository root with `bash ada/gate.sh`; outputs go to `target/ada`.
