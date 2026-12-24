#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#include <wchar.h>
/* Own interface declarations; only the 64-bit Windows Excel ABI is supported.
 * The value union occupies 24 bytes (including the reference/flow variants
 * unused here). A 4-byte type at offset 24 and 8-byte alignment give 32 bytes. */
typedef wchar_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows, columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
};
_Static_assert(sizeof(void *) == 8, "64-bit only");
#ifdef _WIN32
_Static_assert(sizeof(XCHAR) == 2, "Windows x64 only");
#endif
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 type offset");
enum {
    xltypeNum = 0x0001, xltypeStr = 0x0002, xltypeErr = 0x0010,
    xltypeMulti = 0x0040, xltypeInt = 0x0800,
    xlbitXLFree = 0x1000, xlbitDLLFree = 0x4000,
    xlerrValue = 15, xlerrNum = 36, xlerrNA = 42, xlretSuccess = 0,
    xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
    xlGetName = xlSpecial | 9, xlfRegister = 149
};
#endif
