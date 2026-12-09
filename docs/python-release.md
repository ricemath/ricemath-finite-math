# Releasing the Python package pyrmathfinitemath

The workflow `.github/workflows/wheels.yml` builds the platform wheels and publishes them to
PyPI when a tag `py-v*` is pushed. It uses PyPI trusted publishing (OIDC): no token and no
secret is stored in the repository.

## Version

The Python version follows the crate version: `version` in `python/pyproject.toml` equals
`version` in the root `Cargo.toml`, and `tools/gate.sh` fails when they differ. The first PyPI
release is 0.1.1 and its tag is `py-v0.1.1`.

## Release steps

1. Set `version` in `python/pyproject.toml` to the version of the crate. A new version changes
   the whole tree, not only this file.
2. Merge the change to the `main` branch.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1`.
4. The `wheels` jobs build the wheels; the `publish` job checks that the version of
   `python/pyproject.toml` equals the tag (without `py-v`), checks the file names in `dist`,
   and uploads them to PyPI.

A tag `v*` is the Rust release and does not start this workflow.

## Trusted publisher (set up once, before the first tag)

On PyPI, add a trusted publisher to the project `pyrmathfinitemath` with these fields:

| Field        | Value              |
|--------------|--------------------|
| PyPI project | `pyrmathfinitemath` |
| Owner        | `ricemath`         |
| Repository   | `ricemath-finite-math` |
| Workflow     | `wheels.yml`       |
| Environment  | `pypi`             |

The GitHub environment `pypi` must exist in the repository.
