#include <stddef.h>
#include <stdint.h>
#include <windows.h> // NOLINT(misc-include-cleaner): MinGW component headers require the Windows umbrella.
#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#include "ricemath_dimensional.h"
#include <string.h>
static ExcelCallback callback;
static _Thread_local XLOPER12 result;
static XLOPER12 *finish(int32_t code, double value) {
    int32_t kind = rm_dimensional_error_kind(code);
    result.xltype = code == 0 ? xltypeNum : xltypeErr;
    if (code == 0) { result.val.num = value; }
    else { result.val.err = kind == RM_DIMENSIONAL_INVALID_INPUT || kind == RM_DIMENSIONAL_NO_VALUE ? xlerrNum : xlerrValue; }
    return &result;
}
static int make_string(XLOPER12 *out, XCHAR *buf, const char *text) {
    size_t n = strlen(text); // NOLINT(misc-include-cleaner): Clang 18 cannot attribute cross-target size_t to stddef.h.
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
        if (callback == NULL || callback(xlCoerce, 2, args, &coerced) != xlretSuccess) { return finish(RM_DIMENSIONAL_INVALID_INPUT, 0); }
        input = &coerced; owned = 1;
    }
    size_t n = symbol_text(input, text);
    if (owned != 0) { XLOPER12 *free_args[] = {&coerced}; (void)callback(xlFree, 1, free_args, NULL); }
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
#define DEFINE_CATALOG(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(void); XLOPER12 *WINAPI xll_##fn(void) { return finish(0, (double)rm_dimensional_catalog_len()); }
#define DEFINE_FIND(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(XLOPER12 *s); XLOPER12 *WINAPI xll_##fn(XLOPER12 *s) { return lookup(s); }
#define DEFINE_FIVE(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double a, double b, double c, double d, double e); XLOPER12 *WINAPI xll_##fn(double a, double b, double c, double d, double e) { double value = 0; int32_t code = rm_dimensional_##fn(a,b,c,d,e,&value,NULL); return finish(code,value); }
#define DEFINE_SIX(fn) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(double a, double b, double c, double d, double e, double f); XLOPER12 *WINAPI xll_##fn(double a, double b, double c, double d, double e, double f) { double value = 0; int32_t code = rm_dimensional_##fn(a,b,c,d,e,f,&value,NULL); return finish(code,value); }
#define ROW(fn, id, shape, help) DEFINE_##shape(fn)
#include "udf_list.h"
#undef ROW
#define ROW(fn, id, shape, help) {"xll_" #fn, TYPE_##shape, "DIMENSIONAL." #id, help},
static const struct { const char *proc, *type, *name, *help; } rows[] = {
#include "udf_list.h"
};
#undef ROW
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof(callback) == sizeof(address), "callback pointer size");
    memcpy((void *)&callback, (const void *)&address, sizeof(callback));
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (callback(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof(rows) / sizeof(rows[0]); ++i) {
        const char *texts[] = {rows[i].proc, rows[i].type, rows[i].name, "", "ricemath dimensional", "", "", rows[i].help, rows[i].help};
        XLOPER12 values[9] = {0};
        XLOPER12 macro = {.val.num = 1, .xltype = xltypeNum};
        XLOPER12 registered = {0};
        XCHAR strings[9][256];
        for (size_t j = 0; j < 9; ++j) { if (make_string(&values[j], strings[j], texts[j]) == 0) { ok = 0; } }
        XLOPER12 *args[] = {&module, &values[0], &values[1], &values[2], &values[3], &macro, &values[4], &values[5], &values[6], &values[7], &values[8]};
        if (ok == 0 || callback(xlfRegister, 11, args, &registered) != xlretSuccess || registered.xltype == xltypeErr) { ok = 0; break; }
    }
    XLOPER12 *args[] = {&module}; (void)callback(xlFree, 1, args, NULL); return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(XLOPER12 *action);
// cppcheck-suppress constParameterPointer ; Excel lifecycle signature uses a mutable XLOPER12 pointer.
XLOPER12 *WINAPI xlAddInManagerInfo12(XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return finish(RM_DIMENSIONAL_UNKNOWN_ERROR, 0); }
    (void)make_string(&result, name, "ricemath dimensional"); return &result;
}
