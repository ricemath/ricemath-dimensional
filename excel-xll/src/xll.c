#include <stddef.h>
#include <stdint.h>
#include <wchar.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <winnls.h>
#include <stringapiset.h>
#include "xll_abi.h"
#include "ricemath_dimensional.h"
#include "ricemath_dimensional_uncertain.h"
#include <string.h>
static ExcelCallback callback;
static _Thread_local XLOPER12 result;
static int Excel12v(int function, XLOPER12 *output, int count, XLOPER12 **args) {
    if (callback == NULL) { return 1; }
    return callback(function, count, args, output);
}
static XLOPER12 *finish(int32_t code, double value) {
    int32_t kind = rm_dimensional_error_kind(code);
    result.xltype = code == 0 ? xltypeNum : xltypeErr;
    if (code == 0) { result.val.num = value; }
    else { result.val.err = kind == RM_DIMENSIONAL_INVALID_INPUT || kind == RM_DIMENSIONAL_NO_VALUE ? xlerrNum : xlerrValue; }
    return &result;
}
static int make_string(XLOPER12 *out, XCHAR *buf, const char *text) {
    size_t n = strlen(text);
    if (n > 255) { return 0; }
    buf[0] = (XCHAR)n;
    for (size_t i = 0; i < n; ++i) { buf[i + 1] = (unsigned char)text[i]; }
    out->xltype = xltypeStr; out->val.str = buf; return 1;
}
static size_t symbol_text(const XLOPER12 *input, char text[8]) {
    if (input->xltype != xltypeStr || input->val.str == NULL) { return 0; }
    size_t n = input->val.str[0];
    if (n == 0 || n >= 8) { return 0; }
    for (size_t i = 0; i < n; ++i) {
        if (input->val.str[i + 1] > 127) { return 0; }
        text[i] = (char)input->val.str[i + 1];
    }
    return n;
}
static XLOPER12 *lookup(XLOPER12 *input) {
    XLOPER12 coerced = {0};
    XLOPER12 type = {.val.integer = xltypeStr, .xltype = xltypeInt};
    int owned = 0;
    char text[8] = {0};
    if (input == NULL) { return finish(RM_DIMENSIONAL_INVALID_INPUT, 0); }
    if (input->xltype != xltypeStr) {
        XLOPER12 *args[] = {input, &type};
        if (callback == NULL || Excel12v(xlCoerce, &coerced, 2, args) != xlretSuccess) { return finish(RM_DIMENSIONAL_INVALID_INPUT, 0); }
        input = &coerced; owned = 1;
    }
    size_t n = symbol_text(input, text);
    if (owned != 0) { XLOPER12 *free_args[] = {&coerced}; (void)Excel12v(xlFree, NULL, 1, free_args); }
    if (n == 0) { return finish(RM_DIMENSIONAL_INVALID_INPUT, 0); }
    rm_dimensional_number found;
    int32_t code = rm_dimensional_find(text, n, &found, NULL);
    if (code != 0) { return finish(code, 0); }
    for (size_t i = 0; i < rm_dimensional_catalog_len(); ++i) {
        rm_dimensional_number entry;
        code = rm_dimensional_catalog(i, &entry, NULL);
        if (code != 0) { return finish(code, 0); }
        if (strcmp(entry.function, found.function) == 0) { return finish(0, (double)i); }
    }
    return finish(RM_DIMENSIONAL_UNKNOWN_ERROR, 0);
}
/* All spill results are private to the calling thread. Empty vectors use a
 * zero-column multi; rational vectors store numerator, denominator pairs. */
static _Thread_local XLOPER12 cells[1024];
static int integer_value(double x, int64_t *out) {
    if (!(x >= -9007199254740991.0 && x <= 9007199254740991.0)) { return 0; }
    *out = (int64_t)x; return (double)*out == x;
}
static int slice(XLOPER12 *input, double *out, size_t capacity, size_t *n) {
    XLOPER12 converted = {0}; XLOPER12 type = {.val.integer = xltypeMulti, .xltype = xltypeInt};
    if (input == NULL) { return 0; }
    XLOPER12 *args[] = {input, &type};
    if (Excel12v(xlCoerce, &converted, 2, args) != xlretSuccess) { return 0; }
    int ok = converted.xltype == xltypeMulti && converted.val.array.rows >= 0 && converted.val.array.columns >= 0;
    size_t count = ok != 0 ? (size_t)converted.val.array.rows * (size_t)converted.val.array.columns : 0;
    ok = ok != 0 && count <= capacity && (count == 0 || converted.val.array.lparray != NULL);
    for (size_t i = 0; ok != 0 && i < count; ++i) {
        XLOPER12 cell = converted.val.array.lparray[i];
        if (cell.xltype == xltypeNum) { out[i] = cell.val.num; }
        else if (cell.xltype == xltypeInt) { out[i] = (double)cell.val.integer; }
        else { ok = 0; }
    }
    XLOPER12 *free_args[] = {&converted}; (void)Excel12v(xlFree, NULL, 1, free_args);
    *n = count; return ok;
}
static XLOPER12 *spill(int32_t code, const double *values, size_t n) {
    if (code != 0) { return finish(code, 0); }
    for (size_t i = 0; i < n; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = cells; result.val.array.rows = 1; result.val.array.columns = (int32_t)n; return &result;
}
static int dimensions(const double *a, size_t n, rm_dimensional_dimension *vars) {
    if (n % 7 != 0 || n > 112) { return 0; }
    for (size_t i = 0; i < n; ++i) {
        int64_t v = 0; if (integer_value(a[i], &v) == 0 || v < INT32_MIN || v > INT32_MAX) { return 0; }
        vars[i / 7].exponents[i % 7] = (int32_t)v;
    }
    return 1;
}
static int powers_and_indices(const double *values, size_t n, int product, int64_t *powers, size_t *indices) {
    for (size_t i = 0; i < n; ++i) {
        if (integer_value(values[i], &powers[i]) == 0 || (product == 0 && powers[i] < 0)) { return 0; }
        if (product == 0) { indices[i] = (size_t)powers[i]; }
    } return 1;
}
static int32_t repeating(const char *name, const rm_dimensional_dimension *vars, size_t n, const size_t *indices, size_t bn, size_t *set, size_t *count) {
    if (strcmp(name, "default_repeating") == 0) { return rm_dimensional_default_repeating(vars, n, set, 16, count, NULL); }
    return rm_dimensional_repeating_by_preference(vars, n, indices, bn, set, 16, count, NULL);
}
static XLOPER12 *matrix_call(const char *name, XLOPER12 *a, XLOPER12 *b) {
    double av[112] = {0}; double bv[16] = {0}; double output[512] = {0}; size_t an = 0; size_t bn = 0; size_t count = 0; size_t indices[16] = {0}; size_t set[16] = {0};
    rm_dimensional_dimension vars[16] = {0}; rm_dimensional_dimension dimension = {0}; int64_t powers[16] = {0}; int64_t basis[16][16] = {{0}};
    rm_dimensional_rational groups[16][16] = {{{0}}};
    if (slice(a, av, 112, &an) == 0 || dimensions(av, an, vars) == 0) { return finish(1, 0); }
    if (b != NULL && slice(b, bv, 16, &bn) == 0) { return finish(1, 0); }
    int product = strcmp(name, "product_dimension") == 0;
    if (powers_and_indices(bv, bn, product, powers, indices) == 0) { return finish(1, 0); }
    size_t n = an / 7; int32_t code = 0;
    if (strcmp(name, "rank") == 0) { code = rm_dimensional_rank(vars, n, &count, NULL); return finish(code, (double)count); }
    if (strcmp(name, "is_repeating_set") == 0) { code = rm_dimensional_is_repeating_set(vars, n, indices, bn, &count, NULL); return finish(code, (double)count); }
    if (product != 0) {
        code = rm_dimensional_product_dimension(vars, n, powers, bn, &dimension, NULL);
        for (size_t i = 0; i < 7; ++i) { output[i] = (double)dimension.exponents[i]; } count = 7;
    } else if (strcmp(name, "nullspace_basis") == 0) {
        code = rm_dimensional_nullspace_basis(vars, n, basis, 16, &count, NULL);
        for (size_t i = 0; i < count * n; ++i) { size_t r = i / n; size_t c = i % n; output[i] = (double)basis[r][c]; } count *= n;
    } else if (strcmp(name, "pi_groups") == 0) {
        code = rm_dimensional_pi_groups(vars, n, indices, bn, groups, 16, &count, NULL);
        for (size_t i = 0; i < count * n; ++i) { size_t r = i / n; size_t c = i % n; output[2*i] = (double)groups[r][c].num; output[2*i+1] = (double)groups[r][c].den; } count *= 2*n;
    } else {
        code = repeating(name, vars, n, indices, bn, set, &count);
        for (size_t i = 0; i < count; ++i) { output[i] = (double)set[i]; }
    }
    return spill(code, output, count);
}
static XLOPER12 *similarity(XLOPER12 *g, XLOPER12 *v, XLOPER12 *p, double unknown) {
    double gv[32] = {0}; double values[16] = {0}; double out = 0; size_t gn = 0; size_t vn = 0;
    rm_dimensional_rational group[16] = {{0}}; int64_t u = 0;
    if (slice(g, gv, 32, &gn) == 0 || gn % 2 != 0 || slice(v, values, 16, &vn) == 0) { return finish(1, 0); }
    for (size_t i = 0; i < gn / 2; ++i) { if (integer_value(gv[2*i], &group[i].num) == 0 || integer_value(gv[2*i+1], &group[i].den) == 0) { return finish(1, 0); } }
    int32_t code = 0;
    if (p == NULL) { code = rm_dimensional_pi_value(group, gn / 2, values, vn, &out, NULL); }
    else {
        double proto[16] = {0}; size_t pn = 0;
        if (slice(p, proto, 16, &pn) == 0 || integer_value(unknown, &u) == 0 || u < 0) { return finish(1, 0); }
        code = rm_dimensional_prototype_value(group, gn / 2, values, vn, proto, pn, (size_t)u, &out, NULL);
    }
    return finish(code, out);
}
static XLOPER12 *notation(XLOPER12 *input, double capacity, int parse) {
    static _Thread_local XCHAR wide[256]; char text[1025] = {0}; rm_dimensional_dimension d = {0};
    double numbers[7] = {0}; size_t n = 0; int32_t code = 0;
    if (parse != 0) {
        if (input == NULL || input->xltype != xltypeStr || input->val.str == NULL || input->val.str[0] > 255) { return finish(1, 0); }
        int bytes = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, (const wchar_t *)(input->val.str + 1), input->val.str[0], text, (int)sizeof(text), NULL, NULL);
        if (bytes == 0 && input->val.str[0] != 0) { return finish(1, 0); }
        code = rm_dimensional_parse_dimension(text, (size_t)bytes, &d, NULL);
        for (size_t i = 0; i < 7; ++i) { numbers[i] = (double)d.exponents[i]; } return spill(code, numbers, 7);
    }
    int64_t size = 0;
    if (slice(input, numbers, 7, &n) == 0 || n != 7 || dimensions(numbers, n, &d) == 0 || integer_value(capacity, &size) == 0 || size < 0 || size > 1024) { return finish(1, 0); }
    code = rm_dimensional_format_dimension(&d, text, (size_t)size + 1, &n, NULL);
    if (code != 0) { return finish(code, 0); }
    int chars = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, text, (int)n, (wchar_t *)(wide + 1), 255);
    if (chars == 0) { return finish(5, 0); } wide[0] = (XCHAR)chars; result.xltype = xltypeStr; result.val.str = wide; return &result;
}
/* Exact results must remain within the spreadsheet's safe integer range. */
static int safe_integer(int64_t value) {
    return value >= -INT64_C(9007199254740991) && value <= INT64_C(9007199254740991);
}
static XLOPER12 *rational_result(int32_t code, rm_dimensional_rational value) {
    if (code != 0) { return finish(code, 0); }
    if (safe_integer(value.num) == 0 || safe_integer(value.den) == 0) { return finish(RM_DIMENSIONAL_NO_VALUE, 0); }
    const double out[] = {(double)value.num, (double)value.den};
    return spill(0, out, 2);
}
static int read_rational(XLOPER12 *input, rm_dimensional_rational *value) {
    double numbers[2] = {0}; size_t n = 0;
    return slice(input, numbers, 2, &n) != 0 && n == 2 && integer_value(numbers[0], &value->num) != 0 && integer_value(numbers[1], &value->den) != 0;
}
static int read_dimension(XLOPER12 *input, rm_dimensional_dimension *value) {
    double numbers[7] = {0}; size_t n = 0;
    return slice(input, numbers, 7, &n) != 0 && n == 7 && dimensions(numbers, n, value) != 0;
}
typedef int32_t (*DimensionPair)(const rm_dimensional_dimension *, const rm_dimensional_dimension *, rm_dimensional_dimension *, rm_dimensional_error_detail *);
typedef int32_t (*RationalPair)(const rm_dimensional_rational *, const rm_dimensional_rational *, rm_dimensional_rational *, rm_dimensional_error_detail *);
static XLOPER12 *dimension_result(int32_t code, rm_dimensional_dimension value) {
    double out[7];
    for (size_t i = 0; i < 7; ++i) { out[i] = (double)value.exponents[i]; }
    return spill(code, out, 7);
}
static XLOPER12 *dimension_pair(DimensionPair fn, XLOPER12 *a, XLOPER12 *b) {
    rm_dimensional_dimension left = {0}; rm_dimensional_dimension right = {0}; rm_dimensional_dimension out = {0};
    if (read_dimension(a, &left) == 0 || read_dimension(b, &right) == 0) { return finish(RM_DIMENSIONAL_INVALID_INPUT, 0); }
    int32_t code = fn(&left, &right, &out, NULL);
    return dimension_result(code, out);
}
static XLOPER12 *rational_pair(RationalPair fn, XLOPER12 *a, XLOPER12 *b) {
    rm_dimensional_rational left = {0}; rm_dimensional_rational right = {0}; rm_dimensional_rational out = {0};
    if (read_rational(a, &left) == 0 || read_rational(b, &right) == 0) { return finish(RM_DIMENSIONAL_INVALID_INPUT, 0); }
    int32_t code = fn(&left, &right, &out, NULL);
    return rational_result(code, out);
}
static XLOPER12 *echelon(XLOPER12 *input) {
    double numbers[112] = {0}; double out[233] = {0}; size_t n = 0;
    rm_dimensional_dimension vars[16] = {0}; rm_dimensional_echelon form = {0};
    if (slice(input, numbers, 112, &n) == 0 || dimensions(numbers, n, vars) == 0) { return finish(RM_DIMENSIONAL_INVALID_INPUT, 0); }
    int32_t code = rm_dimensional_echelon_form(vars, n / 7, &form, NULL);
    if (code != 0) { return finish(code, 0); }
    out[0] = (double)form.rank; out[1] = (double)form.variables;
    for (size_t i = 0; i < 7; ++i) { out[2+i] = (double)form.pivots[i]; }
    size_t count = 9;
    for (size_t row = 0; row < 7; ++row) {
        for (size_t col = 0; col < n / 7; ++col) {
            rm_dimensional_rational q = form.entries[row][col];
            if (safe_integer(q.num) == 0 || safe_integer(q.den) == 0) { return finish(RM_DIMENSIONAL_NO_VALUE, 0); }
            out[count++] = (double)q.num; out[count++] = (double)q.den;
        }
    }
    return spill(0, out, count);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_dimension_product(XLOPER12 *a, XLOPER12 *b);
XLOPER12 *WINAPI xll_dimension_product(XLOPER12 *a, XLOPER12 *b) { return dimension_pair(rm_dimensional_dimension_product, a, b); }
__declspec(dllexport) XLOPER12 *WINAPI xll_dimension_quotient(XLOPER12 *a, XLOPER12 *b);
XLOPER12 *WINAPI xll_dimension_quotient(XLOPER12 *a, XLOPER12 *b) { return dimension_pair(rm_dimensional_dimension_quotient, a, b); }
__declspec(dllexport) XLOPER12 *WINAPI xll_dimension_power(XLOPER12 *a, double power);
XLOPER12 *WINAPI xll_dimension_power(XLOPER12 *a, double power) {
    rm_dimensional_dimension value = {0}; rm_dimensional_dimension out = {0}; int64_t k = 0;
    if (read_dimension(a, &value) == 0 || integer_value(power, &k) == 0 || k < INT32_MIN || k > INT32_MAX) { return finish(RM_DIMENSIONAL_INVALID_INPUT, 0); }
    int32_t code = rm_dimensional_dimension_power(&value, (int32_t)k, &out, NULL);
    return dimension_result(code, out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_rational_new(double num, double den);
XLOPER12 *WINAPI xll_rational_new(double num, double den) {
    int64_t numerator = 0; int64_t denominator = 0; rm_dimensional_rational out = {0};
    if (integer_value(num, &numerator) == 0 || integer_value(den, &denominator) == 0) { return finish(RM_DIMENSIONAL_INVALID_INPUT, 0); }
    int32_t code = rm_dimensional_rational_new(numerator, denominator, &out, NULL);
    return rational_result(code, out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_rational_checked_neg(XLOPER12 *a);
XLOPER12 *WINAPI xll_rational_checked_neg(XLOPER12 *a) {
    rm_dimensional_rational value = {0}; rm_dimensional_rational out = {0};
    if (read_rational(a, &value) == 0) { return finish(RM_DIMENSIONAL_INVALID_INPUT, 0); }
    int32_t code = rm_dimensional_rational_checked_neg(&value, &out, NULL);
    return rational_result(code, out);
}
__declspec(dllexport) XLOPER12 *WINAPI xll_echelon_form(XLOPER12 *a);
XLOPER12 *WINAPI xll_echelon_form(XLOPER12 *a) { return echelon(a); }
__declspec(dllexport) XLOPER12 *WINAPI xll_version(void);
XLOPER12 *WINAPI xll_version(void) {
    static _Thread_local XCHAR text[256];
    if (make_string(&result, text, rm_dimensional_version()) == 0) { return finish(RM_DIMENSIONAL_NO_VALUE, 0); }
    return &result;
}
#define DEFINE_RATIONAL(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *a, XLOPER12 *b); XLOPER12 *WINAPI xll_##fn(XLOPER12 *a, XLOPER12 *b) { return rational_pair(rm_dimensional_##fn, a, b); }
DEFINE_RATIONAL(rational_checked_add)
DEFINE_RATIONAL(rational_checked_sub)
DEFINE_RATIONAL(rational_checked_mul)
DEFINE_RATIONAL(rational_checked_div)
/* These shapes are exported above, with distinct argument and result layouts. */
#undef DEFINE_RATIONAL
#define DEFINE_RATIONAL(fn)
#define DEFINE_EXACT1(fn)
#define DEFINE_EXACT2(fn)
#define DEFINE_POWER(fn)
#define DEFINE_VERSION(fn)
#define DEFINE_LIST(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *a); XLOPER12 *WINAPI xll_##fn(XLOPER12 *a) { return matrix_call(#fn, a, NULL); }
#define DEFINE_LIST2(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *a, XLOPER12 *b); XLOPER12 *WINAPI xll_##fn(XLOPER12 *a, XLOPER12 *b) { return b == NULL ? finish(1, 0) : matrix_call(#fn, a, b); }
#define DEFINE_FORMAT(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *a, double b); XLOPER12 *WINAPI xll_##fn(XLOPER12 *a, double b) { return notation(a, b, 0); }
#define DEFINE_TEXT(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *a); XLOPER12 *WINAPI xll_##fn(XLOPER12 *a) { return notation(a, 0, 1); }
#define DEFINE_SIM(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *a, XLOPER12 *b); XLOPER12 *WINAPI xll_##fn(XLOPER12 *a, XLOPER12 *b) { return similarity(a, b, NULL, 0); }
#define DEFINE_PROTO(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, double d); XLOPER12 *WINAPI xll_##fn(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c, double d) { return c == NULL ? finish(1, 0) : similarity(a, b, c, d); }
#define DEFINE_TWO(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double a, double b); XLOPER12 *WINAPI xll_##fn(double a, double b) { double value = 0; int32_t code = rm_dimensional_##fn(a, b, &value, NULL); return finish(code, value); }
#define DEFINE_THREE(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double a, double b, double c); XLOPER12 *WINAPI xll_##fn(double a, double b, double c) { double value = 0; int32_t code = rm_dimensional_##fn(a, b, c, &value, NULL); return finish(code, value); }
#define DEFINE_FOUR(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double a, double b, double c, double d); XLOPER12 *WINAPI xll_##fn(double a, double b, double c, double d) { double value = 0; int32_t code = rm_dimensional_##fn(a, b, c, d, &value, NULL); return finish(code, value); }
#define DEFINE_CATALOG(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(void); XLOPER12 *WINAPI xll_##fn(void) { return finish(0, (double)rm_dimensional_catalog_len()); }
#define DEFINE_FIND(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *s); XLOPER12 *WINAPI xll_##fn(XLOPER12 *s) { return lookup(s); }
#define DEFINE_FIVE(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double a, double b, double c, double d, double e); XLOPER12 *WINAPI xll_##fn(double a, double b, double c, double d, double e) { double value = 0; int32_t code = rm_dimensional_##fn(a,b,c,d,e,&value,NULL); return finish(code,value); }
#define DEFINE_SIX(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double a, double b, double c, double d, double e, double f); XLOPER12 *WINAPI xll_##fn(double a, double b, double c, double d, double e, double f) { double value = 0; int32_t code = rm_dimensional_##fn(a,b,c,d,e,f,&value,NULL); return finish(code,value); }
#define ROW(fn, id, shape, help) DEFINE_##shape(fn)
#include "udf_list.h"
#undef ROW
/* A _U function gives a row of value, std_dev and note. An output without a linear uncertainty
 * gives #N/A in the first two cells and the reason in the note cell. */
typedef int32_t (*Propagate)(const double *, const double *, const double *, double *, double *, int32_t *, double *, rm_dimensional_error_detail *);
static _Thread_local XLOPER12 row_cells[3];
static _Thread_local XCHAR note_buffer[256];
static void note_text(int32_t note, const char *names, char *text, size_t capacity) {
    text[0] = '\0';
    if (RM_DIMENSIONAL_NOTE_KIND(note) != RM_DIMENSIONAL_NOTE_NEAR_LIMIT) { return; }
    int32_t wanted = RM_DIMENSIONAL_NOTE_INPUT(note);
    const char *start = names;
    for (int32_t i = 0; i < wanted && start != NULL; ++i) {
        start = strchr(start, ' ');
        if (start != NULL) { ++start; }
    }
    size_t length = 0;
    while (start != NULL && start[length] != '\0' && start[length] != ' ') { ++length; }
    if (length > capacity - 14) { length = capacity - 14; }
    (void)memcpy(text, "near_limit: ", 12);
    if (length > 0) { (void)memcpy(text + 12, start, length); }
    text[12 + length] = '\0';
}
static XLOPER12 *uncertain(Propagate fn, const char *names, const double *value, const double *std_dev) {
    double out_value = 0; double out_std_dev = 0; int32_t note = 0;
    rm_dimensional_error_detail detail = {0};
    int32_t code = fn(value, std_dev, NULL, &out_value, &out_std_dev, &note, NULL, &detail);
    int32_t kind = rm_dimensional_error_kind(code);
    if (kind == RM_DIMENSIONAL_BAD_STD_DEV || kind == RM_DIMENSIONAL_BAD_CORRELATION) { return finish(RM_DIMENSIONAL_INVALID_INPUT, 0); }
    if (code != 0 && kind != RM_DIMENSIONAL_UNAVAILABLE) { return finish(code, 0); }
    if (code == 0) {
        char text[64] = {0};
        note_text(note, names, text, sizeof(text));
        row_cells[0].xltype = xltypeNum; row_cells[0].val.num = out_value;
        row_cells[1].xltype = xltypeNum; row_cells[1].val.num = out_std_dev;
        (void)make_string(&row_cells[2], note_buffer, text);
    } else {
        row_cells[0].xltype = xltypeErr; row_cells[0].val.err = xlerrNA;
        row_cells[1].xltype = xltypeErr; row_cells[1].val.err = xlerrNA;
        if (make_string(&row_cells[2], note_buffer, detail.reason) == 0) { (void)make_string(&row_cells[2], note_buffer, "unavailable"); }
    }
    result.xltype = xltypeMulti; result.val.array.lparray = row_cells; result.val.array.rows = 1; result.val.array.columns = 3;
    return &result;
}
#define DEFINE_U2(fn, names) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn##_u(double a, double b, double sa, double sb); XLOPER12 *WINAPI xll_##fn##_u(double a, double b, double sa, double sb) { const double v[] = {a, b}; const double s[] = {sa, sb}; return uncertain(rm_dimensional_##fn##_propagate, names, v, s); }
#define DEFINE_U3(fn, names) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn##_u(double a, double b, double c, double sa, double sb, double sc); XLOPER12 *WINAPI xll_##fn##_u(double a, double b, double c, double sa, double sb, double sc) { const double v[] = {a, b, c}; const double s[] = {sa, sb, sc}; return uncertain(rm_dimensional_##fn##_propagate, names, v, s); }
#define DEFINE_U4(fn, names) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn##_u(double a, double b, double c, double d, double sa, double sb, double sc, double sd); XLOPER12 *WINAPI xll_##fn##_u(double a, double b, double c, double d, double sa, double sb, double sc, double sd) { const double v[] = {a, b, c, d}; const double s[] = {sa, sb, sc, sd}; return uncertain(rm_dimensional_##fn##_propagate, names, v, s); }
#define DEFINE_U5(fn, names) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn##_u(double a, double b, double c, double d, double e, double sa, double sb, double sc, double sd, double se); XLOPER12 *WINAPI xll_##fn##_u(double a, double b, double c, double d, double e, double sa, double sb, double sc, double sd, double se) { const double v[] = {a, b, c, d, e}; const double s[] = {sa, sb, sc, sd, se}; return uncertain(rm_dimensional_##fn##_propagate, names, v, s); }
#define DEFINE_U6(fn, names) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn##_u(double a, double b, double c, double d, double e, double f, double sa, double sb, double sc, double sd, double se, double sf); XLOPER12 *WINAPI xll_##fn##_u(double a, double b, double c, double d, double e, double f, double sa, double sb, double sc, double sd, double se, double sf) { const double v[] = {a, b, c, d, e, f}; const double s[] = {sa, sb, sc, sd, se, sf}; return uncertain(rm_dimensional_##fn##_propagate, names, v, s); }
#define ROWU(fn, id, n, names) DEFINE_U##n(fn, names)
#include "udf_list_u.h"
#undef ROWU
#define ROW(fn, id, shape, help) {"xll_" #fn, TYPE_##shape, "DIMENSIONAL." #id, help},
#define ROWU(fn, id, n, names) {"xll_" #fn "_u", TYPE_U##n, "DIMENSIONAL." #id, #fn "_u: a row of value, std_dev and note. Inputs: " names "; then one std_dev for each input in the same order."},
static const struct { const char *proc, *type, *name, *help; } rows[] = {
#include "udf_list.h"
#include "udf_list_u.h"
};
#undef ROW
#undef ROWU
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof(callback) == sizeof(address), "callback pointer size");
    memcpy((void *)&callback, (const void *)&address, sizeof(callback));
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (Excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) {
        const char *texts[] = {rows[i].proc, rows[i].type, rows[i].name, "", "ricemath dimensional", "", "", rows[i].help, rows[i].help};
        XLOPER12 values[9] = {0};
        XLOPER12 macro = {.val.num = 1, .xltype = xltypeNum};
        XLOPER12 registered = {0};
        XCHAR strings[9][256];
        for (size_t j = 0; j < 9; ++j) { if (make_string(&values[j], strings[j], texts[j]) == 0) { ok = 0; } }
        XLOPER12 *args[] = {&module, &values[0], &values[1], &values[2], &values[3], &macro, &values[4], &values[5], &values[6], &values[7], &values[8]};
        if (ok == 0 || Excel12v(xlfRegister, &registered, 11, args) != xlretSuccess || registered.xltype == xltypeErr) { ok = 0; break; }
    }
    XLOPER12 *args[] = {&module}; (void)Excel12v(xlFree, NULL, 1, args); return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return finish(RM_DIMENSIONAL_UNKNOWN_ERROR, 0); }
    (void)make_string(&result, name, "ricemath dimensional"); return &result;
}
