/* Wrappers of the exact functions: dimensions, rationals, matrices, text and catalog. */
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "wrap.h"

SEXP r_result(int32_t code, const rm_dimensional_error_detail *d, SEXP value)
{
    const char *names[] = {"code", "field", "reason", "value", ""};
    PROTECT(value);
    SEXP out = PROTECT(mkNamed(VECSXP, names));
    SET_VECTOR_ELT(out, 0, ScalarInteger(code));
    SET_VECTOR_ELT(out, 1, mkString(code ? d->field : ""));
    SET_VECTOR_ELT(out, 2, mkString(code ? d->reason : ""));
    SET_VECTOR_ELT(out, 3, code ? R_NilValue : value);
    UNPROTECT(2);
    return out;
}

#define DETAIL rm_dimensional_error_detail d
#define DONE(value) return r_result(code, &d, code ? R_NilValue : (value))

/* A dimension is 7 integers; a set of n variables is 7 n integers. */
static const rm_dimensional_dimension *dims(SEXP x)
{
    return (const rm_dimensional_dimension *)INTEGER(x);
}

static size_t count(SEXP x) { return (size_t)XLENGTH(x) / RM_DIMENSIONAL_BASE_COUNT; }

static SEXP dimension_value(const rm_dimensional_dimension *d)
{
    /* Doubles, because the lowest 32-bit integer is NA in R. */
    SEXP v = allocVector(REALSXP, RM_DIMENSIONAL_BASE_COUNT);
    for (int i = 0; i < RM_DIMENSIONAL_BASE_COUNT; i++)
        REAL(v)[i] = d->exponents[i];
    return v;
}

static int64_t integer_of(const char *s, const char **end)
{
    char *stop;
    errno = 0;
    long long v = strtoll(s, &stop, 10);
    if (errno || stop == s)
        error("not a whole number in the 64-bit range: %s", s);
    *end = stop;
    return (int64_t)v;
}

static int64_t *integers(SEXP x)
{
    size_t n = (size_t)XLENGTH(x);
    int64_t *out = (int64_t *)R_alloc(n + 1, sizeof *out);
    for (size_t i = 0; i < n; i++) {
        const char *end;
        out[i] = integer_of(CHAR(STRING_ELT(x, i)), &end);
        if (*end)
            error("not a whole number: %s", CHAR(STRING_ELT(x, i)));
    }
    return out;
}

/* Zero-based positions, already checked by the R side. */
static size_t *positions(SEXP x)
{
    size_t n = (size_t)XLENGTH(x);
    size_t *out = (size_t *)R_alloc(n + 1, sizeof *out);
    for (size_t i = 0; i < n; i++)
        out[i] = (size_t)REAL(x)[i];
    return out;
}

/* Reads "p" or "p/q"; on a rejected value returns the code of the C library. */
static int32_t rational_of(SEXP s, rm_dimensional_rational *out, rm_dimensional_error_detail *d)
{
    const char *p = CHAR(s), *end;
    int64_t num = integer_of(p, &end), den = 1;
    if (*end == '/')
        den = integer_of(end + 1, &end);
    if (*end)
        error("not a fraction: %s", p);
    return rm_dimensional_rational_new(num, den, out, d);
}

static SEXP rational_text(rm_dimensional_rational r)
{
    char buf[48];
    if (r.den == 1)
        snprintf(buf, sizeof buf, "%lld", (long long)r.num);
    else
        snprintf(buf, sizeof buf, "%lld/%lld", (long long)r.num, (long long)r.den);
    return mkChar(buf);
}

SEXP r_dimension_product(SEXP a, SEXP b)
{
    DETAIL;
    rm_dimensional_dimension out;
    int32_t code = rm_dimensional_dimension_product(dims(a), dims(b), &out, &d);
    DONE(dimension_value(&out));
}

SEXP r_dimension_quotient(SEXP a, SEXP b)
{
    DETAIL;
    rm_dimensional_dimension out;
    int32_t code = rm_dimensional_dimension_quotient(dims(a), dims(b), &out, &d);
    DONE(dimension_value(&out));
}

SEXP r_dimension_power(SEXP a, SEXP k)
{
    DETAIL;
    rm_dimensional_dimension out;
    int32_t code = rm_dimensional_dimension_power(dims(a), asInteger(k), &out, &d);
    DONE(dimension_value(&out));
}

SEXP r_rational_new(SEXP num, SEXP den)
{
    DETAIL;
    rm_dimensional_rational out;
    int32_t code = rm_dimensional_rational_new(*integers(num), *integers(den), &out, &d);
    DONE(mkString(CHAR(rational_text(out))));
}

/* op: 0 add, 1 subtract, 2 multiply, 3 divide, 4 negate (b is not used). */
SEXP r_rational_op(SEXP op, SEXP a, SEXP b)
{
    DETAIL;
    rm_dimensional_rational x, y, out;
    int which = asInteger(op);
    int32_t code = rational_of(STRING_ELT(a, 0), &x, &d);
    if (!code)
        code = rational_of(STRING_ELT(b, 0), &y, &d);
    if (!code) {
        if (which == 0)
            code = rm_dimensional_rational_checked_add(&x, &y, &out, &d);
        else if (which == 1)
            code = rm_dimensional_rational_checked_sub(&x, &y, &out, &d);
        else if (which == 2)
            code = rm_dimensional_rational_checked_mul(&x, &y, &out, &d);
        else if (which == 3)
            code = rm_dimensional_rational_checked_div(&x, &y, &out, &d);
        else
            code = rm_dimensional_rational_checked_neg(&x, &out, &d);
    }
    DONE(mkString(CHAR(rational_text(out))));
}

SEXP r_echelon_form(SEXP vars)
{
    DETAIL;
    rm_dimensional_echelon e;
    int32_t code = rm_dimensional_echelon_form(dims(vars), count(vars), &e, &d);
    if (code)
        return r_result(code, &d, R_NilValue);
    const char *names[] = {"entries", "pivots", "rank", ""};
    SEXP out = PROTECT(mkNamed(VECSXP, names));
    SEXP m = allocMatrix(STRSXP, RM_DIMENSIONAL_BASE_COUNT, e.variables);
    SET_VECTOR_ELT(out, 0, m);
    for (int c = 0; c < e.variables; c++)
        for (int r = 0; r < RM_DIMENSIONAL_BASE_COUNT; r++)
            SET_STRING_ELT(m, r + RM_DIMENSIONAL_BASE_COUNT * c, rational_text(e.entries[r][c]));
    SEXP p = allocVector(INTSXP, e.rank);
    SET_VECTOR_ELT(out, 1, p);
    for (int i = 0; i < e.rank; i++)
        INTEGER(p)[i] = e.pivots[i] + 1;
    SET_VECTOR_ELT(out, 2, ScalarInteger(e.rank));
    UNPROTECT(1);
    return r_result(code, &d, out);
}

SEXP r_rank(SEXP vars)
{
    DETAIL;
    size_t out = 0;
    int32_t code = rm_dimensional_rank(dims(vars), count(vars), &out, &d);
    DONE(ScalarInteger((int)out));
}

SEXP r_product_dimension(SEXP vars, SEXP exponents)
{
    DETAIL;
    rm_dimensional_dimension out;
    int32_t code = rm_dimensional_product_dimension(
        dims(vars), count(vars), integers(exponents), (size_t)XLENGTH(exponents), &out, &d);
    DONE(dimension_value(&out));
}

/* One row for each vector, one column for each variable. */
SEXP r_nullspace_basis(SEXP vars, SEXP max_rows)
{
    DETAIL;
    size_t len = (size_t)asInteger(max_rows), found = 0, n = count(vars);
    int64_t(*out)[RM_DIMENSIONAL_MAX_VARIABLES] = (void *)R_alloc(len + 1, sizeof *out);
    int32_t code = rm_dimensional_nullspace_basis(dims(vars), n, out, len, &found, &d);
    if (code)
        return r_result(code, &d, R_NilValue);
    SEXP m = allocMatrix(REALSXP, (int)found, (int)n);
    for (size_t r = 0; r < found; r++)
        for (size_t c = 0; c < n; c++)
            REAL(m)[r + found * c] = (double)out[r][c];
    return r_result(code, &d, m);
}

static SEXP position_values(const size_t *p, size_t n)
{
    SEXP v = allocVector(INTSXP, (R_xlen_t)n);
    for (size_t i = 0; i < n; i++)
        INTEGER(v)[i] = (int)p[i] + 1;
    return v;
}

SEXP r_default_repeating(SEXP vars, SEXP max_rows)
{
    DETAIL;
    size_t len = (size_t)asInteger(max_rows), found = 0;
    size_t *out = (size_t *)R_alloc(len + 1, sizeof *out);
    int32_t code = rm_dimensional_default_repeating(dims(vars), count(vars), out, len, &found, &d);
    DONE(position_values(out, found));
}

SEXP r_repeating_by_preference(SEXP vars, SEXP order, SEXP max_rows)
{
    DETAIL;
    size_t len = (size_t)asInteger(max_rows), found = 0;
    size_t *out = (size_t *)R_alloc(len + 1, sizeof *out);
    int32_t code = rm_dimensional_repeating_by_preference(
        dims(vars), count(vars), positions(order), (size_t)XLENGTH(order), out, len, &found, &d);
    DONE(position_values(out, found));
}

SEXP r_is_repeating_set(SEXP vars, SEXP repeating)
{
    DETAIL;
    size_t out = 0;
    int32_t code = rm_dimensional_is_repeating_set(
        dims(vars), count(vars), positions(repeating), (size_t)XLENGTH(repeating), &out, &d);
    DONE(ScalarLogical(out != 0));
}

SEXP r_pi_groups(SEXP vars, SEXP repeating, SEXP max_rows)
{
    DETAIL;
    size_t len = (size_t)asInteger(max_rows), found = 0, n = count(vars);
    rm_dimensional_rational(*out)[RM_DIMENSIONAL_MAX_VARIABLES] =
        (void *)R_alloc(len + 1, sizeof *out);
    int32_t code = rm_dimensional_pi_groups(dims(vars), n, positions(repeating),
        (size_t)XLENGTH(repeating), out, len, &found, &d);
    if (code)
        return r_result(code, &d, R_NilValue);
    SEXP m = PROTECT(allocMatrix(STRSXP, (int)found, (int)n));
    for (size_t r = 0; r < found; r++)
        for (size_t c = 0; c < n; c++)
            SET_STRING_ELT(m, r + found * c, rational_text(out[r][c]));
    UNPROTECT(1);
    return r_result(code, &d, m);
}

static int32_t group_of(SEXP x, rm_dimensional_rational **out, rm_dimensional_error_detail *d)
{
    size_t n = (size_t)XLENGTH(x);
    int32_t code = 0;
    *out = (rm_dimensional_rational *)R_alloc(n + 1, sizeof **out);
    for (size_t i = 0; i < n && !code; i++)
        code = rational_of(STRING_ELT(x, i), *out + i, d);
    return code;
}

static const float *floats(SEXP x)
{
    size_t n = (size_t)XLENGTH(x);
    float *out = (float *)R_alloc(n + 1, sizeof *out);
    for (size_t i = 0; i < n; i++)
        out[i] = (float)REAL(x)[i];
    return out;
}

SEXP r_pi_value(SEXP group, SEXP values, SEXP single)
{
    DETAIL;
    rm_dimensional_rational *g;
    size_t n = (size_t)XLENGTH(group), m = (size_t)XLENGTH(values);
    double y = 0;
    float z = 0;
    int32_t code = group_of(group, &g, &d);
    if (!code && asLogical(single) == 1) {
        code = rm_dimensional_pi_value_f32(g, n, floats(values), m, &z, &d);
        y = z;
    } else if (!code) {
        code = rm_dimensional_pi_value(g, n, REAL(values), m, &y, &d);
    }
    DONE(ScalarReal(y));
}

SEXP r_prototype_value(SEXP group, SEXP model, SEXP prototype, SEXP unknown, SEXP single)
{
    DETAIL;
    rm_dimensional_rational *g;
    size_t n = (size_t)XLENGTH(group), m = (size_t)XLENGTH(model), p = (size_t)XLENGTH(prototype);
    size_t u = *positions(unknown);
    double y = 0;
    float z = 0;
    int32_t code = group_of(group, &g, &d);
    if (!code && asLogical(single) == 1) {
        code = rm_dimensional_prototype_value_f32(
            g, n, floats(model), m, floats(prototype), p, u, &z, &d);
        y = z;
    } else if (!code) {
        code = rm_dimensional_prototype_value(
            g, n, REAL(model), m, REAL(prototype), p, u, &y, &d);
    }
    DONE(ScalarReal(y));
}

SEXP r_format_dimension(SEXP dim, SEXP max_chars)
{
    DETAIL;
    size_t cap = (size_t)asInteger(max_chars) + 1, len = 0;
    char *buf = R_alloc(cap, 1);
    int32_t code = rm_dimensional_format_dimension(dims(dim), buf, cap, &len, &d);
    DONE(ScalarString(mkCharLenCE(buf, (int)len, CE_UTF8)));
}

SEXP r_parse_dimension(SEXP text)
{
    DETAIL;
    rm_dimensional_dimension out;
    const char *s = translateCharUTF8(STRING_ELT(text, 0));
    int32_t code = rm_dimensional_parse_dimension(s, strlen(s), &out, &d);
    DONE(dimension_value(&out));
}

static SEXP string_value(const char *s) { return ScalarString(mkCharCE(s, CE_UTF8)); }

static SEXP number_value(const rm_dimensional_number *x)
{
    const char *names[] = {"symbol", "name", "function", "definition", "denominator", "factors", ""};
    SEXP out = PROTECT(mkNamed(VECSXP, names));
    SET_VECTOR_ELT(out, 0, string_value(x->symbol));
    SET_VECTOR_ELT(out, 1, string_value(x->name));
    SET_VECTOR_ELT(out, 2, string_value(x->function));
    SET_VECTOR_ELT(out, 3, string_value(x->definition));
    SET_VECTOR_ELT(out, 4, ScalarInteger(x->denominator));
    SEXP list = allocVector(VECSXP, x->factor_count);
    SET_VECTOR_ELT(out, 5, list);
    for (int i = 0; i < x->factor_count; i++) {
        const char *fields[] = {"name", "exponent", "dimension", ""};
        SEXP f = mkNamed(VECSXP, fields);
        SET_VECTOR_ELT(list, i, f);
        SET_VECTOR_ELT(f, 0, string_value(x->factors[i].name));
        SET_VECTOR_ELT(f, 1, ScalarInteger(x->factors[i].exponent));
        SET_VECTOR_ELT(f, 2, dimension_value(&x->factors[i].dimension));
    }
    UNPROTECT(1);
    return out;
}

SEXP r_find(SEXP symbol)
{
    DETAIL;
    rm_dimensional_number out;
    const char *s = translateCharUTF8(STRING_ELT(symbol, 0));
    int32_t code = rm_dimensional_find(s, strlen(s), &out, &d);
    DONE(number_value(&out));
}

SEXP r_catalog(SEXP index)
{
    DETAIL;
    rm_dimensional_number out;
    int32_t code = rm_dimensional_catalog(*positions(index), &out, &d);
    DONE(number_value(&out));
}

SEXP r_catalog_len(void) { return ScalarInteger((int)rm_dimensional_catalog_len()); }

SEXP r_version(void) { return mkString(rm_dimensional_version()); }

SEXP r_error_kind_name(SEXP code)
{
    return mkString(rm_dimensional_error_kind_name(rm_dimensional_error_kind(asInteger(code))));
}
