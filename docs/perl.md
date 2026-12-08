# Perl binding

## Status

`Math::RiceMath::FluidFittings` version 0.1.1 is not on CPAN. The distribution is
in `perl/` and has not been published. It needs Perl 5.20 or later.

## Why this route

The binding uses FFI::Platypus 2.00 or later to call the shared C library from
`capi/`. FFI::Platypus is its only runtime dependency. There is no Perl formula
implementation or compiled Perl extension. Calls return the same result bits as
the Rust core, including the `_f32` forms. See [the C API](c-api.md).

## Setup

Build the C library and run from the checkout root:

```sh
cargo build --offline --locked --release -j 2 -p ricemath-fluid-fittings-capi
PERL5LIB=perl/lib perl perl/examples/example.pl
```

Install FFI::Platypus 2.00 or later first. Tests also need Test2::V0.
If these modules are installed in a local Perl library, include that directory in
`PERL5LIB` along with `perl/lib`.

The loader uses `RICEMATH_FLUID_FITTINGS_LIB` when set. Otherwise it looks for
`target/release/libricemath_fluid_fittings_capi.so` relative to the checkout
(`.dylib` on macOS). Use an absolute shared-library path when running an installed
copy, or when running from a different distribution layout. The C shared library
is built separately and is not included in the Perl tarball. A missing file
raises `Math::RiceMath::FluidFittings::Error::LibraryNotFound` on the first call.

## API

Nothing is exported by default. Import the names you use explicitly with
`use Math::RiceMath::FluidFittings qw(cv_to_kv);`, or use fully qualified names.
Every function below takes positional arguments and returns one numeric scalar.
The unsuffixed form computes in f64; its `_f32` twin takes f32 inputs, computes in
f32, and returns that value as a Perl scalar. A failed call throws an error.
The package variable `$Math::RiceMath::FluidFittings::VERSION` is the binding version.

Units: meter and valve diameters in m; fitting lengths in one common unit;
angles in degrees; pressure in Pa; density `rho` in kg/m^3; velocity `v` in m/s;
dynamic viscosity `mu` in Pa s; mass flow `qm` in kg/s. `fd` is the Darcy friction
factor; `re_d` is the pipe Reynolds number; `epsilon` is expansibility;
`kappa` is the isentropic exponent. K, discharge coefficient C, and expansibility
are dimensionless. `d_o` is the meter opening diameter; `rc` is a rounding radius;
`l` is length and `t` is thickness. `dp` is differential pressure, `p1` and `p2`
are upstream and downstream absolute pressures.

`taps` codes: 0 corner, 1 flange, 2 D and D/2. `meter` codes: 0 orifice corner,
1 orifice flange, 2 orifice D and D/2, 3 ISA 1932 nozzle, 4 long radius nozzle,
5 venturi nozzle. Selectors are integers in both precision forms.
Domain checks come from the Rust core. Correlation validity ranges remain the
caller's responsibility; see [PLAN.md](../PLAN.md).

| Function (f64 / f32) | Arguments in order | Result |
|---|---|---|
| `change_k_basis` / `change_k_basis_f32` | k1, d1, d2 | Returns K on the new diameter basis d2. |
| `pressure_drop` / `pressure_drop_f32` | k, rho, v | Returns pressure drop in Pa from K, density and velocity. |
| `k_from_pressure_drop` / `k_from_pressure_drop_f32` | dp, rho, v | Returns K from pressure drop, density and velocity. |
| `bend_rounded` / `bend_rounded_f32` | d, rc, angle, fd | Returns dimensionless K for the bend rounded correlation. |
| `bend_miter` / `bend_miter_f32` | angle | Returns dimensionless K for the bend miter correlation. |
| `contraction_sudden` / `contraction_sudden_f32` | d1, d2 | Returns dimensionless K for the contraction sudden correlation. |
| `contraction_rounded` / `contraction_rounded_f32` | d1, d2, rc | Returns dimensionless K for the contraction rounded correlation. |
| `contraction_conical` / `contraction_conical_f32` | d1, d2, angle, fd | Returns dimensionless K for the contraction conical correlation. |
| `contraction_beveled` / `contraction_beveled_f32` | d1, d2, l, angle | Returns dimensionless K for the contraction beveled correlation. |
| `diffuser_conical` / `diffuser_conical_f32` | d1, d2, angle, fd | Returns dimensionless K for the diffuser conical correlation. |
| `diffuser_curved` / `diffuser_curved_f32` | d1, d2, l | Returns dimensionless K for the diffuser curved correlation. |
| `diffuser_pipe_reducer` / `diffuser_pipe_reducer_f32` | d1, d2, l, fd1, fd2 | Returns dimensionless K for the diffuser pipe reducer correlation. |
| `entrance_sharp` / `entrance_sharp_f32` | none | Returns sharp entrance K. |
| `entrance_rounded` / `entrance_rounded_f32` | d, rc | Returns dimensionless K for the entrance rounded correlation. |
| `entrance_angled` / `entrance_angled_f32` | angle | Returns dimensionless K for the entrance angled correlation. |
| `entrance_beveled` / `entrance_beveled_f32` | d, l, angle | Returns dimensionless K for the entrance beveled correlation. |
| `entrance_beveled_orifice` / `entrance_beveled_orifice_f32` | d, d_o, l, angle | Returns dimensionless K for the entrance beveled orifice correlation. |
| `entrance_distance` / `entrance_distance_f32` | d, t | Returns dimensionless K for the entrance distance correlation. |
| `exit_normal` / `exit_normal_f32` | none | Returns normal exit K. |
| `expansion_sudden` / `expansion_sudden_f32` | d1, d2 | Returns dimensionless K of a sudden expansion. |
| `isa_1932_nozzle_coefficient` / `isa_1932_nozzle_coefficient_f32` | d, d_o, re_d | Returns the discharge coefficient C of an ISA 1932 nozzle. |
| `long_radius_nozzle_coefficient` / `long_radius_nozzle_coefficient_f32` | d, d_o, re_d | Returns the discharge coefficient C of a long radius nozzle. |
| `venturi_nozzle_coefficient` / `venturi_nozzle_coefficient_f32` | d, d_o | Returns the discharge coefficient C of a venturi nozzle. |
| `nozzle_expansibility` / `nozzle_expansibility_f32` | d, d_o, p1, p2, kappa | Returns the expansibility epsilon of a nozzle. |
| `orifice_coefficient` / `orifice_coefficient_f32` | d, d_o, re_d, taps | Returns the discharge coefficient C of an orifice plate. `taps` is 0 (corner), 1 (flange) or 2 (D and D/2). |
| `orifice_expansibility` / `orifice_expansibility_f32` | d, d_o, p1, p2, kappa | Returns the expansibility epsilon of an orifice plate. |
| `orifice_pressure_loss` / `orifice_pressure_loss_f32` | d, d_o, c, dp | Returns the permanent pressure loss of an orifice plate in Pa. |
| `orifice_loss_coefficient` / `orifice_loss_coefficient_f32` | d, d_o, c | Returns the dimensionless loss coefficient K of an orifice plate. |
| `orifice_quarter_circle_coefficient` / `orifice_quarter_circle_coefficient_f32` | d, d_o | Returns the discharge coefficient C of a quarter-circle orifice. |
| `orifice_coefficient_from_loss` / `orifice_coefficient_from_loss_f32` | d, d_o, k | Returns the discharge coefficient C of an orifice plate from its loss coefficient K. |
| `mass_flow` / `mass_flow_f32` | meter, d, d_o, dp, rho, mu, epsilon | Mass flow in kg/s for the selected meter. |
| `differential_pressure` / `differential_pressure_f32` | meter, d, d_o, qm, rho, mu, epsilon | Returns the differential pressure in Pa for a mass flow and a meter code. |
| `cv_to_kv` / `cv_to_kv_f32` | cv | Kv in m^3/h from Cv. |
| `kv_to_cv` / `kv_to_cv_f32` | kv | Cv in US gal/min from Kv. |
| `k_to_kv` / `k_to_kv_f32` | k, d | Kv in m^3/h from K and diameter d (m). |
| `kv_to_k` / `kv_to_k_f32` | kv, d | Dimensionless K from Kv and diameter d (m). |
| `k_to_cv` / `k_to_cv_f32` | k, d | Cv in US gal/min from K and diameter d (m). |
| `cv_to_k` / `cv_to_k_f32` | cv, d | Dimensionless K from Cv and diameter d (m). |

## Errors

Native failures throw subclasses of `Math::RiceMath::FluidFittings::Error`.
Catch with `eval`, preserve `$@` immediately, and check `->isa` before using the
error accessors, as the example does. A wrong argument count throws a plain
Carp error rather than a native error object.

| Subclass suffix | C kind | Meaning |
|---|---|---|
| `InvalidInput` | 1 | An argument is outside its domain. |
| `NoValue` | 2 | The result is not finite in the chosen precision. |
| `NoConvergence` | 3 | The flow iteration did not converge. |
| `NullPointer` | 4 | A required native pointer is null. |
| `Panic` | 5 | The native call panicked. |
| `UnknownError` | other | An unknown native status. |
| `LibraryNotFound` | none | The shared-library file was not found. |

Native error accessors are `status`, `kind`, `kind_name`, `position` (zero based,
or `undef` when there is no argument), `field`, `reason`, and `message`.
`expected`, `found`, `index`, `expected_value`, and `found_value` return `undef`
unless the C detail sets the corresponding bit. Each call owns its detail;
later calls do not overwrite an earlier error. `LibraryNotFound` provides a
`message` with the explicit path and fallback path; it has no native detail.
Stringifying an error gives its message.

## Lint and tests

Run `tools/gate.sh` from the repository root. The Perl gate steps are:

- `perl -c` for modules, tests, scripts and Makefile.PL, then `podchecker` for modules.
- `perlcritic` at severity 3 with `perl/.perlcriticrc`.
- `perltidy --profile=perl/.perltidyrc -st` compared with each source file.
- Build the release C library and native fixture results, then `prove -I perl/lib -r perl/t`.

The gate skips optional tools when absent and skips Perl tests with a reason if
FFI::Platypus or Test2::V0 is missing. The full successful gate ends in `GATE GREEN`.
A lint exception has the syntax `## no critic (Policy::Name) -- reason` and must
name a policy and explain the reason.

`perl/t/10-replay.t` replays the fixtures against the Rust result bits and error
details. `perl/t/20-docs.t` checks every exported name, the embedded script, and
each output line below. `perl/t/21-dist.t` copies the distribution to a temporary
directory outside the checkout and runs `perl Makefile.PL`, `make distcheck`, and
`make dist`. It checks the tarball and leaves no build products in the checkout;
it skips with a reason when `make` is unavailable. Nothing is uploaded to CPAN.

## Example

Run `PERL5LIB=perl/lib perl perl/examples/example.pl` from the checkout root after
setup. The script makes five typical calls across different modules and catches
one invalid-input error.

```perl
package main;
use strict;
use warnings;
use Carp                          qw(croak);
use Math::RiceMath::FluidFittings qw(cv_to_kv expansion_sudden pressure_drop_f32
    orifice_coefficient mass_flow k_to_kv);

printf "cv_to_kv(10) = %.12g\n",                     cv_to_kv(10);
printf "expansion_sudden(0.05, 0.1) = %.12g\n",      expansion_sudden( 0.05, 0.1 );
printf "pressure_drop_f32(2, 1000, 3) = %.12g Pa\n", pressure_drop_f32( 2, 1000, 3 );
printf "orifice_coefficient = %.12g\n",              orifice_coefficient( 0.1, 0.05, 100_000, 0 );
printf "mass_flow = %.12g kg/s\n",                   mass_flow( 0, 0.1, 0.05, 100, 1000, 0.001, 1 );

my $ok = eval { k_to_kv( -1, 0.1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    croak $error
        if !ref $error || !$error->isa('Math::RiceMath::FluidFittings::Error::InvalidInput');
    printf "k_to_kv(-1, 0.1): status=%d kind=%s position=%d field=%s\n",
        $error->status, $error->kind_name, $error->position, $error->field;
    printf "reason=%s\n", $error->reason;
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
cv_to_kv(10) = 8.64977655442
expansion_sudden(0.05, 0.1) = 0.5625
pressure_drop_f32(2, 1000, 3) = 9000 Pa
orifice_coefficient = 0.606873163265
mass_flow = 0.564363239934 kg/s
k_to_kv(-1, 0.1): status=257 kind=invalid_input position=0 field=k
reason=must be finite and greater than 0
```
