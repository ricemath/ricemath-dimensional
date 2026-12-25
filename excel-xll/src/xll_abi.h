#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
/* Own interoperability declarations: 64-bit Windows only, no SDK dependency. */
#include <stddef.h>
#include <stdint.h>
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err, integer;
        struct { XLOPER12 *lparray; int32_t rows, columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
};
/* The reference union includes a 20-byte single reference (count + four
 * 32-bit coordinates), rounded to 24 by 8-byte pointer/double alignment.
 * The 4-byte type follows; final alignment rounds 28 bytes to 32. */
_Static_assert(sizeof(void *) == 8 && sizeof(wchar_t) == 2, "64-bit Windows ABI required");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 type offset");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
       xltypeInt = 2048, xlerrValue = 15, xlerrNA = 42, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial + 2,
       xlGetName = xlSpecial + 9, xlfRegister = 149 };
#define TYPE_CATALOG "Q$"
#define TYPE_FIND "QQ$"
#define TYPE_FIVE "QBBBBB$"
#define TYPE_SIX "QBBBBBB$"
/* A _U function has its inputs, then one standard deviation for each input. */
#define TYPE_U2 "QBBBB$"
#define TYPE_U3 "QBBBBBB$"
#define TYPE_U4 "QBBBBBBBB$"
#define TYPE_U5 "QBBBBBBBBBB$"
#define TYPE_U6 "QBBBBBBBBBBBB$"
typedef int (__stdcall *ExcelCallback)(int, int, XLOPER12 **, XLOPER12 *);
#endif
