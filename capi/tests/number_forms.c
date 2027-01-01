/* C99 caller checks the by-value ratio ABI and unchanged outputs on failure. */
#include "ricemath_finite_math.h"
#include <assert.h>
#include <float.h>
#include <stddef.h>
#include <stdint.h>

int main(void) {
    const rm_ratio principal = {100, 1};
    const rm_ratio rate = {1, 2};
    const rm_ratio time = {2, 1};
    const rm_ratio zero_den = {1, 0};
    const rm_ratio large = {INT64_C(9007199254740993), 1};
    double out = 123.0;
    float small = 123.0f;
    rm_finite_error_detail detail;
    assert(rm_finite_simple_interest_ratio(principal, rate, time, &out, &detail) == 0);
    assert(out == 100.0 && detail.code == 0);
    assert(rm_finite_simple_interest_i64(100, 1, 2, &out, NULL) == 0);
    assert(out == 200.0);
    assert(rm_finite_simple_interest_i64(INT64_C(9007199254740993), 1, 2, &out, &detail) == 257);
    assert(out == 200.0 && detail.code == 257);
    assert(rm_finite_simple_interest_ratio(large, rate, time, &out, NULL) == 257);
    assert(rm_finite_simple_interest_ratio(zero_den, rate, time, &out, NULL) == 257);
    assert(out == 200.0);
    assert(rm_finite_simple_interest_f32(FLT_MAX, 2.0f, 1.0f, &small, NULL) == 4);
    assert(small == 123.0f);
    assert(rm_finite_simple_interest_f32(100.0f, 0.5f, 2.0f, &small, NULL) == 0);
    assert(small == 100.0f);
    return 0;
}
