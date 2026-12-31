# Assistant catalog: examples and search with the C library used by the Python gate step.
step "Assistant catalog: checker self-test and examples/search"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FINITE_MATH_LIB="$PWD/target/release/libricemath_finite_math_capi.so" python3 tools/check_assistant.py pyrmathfinitemath --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FINITE_MATH_LIB="$PWD/target/release/libricemath_finite_math_capi.so" python3 tools/check_assistant.py pyrmathfinitemath
ruff check --config tools/lint/ruff.toml tools/check_assistant.py
ruff format --config tools/lint/ruff.toml --check tools/check_assistant.py
