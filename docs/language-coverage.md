# Language coverage

Each language folder of this library should have each function of the C header. A function can have
another name in a language, for example with an ending such as `_u` written as `Uncertain`. When a
function cannot be in a language, this page gives the technical reason. The folder
`tools/language_gaps/` has one file for each language (`LANGUAGE.txt`) with the functions that are not written yet. `tools/check_language_functions.py`
checks the folders, the header and this table, and the gate runs it.

| language | function | reason |
| --- | --- | --- |
| ada | catalog_len | the name is Ricemath_Dimensional.Catalog.Catalog'Length |
| ada | echelon_form | the name is Ricemath_Dimensional.Matrix.Make_Echelon |
| ada | rational_checked_add | the name is Ricemath_Dimensional.Matrix.Checked_Add |
| ada | rational_checked_div | the name is Ricemath_Dimensional.Matrix.Checked_Div |
| ada | rational_checked_mul | the name is Ricemath_Dimensional.Matrix.Checked_Mul |
| ada | rational_checked_neg | the name is Ricemath_Dimensional.Matrix.Checked_Neg |
| ada | rational_checked_sub | the name is Ricemath_Dimensional.Matrix.Checked_Sub |
| ada | rational_new | the name is Ricemath_Dimensional.Matrix.Reduce |
