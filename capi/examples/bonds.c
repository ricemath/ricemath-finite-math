/* A bond price and duration, a day count factor, and an error code. */
#include <stdio.h>
#include "ricemath_finite_math.h"

int main(void) {
    double price[3];
    double duration[4];
    double factor;
    int64_t fraction[2];
    rm_finite_error_detail detail;
    /* 100 face, 5 % coupon paid twice a year, 10 coupons left, redeemed at 100, yield 4 %. */
    int32_t code = rm_finite_bond_price(100.0, 0.05, 2, 10, 100.0, 1.0, 0.04, price, &detail);
    printf("bond_price: %.6f %.6f %.6f (status %d)\n", price[0], price[1], price[2], (int)code);
    if (rm_finite_bond_duration(100.0, 0.05, 2, 10, 100.0, 1.0, 0.04, duration, &detail) == 0) {
        printf("bond_duration: %.6f %.6f\n", duration[0], duration[1]);
    }
    if (rm_finite_day_count_factor(2024, 1, 31, 2024, 3, 31, 0, 0, 0, 0, 0, &factor, fraction, &detail) == 0) {
        printf("day_count_factor: %lld/%lld = %.6f\n", (long long)fraction[0], (long long)fraction[1], factor);
    }
    code = rm_finite_bond_price(100.0, 0.05, 0, 10, 100.0, 1.0, 0.04, price, &detail);
    printf("bond_price error: kind %s, %s: %s\n", rm_finite_error_kind_name(code), detail.field, detail.reason);
    return 0;
}
