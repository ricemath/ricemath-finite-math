step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_c_number_forms.py --check
step "C number forms: C99 caller and index examples"
cargo test --offline --locked $J -p ricemath-finite-math-capi --test number_forms --test number_forms_generated
cargo build --offline --locked $J --release -p ricemath-finite-math-capi
mkdir -p target/capi
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/number_forms.c target/release/libricemath_finite_math_capi.a -ldl -lpthread -lm -o target/capi/number-forms
target/capi/number-forms
step "Python number forms: generated dispatch and coverage"
python3 -I tools/gen_python_number_forms.py --check
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 python3 -m pytest -q -p no:cacheprovider python/tests/test_number_forms.py


step "JavaScript number forms: generated bindings, index coverage and examples"
python3 -I tools/wasm/gen_number_forms.py --check
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-finite-math-wasm
node --test wasm/tests/number_forms.mjs wasm/tests/number_forms_generated.mjs
