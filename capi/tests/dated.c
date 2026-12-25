/* Replays the xnpv and xirr rows of tests/fixtures/dated.tsv (path in argv[1]) through the C library,
 * with the tolerance of tests/dated.rs, and tests one invalid input. */
#include <float.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_finite_math.h"

static int fails = 0;
#define CHECK(c) do { if (!(c)) { printf("FAIL line %d: %s\n", __LINE__, #c); fails++; } } while (0)

int main(int argc, char **argv) {
    char line[16384];
    int nx = 0, ni = 0;
    double worst_x = 0.0, worst_i = 0.0;
    FILE *f;
    if (argc < 2) { printf("usage: dated <fixture>\n"); return 2; }
    f = fopen(argv[1], "r");
    if (!f) { printf("cannot open fixture\n"); return 2; }
    while (fgets(line, sizeof line, f)) {
        double v[400] = {0.0};
        int64_t d[100] = {0};
        int n = 0, k, i;
        char *tok;
        int is_x, is_i;
        if (line[0] == '#') continue;
        is_x = strncmp(line, "xnpv\t", 5) == 0;
        is_i = strncmp(line, "xirr\t", 5) == 0;
        if (!is_x && !is_i) continue;
        tok = strtok(line, "\t\n");
        while ((tok = strtok(NULL, "\t\n")) != NULL && n < 400) v[n++] = strtod(tok, NULL);
        if (n < 4) continue;
        if (is_x) {
            double out = 0.0, scale;
            k = (int)v[1];
            if (k < 0 || k > 100) continue;
            for (i = 0; i < k; i++) d[i] = (int64_t)v[2 + k + i];
            CHECK(rm_finite_xnpv(v[0], v + 2, d, (size_t)k, &out, NULL) == 0);
            scale = v[2 + 2 * k + 1];
            worst_x = fmax(worst_x, fabs(out - v[2 + 2 * k]) / (scale * DBL_EPSILON));
            nx++;
        } else {
            double out = 0.0, x, allowed;
            const double *o;
            k = (int)v[0];
            if (k < 0 || k > 100) continue;
            for (i = 0; i < k; i++) d[i] = (int64_t)v[1 + k + i];
            o = v + 1 + 2 * k;
            CHECK(rm_finite_xirr(v + 1, d, (size_t)k, 0.1, &out, NULL) == 0);
            x = 1.0 + o[0];
            allowed = DBL_EPSILON * o[1] / fabs(o[2]) * x;
            if (allowed < DBL_EPSILON * x) allowed = DBL_EPSILON * x;
            worst_i = fmax(worst_i, fabs(out - o[0]) / allowed);
            ni++;
        }
    }
    fclose(f);
    CHECK(nx >= 21);
    CHECK(ni >= 18);
    CHECK(worst_x <= 64.0);
    CHECK(worst_i <= 64.0);
    {
        /* invalid input: a day before the first day */
        double a[2] = {-100.0, 110.0}, out = 7.0;
        int64_t d[2] = {10, 5};
        rm_finite_error_detail det;
        int32_t code = rm_finite_xnpv(0.1, a, d, 2, &out, &det);
        CHECK(rm_finite_error_kind(code) == RM_FINITE_INVALID_INPUT);
        CHECK(strcmp(det.field, "day_numbers") == 0);
        CHECK(out == 7.0);
        /* xirr_all with a short out */
        {
            int64_t d2[2] = {0, 365};
            double r[1];
            size_t found = 0;
            CHECK(rm_finite_xirr_all(a, d2, 2, -0.5, 5.0, r, 0, &found, NULL) != 0 || found == 0);
        }
        /* uncertain forms */
        {
            int64_t d2[2] = {0, 365};
            double sd[2] = {1.0, 1.0}, val = 0.0, s = 0.0;
            CHECK(rm_finite_xirr_u(a, sd, d2, 2, 0.1, &val, &s, NULL) == 0);
            CHECK(fabs(val - 0.1) < 1e-9);
            CHECK(s > 0.0);
            CHECK(rm_finite_xnpv_u(0.1, 0.0, a, sd, d2, 2, &val, &s, NULL) == 0);
        }
    }
    printf("dated: xnpv %d rows worst %.2f, xirr %d rows worst %.2f\n", nx, worst_x, ni, worst_i);
    return fails ? 1 : 0;
}
