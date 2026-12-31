# Language coverage

Each language folder of this library should have each function of the C header. A function can have
another name in a language, for example with an ending such as `_u` written as `Uncertain`. When a
function cannot be in a language, this page gives the technical reason. The folder
`tools/language_gaps/` has one file for each language (`LANGUAGE.txt`) with the functions that are not written yet. `tools/check_language_functions.py`
checks the folders, the header and this table, and the gate runs it.

| language | function | reason |
| --- | --- | --- |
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
