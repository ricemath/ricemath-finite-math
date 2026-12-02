#include "ricemath_finite_math.h"
#include <inttypes.h>
#include <stdio.h>

#define CHECK(call) do { if ((call) != RM_FINITE_OK) { return 1; } } while (0)

int main(void)
{
    double v = 0;
    float small = 0;
    const double cash[] = {-100, 39, 59, 55, 20};
    const double p[] = {0.9, 0.1, 0.5, 0.5};
    double out[2] = {0};
    double work[10] = {0};
    rm_finite_period periods[3];
    rm_finite_error_detail d;
    int32_t status;
    int32_t kind;
    size_t i;

    CHECK(rm_finite_pmt(0.05 / 12, 360, 200000, 0, RM_FINITE_WHEN_END, &v, NULL));
    printf("pmt: %.15g\n", v);
    CHECK(rm_finite_fv_f32(0.05f / 12, 120, -100, -100, RM_FINITE_WHEN_END, &small, NULL));
    printf("fv_f32: %.6g\n", (double)small);
    CHECK(rm_finite_irr(cash, 5, &v, NULL));
    printf("irr: %.15g\n", v);
    CHECK(rm_finite_schedule(0.01, 3, 1000, periods, NULL));
    for (i = 0; i < 3; ++i) {
        printf("period %" PRIu32 ": %.15g %.15g %.15g %.15g\n",
               periods[i].number, periods[i].payment, periods[i].interest,
               periods[i].principal, periods[i].balance);
    }
    CHECK(rm_finite_stationary_distribution(2, p, out, work, NULL));
    printf("stationary_distribution: %.15g %.15g\n", out[0], out[1]);
    status = rm_finite_fv(-1, 120, -100, -100, RM_FINITE_WHEN_END, &v, &d);
    kind = rm_finite_error_kind(status);
    printf("fv error: code %" PRId32 " kind %s position %" PRId32 "\n", status,
           rm_finite_error_kind_name(kind), (status >> 8) - 1);
    printf("fv detail: %s: %s\n", d.field, d.reason);
    return 0;
}
