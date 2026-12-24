#include <stddef.h>
#include <stdint.h>
#include <windows.h>
#include <winnls.h>
#include <stringapiset.h>
#include <errhandlingapi.h>
#include <wchar.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#include "ricemath_dimensional.h"
#include <stdio.h>
#include <string.h>
#include <float.h>
#include <math.h>
#include "ricemath_dimensional_uncertain.h"
#include <stdlib.h>
#define ROW(fn, id, shape, help) {"xll_" #fn, "DIMENSIONAL." #id, TYPE_##shape, help, 0},
static struct { const char *proc, *name, *type, *help; int seen; } rows[] = {
#include "udf_list.h"
};
#undef ROW
#define ROWU(fn, id, n, names) {"xll_" #fn "_u", "DIMENSIONAL." #id, TYPE_U##n, #fn "_u: a row of value, std_dev and note. Inputs: " names "; then one std_dev for each input in the same order.", 0},
static struct { const char *proc, *name, *type, *help; int seen; } urows[] = {
#include "udf_list_u.h"
};
#undef ROWU
static int failures;
static int frees;
static int reject_registration;
static void check(int ok) { if (!ok) { ++failures; (void)fprintf(stderr, "XLL check failed\n"); } }
static int same(const XLOPER12 *v, const char *s) {
    if (v == NULL || v->xltype != xltypeStr || v->val.str == NULL) { return 0; }
    size_t n = strlen(s);
    if (v->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (v->val.str[i + 1] != (unsigned char)s[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out) {
    static XCHAR name[] = {4, 't', 'e', 's', 't'};
    if (fn == xlGetName && count == 0 && out != NULL) { out->xltype = xltypeStr; out->val.str = name; return xlretSuccess; }
    if (fn == xlFree && count == 1) { ++frees; return xlretSuccess; }
    if (fn == xlCoerce && count == 2 && args != NULL && out != NULL) { *out = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count != 11 || args == NULL || out == NULL) { return 1; }
    int matched = 0;
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) {
        if (same(args[1], rows[i].proc)) {
            check(same(args[0], "test") && same(args[2], rows[i].type) && same(args[3], rows[i].name));
            check(same(args[6], "ricemath dimensional") && same(args[9], rows[i].help));
            check(args[5]->xltype == xltypeNum && args[5]->val.num == 1);
            ++rows[i].seen; ++matched;
        }
    }
    for (size_t i = 0; i < sizeof(urows) / sizeof(urows[0]); ++i) {
        if (same(args[1], urows[i].proc)) {
            check(same(args[0], "test") && same(args[2], urows[i].type) && same(args[3], urows[i].name));
            check(same(args[6], "ricemath dimensional") && same(args[9], urows[i].help));
            check(args[5]->xltype == xltypeNum && args[5]->val.num == 1);
            ++urows[i].seen; ++matched;
        }
    }
    if (reject_registration != 0) { return 1; }
    check(matched == 1); out->xltype = xltypeNum; out->val.num = 1; return xlretSuccess;
}
static void load_symbol(HMODULE dll, const char *name, void *out, size_t size) {
    FARPROC address = GetProcAddress(dll, name);
    check(address != NULL && size == sizeof(address));
    if (address == NULL || size != sizeof(address)) { exit(1); }
    memcpy(out, (const void *)&address, size);
}
#define LOAD(type, var, name) type var; load_symbol(dll, name, (void *)&(var), sizeof(var))

typedef int (WINAPI *Open)(void);
typedef XLOPER12 *(WINAPI *Zero)(void);
typedef XLOPER12 *(WINAPI *One)(XLOPER12 *);
typedef XLOPER12 *(WINAPI *Five)(double, double, double, double, double);
typedef XLOPER12 *(WINAPI *Six)(double, double, double, double, double, double);
static void numeric(const XLOPER12 *v, double expected) {
    uint64_t actual_bits = 0;
    uint64_t expected_bits = 0;
    _Static_assert(sizeof(double) == sizeof(uint64_t), "64-bit double");
    check(v != NULL && v->xltype == xltypeNum);
    if (v == NULL) { return; }
    memcpy(&actual_bits, &v->val.num, sizeof(actual_bits));
    memcpy(&expected_bits, &expected, sizeof(expected_bits));
    check(actual_bits == expected_bits);
}
static void error(const XLOPER12 *v) { check(v != NULL && v->xltype == xltypeErr && v->val.err == xlerrNum); }
/* The gate compiles one translation unit, so the replay is included here. */
#include "replay.h"
#include "docs.h"
#include "uncertain.h"
int main(int argc, char **argv) {
    if (argc < 2) { return 1; }
    wchar_t path[MAX_PATH];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, MAX_PATH) == 0) { return 1; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { (void)fprintf(stderr, "LoadLibrary failed: %lu\n", GetLastError()); return 1; }
    LOAD(Open, open_xll, "xlAutoOpen"); LOAD(Open, close_xll, "xlAutoClose");
    LOAD(Zero, catalog, "xll_catalog"); LOAD(One, find, "xll_find"); LOAD(One, info, "xlAddInManagerInfo12");
    LOAD(Five, grashof, "xll_grashof"); LOAD(Six, rayleigh, "xll_rayleigh");
    check(open_xll() == 1);
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) { check(rows[i].seen == 1); }
    for (size_t i = 0; i < sizeof(urows) / sizeof(urows[0]); ++i) { check(urows[i].seen == 1); }
    failures += uncertain_reference(dll, argc > 3 ? argv[3] : "");
    uncertain_edges(dll);
    failures += coverage(dll);
    failures += docs_check(dll);
    check(frees == 1); numeric(catalog(), (double)rm_dimensional_catalog_len());
    XCHAR re[] = {2, 'R', 'e'};
    XCHAR bad[] = {1, '?'};
    XLOPER12 symbol = {.val.str = re, .xltype = xltypeStr};
    rm_dimensional_number entry; check(rm_dimensional_find("Re", 2, &entry, NULL) == 0);
    size_t index = 0;
    for (; index < rm_dimensional_catalog_len(); ++index) {
        rm_dimensional_number candidate; check(rm_dimensional_catalog(index, &candidate, NULL) == 0);
        if (strcmp(candidate.function, entry.function) == 0) { break; }
    }
    numeric(find(&symbol), (double)index); symbol.val.str = bad; error(find(&symbol));
    XCHAR empty[] = {0};
    XCHAR long_symbol[] = {8};
    symbol.val.str = empty; error(find(&symbol)); symbol.val.str = long_symbol; error(find(&symbol));
    symbol.val.str = NULL; error(find(&symbol)); error(find(NULL));
    symbol.xltype = xltypeNum; symbol.val.num = 1; error(find(&symbol));
    check(info(&symbol)->xltype == xltypeStr); symbol.val.num = 0; check(info(&symbol)->xltype == xltypeErr);
    double expected = 0;
    check(rm_dimensional_grashof(2, 3, -4, 5, 6, &expected, NULL) == 0); numeric(grashof(2, 3, -4, 5, 6), expected);
    error(grashof(0, 3, 4, 5, 6)); error(grashof(DBL_MAX, DBL_MAX, 4, 5, 6));
    check(rm_dimensional_rayleigh(2, 3, -4, 5, 6, 7, &expected, NULL) == 0); numeric(rayleigh(2, 3, -4, 5, 6, 7), expected);
    error(rayleigh(2, 3, 4, 5, 6, 0));
    check(strcmp(TYPE_CATALOG, "Q$") == 0 && strcmp(TYPE_FIND, "QQ$") == 0);
    check(strcmp(TYPE_FIVE, "QBBBBB$") == 0 && strcmp(TYPE_SIX, "QBBBBBB$") == 0);
    reject_registration = 1; check(open_xll() == 0); check(frees == 3);
    check(close_xll() == 1); failures += replay(dll, argc > 2 ? argv[2] : ""); replay_edges(dll); check(FreeLibrary(dll) != 0);
    (void)printf("XLL: %u registrations, all UDFs, %d failures\n", (unsigned int)(sizeof(rows) / sizeof(rows[0])), failures);
    return failures == 0 ? 0 : 1;
}
