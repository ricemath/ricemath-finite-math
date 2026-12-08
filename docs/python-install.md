# Install pyrmathfinitemath

## Install from PyPI

Run this command:

```sh
pip install pyrmathfinitemath
```

The package needs Python 3.11 or later.
It has no runtime dependency.
The wheel has the tag `cp311-abi3`.
One wheel works with Python 3.11 and with later versions on the same platform.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathfinitemath
```

On Windows:

```bat
py -m venv .venv
.venv\Scripts\activate
pip install pyrmathfinitemath
```

## Check the install

Run this code.
It uses the example of the package README.

```python
import pyrmathfinitemath as fm

payment = fm.pmt(0.05 / 12, 360, 200000, 0)
print(f"monthly payment: {payment:.2f}")
```

It prints this line:

```text
monthly payment: -1073.64
```

## Build from source

Use this procedure when no wheel matches your platform.

1. Install the Rust version that `rust-toolchain.toml` names (the `stable` channel).
2. Install `maturin`.
3. Build the wheel in the root folder of the repository with the command of `tools/gate.sh`:

   ```sh
   cd python
   CARGO_TARGET_DIR=../target/pyo3 maturin build --offline --locked --release -i python3 -o ../target/wheels
   ```

4. Install the wheel:

   ```sh
   pip install ../target/wheels/pyrmathfinitemath-*.whl
   ```

The option `--offline` stops network use.
Fetch the Rust crates before you run the command.
The wheel holds the compiled module and does not hold the C library.

## Use your own C library

The package has a second layer.
This layer uses `ctypes` and a C library that you build.
The package uses it only when the compiled module cannot be imported.
Build the C library in the root folder of the repository:

```sh
cargo build --release --locked -p ricemath-finite-math-capi
```

The library file is `target/release/libricemath_finite_math_capi.so` on Linux.
On macOS the file ends in `.dylib`.
On Windows the file is `ricemath_finite_math_capi.dll`.
Set the environment variable `RICEMATH_FINITE_MATH_LIB` to the path of this file.
The package then loads only that file.
Without the variable, the package loads `_lib/` next to `_native.py`, if that file exists.
Otherwise it loads the file in `target/release/` of the repository.

```sh
PYTHONPATH=python RICEMATH_FINITE_MATH_LIB=target/release/libricemath_finite_math_capi.so \
  python3 -c "import pyrmathfinitemath"
```

## Error when no library is found

The ctypes layer raises `LibraryNotFoundError` at import when no library loads.
This error is a subclass of `OSError`.
The message names the value of `RICEMATH_FINITE_MATH_LIB`, the wheel library and the repository library.
It has this form:

```text
RICEMATH_FINITE_MATH_LIB=None; installed wheel library=<path>; repository default=<path>: <system error>
```

## Uninstall

Run this command:

```sh
pip uninstall pyrmathfinitemath
```
