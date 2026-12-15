#!/usr/bin/env bash
set -euo pipefail
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
R=$PWD
B=$(mktemp -d)
U=$(mktemp -d)
cp -R perl/. "$B/"
cd "$B"
perl Makefile.PL >/dev/null
make distcheck 2>&1 | tail -3
make dist >/dev/null
make distmeta >/dev/null
tar -xzf Math-RiceMath-FluidFittings-v0.1.1.tar.gz -C "$U"
cd "$U/Math-RiceMath-FluidFittings-v0.1.1"
perl Makefile.PL >/dev/null
RICEMATH_FLUIDFITTINGS_LIB="$R/target/release/libricemath_fluid_fittings_capi.so" make test 2>&1 | tail -12
grep -E '"(author|bugtracker|homepage|repository)"' META.json | head
for t in perltidy perlcritic; do :; done
cd "$R"
perltidy --profile=perl/.perltidyrc -st perl/lib/Math/RiceMath/FluidFittings/FFI.pm | diff -u perl/lib/Math/RiceMath/FluidFittings/FFI.pm - || true
for f in perl/t/*.t perl/Makefile.PL perl/lib/Math/RiceMath/FluidFittings/FFI.pm; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -q "$f" - || echo "TIDY DIFF $f"
  perlcritic --profile perl/.perlcriticrc "$f" || true
done
