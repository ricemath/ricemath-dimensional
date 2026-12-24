/* Registration of the .Call entry points. */
#include <R_ext/Rdynload.h>
#include "wrap.h"

#define FN(name, n) SEXP r_##name(SEXP, SEXP);
#include "floats.h"
#undef FN
#define FN(name, n) SEXP r_##name##_propagate(SEXP, SEXP, SEXP);
#include "floats.h"
#undef FN

SEXP r_dimension_product(SEXP, SEXP);
SEXP r_dimension_quotient(SEXP, SEXP);
SEXP r_dimension_power(SEXP, SEXP);
SEXP r_rational_new(SEXP, SEXP);
SEXP r_rational_op(SEXP, SEXP, SEXP);
SEXP r_echelon_form(SEXP);
SEXP r_rank(SEXP);
SEXP r_product_dimension(SEXP, SEXP);
SEXP r_nullspace_basis(SEXP, SEXP);
SEXP r_default_repeating(SEXP, SEXP);
SEXP r_repeating_by_preference(SEXP, SEXP, SEXP);
SEXP r_is_repeating_set(SEXP, SEXP);
SEXP r_pi_groups(SEXP, SEXP, SEXP);
SEXP r_pi_value(SEXP, SEXP, SEXP);
SEXP r_prototype_value(SEXP, SEXP, SEXP, SEXP, SEXP);
SEXP r_format_dimension(SEXP, SEXP);
SEXP r_parse_dimension(SEXP);
SEXP r_find(SEXP);
SEXP r_catalog(SEXP);
SEXP r_catalog_len(void);
SEXP r_version(void);
SEXP r_error_kind_name(SEXP);

#define E(f, n) {#f, (DL_FUNC)&f, n}
static const R_CallMethodDef entries[] = {
#define FN(name, n) E(r_##name, 2),
#include "floats.h"
#undef FN
#define FN(name, n) E(r_##name##_propagate, 3),
#include "floats.h"
#undef FN
    E(r_dimension_product, 2), E(r_dimension_quotient, 2), E(r_dimension_power, 2),
    E(r_rational_new, 2), E(r_rational_op, 3), E(r_echelon_form, 1), E(r_rank, 1),
    E(r_product_dimension, 2), E(r_nullspace_basis, 2), E(r_default_repeating, 2),
    E(r_repeating_by_preference, 3), E(r_is_repeating_set, 2), E(r_pi_groups, 3),
    E(r_pi_value, 3), E(r_prototype_value, 5), E(r_format_dimension, 2),
    E(r_parse_dimension, 1), E(r_find, 1), E(r_catalog, 1), E(r_catalog_len, 0),
    E(r_version, 0), E(r_error_kind_name, 1),
    {NULL, NULL, 0}};

void R_init_ricemathdimensional(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, entries, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
