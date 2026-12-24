/* Included by harness.c: check the _U functions against the reference table and the edge rules. */
#include <math.h>
#include "ricemath_dimensional_uncertain.h"
typedef XLOPER12 *(WINAPI *U2)(double, double, double, double);
typedef XLOPER12 *(WINAPI *U3)(double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *U4)(double, double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *U5)(double, double, double, double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *U6)(double, double, double, double, double, double, double, double, double, double, double, double);
/* Call a _U function: n inputs, then n standard deviations, in a. */
static XLOPER12 *call_u(HMODULE dll, const char *proc, const double *a, size_t n) {
    switch (n) {
    case 2: { LOAD(U2, f, proc); return f(a[0], a[1], a[2], a[3]); }
    case 3: { LOAD(U3, f, proc); return f(a[0], a[1], a[2], a[3], a[4], a[5]); }
    case 4: { LOAD(U4, f, proc); return f(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]); }
    case 5: { LOAD(U5, f, proc); return f(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9]); }
    default: { LOAD(U6, f, proc); return f(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10], a[11]); }
    }
}
static size_t split_numbers(char *text, double *out, size_t capacity) {
    size_t n = 0; char *context = NULL;
    for (const char *part = strtok_s(text, ",", &context); part != NULL && n < capacity; part = strtok_s(NULL, ",", &context)) { out[n++] = strtod(part, NULL); }
    return n;
}
static int row_is(const XLOPER12 *r) {
    return r != NULL && r->xltype == xltypeMulti && r->val.array.rows == 1 && r->val.array.columns == 3 && r->val.array.lparray != NULL;
}
static size_t unc_row(const char *name) {
    char proc[96]; (void)snprintf(proc, sizeof(proc), "xll_%s_u", name);
    size_t i = 0; for (; i < sizeof(urows) / sizeof(urows[0]); ++i) { if (strcmp(urows[i].proc, proc) == 0) { break; } } return i;
}
/* Split one reference line into 7 tab fields; the result is the field count. */
static size_t split_fields(char *line, char **fields) {
    char *context = NULL; size_t count = 0;
    for (char *part = strtok_s(line, "\t\r\n", &context); part != NULL && count < 7; part = strtok_s(NULL, "\t\r\n", &context)) { fields[count++] = part; }
    return count;
}
/* Check one reference row against the plain call and the _U call; 1 when it agrees. */
static int reference_row_ok(HMODULE dll, const char *name, char **fields, size_t row, size_t plain_row) {
    double a[16] = {0}; size_t n = split_numbers(fields[1], a, 6); size_t m = split_numbers(fields[2], a + n, 6);
    double expected = strtod(fields[5], NULL); double rtol = strtod(fields[6], NULL);
    const XLOPER12 *plain = invoke(dll, plain_row, a, n);
    double plain_value = plain != NULL && plain->xltype == xltypeNum ? plain->val.num : 0.0;
    const XLOPER12 *r = call_u(dll, urows[row].proc, a, n);
    if (!(n == m && row_is(r) && r->val.array.lparray[0].xltype == xltypeNum && r->val.array.lparray[1].xltype == xltypeNum)) { return 0; }
    double got = r->val.array.lparray[1].val.num; double diff = got - expected;
    int ok = bits_equal(r->val.array.lparray[0].val.num, plain_value) != 0 && (diff < 0 ? -diff : diff) <= rtol * (expected < 0 ? -expected : expected) && same(&r->val.array.lparray[2], "") != 0;
    if (ok == 0) { (void)fprintf(stderr, "_U differs from the reference: %s\n", name); }
    return ok;
}
/* Given the reference table, when each _U function runs, then value and std_dev agree with it. */
static int uncertain_reference(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r"); char line[8192]; size_t checked = 0; int failed = 0;
    if (file == NULL) { (void)fprintf(stderr, "Missing reference table: %s\n", path); return 1; }
    while (fgets(line, (int)sizeof(line), file) != NULL) {
        char *fields[7];
        if (line[0] == '#') { continue; }
        const char *name = split_fields(line, fields) == 7 ? strstr(fields[0], "::") : NULL;
        /* The _U functions take independent inputs: correlated rows have no cell form. */
        if (name == NULL || strtod(fields[3], NULL) != 0.0) { continue; }
        name += 2;
        size_t row = unc_row(name); size_t plain_row = registered_row(name);
        if (row == sizeof(urows) / sizeof(urows[0]) || plain_row == sizeof(rows) / sizeof(rows[0])) { (void)fprintf(stderr, "No _U function for %s\n", name); failed = 1; continue; }
        if (reference_row_ok(dll, name, fields, row, plain_row) == 0) { failed = 1; }
        ++checked;
    }
    (void)fclose(file);
    check(checked > 40 && failed == 0);
    return 0;
}
/* Given an empty cell, a bad std_dev, a near limit and an unavailable output, then each shows its rule. */
static void uncertain_edges(HMODULE dll) {
    const double exact[] = {2, 3, 4, 2, 0, 0, 0, 0};
    const XLOPER12 *r = call_u(dll, "xll_reynolds_u", exact, 4);
    check(row_is(r) && r->val.array.lparray[1].xltype == xltypeNum && r->val.array.lparray[1].val.num == 0.0 && same(&r->val.array.lparray[2], "") != 0);
    const double negative[] = {2, 3, 4, 2, 0, -1, 0, 0};
    error(call_u(dll, "xll_reynolds_u", negative, 4));
    const double infinite[] = {2, 3, 4, 2, 0, 0, HUGE_VAL, 0};
    error(call_u(dll, "xll_reynolds_u", infinite, 4));
    const double not_a_number[] = {2, 3, 4, 2, 0, 0, 0, (double)NAN};
    error(call_u(dll, "xll_reynolds_u", not_a_number, 4));
    const double edge[] = {2, 3, 1.5, 0};
    r = call_u(dll, "xll_mach_u", edge, 2);
    check(row_is(r) && r->val.array.lparray[0].xltype == xltypeNum && same(&r->val.array.lparray[2], "near_limit: v") != 0);
    const double outside[] = {2, 0, 0, 0};
    error(call_u(dll, "xll_mach_u", outside, 2));
}
