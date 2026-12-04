/* Included by harness.c so the unchanged gate links the replay. */
#include <inttypes.h>
#include <stdlib.h>
static void range(XLOPER12 *out, XLOPER12 *storage, const double *a, size_t count) {
    for (size_t i = 0; i < count; ++i) { storage[i].xltype = xltypeNum; storage[i].val.num = a[i]; }
    out->xltype = xltypeMulti; out->val.array.lparray = storage;
    out->val.array.rows = 1; out->val.array.columns = (int32_t)count;
}
static void split_ranges(XLOPER12 *x, XLOPER12 *y, XLOPER12 *storage, const double *a, size_t count, size_t offset, size_t first) {
    range(x, storage, a + offset, first); range(y, storage + first, a + offset + first, count - offset - first);
}
static XLOPER12 *invoke(HMODULE dll, const char *name, const double *a, size_t count, double when) {
    XLOPER12 x = {0}, y = {0}, storage[16384] = {0};
    (void)x; (void)y; (void)storage; (void)count; (void)when;
    char procedure[128]; (void)snprintf(procedure, sizeof procedure, "xll_%s", name);
    FARPROC address = GetProcAddress(dll, procedure);
    if (address == NULL) { return NULL; }
#define REPLAY_ddd { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double); } call = {.raw = address};  return call.fn(a[0], a[1], a[2]); }
#define REPLAY_dddd { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double); } call = {.raw = address};  return call.fn(a[0], a[1], a[2], a[3]); }
#define REPLAY_dd { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double); } call = {.raw = address};  return call.fn(a[0], a[1]); }
#define REPLAY_du { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double); } call = {.raw = address};  return call.fn(a[0], a[1]); }
#define REPLAY_ddu { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double); } call = {.raw = address};  return call.fn(a[0], a[1], a[2]); }
#define REPLAY_dduu { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double); } call = {.raw = address};  return call.fn(a[0], a[1], a[2], a[3]); }
#define REPLAY_ddud { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double); } call = {.raw = address};  return call.fn(a[0], a[1], a[2], a[3]); }
#define REPLAY_dddw { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double); } call = {.raw = address};  return call.fn(a[0], a[1], a[2], when); }
#define REPLAY_ddw { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double); } call = {.raw = address};  return call.fn(a[0], a[1], when); }
#define REPLAY_ddddw { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double, double); } call = {.raw = address};  return call.fn(a[0], a[1], a[2], a[3], when); }
#define REPLAY_dudddw { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double, double, double); } call = {.raw = address};  return call.fn(a[0], a[1], a[2], a[3], a[4], when); }
#define REPLAY_three { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double); } call = {.raw = address};  return call.fn(a[0],a[1],a[2]); }
#define REPLAY_four { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double); } call = {.raw = address};  return call.fn(a[0],a[1],a[2],a[3]); }
#define REPLAY_schedule { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double); } call = {.raw = address};  return call.fn(a[0],a[1],a[2]); }
#define REPLAY_npv { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *); } call = {.raw = address}; range(&x,storage,a+1,count-1); return call.fn(a[0],&x); }
#define REPLAY_irr { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(XLOPER12 *); } call = {.raw = address}; range(&x,storage,a,count); return call.fn(&x); }
#define REPLAY_mirr { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, double); } call = {.raw = address}; range(&x,storage,a+2,count-2); return call.fn(&x,a[0],a[1]); }
#define REPLAY_determinant { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *); } call = {.raw = address}; range(&x,storage,a+1,count-1); return call.fn(a[0],&x); }
#define REPLAY_inverse { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *); } call = {.raw = address}; range(&x,storage,a+1,count-1); return call.fn(a[0],&x); }
#define REPLAY_fundamental_matrix { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *); } call = {.raw = address}; range(&x,storage,a+1,count-1); return call.fn(a[0],&x); }
#define REPLAY_expected_steps { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *); } call = {.raw = address}; range(&x,storage,a+1,count-1); return call.fn(a[0],&x); }
#define REPLAY_stationary_distribution { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *); } call = {.raw = address}; range(&x,storage,a+1,count-1); return call.fn(a[0],&x); }
#define REPLAY_power { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *, double); } call = {.raw = address}; range(&x,storage,a+2,count-2); return call.fn(a[0],&x,a[1]); }
#define REPLAY_is_row_stochastic { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *, double); } call = {.raw = address}; range(&x,storage,a+2,count-2); return call.fn(a[0],&x,a[1]); }
#define REPLAY_solve { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *, XLOPER12 *); } call = {.raw = address}; split_ranges(&x,&y,storage,a,count,1,(size_t)(a[0]*a[0])); return call.fn(a[0],&x,&y); }
#define REPLAY_add { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, XLOPER12 *, XLOPER12 *); } call = {.raw = address}; split_ranges(&x,&y,storage,a,count,2,(size_t)(a[0]*a[1])); return call.fn(a[0],a[1],&x,&y); }
#define REPLAY_absorption_probabilities { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, XLOPER12 *, XLOPER12 *); } call = {.raw = address}; split_ranges(&x,&y,storage,a,count,2,(size_t)(a[0]*a[0])); return call.fn(a[0],a[1],&x,&y); }
#define REPLAY_multiply { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, XLOPER12 *, XLOPER12 *); } call = {.raw = address}; split_ranges(&x,&y,storage,a,count,3,(size_t)(a[0]*a[1])); return call.fn(a[0],a[1],a[2],&x,&y); }
#define REPLAY_distribution_after { union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *, XLOPER12 *, double); } call = {.raw = address}; split_ranges(&x,&y,storage,a,count,2,(size_t)(a[0]*a[0])); return call.fn(a[0],&x,&y,a[1]); }
#define UDF(fn, id, shape, help) if (strcmp(name, #fn) == 0) REPLAY_##shape
#include "../src/udf_list.h"
#undef UDF
    return NULL;
}
static size_t read_bits(char *text, double *out, size_t capacity) {
    if (strcmp(text, "-") == 0) { return 0; }
    size_t count = 0; char *next = NULL;
    for (char *part = strtok_r(text, ",", &next); part != NULL; part = strtok_r(NULL, ",", &next)) {
        uint64_t bits = 0; char tail = 0;
        if (count == capacity || strlen(part) != 16 || sscanf(part, "%16" SCNx64 "%c", &bits, &tail) != 1) { return SIZE_MAX; }
        (void)memcpy(&out[count++], &bits, sizeof bits);
    }
    return count;
}
static int same_number(const XLOPER12 *actual, double expected) {
    uint64_t got = 0, want = 0;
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
        double value = schedule_result != 0 ? (i % 5 == 0 ? (double)(i / 5 + 1) : expected[i / 5 * 4 + i % 5 - 1]) : expected[i];
        if (!same_number(&actual->val.array.lparray[i], value)) { return 0; }
    }
    return 1;
}
static int replay_line(HMODULE dll, char **f, unsigned *skipped, unsigned *success) {
    double args[16384] = {0}, expected[16384] = {0};
    size_t count = read_bits(f[5], args, 16384), results_count = read_bits(f[7], expected, 16384);
    if (count == SIZE_MAX || results_count == SIZE_MAX) { return 0; }
    XLOPER12 *actual = invoke(dll, f[2], args, count, strtod(f[4], NULL));
    if (actual == NULL) { ++*skipped; (void)printf("XLL unregistered: %s\n", f[2]); return 1; }
    int status = atoi(f[6]);
    int ok = same_result(actual, f[2], status, expected, results_count);
    if (ok != 0 && status == 0) { ++*success; }
    return ok;
}
static unsigned replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)fprintf(stderr, "XLL missing results file: %s\n", path); return 1; }
    char line[1048576]; unsigned rows = 0, skipped = 0, differences = 0, successes = 0, total = 0, end = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end = (unsigned)strtoul(line + 4, NULL, 10); break; }
        char *f[9] = {0}, *next = NULL; size_t columns = 0;
        for (char *part = strtok_r(line, "\t\r\n", &next); part != NULL && columns < 9; part = strtok_r(NULL, "\t\r\n", &next)) { f[columns++] = part; }
        if (columns != 9 || strcmp(f[0], "R") != 0) { ++differences; continue; }
        ++total;
        if (strcmp(f[1], "f64") != 0) { continue; }
        ++rows;
        if (replay_line(dll, f, &skipped, &successes) == 0) { if (differences < 10) { (void)fprintf(stderr, "XLL difference: %s case %s\n", f[2], f[3]); } ++differences; }
    }
    if (end != total || rows == 0 || successes == 0) { ++differences; }
    (void)fclose(file);
    (void)printf("XLL replay: %u f64 rows, %u unregistered, %u differences\n", rows, skipped, differences);
    return differences + skipped;
}
