#!/usr/bin/env bash
# Install the tools and Rust targets the CI gate requires.
# Downloads stay in this script. tools/gate.sh stays offline.
set -euo pipefail
cd "$(dirname "$0")/../.."
export DEBIAN_FRONTEND=noninteractive
sudo apt-get update -y
sudo apt-get install -y build-essential clang-tidy cppcheck gfortran fortran-fpm gcc-aarch64-linux-gnu gcc-mingw-w64-x86-64 libc6-dev-arm64-cross octave-dev libperl-critic-perl libtest2-suite-perl octave cpanminus python3-dev qemu-user r-base-dev r-cran-testthat wine wine64
# One fixed Perl::Tidy: another version formats the Perl files in another way.
cpanm --notest --local-lib "$HOME/perl5" Perl::Tidy@20260826
rustup target add aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages ruff==0.17.6 maturin==1.16.0 pytest==9.2.0 miss-hit==0.9.44
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
for t in aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  cargo fetch --locked --target "$t"
  cargo fetch --locked --manifest-path capi/Cargo.toml --target "$t"
done
