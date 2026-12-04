#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
/* Own interface declarations: Windows x64 only. No Excel SDK header is used.
 * Public reference locators: Excel XLOPER12, Excel12v, xlfRegister,
 * xlGetName, xlFree, xlCoerce, xlAutoOpen (Microsoft Learn).
 * The union's largest reference representation occupies 24 bytes (8-byte
 * alignment). xltype is a 4-byte DWORD at 24; tail alignment gives 32 bytes.
 */
#include <stddef.h>
#include <stdint.h>
#if !defined(_WIN64)
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
_Static_assert(sizeof(void *) == 8, "Windows x64 pointers");
_Static_assert(sizeof(XLOPER12) == 32, "Excel x64 XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel x64 xltype offset");
enum { xltypeNum = 0x1, xltypeStr = 0x2, xltypeBool = 0x4,
       xltypeErr = 0x10, xltypeMulti = 0x40, xltypeMissing = 0x80,
       xltypeNil = 0x100, xltypeInt = 0x800, xlbitXLFree = 0x1000,
       xlbitDLLFree = 0x4000, xlerrValue = 15, xlerrNum = 36,
       xlretSuccess = 0, xlSpecial = 0x4000, xlFree = xlSpecial,
       xlCoerce = xlSpecial | 2, xlGetName = xlSpecial | 9, xlfRegister = 149 };
#endif
