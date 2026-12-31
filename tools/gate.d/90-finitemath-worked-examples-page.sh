#!/bin/sh
# Worked examples page: Python blocks match their printed results (missing prerequisites fail).
set -eu
PYTHONPATH=python RICEMATH_FINITE_MATH_LIB="$PWD/target/release/libricemath_finite_math_capi.so" python3 tools/check_examples_page.py --self-test
PYTHONPATH=python RICEMATH_FINITE_MATH_LIB="$PWD/target/release/libricemath_finite_math_capi.so" python3 tools/check_examples_page.py
