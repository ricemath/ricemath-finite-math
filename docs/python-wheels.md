# pyrmathfinitemath wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel in each job below.
It uses `PyO3/maturin-action`.
Each wheel is an abi3 wheel for Python 3.11 and later.
The Python tag is `cp311` and the ABI tag is `abi3`.

| Operating system | CPU | Runner | Wheel platform tag |
|---|---|---|---|
| Linux (glibc) | x86_64 | `ubuntu-24.04` | `manylinux_*_x86_64` |
| Linux (glibc) | aarch64 | `ubuntu-24.04-arm` | `manylinux_*_aarch64` |
| Linux (musl) | x86_64 | `ubuntu-24.04` | `musllinux_1_2_x86_64` |
| Linux (musl) | aarch64 | `ubuntu-24.04-arm` | `musllinux_1_2_aarch64` |
| macOS | x86_64 | `macos-15-intel` | `macosx_*_x86_64` |
| macOS | arm64 | `macos-15` | `macosx_*_arm64` |
| Windows | x86_64 | `windows-2022` | `win_amd64` |

The workflow sets `manylinux: auto` for the glibc wheels.
It sets `manylinux: musllinux_1_2` for the musl wheels.
It sets `manylinux: "off"` for macOS and Windows.
The workflow sets no minimum glibc version and no minimum macOS version.
A wheel with `py3-none` tags is not built.

## What is inside a wheel

- The compiled pyo3 module `pyrmathfinitemath/_native_pyo3` (the file `_native_pyo3.abi3.so` on Linux).
- The ctypes layer: `_native.py`, `_ctypes_layer.py`, `_errors.py`, `_scalar.py`, `_tvm.py`, `_cash_flows.py` and `_matrix.py`.
- `__init__.py` and the stub file `__init__.pyi`.
- The marker file `py.typed`.
- The files `LICENSE-MIT` and `LICENSE-APACHE` in the `.dist-info` folder.

The wheel does not hold the C library.
`import pyrmathfinitemath` uses the compiled module.
It uses the ctypes layer only when the compiled module cannot be imported.
The ctypes layer then needs a C library that you build.
For the steps, see [python-install.md](python-install.md).

## Dependencies

The package has no runtime dependency.
The `dependencies` list in `python/pyproject.toml` is empty.
The build needs `maturin` 1.16 or later and before 2.

## Source distribution

No workflow step builds a source distribution.
To build from source, see [python-install.md](python-install.md).

## How a release is made

The workflow starts on a tag that begins with `py-v` and on a manual start.
Each `wheels` job builds the wheel.
It installs the wheel and runs `python/pyo3/tests/test_replay.py`.
The musl jobs do not run this replay.
The workflow keeps the wheels as workflow artifacts.
The `publish` job runs only on a `py-v*` tag.
It checks that the version in `python/pyproject.toml` equals the tag.
It checks that every file name in `dist` starts with `pyrmathfinitemath-`.
It uploads the wheels to PyPI with PyPI trusted publishing.
The workflow uses no token and no secret.
The steps of a release are in [python-release.md](python-release.md).
