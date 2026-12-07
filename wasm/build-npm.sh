#!/usr/bin/env bash
# Builds the files of the npm package @ricemath/fluid-fittings into wasm/js/:
# the WebAssembly module (fluid-fittings.wasm) and the licence files of the repository.
# The copied files are git-ignored; never commit a built .wasm. Usage: wasm/build-npm.sh
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
cargo build --release --manifest-path wasm/Cargo.toml --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/ricemath_fluid_fittings_wasm.wasm wasm/js/fluid-fittings.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "build-npm: wasm/js/fluid-fittings.wasm and the licence files are in place"
