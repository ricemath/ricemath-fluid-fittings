step "Language parity: functions of the C header in each language"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_fluid_fittings_capi.so
