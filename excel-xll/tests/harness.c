#include <stddef.h>
/* MinGW declares size_t here; retain it across include-cleaner versions. */
#include <corecrt.h> // IWYU pragma: keep
#include "xll_abi.h"
#include "ricemath_finite_math.h"
#include <math.h>
#include <ctype.h>
#include <stdio.h>
#include <string.h>
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <winnt.h>
#include <winnls.h>
#include <stringapiset.h>
#include <errhandlingapi.h>
#include <libloaderapi.h>
#include <stdint.h>

static unsigned seen[42];
static unsigned failures;
static int reject_registration;
static unsigned released;
static const char *const names[] = {"SCHEDULE", "BALANCE_AFTER", "TOTAL_INTEREST", "TOTAL_PAID", "ANNUITY_PV", "ANNUITY_FV", "GROWING_ANNUITY_PV", "PERPETUITY", "GROWING_PERPETUITY", "SINKING_FUND_PAYMENT", "NPV", "IRR", "MIRR", "STRAIGHT_L <<cut 443 chars by kit>>
static const char *const types[] = {"QBBB$", "QBBBB$", "QBBB$", "QBBB$", "QBBBB$", "QBBBB$", "QBBBB$", "QBBB$", "QBBB$", "QBBBB$", "QBQ$", "QQ$", "QQBB$", "QBBB$", "QBBBB$", "QBBBB$", "QBBBB$", "QBBB$", "QBBBB$", "QBBB$", "QBB$", "QBB$", "Q <<cut 193 chars by kit>>
static void check(int ok) { if (!ok) { ++failures; } }
static int equals(const XLOPER12 *value, const char *text) {
    size_t len = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != len) { return 0; }
    for (size_t i = 0; i < len; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR module[] = {9, 't','e','s','t','s','.','x','l','l'};
    if (fn == xlGetName && count == 0 && result != NULL) { result->xltype = xltypeStr; result->val.str = module; return xlretSuccess; }
    if (fn == xlFree && count == 1) { ++released; return xlretSuccess; }
    if (fn == xlCoerce && count == 2 && args != NULL && result != NULL) { *result = *args[0]; result->xltype |= xlbitXLFree; return xlretSuccess; }
    if (fn == xlfRegister && reject_registration != 0) { return 1; }
    if (fn != xlfRegister || count != 10 || args == NULL || result == NULL) { ++failures; return 1; }
    for (size_t i = 0; i < 42; ++i) {
        char name[64] = "FINITEMATH.";
        char proc[64] = "xll_";
        (void)snprintf(name, sizeof name, "FINITEMATH.%s", names[i]);
        if (!equals(args[3], name)) { continue; }
        for (size_t j = 0; j < sizeof(proc) - 5 && names[i][j] != '\0'; ++j) { size_t pos = j + 4; proc[pos] = (char)tolower((unsigned char)names[i][j]); proc[pos + 1] = '\0'; }
        ++seen[i];
        check(equals(args[0], "tests.xll") && equals(args[1], proc) && equals(args[2], types[i]));
        check(equals(args[6], "ricemath finitemath") && args[9]->xltype == xltypeStr && args[9]->val.str[0] > 0);
        result->xltype = xltypeNum | xlbitXLFree; result->val.num = (double)(i + 1); return xlretSuccess;
    }
    ++failures; return 1;
}
typedef XLOPER12 * (WINAPI *Three)(double, double, double);
typedef XLOPER12 * (WINAPI *Four)(double, double, double, double);
static void scalar(const XLOPER12 *actual, double expected) {
    uint64_t actual_bits = 0;
    uint64_t expected_bits = 0;
    if (actual == NULL || actual->xltype != xltypeNum) { check(0); return; }
    (void)memcpy(&actual_bits, &actual->val.num, sizeof actual_bits);
    (void)memcpy(&expected_bits, &expected, sizeof expected_bits);
    check(actual_bits == expected_bits);
}
static void numeric_error(const XLOPER12 *actual) { check(actual != NULL && actual->xltype == xltypeErr && actual->val.err == xlerrNum); }
static void check_schedule(Three fn) {
    rm_finite_period periods[3] = {0};
    check(rm_finite_schedule(0.01, 3, 1000, periods, NULL) == RM_FINITE_OK);
    XLOPER12 *value = fn(0.01, 3, 1000);
    if (value == NULL || value->xltype != xltypeMulti || value->val.array.rows != 3 || value->val.array.columns != 5) { check(0); return; }
    for (size_t i = 0; i < 3; ++i) {
        const double row[] = {(double)periods[i].number, periods[i].payment, periods[i].interest, periods[i].principal, periods[i].balance};
        for (size_t j = 0; j < 5; ++j) { scalar(&value->val.array.lparray[i * 5 + j], row[j]); }
    }
    numeric_error(fn(-1, 3, 1000)); numeric_error(fn(0.01, 1.5, 1000));
    numeric_error(fn(0.01, 0, 1000)); numeric_error(fn(0.01, 1048577, 1000));
    numeric_error(fn(0.01, 3, INFINITY));
}
/* Replay lives in this translation unit so the fixed gate needs one C include. */
#include <errno.h>
#include <stdlib.h>
static void range(XLOPER12 *out, XLOPER12 *storage, const double *a, size_t count) {
    for (size_t i = 0; i < count; ++i) { storage[i].xltype = xltypeNum; storage[i].val.num = a[i]; }
    out->xltype = xltypeMulti; out->val.array.lparray = storage;
    out->val.array.rows = 1; out->val.array.columns = (int32_t)count;
}
static void split_ranges(XLOPER12 *x, XLOPER12 *y, XLOPER12 *storage, const double *a, size_t count, size_t offset, size_t first) {
    range(x, storage, a + offset, first); range(y, storage + first, a + offset + first, count - offset - first);
}
static XLOPER12 *replay_ddd(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { F <<cut 124 chars by kit>>
static XLOPER12 *replay_dddd(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union {  <<cut 139 chars by kit>>
static XLOPER12 *replay_dd(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FA <<cut 109 chars by kit>>
static XLOPER12 *replay_du(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FA <<cut 109 chars by kit>>
static XLOPER12 *replay_ddu(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { F <<cut 124 chars by kit>>
static XLOPER12 *replay_dduu(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union {  <<cut 139 chars by kit>>
static XLOPER12 *replay_ddud(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union {  <<cut 139 chars by kit>>
static XLOPER12 *replay_dddw(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union {  <<cut 139 chars by kit>>
static XLOPER12 *replay_ddw(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { F <<cut 124 chars by kit>>
static XLOPER12 *replay_ddddw(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { <<cut 154 chars by kit>>
static XLOPER12 *replay_dudddw(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union  <<cut 169 chars by kit>>
static XLOPER12 *replay_three(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { <<cut 124 chars by kit>>
static XLOPER12 *replay_four(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union {  <<cut 136 chars by kit>>
static XLOPER12 *replay_schedule(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  unio <<cut 127 chars by kit>>
static XLOPER12 *replay_npv(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { F <<cut 141 chars by kit>>
static XLOPER12 *replay_irr(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { F <<cut 124 chars by kit>>
static XLOPER12 *replay_mirr(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union {  <<cut 155 chars by kit>>
static XLOPER12 *replay_determinant(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  u <<cut 149 chars by kit>>
static XLOPER12 *replay_inverse(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union <<cut 145 chars by kit>>
static XLOPER12 *replay_fundamental_matrix(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)w <<cut 156 chars by kit>>
static XLOPER12 *replay_expected_steps(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when; <<cut 152 chars by kit>>
static XLOPER12 *replay_stationary_distribution(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (v <<cut 161 chars by kit>>
static XLOPER12 *replay_power(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { <<cut 156 chars by kit>>
static XLOPER12 *replay_is_row_stochastic(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)wh <<cut 168 chars by kit>>
static XLOPER12 *replay_solve(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { <<cut 186 chars by kit>>
static XLOPER12 *replay_add(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { F <<cu
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 14006 bytes)
