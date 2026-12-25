# pyrmathfinitemath: notes for Python users

## Number types

Give real numbers as Python floats or integers.
The standard functions use double precision (f64).
The functions with the suffix `_f32` round each input to single precision.
They return the result as a Python float.
Give counts, such as `life`, `period`, `per`, `k` and `periods_per_year`, as `int` values in the range 0 to 2**32 - 1.
`nper` is an `int` in `schedule`, `balance_after`, `total_interest` and `total_paid`.
In the other functions, `nper` is a number.
The package does not use a decimal money type.

```python
import pyrmathfinitemath as fm

print(fm.pmt(0.05 / 12, 360, 200000, 0))
print(fm.pmt(0.05 / 12, 360, 200000, 0) == fm.pmt(rate=0.05 / 12, nper=360, pv=200000, fv=0))
print(fm.pmt_f32(0.05 / 12, 360, 200000, 0))
```

## Sign of money and timing

Money that you receive is positive.
Money that you pay is negative.
The payment functions take `when`.
Use `fm.When.END` (the default) or `fm.When.BEGIN`.
`When` is not an integer argument: give a `When` value.

```python
import pyrmathfinitemath as fm

print(fm.fv(0.01, 10, -100, 0))
print(fm.fv(0.01, 10, -100, 0, fm.When.BEGIN))
```

## Sequences and buffers

Cash flows and matrix entries are flat sequences of numbers.
A matrix is in row order, for example `[1, 2, 3, 4]` for 2 by 2.
You can give a list or a tuple.
A function copies its input and does not change it.
A function returns a new list for a vector or a matrix.
`determinant` returns a float.
`is_row_stochastic` returns a bool.
`schedule` returns a list of `Period` objects.

```python
import pyrmathfinitemath as fm

print(fm.npv(0.08, [-100, 39, 59, 55, 20]))
print(fm.multiply(2, 2, 2, [1, 2, 3, 4], (5, 6, 7, 8)))
print(fm.determinant(2, [1, 2, 3, 4]))
print(fm.schedule(0.01, 2, 100)[0].payment)
```

## Buffer functions

The compiled module has the functions `simple_interest_batch`, `straight_line_batch`, `multiply_into`, `power_into` and `distribution_after_into`.
Each has an `_f32` form.
They read and write buffers, such as `array.array` or NumPy arrays.
NumPy is not needed.
The buffers must be contiguous, and the output buffers must be writable.
The formats are `d` for f64, `f` for f32, `I` for 32-bit life values and `i` for statuses.
In a batch function, status 0 means success.
An error lane holds NaN and the error status.
The ctypes layer does not have these functions.

```python
# not run: the ctypes layer has no batch functions
import array

import pyrmathfinitemath as fm

value = array.array("d", [0.0, 0.0])
status = array.array("i", [0, 0])
fm.simple_interest_batch(
    array.array("d", [100.0, 200.0]),
    array.array("d", [0.05, 0.05]),
    array.array("d", [1.0, 2.0]),
    value,
    status,
)
print(list(value), list(status))
```

## NaN and infinity

An input that is NaN or infinite is not valid.
The function raises `InvalidInputError`.
A formula with no finite result raises `NoValueError`.

```python
import math

import pyrmathfinitemath as fm

try:
    fm.fv(math.nan, 10, -100, 0)
except fm.InvalidInputError as error:
    print(error.status, error.status_name, error.name)
```

## Errors

A failed calculation raises a subclass of `FiniteMathError`.
Each error has `status`, `status_name`, `name` (the argument) and `reason`.

| Rust error | Status | Python class |
|---|---|---|
| `InvalidInput` | 1 | `InvalidInputError` |
| `LengthMismatch` | 2 | `LengthMismatchError` |
| singular matrix | 3 | `SingularError` |
| `NoValue` | 4 | `NoValueError` |
| no solution | 5 | `NoSolutionError` |

`LengthMismatchError` also has `expected` and `found`.
A wrong argument type or an integer out of range can raise `TypeError`, `ValueError` or `OverflowError`.
`LibraryNotFoundError` is an `OSError`.
It occurs only in the ctypes layer, when no C library loads.

```python
import pyrmathfinitemath as fm

try:
    fm.inverse(2, [1, 2, 2, 4])
except fm.SingularError as error:
    print(error.status_name)
try:
    fm.determinant(2, [1, 2, 3])
except fm.LengthMismatchError as error:
    print(error.expected, error.found)
```

## Keyword arguments and defaults

Each argument has the name that the stub file `__init__.pyi` shows.
You can give an argument by position or by keyword.
`when` is the only argument with a default.
Its default is `When.END`.

## Threads and the GIL

The ctypes layer releases the Python lock during each C call.
The compiled module releases the GIL only in `simple_interest_batch` and `straight_line_batch`.
The other compiled functions keep the GIL while they run.
The C library has no shared state.
Each call has its own output and error detail.
The test `python/tests/test_threads.py` runs calls from 8 workers and compares them with serial calls.

## Compiled module or ctypes layer

The wheel has a compiled pyo3 module and a ctypes layer.
`import pyrmathfinitemath` uses the compiled module when it can import it.
Otherwise it uses the ctypes layer.
Both give the same names, parameters and error classes.
The module `pyrmathfinitemath._native_pyo3` is `None` when the ctypes layer is in use.

```python
import pyrmathfinitemath as fm

print(fm._native_pyo3 is not None)
```

## Differences from the Rust API

- The Python name of a function is the name of the Rust function.
- The `f64` function has the plain name. The `f32` function has the suffix `_f32`. Rust uses one generic function.
- A Rust matrix function takes slices and an output slice. The Python function returns a new list.
- A Rust function returns `Result`. The Python function raises an exception of the table above.
- `schedule` returns a list of `Period` objects.

## Source package and free-threaded Python

The workflow `wheels.yml` builds a source package with `maturin sdist`. It holds the Rust sources and no built library, and `tools/python/sdist_install_check.sh` installs it and replays the fixtures. The pyo3 module links the C API crate as a Rust library and keeps every exported C function in its own file (`python/pyo3/src/keep.rs`, made by `tools/gen_keep.py`), so the ctypes layer can load the module file when no C library is installed. The feature `free-threaded` replaces the abi3 feature and declares the module with `gil_used = false`; the job `freethreaded` builds it for Python 3.14t, and its artifacts start with `extra-`, so `publish` does not take them.
