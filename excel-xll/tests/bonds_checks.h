#include <float.h>
/* Included by harness.c; the gate compiles that translation unit. Replays the bond and day count
 * rows of tests/fixtures (read in place) through the XLL functions, with the tolerance of tests/bonds.rs. */
typedef XLOPER12 *(WINAPI *Bond7)(double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *Zero4)(double, double, double, double);
typedef XLOPER12 *(WINAPI *Dates6)(double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *Leap1)(double);
typedef XLOPER12 *(WINAPI *Count11)(double, double, double, double, double, double, double, double, double, double, double);
static size_t bond_fields(char *line, double *out, size_t capacity) {
    size_t count = 0; char *next = NULL;
    for (const char *part = strtok_r(line, "\t\r\n", &next); part != NULL && count < capacity + 1; part = strtok_r(NULL, "\t\r\n", &next)) {
        if (count > 0) { out[count - 1] = strtod(part, NULL); }
        ++count;
    }
    return count == 0 ? 0 : count - 1;
}
static int near_value(const XLOPER12 *actual, double expected, double relative) {
    return actual != NULL && actual->xltype == xltypeNum && fabs(actual->val.num - expected) <= relative * fmax(fabs(expected), 1e-300);
}
static int bond_row_matches(const XLOPER12 *actual, const double *expected, int32_t count) {
    if (actual == NULL || actual->xltype != xltypeMulti || actual->val.array.columns != count) { return 0; }
    for (int32_t i = 0; i < count; ++i) { if (!near_value(&actual->val.array.lparray[i], expected[i], 4096 * DBL_EPSILON)) { return 0; } }
    return 1;
}
typedef union { FARPROC raw; Bond7 bond; Zero4 zero; Dates6 dates; Leap1 leap; Count11 count; } BondFn;
typedef struct { BondFn price, duration, yield, zp, zy, factor, between, leap; } BondFns;
static int bond_fns_load(HMODULE dll, BondFns *f) {
    f->price.raw = GetProcAddress(dll, "xll_bond_price"); f->duration.raw = GetProcAddress(dll, "xll_bond_duration");
    f->yield.raw = GetProcAddress(dll, "xll_bond_yield"); f->zp.raw = GetProcAddress(dll, "xll_zero_coupon_price");
    f->zy.raw = GetProcAddress(dll, "xll_zero_coupon_yield"); f->factor.raw = GetProcAddress(dll, "xll_day_count_factor");
    f->between.raw = GetProcAddress(dll, "xll_days_between"); f->leap.raw = GetProcAddress(dll, "xll_is_leap_year");
    const FARPROC all[] = {f->price.raw, f->duration.raw, f->yield.raw, f->zp.raw, f->zy.raw, f->factor.raw, f->between.raw, f->leap.raw};
    for (size_t i = 0; i < sizeof all / sizeof all[0]; ++i) { if (all[i] == NULL) { return 0; } }
    return 1;
}
static int num_close(const XLOPER12 *got, double expected) {
    return got != NULL && got->xltype == xltypeNum && fabs(got->val.num - expected) <= 1e-9 * (1 + fabs(expected));
}
static unsigned bond_row_differences(const BondFns *f, const char *line, const double *v) {
    unsigned differences = 0;
    if (strncmp(line, "price\t", 6) == 0) {
        differences += (unsigned)!bond_row_matches(f->price.bond(v[0], v[1], v[2], v[3], v[4], v[5], v[6]), v + 7, 3);
        differences += (unsigned)!bond_row_matches(f->duration.bond(v[0], v[1], v[2], v[3], v[4], v[5], v[6]), v + 10, 4);
    } else if (strncmp(line, "yield\t", 6) == 0) {
        differences += (unsigned)!num_close(f->yield.bond(v[6], v[0], v[1], v[2], v[3], v[4], v[5]), v[7]);
    } else {
        differences += (unsigned)!near_value(f->zp.zero(v[0], v[3], v[1], v[2]), v[4], 4096 * DBL_EPSILON);
        differences += (unsigned)!num_close(f->zy.zero(v[4], v[0], v[1], v[2]), v[5]);
    }
    return differences;
}
static unsigned replay_bond_file(const BondFns *f, const char *path, unsigned *rows) {
    char line[8192]; double v[32];
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)fprintf(stderr, "XLL bonds: cannot read %s\n", path); return 1; }
    unsigned differences = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "price\t", 6) != 0 && strncmp(line, "yield\t", 6) != 0 && strncmp(line, "zero\t", 5) != 0) { continue; }
        char copy[8192]; (void)snprintf(copy, sizeof copy, "%s", line);
        (void)bond_fields(copy, v, 32); ++*rows;
        { unsigned dd = bond_row_differences(f, line, v); if (dd) { XLOPER12 *r = f->yield.bond(v[6], v[0], v[1], v[2], v[3], v[4], v[5]); (void)fprintf(stderr, "DIFF %.60s exp=%g type=%u got=%g\n", line, v[7], r->xltype, r->val.num); } differences += dd; }
    }
    (void)fclose(file);
    return differences;
}
static unsigned replay_pair_file(const BondFns *f, const char *path, unsigned *rows) {
    char line[8192];
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)fprintf(stderr, "XLL bonds: cannot read %s\n", path); return 1; }
    unsigned differences = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "pair\t", 5) != 0) { continue; }
        double d[7] = {0}; (void)bond_fields(line, d, 7);
        differences += (unsigned)!near_value(f->between.dates(d[0], d[1], d[2], d[3], d[4], d[5]), d[6], 0);
        ++*rows;
    }
    (void)fclose(file);
    return differences;
}
static unsigned replay_bonds(HMODULE dll, const char *directory) {
    BondFns f;
    if (!bond_fns_load(dll, &f)) { (void)fprintf(stderr, "XLL bonds: a function is not exported\n"); return 1; }
    unsigned rows = 0; char path[1024];
    (void)snprintf(path, sizeof path, "%s/bonds.tsv", directory);
    unsigned differences = replay_bond_file(&f, path, &rows);
    (void)snprintf(path, sizeof path, "%s/daycount.tsv", directory);
    differences += replay_pair_file(&f, path, &rows);
    differences += (unsigned)!near_value(f.leap.leap(2024), 1, 0) + (unsigned)!near_value(f.leap.leap(1900), 0, 0);
    differences += (unsigned)!near_value(f.factor.count(2024, 1, 1, 2024, 7, 1, 3, 2024, 1, 1, 0), 182.0 / 365.0, 4 * DBL_EPSILON);
    /* One invalid input for each function: a frequency of 0, a month of 13, a year with a fraction. */
    numeric_error(f.price.bond(100, 0.05, 0, 1, 100, 1, 0)); numeric_error(f.duration.bond(100, 0.05, 0, 1, 100, 1, 0));
    numeric_error(f.yield.bond(100, 100, 0.05, 0, 1, 100, 1)); numeric_error(f.zp.zero(1000, 0.01, 0, 1)); numeric_error(f.zy.zero(900, 1000, 0, 1));
    numeric_error(f.between.dates(2024, 13, 1, 2024, 3, 1)); numeric_error(f.leap.leap(2024.5));
    numeric_error(f.factor.count(2024, 13, 1, 2024, 3, 1, 0, 2024, 1, 1, 0));
    (void)printf("XLL bonds: %u rows, %u differences\n", rows, differences);
    return differences;
}
