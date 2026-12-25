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

static unsigned seen[52];
static const char *const u_names[] = {"FV", "PV", "PMT", "NPER", "RATE", "IPMT", "PPMT", "SIMPLE_INTEREST", "COMPOUND_AMOUNT", "CONTINUOUS_AMOUNT", "EFFECTIVE_RATE", "NOMINAL_RATE", "TIME_TO_MULTIPLE", "ANNUITY_PV", "ANNUITY_FV", "GROWING_ANNUITY_PV", "PERPETUITY", "GROWING_PERPETUITY", "SINKING_FUND_PAYMENT", "BALANCE_AFTER", "TOTAL_INTEREST", "TOTAL_PAID", "STRAIGHT_LINE", "DECLINING_BALANCE", "DOUBLE_DECLINING_BALANCE", "SUM_OF_YEARS_DIGITS"};
#define U_COUNT (sizeof u_names / sizeof u_names[0])
static unsigned seen_u[U_COUNT];
static unsigned failures;
static int reject_registration;
static unsigned released;
static const char *const names[] = {"SCHEDULE", "BALANCE_AFTER", "TOTAL_INTEREST", "TOTAL_PAID", "ANNUITY_PV", "ANNUITY_FV", "GROWING_ANNUITY_PV", "PERPETUITY", "GROWING_PERPETUITY", "SINKING_FUND_PAYMENT", "NPV", "IRR", "MIRR", "STRAIGHT_LINE", "DECLINING_BALANCE", "DOUBLE_DECLINING_BALANCE", "SUM_OF_YEARS_DIGITS", "SIMPLE_INTEREST", "COMPOUND_AMOUNT", "CONTINUOUS_AMOUNT", "EFFECTIVE_RATE", "NOMINAL_RATE", "TIME_TO_MULTIPLE", "DETERMINANT", "SOLVE", "INVERSE", "FUNDAMENTAL_MATRIX", "EXPECTED_STEPS", "ABSORPTION_PROBABILITIES", "IS_ROW_STOCHASTIC", "DISTRIBUTION_AFTER", "STATIONARY_DISTRIBUTION", "ADD", "MULTIPLY", "POWER", "NPER", "RATE", "FV", "PV", "PMT", "IPMT", "PPMT", "BOND_PRICE", "BOND_YIELD", "BOND_DURATION", "ZERO_COUPON_PRICE", "ZERO_COUPON_YIELD", "DAY_COUNT_FACTOR", "DAYS_BETWEEN", "IS_LEAP_YEAR", "LP_SOLVE", "LP_SOLVE_EXACT"};
static const char *const types[] = {"QBBB$", "QBBBB$", "QBBB$", "QBBB$", "QBBBB$", "QBBBB$", "QBBBB$", "QBBB$", "QBBB$", "QBBBB$", "QBQ$", "QQ$", "QQBB$", "QBBB$", "QBBBB$", "QBBBB$", "QBBBB$", "QBBB$", "QBBBB$", "QBBB$", "QBB$", "QBB$", "QBB$", "QBQ$", "QBQQ$", "QBQ$", "QBQ$", "QBQ$", "QBBQQ$", "QBQB$", "QBQQB$", "QBQ$", "QBBQQ$", "QBBBQQ$", "QBQB$", "QBBBBB$", "QBBBBB$", "QBBBBB$", "QBBBBB$", "QBBBBB$", "QBBBBBB$", "QBBBBBB$", "QBBBBBBB$", "QBBBBBBB$", "QBBBBBBB$", "QBBBB$", "QBBBB$", "QBBBBBBBBBBB$", "QBBBBBB$", "QB$", "QBBBQQQQ$", "QBBBQQQQQQQ$"};
static void check_at(int ok, int line) { if (!ok) { ++failures; (void)fprintf(stderr, "CHECKFAIL %d\n", line); } }
#define check(x) check_at((x), __LINE__)
static int equals(const XLOPER12 *value, const char *text) {
    size_t len = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != len) { return 0; }
    for (size_t i = 0; i < len; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
static int register_u(XLOPER12 **args, XLOPER12 *result) {
    for (size_t i = 0; i < U_COUNT; ++i) {
        char name[96]; char proc[96] = "xll_"; size_t used = 4;
        (void)snprintf(name, sizeof name, "FINITEMATH.%s_U", u_names[i]);
        if (!equals(args[3], name)) { continue; }
        for (size_t j = 0; u_names[i][j] != '\0' && used < sizeof proc - 4; ++j) { proc[used++] = (char)tolower((unsigned char)u_names[i][j]); }
        proc[used++] = '_'; proc[used++] = 'u'; proc[used] = '\0';
        ++seen_u[i];
        check(equals(args[0], "tests.xll") && equals(args[1], proc));
        check(args[2]->xltype == xltypeStr && args[2]->val.str[0] >= 4 && args[2]->val.str[1] == 'Q' && args[2]->val.str[args[2]->val.str[0]] == '$');
        check(args[9]->xltype == xltypeStr && args[9]->val.str[0] > 0);
        result->xltype = xltypeNum | xlbitXLFree; result->val.num = (double)(i + 100); return 1;
    }
    return 0;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR module[] = {9, 't','e','s','t','s','.','x','l','l'};
    if (fn == xlGetName && count == 0 && result != NULL) { result->xltype = xltypeStr; result->val.str = module; return xlretSuccess; }
    if (fn == xlFree && count == 1) { ++released; return xlretSuccess; }
    if (fn == xlCoerce && count == 2 && args != NULL && result != NULL) { *result = *args[0]; result->xltype |= xlbitXLFree; return xlretSuccess; }
    if (fn == xlfRegister && reject_registration != 0) { return 1; }
    if (fn != xlfRegister || count != 10 || args == NULL || result == NULL) { ++failures; return 1; }
    for (size_t i = 0; i < 52; ++i) {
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
    if (register_u(args, result)) { return xlretSuccess; }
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
static XLOPER12 *replay_ddd(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double); } call = {.raw = address};  return call.fn(a[0], a[1], a[2]);  }
static XLOPER12 *replay_dddd(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double); } call = {.raw = address};  return call.fn(a[0], a[1], a[2], a[3]);  }
static XLOPER12 *replay_dd(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double); } call = {.raw = address};  return call.fn(a[0], a[1]);  }
static XLOPER12 *replay_du(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double); } call = {.raw = address};  return call.fn(a[0], a[1]);  }
static XLOPER12 *replay_ddu(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double); } call = {.raw = address};  return call.fn(a[0], a[1], a[2]);  }
static XLOPER12 *replay_dduu(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double); } call = {.raw = address};  return call.fn(a[0], a[1], a[2], a[3]);  }
static XLOPER12 *replay_ddud(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double); } call = {.raw = address};  return call.fn(a[0], a[1], a[2], a[3]);  }
static XLOPER12 *replay_dddw(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double); } call = {.raw = address};  return call.fn(a[0], a[1], a[2], when);  }
static XLOPER12 *replay_ddw(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double); } call = {.raw = address};  return call.fn(a[0], a[1], when);  }
static XLOPER12 *replay_ddddw(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double, double); } call = {.raw = address};  return call.fn(a[0], a[1], a[2], a[3], when);  }
static XLOPER12 *replay_dudddw(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double, double, double); } call = {.raw = address};  return call.fn(a[0], a[1], a[2], a[3], a[4], when);  }
static XLOPER12 *replay_three(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double); } call = {.raw = address};  return call.fn(a[0],a[1],a[2]);  }
static XLOPER12 *replay_four(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double); } call = {.raw = address};  return call.fn(a[0],a[1],a[2],a[3]);  }
static XLOPER12 *replay_schedule(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double); } call = {.raw = address};  return call.fn(a[0],a[1],a[2]);  }
static XLOPER12 *replay_npv(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *); } call = {.raw = address}; range(&x,storage,a+1,count-1); return call.fn(a[0],&x);  }
static XLOPER12 *replay_irr(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(XLOPER12 *); } call = {.raw = address}; range(&x,storage,a,count); return call.fn(&x);  }
static XLOPER12 *replay_mirr(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, double); } call = {.raw = address}; range(&x,storage,a+2,count-2); return call.fn(&x,a[0],a[1]);  }
static XLOPER12 *replay_determinant(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *); } call = {.raw = address}; range(&x,storage,a+1,count-1); return call.fn(a[0],&x);  }
static XLOPER12 *replay_inverse(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *); } call = {.raw = address}; range(&x,storage,a+1,count-1); return call.fn(a[0],&x);  }
static XLOPER12 *replay_fundamental_matrix(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *); } call = {.raw = address}; range(&x,storage,a+1,count-1); return call.fn(a[0],&x);  }
static XLOPER12 *replay_expected_steps(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *); } call = {.raw = address}; range(&x,storage,a+1,count-1); return call.fn(a[0],&x);  }
static XLOPER12 *replay_stationary_distribution(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *); } call = {.raw = address}; range(&x,storage,a+1,count-1); return call.fn(a[0],&x);  }
static XLOPER12 *replay_power(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *, double); } call = {.raw = address}; range(&x,storage,a+2,count-2); return call.fn(a[0],&x,a[1]);  }
static XLOPER12 *replay_is_row_stochastic(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *, double); } call = {.raw = address}; range(&x,storage,a+2,count-2); return call.fn(a[0],&x,a[1]);  }
static XLOPER12 *replay_solve(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *, XLOPER12 *); } call = {.raw = address}; split_ranges(&x,&y,storage,a,count,1,(size_t)(a[0]*a[0])); return call.fn(a[0],&x,&y);  }
static XLOPER12 *replay_add(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, XLOPER12 *, XLOPER12 *); } call = {.raw = address}; split_ranges(&x,&y,storage,a,count,2,(size_t)(a[0]*a[1])); return call.fn(a[0],a[1],&x,&y);  }
static XLOPER12 *replay_absorption_probabilities(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, XLOPER12 *, XLOPER12 *); } call = {.raw = address}; split_ranges(&x,&y,storage,a,count,2,(size_t)(a[0]*a[0])); return call.fn(a[0],a[1],&x,&y);  }
static XLOPER12 *replay_multiply(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, XLOPER12 *, XLOPER12 *); } call = {.raw = address}; split_ranges(&x,&y,storage,a,count,3,(size_t)(a[0]*a[1])); return call.fn(a[0],a[1],a[2],&x,&y);  }
static XLOPER12 *replay_distribution_after(FARPROC address, const double *a, size_t count, double when) { static XLOPER12 x = {0}; static XLOPER12 y = {0}; static XLOPER12 storage[4096]; (void)x; (void)y; (void)storage; (void)count; (void)when;  union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *, XLOPER12 *, double); } call = {.raw = address}; split_ranges(&x,&y,storage,a,count,2,(size_t)(a[0]*a[0])); return call.fn(a[0],&x,&y,a[1]);  }
/* The LP functions have no fixture rows; check_lp in lp_checks.h runs them against the C library. */
static XLOPER12 *replay_lp(FARPROC address, const double *a, size_t count, double when) { (void)address; (void)a; (void)count; (void)when; return NULL; }
static XLOPER12 *replay_lp_exact(FARPROC address, const double *a, size_t count, double when) { (void)address; (void)a; (void)count; (void)when; return NULL; }
static XLOPER12 *replay_bond_three(FARPROC address, const double *a, size_t count, double when) { (void)when; if (count < 7) { return NULL; } union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double, double, double, double); } call = {.raw = address}; return call.fn(a[0], a[1], a[2], a[3], a[4], a[5], a[6]); }
static XLOPER12 *replay_bond_four(FARPROC address, const double *a, size_t count, double when) { (void)when; if (count < 7) { return NULL; } union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double, double, double, double); } call = {.raw = address}; return call.fn(a[0], a[1], a[2], a[3], a[4], a[5], a[6]); }
static XLOPER12 *replay_bond_yield_value(FARPROC address, const double *a, size_t count, double when) { (void)when; if (count < 7) { return NULL; } union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double, double, double, double); } call = {.raw = address}; return call.fn(a[0], a[1], a[2], a[3], a[4], a[5], a[6]); }
static XLOPER12 *replay_day_count(FARPROC address, const double *a, size_t count, double when) { (void)when; if (count < 11) { return NULL; } union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double, double, double, double, double, double, double, double); } call = {.raw = address}; return call.fn(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8], a[9], a[10]); }
static XLOPER12 *replay_date_diff(FARPROC address, const double *a, size_t count, double when) { (void)when; if (count < 6) { return NULL; } union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double, double, double); } call = {.raw = address}; return call.fn(a[0], a[1], a[2], a[3], a[4], a[5]); }
static XLOPER12 *replay_leap_year(FARPROC address, const double *a, size_t count, double when) { (void)when; if (count < 1) { return NULL; } union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double); } call = {.raw = address}; return call.fn(a[0]); }
static const struct { const char *name; XLOPER12 *(*call)(FARPROC, const double *, size_t, double); } replay_udfs[] = {
#define UDF(fn, id, shape, help) {#fn, replay_##shape},
#include "../src/udf_list.h"
#undef UDF
};
static XLOPER12 *invoke(HMODULE dll, const char *name, const double *a, size_t count, double when) {
    char procedure[128]; (void)snprintf(procedure, sizeof procedure, "xll_%s", name); FARPROC address = GetProcAddress(dll, procedure);
    if (address == NULL) { return NULL; }
    for (size_t i = 0; i < sizeof replay_udfs / sizeof replay_udfs[0]; ++i) { if (strcmp(name, replay_udfs[i].name) == 0) { return replay_udfs[i].call(address,a,count,when); } }
    return NULL;
}
static size_t read_bits(char *text, double *out, size_t capacity) {
    if (strcmp(text, "-") == 0) { return 0; }
    size_t count = 0; char *next = NULL;
    for (const char *part = strtok_r(text, ",", &next); part != NULL; part = strtok_r(NULL, ",", &next)) {
        char *tail = NULL; errno = 0; uint64_t bits = strtoull(part, &tail, 16);
        if (count == capacity || strlen(part) != 16 || errno != 0 || *tail != 0) { return SIZE_MAX; }
        (void)memcpy(&out[count++], &bits, sizeof bits);
    }
    return count;
}
static int same_number(const XLOPER12 *actual, double expected) {
    uint64_t got = 0; uint64_t want = 0;
    if (actual == NULL || actual->xltype != xltypeNum) { return 0; }
    (void)memcpy(&got, &actual->val.num, sizeof got); (void)memcpy(&want, &expected, sizeof want); return got == want;
}
static int same_result(const XLOPER12 *actual, const char *name, int status, const double *expected, size_t count) {
    if (actual == NULL) { return 0; }
    if (status != 0) { return actual->xltype == xltypeErr && actual->val.err == (status == 1 || status == 4 ? xlerrNum : xlerrValue); }
    if (actual->xltype == xltypeNum) { return count == 1 && same_number(actual, expected[0]); }
    if (actual->xltype != xltypeMulti) { return 0; }
    size_t cells_count = (size_t)actual->val.array.rows * (size_t)actual->val.array.columns;
    int schedule_result = strcmp(name, "schedule") == 0;
    size_t wanted = schedule_result != 0 ? count / 4 * 5 : count;
    if (cells_count != wanted) { return 0; }
    for (size_t i = 0; i < cells_count; ++i) {
        if (schedule_result != 0 && i % 5 == 0) { continue; }
        double value = expected[schedule_result != 0 ? i / 5 * 4 + i % 5 - 1 : i];
        if (!same_number(&actual->val.array.lparray[i], value)) { return 0; }
    }
    return 1;
}
static unsigned replay_checked[42];
static int replay_line(HMODULE dll, char **f, unsigned *skipped, unsigned *success) {
    double args[4096] = {0}; double expected[4096] = {0};
    size_t count = read_bits(f[5], args, 4096); size_t results_count = read_bits(f[7], expected, 4096);
    if (count == SIZE_MAX || results_count == SIZE_MAX) { return 0; }
    const XLOPER12 *actual = invoke(dll, f[2], args, count, strtod(f[4], NULL));
    if (actual == NULL) { ++*skipped; (void)printf("XLL unregistered: %s\n", f[2]); return 1; }
    int status = (int)strtol(f[6], NULL, 10);
    XLOPER12 selected;
    if (strcmp(f[2], "schedule") == 0 && status == 0 && actual->xltype == xltypeMulti && args[3] > 0) { selected = *actual; selected.val.array.lparray += ((size_t)args[3] - 1) * 5; selected.val.array.rows = 1; actual = &selected; }
    int ok = same_result(actual, f[2], status, expected, results_count);
    if (ok != 0 && status == 0) { ++*success; for (size_t i = 0; i < 42; ++i) { if (_stricmp(names[i], f[2]) == 0) { ++replay_checked[i]; } } }
    return ok;
}
static unsigned replay_coverage(void) {
    unsigned missing = 0;
    for (size_t i = 0; i < 42; ++i) { if (replay_checked[i] != 0) { continue; } char name[128] = {0}; for (size_t j = 0; names[i][j] != 0; ++j) { name[j] = (char)tolower((unsigned char)names[i][j]); } (void)fprintf(stderr, "XLL missing valid C export replay: rm_finite_%s\n", name); ++missing; }
    return missing;
}
static unsigned replay_tail(FILE *file) {
    if (ferror(file) != 0) { return 1; }
    if (feof(file) != 0) { return 0; }
    return (unsigned)(fgetc(file) != EOF || ferror(file) != 0);
}
static unsigned replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)fprintf(stderr, "XLL missing results file: %s\n", path); return 1; }
    char line[262144]; unsigned rows = 0; unsigned skipped = 0; unsigned differences = 0; unsigned successes = 0; unsigned total = 0; unsigned end = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end = (unsigned)strtoul(line + 4, NULL, 10); break; }
        char *f[9] = {0}; char *next = NULL; size_t columns = 0;
        for (char *part = strtok_r(line, "\t\r\n", &next); part != NULL && columns < 9; part = strtok_r(NULL, "\t\r\n", &next)) { f[columns++] = part; }
        if (columns != 9 || strcmp(f[0], "R") != 0) { ++differences; continue; }
        ++total;
        if (strcmp(f[1], "f64") != 0) { continue; }
        ++rows;
        if (replay_line(dll, f, &skipped, &successes) == 0) { if (differences < 10) { (void)fprintf(stderr, "XLL difference: %s case %s\n", f[2], f[3]); } ++differences; }
    }
    if (end != total || rows == 0 || successes == 0) { ++differences; }
    differences += replay_tail(file);
    (void)fclose(file);
    differences += replay_coverage();
    (void)printf("XLL replay: %u f64 rows, %u unregistered, %u differences\n", rows, skipped, differences);
    return differences;
}
static int example_line(HMODULE dll, size_t index, char *out, size_t capacity) {
    static const struct {
        const char *function;
        const char *formula;
        double args[3];
        double when;
    } examples[] = {
        {"simple_interest", "FINITEMATH.SIMPLE_INTEREST(1000,0.05,2)", {1000, 0.05, 2}, 0},
        {"annuity_pv", "FINITEMATH.ANNUITY_PV(0.01,12,100,0)", {0.01, 12, 100}, 0},
        {"straight_line", "FINITEMATH.STRAIGHT_LINE(1200,200,5)", {1200, 200, 5}, 0},
        {"annuity_pv", "FINITEMATH.ANNUITY_PV(-1,12,100,0)", {-1, 12, 100}, 0}
    };
    const XLOPER12 *value = invoke(dll, examples[index].function, examples[index].args, 3, examples[index].when);
    if (value == NULL) { return 0; }
    int length = -1;
    if (index < 3 && value->xltype == xltypeNum) {
        length = snprintf(out, capacity, "%s = %.12g", examples[index].formula, value->val.num);
    } else if (index == 3 && value->xltype == xltypeErr && value->val.err == xlerrNum) {
        length = snprintf(out, capacity, "%s = #NUM!", examples[index].formula);
    }
    return length >= 0 && (size_t)length < capacity;
}

static int doc_line(FILE *file, char *line, size_t capacity) {
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    size_t length = strlen(line);
    while (length > 0 && (line[length - 1] == '\n' || line[length - 1] == '\r')) {
        line[--length] = '\0';
    }
    return 1;
}

static unsigned check_example(FILE *file, HMODULE dll, size_t *line_number) {
    char documented[512] = {0};
    if (!doc_line(file, documented, sizeof documented) || strcmp(documented, "```text") != 0) {
        (void)fprintf(stderr, "XLL docs: expected text fence at line %llu: %s\n", (unsigned long long)(*line_number + 1), documented);
        return 1;
    }
    ++*line_number;
    for (size_t i = 0; i < 4; ++i) {
        char actual[256] = {0};
        if (!example_line(dll, i, actual, sizeof actual)) {
            (void)fprintf(stderr, "XLL docs: example UDF %llu failed\n", (unsigned long long)(i + 1));
            return 1;
        }
        (void)puts(actual);
        ++*line_number;
        if (!doc_line(file, documented, sizeof documented) || strcmp(documented, actual) != 0) {
            (void)fprintf(stderr, "XLL docs: first differing line %llu\n  document: %s\n  harness:  %s\n", (unsigned long long)*line_number, documented, actual);
            return 1;
        }
    }
    ++*line_number;
    if (!doc_line(file, documented, sizeof documented) || strcmp(documented, "```") != 0) {
        (void)fprintf(stderr, "XLL docs: expected closing fence at line %llu: %s\n", (unsigned long long)*line_number, documented);
        return 1;
    }
    return 0;
}

static unsigned check_doc_ids(const unsigned *documented) {
    unsigned missing = 0;
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        if (documented[i] == 1) { continue; }
        (void)fprintf(stderr, "XLL docs: FINITEMATH.%s needs exactly one function table row (found %u)\n", names[i], documented[i]);
        ++missing;
    }
    return missing;
}

static unsigned check_docs(HMODULE dll) {
    static const char *const required[] = {
        "64-bit Excel for Windows only", "not signed", "not published",
        "never code-signed", "Properties", "Unblock", "SmartScreen",
        "owner steps", "No Microsoft SDK file", "size checks", "MIT OR Apache-2.0"
    };
    unsigned present[sizeof required / sizeof required[0]] = {0};
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) {
        (void)fprintf(stderr, "XLL docs: cannot read docs/excel-xll.md\n");
        return 1;
    }
    unsigned documented[52] = {0};
    unsigned errors = 0;
    unsigned markers = 0;
    size_t line_number = 0;
    char line[512];
    while (doc_line(file, line, sizeof line)) {
        ++line_number;
        for (size_t i = 0; i < sizeof required / sizeof required[0]; ++i) {
            present[i] |= (unsigned)(strstr(line, required[i]) != NULL);
        }
        if (strstr(line, "TODO") != NULL) {
            (void)fprintf(stderr, "XLL docs: unfinished text at line %llu: %s\n", (unsigned long long)line_number, line);
            ++errors;
        }
        for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
            char row[96];
            (void)snprintf(row, sizeof row, "| `FINITEMATH.%s` |", names[i]);
            if (strncmp(line, row, strlen(row)) == 0) { ++documented[i]; }
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++markers;
            errors += check_example(file, dll, &line_number);
        }
    }
    if (ferror(file) != 0) { ++errors; }
    (void)fclose(file);
    for (size_t i = 0; i < sizeof required / sizeof required[0]; ++i) {
        if (present[i] != 0) { continue; }
        (void)fprintf(stderr, "XLL docs: missing required guidance: %s\n", required[i]);
        ++errors;
    }
    if (markers != 1) {
        (void)fprintf(stderr, "XLL docs: expected one example marker, found %u\n", markers);
        ++errors;
    }
    return errors + check_doc_ids(documented);
}
static void check_array_edges(HMODULE dll) {
    double args[] = {0.1, -100, 60, 60}; double expected = 0;
    check(rm_finite_npv(args[0], args + 1, 3, &expected, NULL) == 0); scalar(invoke(dll, "npv", args, 4, 0), expected);
    const double annuity[] = {0.1, 12, 100}; numeric_error(invoke(dll, "annuity_pv", annuity, 3, 2));
    XLOPER12 input = {0}; XLOPER12 storage[3] = {0}; range(&input, storage, args + 1, 3); input.val.array.rows = 3; input.val.array.columns = 1;
    union { FARPROC raw; XLOPER12 *(WINAPI *npv)(double, XLOPER12 *); } call = {.raw = GetProcAddress(dll, "xll_npv")};
    if (call.raw == NULL) { check(0); return; } scalar(call.npv(args[0], &input), expected); input.xltype = xltypeStr;
    const XLOPER12 *value = call.npv(args[0], &input); check(value != NULL && value->xltype == xltypeErr && value->val.err == xlerrValue);
}
static void check_totals(HMODULE dll) {
    double expected = 0;
    for (size_t i = 2; i < 4; ++i) {
        union { FARPROC raw; Three three; } call = {.raw = GetProcAddress(dll, i == 2 ? "xll_total_interest" : "xll_total_paid")};
        if (call.raw == NULL) { check(0); return; }
        int32_t status = i == 2 ? rm_finite_total_interest(0.01, 3, 1000, &expected, NULL) : rm_finite_total_paid(0.01, 3, 1000, &expected, NULL);
        check(status == RM_FINITE_OK); scalar(call.three(0.01, 3, 1000), expected);
        numeric_error(call.three(-1, 3, 1000)); numeric_error(call.three(0.01, NAN, 1000));
    }
}
#include "uncertain_checks.h"
#include "bonds_checks.h"
#include "lp_checks.h"
int main(int argc, char **argv) {
    WCHAR path[1024] = {0};
    if (argc < 2 || MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { (void)fprintf(stderr, "XLL load failed: %lu\n", GetLastError()); return 1; }
    union { FARPROC raw; int (WINAPI *open)(void); Three three; Four four; } call;
    call.raw = GetProcAddress(dll, "xlAutoOpen");
    if (call.raw == NULL) { return 1; }
    reject_registration = 1; check(call.open() == 0);
    reject_registration = 0; check(call.open() == 1);
    for (size_t i = 0; i < 52; ++i) { check(seen[i] == 1); }
    check(u_registered(released));
    failures += check_docs(dll);
    if (argc == 3 && strcmp(argv[2], "--docs-only") == 0) {
        check(FreeLibrary(dll) != 0);
        return failures != 0;
    }
    call.raw = GetProcAddress(dll, "xll_schedule");
    if (call.raw == NULL) { return 1; }
    check_schedule(call.three);
    call.raw = GetProcAddress(dll, "xll_balance_after");
    if (call.raw == NULL) { return 1; }
    double expected = 0;
    check(rm_finite_balance_after(0.01, 3, 1000, 2, &expected, NULL) == RM_FINITE_OK);
    scalar(call.four(0.01, 3, 1000, 2), expected);
    numeric_error(call.four(-1, 3, 1000, 2)); numeric_error(call.four(0.01, 3, 1000, 4));
    check_totals(dll);
    union { FARPROC raw; XLOPER12 *(WINAPI *info)(XLOPER12 *); } manager;
    manager.raw = GetProcAddress(dll, "xlAddInManagerInfo12");
    XLOPER12 action = {.val.w = 1, .xltype = xltypeInt};
    if (manager.raw == NULL) { return 1; }
    unsigned before = released;
    check(equals(manager.info(&action), "ricemath finitemath"));
    check(released == before + 1);
    action.val.w = 2;
    const XLOPER12 *info = manager.info(&action);
    check(info->xltype == xltypeErr && info->val.err == xlerrValue);
    check_uncertain(dll, argc, argv); check_lp(dll);
    check_array_edges(dll); failures += argc < 3 ? 1 : replay(dll, argv[2]);
    failures += argc < 4 ? 1 : replay_bonds(dll, argv[3]);
    call.raw = GetProcAddress(dll, "xlAutoClose");
    check(call.raw != NULL && call.open() == 1);
    check(FreeLibrary(dll) != 0);
    (void)printf("XLL: %u registrations, %u UDFs, %u _U UDFs, %u failures\n", (unsigned)(52 + U_COUNT), 52u, (unsigned)U_COUNT, failures);
    return failures != 0;
}
