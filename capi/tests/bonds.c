/* Replays tests/fixtures/bonds.tsv and daycount.tsv through the C library and checks invalid inputs. */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_finite_math.h"

#define EPS 2.220446049250313e-16
static int failures = 0;
static void check(int ok, const char *what, long row) {
    if (!ok) {
        failures++;
        fprintf(stderr, "FAIL %s row %ld\n", what, row);
    }
}
static double rel(double y, double o) { return fabs(y - o) / fmax(fabs(o), 1e-300); }
static int split(char *line, char **f, int max) {
    int n = 0;
    for (char *p = strtok(line, "\t\n"); p && n < max; p = strtok(NULL, "\t\n")) {
        f[n++] = p;
    }
    return n;
}
static long long whole(const char *s) { return strtoll(s, NULL, 10); }
static double num(const char *s) { return strtod(s, NULL); }
static uint32_t cnt(const char *s) { return (uint32_t)strtoul(s, NULL, 10); }

static void bonds(void) {
    FILE *fp = fopen("tests/fixtures/bonds.tsv", "r");
    char line[1024];
    char *f[24];
    long row = 0;
    long np = 0;
    long ny = 0;
    long nz = 0;
    check(fp != NULL, "open bonds.tsv", 0);
    if (!fp) {
        return;
    }
    while (fgets(line, sizeof line, fp)) {
        row++;
        if (line[0] == '#') {
            continue;
        }
        int n = split(line, f, 24);
        if (n < 2) {
            continue;
        }
        if (strcmp(f[0], "price") == 0 && n == 15) {
            double out[4];
            double face = num(f[1]);
            double c = num(f[2]);
            double y = num(f[7]);
            uint32_t fr = cnt(f[3]);
            uint32_t per = cnt(f[4]);
            double red = num(f[5]);
            double w = num(f[6]);
            int32_t code = rm_finite_bond_price(face, c, fr, per, red, w, y, out, NULL);
            check(code == 0, "bond_price status", row);
            for (int i = 0; i < 3; i++) {
                check(rel(out[i], num(f[8 + i])) <= 16 * EPS, "bond_price value", row);
            }
            code = rm_finite_bond_duration(face, c, fr, per, red, w, y, out, NULL);
            check(code == 0, "bond_duration status", row);
            for (int i = 0; i < 4; i++) {
                check(rel(out[i], num(f[11 + i])) <= 256 * EPS, "bond_duration value", row);
            }
            np++;
        } else if (strcmp(f[0], "yield") == 0 && n == 9) {
            double face = num(f[1]);
            double c = num(f[2]);
            double red = num(f[5]);
            double w = num(f[6]);
            double dirty = num(f[7]);
            double want = num(f[8]);
            uint32_t fr = cnt(f[3]);
            uint32_t per = cnt(f[4]);
            double y;
            double d[4];
            check(rm_finite_bond_yield(dirty, face, c, fr, per, red, w, &y, NULL) == 0, "bond_yield status", row);
            check(rm_finite_bond_duration(face, c, fr, per, red, w, want, d, NULL) == 0, "duration for scale", row);
            check(fabs(y - want) <= 16 * EPS * (fabs(want) + 1.0 / d[1]), "bond_yield value", row);
            ny++;
        } else if (strcmp(f[0], "zero") == 0 && n == 7) {
            double face = num(f[1]);
            double years = num(f[3]);
            double y = num(f[4]);
            double price = num(f[5]);
            double wy = num(f[6]);
            uint32_t fr = cnt(f[2]);
            double p;
            double yy;
            check(rm_finite_zero_coupon_price(face, y, fr, years, &p, NULL) == 0, "zero price status", row);
            check(rel(p, price) <= 16 * EPS, "zero price value", row);
            check(rm_finite_zero_coupon_yield(price, face, fr, years, &yy, NULL) == 0, "zero yield status", row);
            check(fabs(yy - wy) <= 16 * EPS * (fabs(wy) + 1.0 / years), "zero yield value", row);
            nz++;
        }
    }
    fclose(fp);
    check(np > 150 && ny > 100 && nz > 20, "enough bond rows", np);
}

static void ymd(char **f, int32_t *y, uint32_t *m, uint32_t *d) {
    *y = (int32_t)whole(f[0]);
    *m = cnt(f[1]);
    *d = cnt(f[2]);
}
static int same_fraction(const int64_t *fr, const char *text) {
    const char *slash = strchr(text, '/');
    long long p = whole(text);
    long long q = slash ? whole(slash + 1) : 1;
    return fr[0] * q == p * fr[1];
}
static void days(void) {
    FILE *fp = fopen("tests/fixtures/daycount.tsv", "r");
    char line[1024];
    char *f[24];
    long row = 0;
    long npair = 0;
    long nicma = 0;
    check(fp != NULL, "open daycount.tsv", 0);
    if (!fp) {
        return;
    }
    while (fgets(line, sizeof line, fp)) {
        row++;
        if (line[0] == '#') {
            continue;
        }
        int n = split(line, f, 24);
        int32_t y1;
        int32_t y2;
        int32_t yn = 0;
        uint32_t m1;
        uint32_t d1;
        uint32_t m2;
        uint32_t d2;
        uint32_t mn = 0;
        uint32_t dn = 0;
        double fac;
        int64_t fr[2];
        int64_t nd;
        if (n == 14 && strcmp(f[0], "pair") == 0) {
            ymd(f + 1, &y1, &m1, &d1);
            ymd(f + 4, &y2, &m2, &d2);
            check(rm_finite_days_between(y1, m1, d1, y2, m2, d2, &nd, NULL) == 0 && nd == whole(f[7]), "days_between", row);
            for (int c = 0; c < 6; c++) {
                int32_t code = rm_finite_day_count_factor(y1, m1, d1, y2, m2, d2, c, 0, 0, 0, 0, &fac, fr, NULL);
                check(code == 0, "factor status", row);
                check(same_fraction(fr, f[8 + c]), "factor fraction", row);
                const char *slash = strchr(f[8 + c], '/');
                double exact = (double)whole(f[8 + c]) / (slash ? (double)whole(slash + 1) : 1.0);
                check(fabs(fac - exact) <= 4 * EPS * fabs(exact), "factor value", row);
            }
            npair++;
        } else if (n == 12 && strcmp(f[0], "icma") == 0) {
            ymd(f + 1, &y1, &m1, &d1);
            ymd(f + 4, &y2, &m2, &d2);
            ymd(f + 7, &yn, &mn, &dn);
            int32_t code = rm_finite_day_count_factor(y1, m1, d1, y2, m2, d2, 6, yn, mn, dn, cnt(f[10]), &fac, fr, NULL);
            check(code == 0 && same_fraction(fr, f[11]), "icma fraction", row);
            nicma++;
        }
    }
    fclose(fp);
    check(npair == 2000 && nicma == 300, "row counts", npair);
}

static void invalid(void) {
    double out[4] = {-1, -1, -1, -1};
    rm_finite_error_detail d;
    int32_t code = rm_finite_bond_price(100.0, 0.05, 0, 10, 100.0, 1.0, 0.04, out, &d);
    check(rm_finite_error_kind(code) == RM_FINITE_INVALID_INPUT && d.code == code && out[0] == -1, "zero frequency", 0);
    code = rm_finite_bond_price(100.0, 0.05, 2, 10, 100.0, 1.0, 0.04, NULL, NULL);
    check(rm_finite_error_kind(code) == RM_FINITE_NULL_POINTER, "null out", 0);
    int64_t nd = 7;
    int64_t fr[2];
    code = rm_finite_days_between(2023, 2, 30, 2023, 3, 1, &nd, &d);
    check(rm_finite_error_kind(code) == RM_FINITE_INVALID_INPUT && nd == 7, "invalid date", 0);
    double fac;
    code = rm_finite_day_count_factor(2023, 1, 1, 2023, 2, 1, 9, 0, 0, 0, 0, &fac, fr, NULL);
    check(rm_finite_error_kind(code) == RM_FINITE_INVALID_INPUT, "invalid convention", 0);
    int32_t leap;
    check(rm_finite_is_leap_year(2024, &leap, NULL) == 0 && leap == 1, "leap 2024", 0);
    check(rm_finite_is_leap_year(1900, &leap, NULL) == 0 && leap == 0, "leap 1900", 0);
    float fo[3];
    check(rm_finite_bond_price_f32(100.0f, 0.05f, 1, 1, 100.0f, 1.0f, 0.0f, fo, NULL) == 0 && fabsf(fo[0] - 105.0f) < 1e-3f, "f32 price", 0);
}

int main(void) {
    bonds();
    days();
    invalid();
    if (failures) {
        fprintf(stderr, "%d failures\n", failures);
        return 1;
    }
    puts("bonds.c ok");
    return 0;
}
