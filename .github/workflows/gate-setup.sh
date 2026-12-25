#!/usr/bin/env bash
# Install runner prerequisites before the offline gate.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/../.."
sudo apt-get update
sudo apt-get install -y --no-install-recommends gcc-aarch64-linux-gnu libc6-dev-arm64-cross qemu-user build-essential clang-tidy cppcheck gcc-mingw-w64-x86-64 \
  libffi-platypus-perl octave-dev libperl-critic-perl libtest2-suite-perl \
  gfortran fortran-fpm gnucobol3 openjdk-25-jdk-headless dotnet-sdk-10.0 \
  octave perltidy python3-venv r-base-dev r-cran-testthat wine wine64
rustup target add aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
js_tools="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$js_tools" --no-package-lock --no-save \
  typescript@5.9.3 @types/node@22.20.7 eslint@9.39.5 \
  typescript-eslint@8.74.0 prettier@3.10.2
python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44 maturin==1.16.0
export PATH="$HOME/go/bin:$PATH"
export GOMAXPROCS=2 GOFLAGS=-p=2
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
# Fetch each independent package before the gate disables the network.
git ls-files 'Cargo.lock' '*/Cargo.lock' | while IFS= read -r lockfile; do
  cargo fetch --locked --manifest-path "${lockfile%Cargo.lock}Cargo.toml"
done
