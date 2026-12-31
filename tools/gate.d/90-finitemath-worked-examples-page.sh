#!/bin/sh
# Worked examples page: Python blocks match their printed results (missing prerequisites fail).
set -eu
RICEMATH_FINITE_MATH_LIB="$PWD/target/release/libricemath_finite_math_capi.so" python3 -I tools/check_examples_page.py --self-test
RICEMATH_FINITE_MATH_LIB="$PWD/target/release/libricemath_finite_math_capi.so" python3 -I tools/check_examples_page.py
