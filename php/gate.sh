#!/usr/bin/env bash
# Gate of the PHP package: generator check, syntax, tests and the example of the page.
set -euo pipefail
here="${BASH_SOURCE[0]%/*}"
[ "$here" != "${BASH_SOURCE[0]}" ] || here=.
cd "$here/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP: version $(php -r 'echo PHP_VERSION;') is older than 8.2" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo 'PHP: extension_loaded("ffi") is false' >&2; exit 1; }

python3 -I tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-fluid-fittings-capi
lib="$PWD/target/release/libricemath_fluid_fittings_capi.so"
test -f "$lib" || { echo "PHP: $lib was not built" >&2; exit 1; }
mkdir -p target/php

# The replay data is the committed table that the Java replay reads (tests/fixtures).
for table in values.tsv values_f32.tsv; do
  test -s "tests/fixtures/$table" || { echo "PHP: tests/fixtures/$table is missing" >&2; exit 1; }
done

while IFS= read -r file; do
  php -l "$file" >/dev/null
done < <(find php/src php/tests -name '*.php' | sort)

# The coverage test must fail and name a function that has no call and no reason.
rm -rf target/php/headers
mkdir -p target/php/headers
cp capi/include/*.h target/php/headers/
printf 'int32_t rm_fluidfittings_made_up_bulk_call(double x);\n' >> target/php/headers/ricemath_fluidfittings.h
if php -d ffi.enable=1 php/tests/coverage_test.php target/php/headers >target/php/coverage_negative.txt 2>&1; then
  echo "PHP: the coverage test passed with a function that has no call" >&2; exit 1
fi
grep -q 'rm_fluidfittings_made_up_bulk_call' target/php/coverage_negative.txt \
  || { echo "PHP: the coverage test did not name the function" >&2; exit 1; }

export RICEMATH_FLUID_FITTINGS_LIB="$lib"
for test in coverage replay errors loader page; do
  php -d ffi.enable=1 "php/tests/${test}_test.php"
done
echo "PHP: gate ok"
