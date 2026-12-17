/* Shared helpers of the .Call wrappers. */
#ifndef RICEMATH_R_WRAP_H
#define RICEMATH_R_WRAP_H
#include <R.h>
#include <Rinternals.h>
#include "ricemath_dimensional.h"

/* list(code, field, reason, value): the R side turns a non-zero code into an error. */
SEXP r_result(int32_t code, const rm_dimensional_error_detail *d, SEXP value);

#endif
