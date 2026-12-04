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
static const char *const names[] = {"SCHEDULE", "BALANCE_AFTER", "TOTAL_INTEREST", "TOTAL_PAID", "ANNUITY_PV", "ANNUITY_FV", "GROWING_ANNUITY_PV", "PERPETUITY", "GROWING_PERPETUITY", "SINKING_FUND_PAYMENT", "NPV", "IRR", "MIRR", "STRAIGHT_LINE", "DECLINING_BALANCE", "DOUBLE_DECLINING_BALANCE", "SUM_OF_YEARS_DIGITS", "SIMPLE_INTEREST", "COMPOUND_AMOUNT", "CONTINUOUS_AMOUNT", "EFFECTIVE_RATE", "NOMINAL_RATE", "TIME_TO_MULTIPLE", "DETERMINANT", "SOLVE", "INVERSE", "FUNDAMENTAL_MATRIX", "EXPECTED_STEPS", "ABSORPTION_PROBABILITIES", "IS_ROW_STOCHASTIC", "DISTRIBUTION_AFTER", "STATIONARY_DISTRIBUTION", "ADD", "MULTIPLY", "POWER", "NPER", "RATE", "FV", "PV", "PMT", "IPMT", "PPMT"};
static const char *const types[] = {"QBBB$", "QBBBB$", "QBBB$", "QBBB$", "QBBBB$", "QBBBB$", "QBBBB$", "QBBB$", "QBBB$", "QBBBB$", "QBQ$", "QQ$", "QQBB$", "QBBB$", "QBBBB$", "QBBBB$", "QBBBB$", "QBBB$", "QBBBB$", "QBBB$", "QBB$", "QBB$", "QBB$", "QBQ$", "QBQQ$", "QBQ$", "QBQ$", "QBQ$", "QBBQQ$", "QBQB$", "QBQQB$", "QBQ$", "QBBQQ$", "QBBBQQ$", "QBQB$", "QBBBBB$", "QBBBBB$", "QBBBBB$", "QBBBBB$", "QBBBBB$", "QBBBBBB$", "QBBBBBB$"};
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
#include "replay.c" // NOLINT(bugprone-suspicious-include): the fixed gate compiles only harness.c.
/* The fixed gate compiles only harness.c, so include the document tests. */
#define XLL_DOC_TESTS "docs.c"
#include XLL_DOC_TESTS
static void check_array_edges(HMODULE dll) {
    double args[] = {0.1, -100, 60, 60}; double expected = 0;
    check(rm_finite_npv(args[0], args + 1, 3, &expected, NULL) == 0); scalar(invoke(dll, "npv", args, 4, 0), expected);
    const double annuity[] = {0.1, 12, 100}; numeric_error(invoke(dll, "annuity_pv", annuity, 3, 2));
    XLOPER12 input = {0}; XLOPER12 storage[3] = {0}; range(&input, storage, args + 1, 3); input.val.array.rows = 3; input.val.array.columns = 1;
    union { FARPROC raw; XLOPER12 *(WINAPI *npv)(double, XLOPER12 *); } call = {.raw = GetProcAddress(dll, "xll_npv")};
    if (call.raw == NULL) { check(0); return; } scalar(call.npv(args[0], &input), expected); input.xltype = xltypeStr;
    const XLOPER12 *value = call.npv(args[0], &input); check(value != NULL && value->xltype == xltypeErr && value->val.err == xlerrValue);
}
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
    for (size_t i = 0; i < 42; ++i) { check(seen[i] == 1); }
    check(released == 44);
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
    for (size_t i = 2; i < 4; ++i) {
        call.raw = GetProcAddress(dll, i == 2 ? "xll_total_interest" : "xll_total_paid");
        if (call.raw == NULL) { return 1; }
        int32_t status = i == 2 ? rm_finite_total_interest(0.01, 3, 1000, &expected, NULL) : rm_finite_total_paid(0.01, 3, 1000, &expected, NULL);
        check(status == RM_FINITE_OK); scalar(call.three(0.01, 3, 1000), expected);
        numeric_error(call.three(-1, 3, 1000)); numeric_error(call.three(0.01, NAN, 1000));
    }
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
    check_array_edges(dll); failures += argc < 3 ? 1 : replay(dll, argv[2]);
    call.raw = GetProcAddress(dll, "xlAutoClose");
    check(call.raw != NULL && call.open() == 1);
    check(FreeLibrary(dll) != 0);
    (void)printf("XLL: 42 registrations, 42 UDFs, %u failures\n", failures);
    return failures != 0;
}
