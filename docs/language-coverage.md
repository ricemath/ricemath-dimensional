# Language coverage

Each language folder of this library should have each function of the C header. A function can have
another name in a language, for example with an ending such as `_u` written as `Uncertain`. When a
function cannot be in a language, this page gives the technical reason. The folder
`tools/language_gaps/` has one file for each language (`LANGUAGE.txt`) with the functions that are not written yet. `tools/check_language_functions.py`
checks the folders, the header and this table, and the gate runs it.

| language | function | reason |
| --- | --- | --- |
| go | dimension_power | the name is Dimension.Power |
| go | dimension_product | the name is Dimension.Product |
| go | dimension_quotient | the name is Dimension.Quotient |
| go | echelon_form | the name is NewEchelon |
| go | rational_checked_add | the name is Rational.CheckedAdd |
| go | rational_checked_div | the name is Rational.CheckedDiv |
| go | rational_checked_mul | the name is Rational.CheckedMul |
| go | rational_checked_neg | the name is Rational.CheckedNeg |
| go | rational_checked_sub | the name is Rational.CheckedSub |
| go | rational_new | the name is NewRational |
| perl | catalog_len | the name is `scalar Math::RiceMath::Dimensional::Catalog::catalog()` |
| perl | dimension_power | the name is `Math::RiceMath::Dimensional::Dimension->power` |
| perl | dimension_product | the name is `Math::RiceMath::Dimensional::Dimension->product` |
| perl | dimension_quotient | the name is `Math::RiceMath::Dimensional::Dimension->quotient` |
| perl | echelon_form | the name is `Math::RiceMath::Dimensional::Matrix::Echelon->new` |
| perl | rational_checked_add | the name is `Math::RiceMath::Dimensional::Rational->checked_add` |
| perl | rational_checked_div | the name is `Math::RiceMath::Dimensional::Rational->checked_div` |
| perl | rational_checked_mul | the name is `Math::RiceMath::Dimensional::Rational->checked_mul` |
| perl | rational_checked_neg | the name is `Math::RiceMath::Dimensional::Rational->checked_neg` |
| perl | rational_checked_sub | the name is `Math::RiceMath::Dimensional::Rational->checked_sub` |
| perl | rational_new | the name is `Math::RiceMath::Dimensional::Rational->new` |
| excel | catalog_len | the name is CATALOG (exported as catalog); it returns the number of catalog entries |
| excel | dimension_power | Office.js uses the WebAssembly engine; its `dimension_power` dispatch has no implementation and returns `BAD_CALL` for valid inputs. |
| excel | dimension_product | Office.js uses the WebAssembly engine; its `dimension_product` dispatch has no implementation and returns `BAD_CALL` for valid inputs. |
| excel | dimension_quotient | Office.js uses the WebAssembly engine; its `dimension_quotient` dispatch has no implementation and returns `BAD_CALL` for valid inputs. |
| excel | echelon_form | Office.js uses the WebAssembly engine; its `echelon_form` dispatch has no implementation and returns `BAD_CALL` for valid inputs. |
| excel | rational_checked_add | Office.js uses the WebAssembly engine; its `rational_checked_add` dispatch has no implementation and returns `BAD_CALL` for valid inputs. |
| excel | rational_checked_div | Office.js uses the WebAssembly engine; its `rational_checked_div` dispatch has no implementation and returns `BAD_CALL` for valid inputs. |
| excel | rational_checked_mul | Office.js uses the WebAssembly engine; its `rational_checked_mul` dispatch has no implementation and returns `BAD_CALL` for valid inputs. |
| excel | rational_checked_neg | Office.js uses the WebAssembly engine; its `rational_checked_neg` dispatch has no implementation and returns `BAD_CALL` for valid inputs. |
| excel | rational_checked_sub | Office.js uses the WebAssembly engine; its `rational_checked_sub` dispatch has no implementation and returns `BAD_CALL` for valid inputs. |
| excel | rational_new | Office.js uses the WebAssembly engine; its `rational_new` dispatch has no implementation and returns `BAD_CALL` for valid inputs. |
| ada | catalog_len | the name is Ricemath_Dimensional.Catalog.Catalog'Length |
| ada | echelon_form | the name is Ricemath_Dimensional.Matrix.Make_Echelon |
| ada | rational_checked_add | the name is Ricemath_Dimensional.Matrix.Checked_Add |
| ada | rational_checked_div | the name is Ricemath_Dimensional.Matrix.Checked_Div |
| ada | rational_checked_mul | the name is Ricemath_Dimensional.Matrix.Checked_Mul |
| ada | rational_checked_neg | the name is Ricemath_Dimensional.Matrix.Checked_Neg |
| ada | rational_checked_sub | the name is Ricemath_Dimensional.Matrix.Checked_Sub |
| ada | rational_new | the name is Ricemath_Dimensional.Matrix.Reduce |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
