# Platforms

## Release CI: how to run

The `release-ci` workflow runs only when a version tag matching `v*` is pushed,
or when someone starts it by hand. To start it by hand, use
`gh workflow run release-ci.yml --ref <branch>`, or select the workflow on the
repository Actions page and choose **Run workflow**.

The workflow has three jobs:

- `gate` runs `tools/gate.sh` on `ubuntu-latest` and checks that its last line is
  `GATE GREEN`. It uses Rust stable with clippy, rustfmt, the
  `thumbv7em-none-eabihf` and `wasm32-unknown-unknown` targets, and Node.js 22.
  Optional tools that are absent follow the gate’s own `SKIPPED` paths.
- `native` runs the release workspace tests and C smoke test on `macos-latest`
  (Apple arm64), `windows-latest` (x86_64 MSVC), and `ubuntu-24.04-arm`
  (Linux aarch64). C smoke steps run when `capi/tests/smoke.c` exists.
- `emulated` runs the root crate’s release tests and fixture replay on
  `ubuntu-latest`, using cross-rs with QEMU user emulation in its Docker images
  for `s390x-unknown-linux-gnu` (big-endian) and `riscv64gc-unknown-linux-gnu`.

In a private repository, runner minutes for macOS, Windows, and arm runners
count against the account. The local gate remains the check for every change.
The workflow does not publish a release or upload packages to a registry.

The result table of each run is added to this page by hand after the run.
