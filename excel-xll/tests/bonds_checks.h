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
    for (char *part = strtok_r(line, "\t\r\n", &next); part != NULL && count < capacity + 1; part = strtok_r(NULL, "\t\r\n", &next)) {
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
static unsigned replay_bonds(HMODULE dll, const char *directory) {
    union { FARPROC raw; Bond7 bond; Zero4 zero; Dates6 dates; Leap1 leap; Count11 count; } price, duration, yield, zp, zy, factor, between, leap;
    price.raw = GetProcAddress(dll, "xll_bond_price"); duration.raw = GetProcAddress(dll, "xll_bond_duration");
    yield.raw = GetProcAddress(dll, "xll_bond_yield"); zp.raw = GetProcAddress(dll, "xll_zero_coupon_price");
    zy.raw = GetProcAddress(dll, "xll_zero_coupon_yield"); factor.raw = GetProcAddress(dll, "xll_day_count_factor");
    between.raw = GetProcAddress(dll, "xll_days_between"); leap.raw = GetProcAddress(dll, "xll_is_leap_year");
    if (price.raw == NULL || duration.raw == NULL || yield.raw == NULL || zp.raw == NULL || zy.raw == NULL || factor.raw == NULL || between.raw == NULL || leap.raw == NULL) {
        (void)fprintf(stderr, "XLL bonds: a function is not exported\n"); return 1;
    }
    unsigned differences = 0; unsigned rows = 0; char path[1024]; char line[8192]; double v[32];
    (void)snprintf(path, sizeof path, "%s/bonds.tsv", directory);
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)fprintf(stderr, "XLL bonds: cannot read %s\n", path); return 1; }
    while (fgets(line, sizeof line, file) != NULL) {
        int is_price = strncmp(line, "price\t", 6) == 0; int is_yield = strncmp(line, "yield\t", 6) == 0; int is_zero = strncmp(line, "zero\t", 5) == 0;
        if (!is_price && !is_yield && !is_zero) { continue; }
        size_t count = bond_fields(line, v, 32); (void)count; ++rows;
        if (is_price) {
            differences += (unsigned)!bond_row_matches(price.bond(v[0], v[1], v[2], v[3], v[4], v[5], v[6]), v + 7, 3);
            differences += (unsigned)!bond_row_matches(duration.bond(v[0], v[1], v[2], v[3], v[4], v[5], v[6]), v + 10, 4);
        } else if (is_yield) {
            const XLOPER12 *got = yield.bond(v[6], v[0], v[1], v[2], v[3], v[4], v[5]);
            differences += (unsigned)!(got != NULL && got->xltype == xltypeNum && fabs(got->val.num - v[7]) <= 1e-9 * (1 + fabs(v[7])));
        } else {
            differences += (unsigned)!near_value(zp.zero(v[0], v[3], v[1], v[2]), v[4], 4096 * DBL_EPSILON);
            const XLOPER12 *got = zy.zero(v[4], v[0], v[1], v[2]);
            differences += (unsigned)!(got != NULL && got->xltype == xltypeNum && fabs(got->val.num - v[5]) <= 1e-9 * (1 + fabs(v[5])));
        }
    }
    (void)fclose(file);
    (void)snprintf(path, sizeof path, "%s/daycount.tsv", directory);
    file = fopen(path, "r");
    if (file == NULL) { (void)fprintf(stderr, "XLL bonds: cannot read %s\n", path); return differences + 1; }
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "pair\t", 5) != 0) { continue; }
        char *tail = strchr(line + 5, '\t'); (void)tail;
        char *next = NULL; double d[7] = {0}; size_t k = 0;
        for (char *part = strtok_r(line, "\t\r\n", &next); part != NULL && k < 8; part = strtok_r(NULL, "\t\r\n", &next)) { if (k > 0) { d[k - 1] = strtod(part, NULL); } ++k; }
        differences += (unsigned)!near_value(between.dates(d[0], d[1], d[2], d[3], d[4], d[5]), d[6], 0);
        ++rows;
    }
    (void)fclose(file);
    differences += (unsigned)!near_value(leap.leap(2024), 1, 0) + (unsigned)!near_value(leap.leap(1900), 0, 0);
    differences += (unsigned)!near_value(factor.count(2024, 1, 1, 2024, 7, 1, 3, 2024, 1, 1, 0), 182.0 / 365.0, 4 * DBL_EPSILON);
    /* One invalid input for each function: a frequency of 0, a month of 13, a year with a fraction. */
    numeric_error(price.bond(100, 0.05, 0, 1, 100, 1, 0)); numeric_error(duration.bond(100, 0.05, 0, 1, 100, 1, 0));
    numeric_error(yield.bond(100, 100, 0.05, 0, 1, 100, 1)); numeric_error(zp.zero(1000, 0.01, 0, 1)); numeric_error(zy.zero(900, 1000, 0, 1));
    numeric_error(between.dates(2024, 13, 1, 2024, 3, 1)); numeric_error(leap.leap(2024.5));
    numeric_error(factor.count(2024, 13, 1, 2024, 3, 1, 0, 2024, 1, 1, 0));
    (void)printf("XLL bonds: %u rows, %u differences\n", rows, differences);
    return differences;
}
