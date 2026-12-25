/* Replays the xnpv and xirr rows of tests/fixtures/dated.tsv (path in argv[1]) through the C library,
 * with the tolerance of tests/dated.rs, and tests one invalid input. */
#include <float.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_finite_math.h"

static int fails = 0;
static void check(int ok, int line, const char *text) {
    if (!ok) {
        printf("FAIL line %d: %s\n", line, text);
        fails++;
    }
}
#define CHECK(c) check((c) ? 1 : 0, __LINE__, #c)

enum { MAXV = 400, MAXD = 100 };

typedef struct {
    int rows;
    double worst;
} stats;

static size_t read_values(char *line, double *v) {
    size_t n = 0;
    const char *tok;
    (void)strtok(line, "\t\n");
    tok = strtok(NULL, "\t\n");
    while (tok != NULL && n < MAXV) {
        v[n] = strtod(tok, NULL);
        n++;
        tok = strtok(NULL, "\t\n");
    }
    return n;
}

static void do_xnpv(const double *v, stats *st) {
    double out = 0.0;
    int64_t d[MAXD] = {0};
    size_t k = (size_t)v[1];
    size_t i;
    double scale;
    if (k > MAXD) {
        return;
    }
    for (i = 0; i < k; i++) {
        d[i] = (int64_t)v[2 + k + i];
    }
    CHECK(rm_finite_xnpv(v[0], v + 2, d, k, &out, NULL) == 0);
    scale = v[2 + 2 * k + 1];
    st->worst = fmax(st->worst, fabs(out - v[2 + 2 * k]) / (scale * DBL_EPSILON));
    st->rows++;
}

static void do_xirr(const double *v, stats *st) {
    double out = 0.0;
    double x;
    double allowed;
    int64_t d[MAXD] = {0};
    size_t k = (size_t)v[0];
    size_t i;
    const double *o;
    if (k > MAXD) {
        return;
    }
    for (i = 0; i < k; i++) {
        d[i] = (int64_t)v[1 + k + i];
    }
    o = v + 1 + 2 * k;
    CHECK(rm_finite_xirr(v + 1, d, k, 0.1, &out, NULL) == 0);
    x = 1.0 + o[0];
    allowed = DBL_EPSILON * o[1] / fabs(o[2]) * x;
    if (allowed < DBL_EPSILON * x) {
        allowed = DBL_EPSILON * x;
    }
    st->worst = fmax(st->worst, fabs(out - o[0]) / allowed);
    st->rows++;
}

static void invalid_and_uncertain(void) {
    const double a[2] = {-100.0, 110.0};
    double out = 7.0;
    const int64_t d[2] = {10, 5};
    const int64_t d2[2] = {0, 365};
    double r[1];
    size_t found = 0;
    const double sd[2] = {1.0, 1.0};
    double val = 0.0;
    double s = 0.0;
    rm_finite_error_detail det;
    int32_t code = rm_finite_xnpv(0.1, a, d, 2, &out, &det);
    /* invalid input: a day before the first day */
    CHECK(rm_finite_error_kind(code) == RM_FINITE_INVALID_INPUT);
    CHECK(strcmp(det.field, "day_numbers") == 0);
    CHECK(out == 7.0);
    /* xirr_all with a short out */
    CHECK(rm_finite_xirr_all(a, d2, 2, -0.5, 5.0, r, 0, &found, NULL) != 0 || found == 0);
    /* uncertain forms */
    CHECK(rm_finite_xirr_u(a, sd, d2, 2, 0.1, &val, &s, NULL) == 0);
    CHECK(fabs(val - 0.1) < 1e-9);
    CHECK(s > 0.0);
    CHECK(rm_finite_xnpv_u(0.1, 0.0, a, sd, d2, 2, &val, &s, NULL) == 0);
}

static void process_line(char *line, stats *sx, stats *si) {
    double v[MAXV] = {0.0};
    int is_x = strncmp(line, "xnpv\t", 5) == 0;
    int is_i = strncmp(line, "xirr\t", 5) == 0;
    if ((is_x || is_i) && read_values(line, v) >= 4) {
        if (is_x) {
            do_xnpv(v, sx);
        } else {
            do_xirr(v, si);
        }
    }
}

int main(int argc, char **argv) {
    char line[16384];
    stats sx = {0, 0.0};
    stats si = {0, 0.0};
    FILE *f;
    if (argc < 2) {
        printf("usage: dated <reference file>\n");
        return 2;
    }
    f = fopen(argv[1], "r");
    if (!f) {
        printf("cannot open reference file\n");
        return 2;
    }
    while (fgets(line, sizeof line, f)) {
        process_line(line, &sx, &si);
    }
    fclose(f);
    CHECK(sx.rows >= 21);
    CHECK(si.rows >= 18);
    CHECK(sx.worst <= 64.0);
    CHECK(si.worst <= 64.0);
    invalid_and_uncertain();
    printf("dated: xnpv %d rows worst %.2f, xirr %d rows worst %.2f\n", sx.rows, sx.worst, si.rows, si.worst);
    return fails ? 1 : 0;
}
