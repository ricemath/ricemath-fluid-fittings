step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
step "Number forms of the Python package: generated files are current"
python3 -I tools/gen_python_forms.py --check
step "Number forms of the Python package: coverage, examples and edge cases"
RICEMATH_FLUID_FITTINGS_LIB="$PWD/target/release/libricemath_fluid_fittings_capi.so" cargo test --offline --locked $J --test python_number_forms -- --ignored
step "Number forms of the JavaScript package: generated files are current"
python3 -I tools/gen_wasm_number_forms.py --check
step "JavaScript number forms: coverage, examples and invalid inputs"
cargo build --offline --locked $J --release -p ricemath-fluid-fittings-wasm --target wasm32-unknown-unknown
node wasm/tests/number-forms.mjs target/wasm32-unknown-unknown/release/ricemath_fluid_fittings_wasm.wasm
