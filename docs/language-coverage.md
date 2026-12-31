# Language coverage

Each language folder of this library should have each function of the C header. A function can have
another name in a language, for example with an ending such as `_u` written as `Uncertain`. When a
function cannot be in a language, this page gives the technical reason. The folder
`tools/language_gaps/` has one file for each language (`LANGUAGE.txt`) with the functions that are not written yet. `tools/check_language_functions.py`
checks the folders, the header and this table, and the gate runs it.

| language | function | reason |
| --- | --- | --- |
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
