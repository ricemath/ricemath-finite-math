/*
 * Fixture replay against the loaded XLL, as a self-contained translation unit.
 * It gives one external function, replay(). harness.c holds its own copy and
 * does not include this file.
 */
#include "xll_abi.h"

#include <errno.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>

unsigned replay(HMODULE dll, const char *path);

enum { CAPACITY = 4096, LINE_CAPACITY = 262144, COLUMNS = 9, NAME_CAPACITY = 128 };

/* Range arguments of the current call. */
static XLOPER12 range_x;
static XLOPER12 range_y;
static XLOPER12 range_cells[CAPACITY];

static void range(XLOPER12 *out, XLOPER12 *storage, const double *a, size_t count) {
    for (size_t i = 0; i < count; ++i) {
        storage[i].xltype = xltypeNum;
        storage[i].val.num = a[i];
    }
    out->xltype = xltypeMulti;
    out->val.array.lparray = storage;
    out->val.array.rows = 1;
    out->val.array.columns = (int32_t)count;
}

/* range_x takes `first` values from a[offset]; range_y takes the rest. */
static void split_ranges(const double *a, size_t count, size_t offset, size_t first) {
    range(&range_x, range_cells, a + offset, first);
    range(&range_y, range_cells + first, a + offset + first, count - offset - first);
}

typedef XLOPER12 *Replay(FARPROC address, const double *a, size_t count, double when);

static XLOPER12 *replay_dd(FARPROC address, const double *a, size_t count, double when) {
    (void)count;
    (void)when;
    union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double); } call = {.raw = address};
    return call.fn(a[0], a[1]);
}

static XLOPER12 *replay_ddd(FARPROC address, const double *a, size_t count, double when) {
    (void)count;
    (void)when;
    union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double); } call = {.raw = address};
    return call.fn(a[0], a[1], a[2]);
}

static XLOPER12 *replay_dddd(FARPROC address, const double *a, size_t count, double when) {
    (void)count;
    (void)when;
    union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double); } call = {.raw = address};
    return call.fn(a[0], a[1], a[2], a[3]);
}

static XLOPER12 *replay_ddw(FARPROC address, const double *a, size_t count, double when) {
    (void)count;
    union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double); } call = {.raw = address};
    return call.fn(a[0], a[1], when);
}

static XLOPER12 *replay_dddw(FARPROC address, const double *a, size_t count, double when) {
    (void)count;
    union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double); } call = {.raw = address};
    return call.fn(a[0], a[1], a[2], when);
}

static XLOPER12 *replay_ddddw(FARPROC address, const double *a, size_t count, double when) {
    (void)count;
    union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double, double); } call = {.raw = address};
    return call.fn(a[0], a[1], a[2], a[3], when);
}

static XLOPER12 *replay_dudddw(FARPROC address, const double *a, size_t count, double when) {
    (void)count;
    union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, double, double, double); } call = {.raw = address};
    return call.fn(a[0], a[1], a[2], a[3], a[4], when);
}

static XLOPER12 *replay_npv(FARPROC address, const double *a, size_t count, double when) {
    (void)when;
    union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *); } call = {.raw = address};
    range(&range_x, range_cells, a + 1, count - 1);
    return call.fn(a[0], &range_x);
}

static XLOPER12 *replay_irr(FARPROC address, const double *a, size_t count, double when) {
    (void)when;
    union { FARPROC raw; XLOPER12 *(WINAPI *fn)(XLOPER12 *); } call = {.raw = address};
    range(&range_x, range_cells, a, count);
    return call.fn(&range_x);
}

static XLOPER12 *replay_mirr(FARPROC address, const double *a, size_t count, double when) {
    (void)when;
    union { FARPROC raw; XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, double); } call = {.raw = address};
    range(&range_x, range_cells, a + 2, count - 2);
    return call.fn(&range_x, a[0], a[1]);
}

static XLOPER12 *replay_power(FARPROC address, const double *a, size_t count, double when) {
    (void)when;
    union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *, double); } call = {.raw = address};
    range(&range_x, range_cells, a + 2, count - 2);
    return call.fn(a[0], &range_x, a[1]);
}

static XLOPER12 *replay_solve(FARPROC address, const double *a, size_t count, double when) {
    (void)when;
    union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *, XLOPER12 *); } call = {.raw = address};
    split_ranges(a, count, 1, (size_t)(a[0] * a[0]));
    return call.fn(a[0], &range_x, &range_y);
}

static XLOPER12 *replay_add(FARPROC address, const double *a, size_t count, double when) {
    (void)when;
    union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, XLOPER12 *, XLOPER12 *); } call = {.raw = address};
    split_ranges(a, count, 2, (size_t)(a[0] * a[1]));
    return call.fn(a[0], a[1], &range_x, &range_y);
}

static XLOPER12 *replay_absorption_probabilities(FARPROC address, const double *a, size_t count, double when) {
    (void)when;
    union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, XLOPER12 *, XLOPER12 *); } call = {.raw = address};
    split_ranges(a, count, 2, (size_t)(a[0] * a[0]));
    return call.fn(a[0], a[1], &range_x, &range_y);
}

static XLOPER12 *replay_multiply(FARPROC address, const double *a, size_t count, double when) {
    (void)when;
    union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, double, double, XLOPER12 *, XLOPER12 *); } call = {.raw = address};
    split_ranges(a, count, 3, (size_t)(a[0] * a[1]));
    return call.fn(a[0], a[1], a[2], &range_x, &range_y);
}

static XLOPER12 *replay_distribution_after(FARPROC address, const double *a, size_t count, double when) {
    (void)when;
    union { FARPROC raw; XLOPER12 *(WINAPI *fn)(double, XLOPER12 *, XLOPER12 *, double); } call = {.raw = address};
    split_ranges(a, count, 2, (size_t)(a[0] * a[0]));
    return call.fn(a[0], &range_x, &range_y, a[1]);
}

/* Argument shapes of udf_list.h that share one C signature and layout. */
#define replay_du replay_dd
#define replay_ddu replay_ddd
#define replay_three replay_ddd
#define replay_schedule replay_ddd
#define replay_dduu replay_dddd
#define replay_ddud replay_dddd
#define replay_four replay_dddd
#define replay_determinant replay_npv
#define replay_inverse replay_npv
#define replay_fundamental_matrix replay_npv
#define replay_expected_steps replay_npv
#define replay_stationary_distribution replay_npv
#define replay_is_row_stochastic replay_power

static const struct { const char *name; Replay *call; } replay_udfs[] = {
#define UDF(fn, id, shape, help) {#fn, replay_##shape},
#include "udf_list.h"
#undef UDF
};

enum { UDF_COUNT = sizeof replay_udfs / sizeof replay_udfs[0] };

/* Successful replays of each function, in the order of replay_udfs. */
static unsigned replay_checked[UDF_COUNT];

/* Index of `name` in replay_udfs, or UDF_COUNT. */
static size_t find_udf(const char *name) {
    size_t i = 0;
    while (i < UDF_COUNT && strcmp(name, replay_udfs[i].name) != 0) {
        ++i;
    }
    return i;
}

static XLOPER12 *invoke(HMODULE dll, const char *name, const double *a, size_t count, double when) {
    char procedure[NAME_CAPACITY];
    (void)snprintf(procedure, sizeof procedure, "xll_%s", name);
    FARPROC address = GetProcAddress(dll, procedure);
    size_t udf = find_udf(name);
    if (address == NULL || udf == UDF_COUNT) {
        return NULL;
    }
    return replay_udfs[udf].call(address, a, count, when);
}

/* Comma-separated f64 bit patterns; "-" is empty and SIZE_MAX is bad input. */
static size_t read_bits(char *text, double *out, size_t capacity) {
    if (strcmp(text, "-") == 0) {
        return 0;
    }
    size_t count = 0;
    char *next = NULL;
    for (const char *part = strtok_r(text, ",", &next); part != NULL; part = strtok_r(NULL, ",", &next)) {
        char *tail = NULL;
        errno = 0;
        uint64_t bits = strtoull(part, &tail, 16);
        if (count == capacity || strlen(part) != 16 || errno != 0 || *tail != 0) {
            return SIZE_MAX;
        }
        (void)memcpy(&out[count++], &bits, sizeof bits);
    }
    return count;
}

static int same_number(const XLOPER12 *actual, double expected) {
    uint64_t got = 0;
    uint64_t want = 0;
    if (actual == NULL || actual->xltype != xltypeNum) {
        return 0;
    }
    (void)memcpy(&got, &actual->val.num, sizeof got);
    (void)memcpy(&want, &expected, sizeof want);
    return got == want;
}

/* A schedule row has five cells; the first (period) is not in `expected`. */
static int same_cells(const XLOPER12 *actual, int schedule_result, const double *expected, size_t count) {
    size_t cells_count = (size_t)actual->val.array.rows * (size_t)actual->val.array.columns;
    size_t wanted = schedule_result != 0 ? count / 4 * 5 : count;
    if (cells_count != wanted) {
        return 0;
    }
    for (size_t i = 0; i < cells_count; ++i) {
        if (schedule_result != 0 && i % 5 == 0) {
            continue;
        }
        double value = expected[schedule_result != 0 ? i / 5 * 4 + i % 5 - 1 : i];
        if (!same_number(&actual->val.array.lparray[i], value)) {
            return 0;
        }
    }
    return 1;
}

static int same_result(const XLOPER12 *actual, const char *name, int status, const double *expected, size_t count) {
    if (actual == NULL) {
        return 0;
    }
    if (status != 0) {
        int32_t error = status == 1 || status == 4 ? xlerrNum : xlerrValue;
        return actual->xltype == xltypeErr && actual->val.err == error;
    }
    if (actual->xltype == xltypeNum) {
        return count == 1 && same_number(actual, expected[0]);
    }
    if (actual->xltype != xltypeMulti) {
        return 0;
    }
    return same_cells(actual, strcmp(name, "schedule") == 0, expected, count);
}

static int replay_line(HMODULE dll, char *const *f, unsigned *skipped, unsigned *success) {
    double args[CAPACITY] = {0};
    double expected[CAPACITY] = {0};
    size_t count = read_bits(f[5], args, CAPACITY);
    size_t results_count = read_bits(f[7], expected, CAPACITY);
    if (count == SIZE_MAX || results_count == SIZE_MAX) {
        return 0;
    }
    const XLOPER12 *actual = invoke(dll, f[2], args, count, strtod(f[4], NULL));
    if (actual == NULL) {
        ++*skipped;
        (void)printf("XLL unregistered: %s\n", f[2]);
        return 1;
    }
    int status = (int)strtol(f[6], NULL, 10);
    XLOPER12 selected;
    if (strcmp(f[2], "schedule") == 0 && status == 0 && actual->xltype == xltypeMulti && args[3] > 0) {
        selected = *actual;
        selected.val.array.lparray += ((size_t)args[3] - 1) * 5;
        selected.val.array.rows = 1;
        actual = &selected;
    }
    int ok = same_result(actual, f[2], status, expected, results_count);
    size_t udf = find_udf(f[2]);
    if (ok != 0 && status == 0 && udf < UDF_COUNT) {
        ++*success;
        ++replay_checked[udf];
    }
    return ok;
}

static unsigned replay_coverage(void) {
    unsigned missing = 0;
    for (size_t i = 0; i < UDF_COUNT; ++i) {
        if (replay_checked[i] == 0) {
            (void)fprintf(stderr, "XLL missing valid C export replay: rm_finite_%s\n", replay_udfs[i].name);
            ++missing;
        }
    }
    return missing;
}

struct Totals {
    unsigned rows;
    unsigned skipped;
    unsigned differences;
    unsigned successes;
    unsigned total;
};

/* One tab-separated result line; only "R" lines of type f64 are replayed. */
static void replay_record(HMODULE dll, char *line, struct Totals *totals) {
    char *f[COLUMNS] = {0};
    char *next = NULL;
    size_t columns = 0;
    for (char *part = strtok_r(line, "\t\r\n", &next); part != NULL && columns < COLUMNS;
         part = strtok_r(NULL, "\t\r\n", &next)) {
        f[columns++] = part;
    }
    if (columns != COLUMNS || strcmp(f[0], "R") != 0) {
        ++totals->differences;
        return;
    }
    ++totals->total;
    if (strcmp(f[1], "f64") != 0) {
        return;
    }
    ++totals->rows;
    if (replay_line(dll, f, &totals->skipped, &totals->successes) == 0) {
        if (totals->differences < 10) {
            (void)fprintf(stderr, "XLL difference: %s case %s\n", f[2], f[3]);
        }
        ++totals->differences;
    }
}

/* 1 when data follows the END line or the file cannot be read. */
static unsigned replay_tail(FILE *file) {
    if (ferror(file) != 0) {
        return 1;
    }
    if (feof(file) != 0) {
        return 0;
    }
    return (unsigned)(fgetc(file) != EOF || ferror(file) != 0);
}

unsigned replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) {
        (void)fprintf(stderr, "XLL missing results file: %s\n", path);
        return 1;
    }
    static char line[LINE_CAPACITY];
    struct Totals totals = {0};
    unsigned end = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) {
            end = (unsigned)strtoul(line + 4, NULL, 10);
            break;
        }
        replay_record(dll, line, &totals);
    }
    if (end != totals.total || totals.rows == 0 || totals.successes == 0) {
        ++totals.differences;
    }
    totals.differences += replay_tail(file);
    (void)fclose(file);
    totals.differences += replay_coverage();
    (void)printf("XLL replay: %u f64 rows, %u unregistered, %u differences\n", totals.rows, totals.skipped,
                 totals.differences);
    return totals.differences;
}
