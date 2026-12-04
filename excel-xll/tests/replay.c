/* Included by harness.c so the unchanged gate links the replay. */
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
    if (fgets(line, sizeof line, file) != NULL) { ++differences; } (void)fclose(file);
    differences += replay_coverage();
    (void)printf("XLL replay: %u f64 rows, %u unregistered, %u differences\n", rows, skipped, differences);
    return differences;
}
