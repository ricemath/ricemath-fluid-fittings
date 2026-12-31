step "Assistant catalog: missing entries, example results, search questions, installed wheel resource"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_FITTINGS_LIB="$PWD/target/release/libricemath_fluid_fittings_capi.so" python3 tools/check_assistant.py pyrmathfluidfittings --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_FITTINGS_LIB="$PWD/target/release/libricemath_fluid_fittings_capi.so" python3 tools/check_assistant.py pyrmathfluidfittings
cargo test --offline --locked -j 2 --test assistant -- --ignored
