#include "xll_abi.h"
#include "ricemath_finite_math.h"
#include <math.h>
#include <float.h>
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <winnt.h>
#include <heapapi.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <corecrt.h>

typedef int (WINAPI *Callback)(int, int, XLOPER12 **, XLOPER12 *);
static Callback excel;
/* Excel12v uses result before count; the host callback uses result last. */
static int Excel12v(int fn, XLOPER12 *value, int count, XLOPER12 **args) {
    return excel(fn, count, args, value);
}
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 *cells;
static XLOPER12 *error(int32_t code) {
    int32_t kind = rm_finite_error_kind(code);
    result.xltype = xltypeErr;
    result.val.err = kind == RM_FINITE_INVALID_INPUT || kind == RM_FINITE_NO_VALUE ? xlerrNum : xlerrValue;
    return &result;
}
static int integer(double number, double minimum, double maximum) {
    return (number >= -DBL_MAX && number <= DBL_MAX) && number >= minimum && number <= maximum && floor(number) == number;
}
static XLOPER12 *number(int32_t code, double value) {
    if (code != RM_FINITE_OK) { return error(code); }
    result.xltype = xltypeNum; result.val.num = value; return &result;
}
typedef int32_t (*Scalar3)(double, uint32_t, double, double *, rm_finite_error_detail *);
typedef int32_t (*Scalar4)(double, uint32_t, double, uint32_t, double *, rm_finite_error_detail *);
typedef int32_t (*Schedule)(double, uint32_t, double, rm_finite_period *, rm_finite_error_detail *);
static XLOPER12 *three(Scalar3 fn, double rate, double nper, double principal) {
    if (!integer(nper, 1, UINT32_MAX)) { return error(RM_FINITE_INVALID_INPUT); }
    double value = 0;
    int32_t code = fn(rate, (uint32_t)nper, principal, &value, NULL);
    return number(code, value);
}
static XLOPER12 *four(Scalar4 fn, double rate, double nper, double principal, double k) {
    if (!integer(nper, 1, UINT32_MAX) || !integer(k, 0, nper)) { return error(RM_FINITE_INVALID_INPUT); }
    double value = 0;
    int32_t code = fn(rate, (uint32_t)nper, principal, (uint32_t)k, &value, NULL);
    return number(code, value);
}
static XLOPER12 *schedule_rows(Schedule fn, double rate, uint32_t count, double principal) {
    rm_finite_period *periods = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, (size_t)count * sizeof(*periods));
    if (periods == NULL) { return error(RM_FINITE_UNKNOWN_ERROR); }
    int32_t code = fn(rate, count, principal, periods, NULL);
    if (code != RM_FINITE_OK) { (void)HeapFree(GetProcessHeap(), 0, periods); return error(code); }
    XLOPER12 *next = cells == NULL ? HeapAlloc(GetProcessHeap(), 0, (size_t)count * 5 * sizeof(*cells)) : HeapReAlloc(GetProcessHeap(), 0, cells, (size_t)count * 5 * sizeof(*cells));
    if (next == NULL) { (void)HeapFree(GetProcessHeap(), 0, periods); return error(RM_FINITE_UNKNOWN_ERROR); }
    cells = next;
    for (size_t i = 0; i < count; ++i) {
        const double row[] = {(double)periods[i].number, periods[i].payment, periods[i].interest, periods[i].principal, periods[i].balance};
        for (size_t j = 0; j < 5; ++j) { cells[i * 5 + j].xltype = xltypeNum; cells[i * 5 + j].val.num = row[j]; }
    }
    (void)HeapFree(GetProcessHeap(), 0, periods);
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = (int32_t)count; result.val.array.columns = 5; return &result;
}
static XLOPER12 *schedule(Schedule fn, double rate, double nper, double principal) {
    /* Excel's worksheet row limit also bounds allocation and index arithmetic. */
    if (!integer(nper, 1, 1048576) || !(rate >= -DBL_MAX && rate <= DBL_MAX) || rate <= -1 || !(principal >= -DBL_MAX && principal <= DBL_MAX)) { return error(RM_FINITE_INVALID_INPUT); }
    return schedule_rows(fn, rate, (uint32_t)nper, principal);
}
#define PARAM_three double rate, double nper, double principal
#define PARAM_schedule PARAM_three
#define PARAM_four PARAM_three, double k
#define ARGS_three rate, nper, principal
#define ARGS_schedule ARGS_three
#define ARGS_four ARGS_three, k
#define UDF(fn, id, shape, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(PARAM_##shape); \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(PARAM_##shape) { return shape(rm_finite_##fn, ARGS_##shape); }
#include "udf_list.h"
#undef UDF
#define TYPE_three "QBBB$"
#define TYPE_schedule TYPE_three
#define TYPE_four "QBBBB$"
#define NAMES_three "rate,nper,principal"
#define NAMES_schedule NAMES_three
#define NAMES_four "rate,nper,principal,k"
static const struct { const char *procedure; const char *type; const char *name; const char *arguments; const char *help; } udfs[] = {
#define UDF(fn, id, shape, help) {"xll_" #fn, TYPE_##shape, "FINITEMATH." #id, NAMES_##shape, help},
#include "udf_list.h"
#undef UDF
};
static int register_udf(size_t index, XLOPER12 *module) {
    if (index >= sizeof(udfs) / sizeof(udfs[0])) { return 0; }
    XCHAR text[9][256] = {{0}};
    XLOPER12 values[9] = {0};
    XLOPER12 *args[10] = {module};
    const char *strings[] = {udfs[index].procedure, udfs[index].type, udfs[index].name, udfs[index].arguments, "", "ricemath finitemath", "", "", udfs[index].help};
    for (size_t i = 0; i < 9; ++i) {
        size_t len = 0;
        while (len < 255 && strings[i][len] != '\0') { text[i][len + 1] = (unsigned char)strings[i][len]; ++len; }
        text[i][0] = (XCHAR)len;
        values[i].xltype = xltypeStr; values[i].val.str = text[i];
        if (i == 4) { values[i].xltype = xltypeNum; values[i].val.num = 1; }
        args[i + 1] = &values[i];
    }
    XLOPER12 registered = {0};
    int status = Excel12v(xlfRegister, &registered, 10, args);
    int ok = status == xlretSuccess && (registered.xltype & ~(uint32_t)xlbitXLFree) == xltypeNum;
    if ((registered.xltype & xlbitXLFree) != 0) { XLOPER12 *release[] = {&registered}; (void)Excel12v(xlFree, NULL, 1, release); }
    return ok;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(XLOPER12 *action);
__declspec(dllexport) int WINAPI xlAutoOpen(void) {
    union { FARPROC raw; Callback callback; } address;
    address.raw = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    if (address.raw == NULL) { return 0; }
    excel = address.callback;
    XLOPER12 module = {0};
    if (Excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof(udfs) / sizeof(udfs[0]); ++i) { if (!register_udf(i, &module)) { ok = 0; break; } }
    XLOPER12 *release[] = {&module}; (void)Excel12v(xlFree, NULL, 1, release);
    return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void) { if (cells != NULL) { (void)HeapFree(GetProcessHeap(), 0, cells); cells = NULL; } return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(XLOPER12 *action) {
    XLOPER12 coerced = {0};
    XLOPER12 type = {.val.w = xltypeInt, .xltype = xltypeInt};
    XLOPER12 *args[] = {action, &type};
    if (excel == NULL || action == NULL || Excel12v(xlCoerce, &coerced, 2, args) != xlretSuccess) { return error(RM_FINITE_UNKNOWN_ERROR); }
    int valid = (coerced.xltype & ~(uint32_t)xlbitXLFree) == xltypeInt && coerced.val.w == 1;
    if ((coerced.xltype & xlbitXLFree) != 0) { XLOPER12 *release[] = {&coerced}; (void)Excel12v(xlFree, NULL, 1, release); }
    if (!valid) { return error(RM_FINITE_UNKNOWN_ERROR); }
    static XCHAR title[] = {19, 'r','i','c','e','m','a','t','h',' ','f','i','n','i','t','e','m','a','t','h'};
    result.xltype = xltypeStr; result.val.str = title; return &result;
}
