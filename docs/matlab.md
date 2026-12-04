# MATLAB and Octave functions

## Status

The functions are not published. The Octave package is a local, platform-specific
binary package: build it for the Octave ABI and operating system that will use it.
No File Exchange upload is made. Octave 8 or later is required.
The binding calls the C library through one MEX gateway.

## Build with Octave

From the checkout root, run the same build commands as the gate:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fluid-fittings-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_fittings_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidfittings_mex.mex
```

In Octave, use these commands to use the checkout and build the package:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/pkg');
out_dir = tempname();
archive = build_pkg(out_dir, which('ricemath_fluidfittings_mex'));
pkg('install', '-local', archive);
```

In a fresh Octave session, load the installed package:

```octave
pkg load ricemath-fluidfittings
ricemath.fluidfittings.version()
```

`build_pkg(out_dir, mex_file)` stages the wrapper, namespace, gateway sources,
MEX binary, DESCRIPTION, generated INDEX and both licences below `out_dir`.
It writes `ricemath-fluidfittings-0.1.0.tar.gz` there and removes its staging folder.
Choose an output directory outside the checkout. The tarball includes `COPYING`
(the MIT licence) as required by Octave, plus `LICENSE-MIT` and `LICENSE-APACHE`.
The INDEX comes from `python3 -I tools/matlab/gen_mex.py --list`.

## Build with MATLAB

Build the Rust C library as above. On Linux, in MATLAB from the checkout root:

```octave
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_fluid_fittings_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_fluidfittings_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Other platforms need their native C library filename and linker options.
The gate does not run MATLAB: no MATLAB licence is available to it. Per D54,
MATLAB `checkcode` is an owner step. The Octave tarball is for Octave only.

## API

Every calculation returns a full real numeric array. Inputs must be full real
`double` or `single` arrays. Compatible dimensions broadcast, including scalars;
incompatible dimensions fail. If any argument is `single`, all arguments are
converted to single and the C `_f32` export runs; otherwise the f64 export runs.
Argument-free `entrance_sharp()` and `exit_normal()` return double; cast their
result with `single(...)` when needed. Empty compatible inputs return empty arrays.
Use SI units for meter and valve calls: metres, Pa, kg/m³, Pa s, kg/s;
angles use degrees. Fitting lengths use a common unit. See [the C API](c-api.md)
and [the formula specifications](../spec/) for input domains and validity ranges.

The C column gives the double export; `_f32` means append that suffix to it.
`out` and `detail` are handled by the gateway and are absent from MATLAB arguments.
The result column describes the numeric value, except for the two query functions.

| C export | MATLAB call | Arguments in order | Result |
|---|---|---|---|
| `rm_fluidfittings_bend_miter` / `_f32` | `ricemath.fluidfittings.bend_miter(angle)` | angle |  dimensionless K. The angle is in degrees |
| `rm_fluidfittings_bend_rounded` / `_f32` | `ricemath.fluidfittings.bend_rounded(d, rc, angle, fd)` | d, rc, angle, fd |  dimensionless K. The angle is in degrees |
| `rm_fluidfittings_change_k_basis` / `_f32` | `ricemath.fluidfittings.change_k_basis(k1, d1, d2)` | k1, d1, d2 |  dimensionless K |
| `rm_fluidfittings_contraction_beveled` / `_f32` | `ricemath.fluidfittings.contraction_beveled(d1, d2, l, angle)` | d1, d2, l, angle |  dimensionless K |
| `rm_fluidfittings_contraction_conical` / `_f32` | `ricemath.fluidfittings.contraction_conical(d1, d2, angle, fd)` | d1, d2, angle, fd |  dimensionless K. The angle is in degrees |
| `rm_fluidfittings_contraction_rounded` / `_f32` | `ricemath.fluidfittings.contraction_rounded(d1, d2, rc)` | d1, d2, rc |  dimensionless K |
| `rm_fluidfittings_contraction_sudden` / `_f32` | `ricemath.fluidfittings.contraction_sudden(d1, d2)` | d1, d2 |  dimensionless K |
| `rm_fluidfittings_cv_to_k` / `_f32` | `ricemath.fluidfittings.cv_to_k(cv, d)` | cv, d |  dimensionless K |
| `rm_fluidfittings_cv_to_kv` / `_f32` | `ricemath.fluidfittings.cv_to_kv(cv)` | cv |  m^3/h |
| `rm_fluidfittings_differential_pressure` / `_f32` | `ricemath.fluidfittings.differential_pressure(meter, d, d_o, qm, rho, mu, epsilon)` | meter, d, d_o, qm, rho, mu, epsilon |  Pa. `meter` is 0 to 5 (`RM_FLUIDFITTINGS_METER_*`) |
| `rm_fluidfittings_diffuser_conical` / `_f32` | `ricemath.fluidfittings.diffuser_conical(d1, d2, angle, fd)` | d1, d2, angle, fd |  dimensionless K. The angle is in degrees |
| `rm_fluidfittings_diffuser_curved` / `_f32` | `ricemath.fluidfittings.diffuser_curved(d1, d2, l)` | d1, d2, l |  dimensionless K |
| `rm_fluidfittings_diffuser_pipe_reducer` / `_f32` | `ricemath.fluidfittings.diffuser_pipe_reducer(d1, d2, l, fd1, fd2)` | d1, d2, l, fd1, fd2 |  dimensionless K |
| `rm_fluidfittings_entrance_angled` / `_f32` | `ricemath.fluidfittings.entrance_angled(angle)` | angle |  dimensionless K. The angle is in degrees |
| `rm_fluidfittings_entrance_beveled` / `_f32` | `ricemath.fluidfittings.entrance_beveled(d, l, angle)` | d, l, angle |  dimensionless K. The angle is in degrees |
| `rm_fluidfittings_entrance_beveled_orifice` / `_f32` | `ricemath.fluidfittings.entrance_beveled_orifice(d, d_o, l, angle)` | d, d_o, l, angle |  dimensionless K |
| `rm_fluidfittings_entrance_distance` / `_f32` | `ricemath.fluidfittings.entrance_distance(d, t)` | d, t |  dimensionless K |
| `rm_fluidfittings_entrance_rounded` / `_f32` | `ricemath.fluidfittings.entrance_rounded(d, rc)` | d, rc |  dimensionless K |
| `rm_fluidfittings_entrance_sharp` / `_f32` | `ricemath.fluidfittings.entrance_sharp()` | none |  dimensionless K |
| `rm_fluidfittings_exit_normal` / `_f32` | `ricemath.fluidfittings.exit_normal()` | none |  dimensionless K |
| `rm_fluidfittings_expansion_sudden` / `_f32` | `ricemath.fluidfittings.expansion_sudden(d1, d2)` | d1, d2 |  dimensionless K |
| gateway enumeration (no C export) | `ricemath.fluidfittings.functions()` | none | cell column of names |
| `rm_fluidfittings_isa_1932_nozzle_coefficient` / `_f32` | `ricemath.fluidfittings.isa_1932_nozzle_coefficient(d, d_o, re_d)` | d, d_o, re_d |  dimensionless C |
| `rm_fluidfittings_k_from_pressure_drop` / `_f32` | `ricemath.fluidfittings.k_from_pressure_drop(dp, rho, v)` | dp, rho, v |  dimensionless K |
| `rm_fluidfittings_k_to_cv` / `_f32` | `ricemath.fluidfittings.k_to_cv(k, d)` | k, d |  US gal/min |
| `rm_fluidfittings_k_to_kv` / `_f32` | `ricemath.fluidfittings.k_to_kv(k, d)` | k, d |  m^3/h |
| `rm_fluidfittings_kv_to_cv` / `_f32` | `ricemath.fluidfittings.kv_to_cv(kv)` | kv |  US gal/min |
| `rm_fluidfittings_kv_to_k` / `_f32` | `ricemath.fluidfittings.kv_to_k(kv, d)` | kv, d |  dimensionless K |
| `rm_fluidfittings_long_radius_nozzle_coefficient` / `_f32` | `ricemath.fluidfittings.long_radius_nozzle_coefficient(d, d_o, re_d)` | d, d_o, re_d |  dimensionless C |
| `rm_fluidfittings_mass_flow` / `_f32` | `ricemath.fluidfittings.mass_flow(meter, d, d_o, dp, rho, mu, epsilon)` | meter, d, d_o, dp, rho, mu, epsilon |  kg/s. `meter` is 0 to 5 (`RM_FLUIDFITTINGS_METER_*`) |
| `rm_fluidfittings_nozzle_expansibility` / `_f32` | `ricemath.fluidfittings.nozzle_expansibility(d, d_o, p1, p2, kappa)` | d, d_o, p1, p2, kappa |  dimensionless epsilon |
| `rm_fluidfittings_orifice_coefficient` / `_f32` | `ricemath.fluidfittings.orifice_coefficient(d, d_o, re_d, taps)` | d, d_o, re_d, taps |  dimensionless C. `taps` is 0 (corner), 1 (flange) or 2 (D and D/2) |
| `rm_fluidfittings_orifice_coefficient_from_loss` / `_f32` | `ricemath.fluidfittings.orifice_coefficient_from_loss(d, d_o, k)` | d, d_o, k |  dimensionless C |
| `rm_fluidfittings_orifice_expansibility` / `_f32` | `ricemath.fluidfittings.orifice_expansibility(d, d_o, p1, p2, kappa)` | d, d_o, p1, p2, kappa |  dimensionless epsilon |
| `rm_fluidfittings_orifice_loss_coefficient` / `_f32` | `ricemath.fluidfittings.orifice_loss_coefficient(d, d_o, c)` | d, d_o, c |  dimensionless K |
| `rm_fluidfittings_orifice_pressure_loss` / `_f32` | `ricemath.fluidfittings.orifice_pressure_loss(d, d_o, c, dp)` | d, d_o, c, dp |  Pa |
| `rm_fluidfittings_orifice_quarter_circle_coefficient` / `_f32` | `ricemath.fluidfittings.orifice_quarter_circle_coefficient(d, d_o)` | d, d_o |  dimensionless C |
| `rm_fluidfittings_pressure_drop` / `_f32` | `ricemath.fluidfittings.pressure_drop(k, rho, v)` | k, rho, v |  Pa |
| `rm_fluidfittings_venturi_nozzle_coefficient` / `_f32` | `ricemath.fluidfittings.venturi_nozzle_coefficient(d, d_o)` | d, d_o |  dimensionless C |
| `rm_fluidfittings_version` | `ricemath.fluidfittings.version()` | none | version character vector |

`taps` is 0 for corner, 1 for flange, 2 for D and D/2.
`meter` is 0, 1 or 2 for an orifice with those taps; 3 for ISA 1932,
4 for long radius, 5 for Venturi nozzle. Pass selectors as double or single
integer-valued arrays, subject to the same broadcasting rules.

There are two output forms:

- `result = ricemath.fluidfittings.k_to_kv(k, d)` throws on a C error.
- `[result, err] = ricemath.fluidfittings.k_to_kv(k, d)` returns `err = []`
  on success, or `result = []` and an error struct on a C failure. A failed
  element discards the whole result array.

The error struct fields are `status` (C status), `kind_name`, `field` (core input
name), `reason` and `message`. When the C detail sets them, `expected`, `found`,
`index`, `expected_value` and `found_value` are also present. Integer detail
values use uint64. This version's core errors do not set optional detail fields.
The status is `kind + 256 * (position + 1)` for a named C argument, whose
position is zero-based; otherwise it is the kind alone.

Thrown identifiers are `ricemath:fluidfittings:invalid_input`,
`ricemath:fluidfittings:no_value`, `ricemath:fluidfittings:no_convergence`,
`ricemath:fluidfittings:null_pointer`, `ricemath:fluidfittings:panic`, and
`ricemath:fluidfittings:unknown_error` (unknown C kinds use `unknown`).
Wrapper and gateway validation errors, including wrong types, selectors or
argument counts, throw even with two outputs. Dimension errors come from
Octave/MATLAB broadcasting and may have host-specific identifiers.

## Bits

There is no formula in the binding. Each element calls the Rust core via C,
with the selected precision and its result bits. Broadcasting and mixed precision
conversion happen before that call. The fixture replay compares packed bits,
status codes, and error detail fields against native Rust results for every row.
This checks numerical implementation against the fixtures; it does not establish
measurement accuracy or standard compliance.

## Lint and tests

Run `tools/gate.sh` from the checkout root. Its MATLAB steps check generated files
with `tools/matlab/gen_mex.py --check`, run miss_hit `mh_style`, `mh_lint` and
`mh_metric`, lint the C gateway with the available C tools, build the MEX, and
run every `matlab/tests/test_*.m` through `matlab/tests/run_tests.m`.
The replay uses the native `fixture_results` output and generated fixtures.
The documentation tests compare this example's source and output, report the
first changed output line, and require every `--list` function in the API table.
The package test builds, installs, loads, calls and uninstalls the tarball in a
separate Octave process with a temporary prefix and package list, then cleans up.
The Octave tests must finish within one minute.

MATLAB lint exceptions use only
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`. This row adds no lint exception.
Missing optional tools are reported by the gate as SKIPPED.

## Example

After adding the checkout paths above, evaluate
`eval(fileread('matlab/examples/example.m'))` from the checkout root.
`matlab/tests/test_docs.m` checks the following script and its printed output.

```matlab
% Typical fitting and meter calls, including the two-output error form.
% Copyright (c) 2026 Kevin J. Rice
fprintf('cv_to_kv(10) = %.12g\n', ricemath.fluidfittings.cv_to_kv(10));
k = ricemath.fluidfittings.expansion_sudden(0.05, 0.1);
fprintf('expansion_sudden(0.05, 0.1) = %.12g\n', k);
fprintf('pressure_drop = %.12g Pa\n', ricemath.fluidfittings.pressure_drop(k, 1000, 2));
fprintf('orifice_coefficient = %.12g\n', ...
        ricemath.fluidfittings.orifice_coefficient(0.1, 0.05, 1e5, 0));
fprintf('mass_flow = %.12g kg/s\n', ...
        ricemath.fluidfittings.mass_flow(0, 0.1, 0.05, 100, 1000, 0.001, 1));
[result, fault] = ricemath.fluidfittings.k_to_kv(-1, 0.1);
fprintf('k_to_kv(-1, 0.1): status=%.12g kind=%s field=%s\n', ...
        fault.status, fault.kind_name, fault.field);
fprintf('reason=%s\n', fault.reason);
```

<!-- expected output of matlab/examples/example.m -->
```text
cv_to_kv(10) = 8.64977655442
expansion_sudden(0.05, 0.1) = 0.5625
pressure_drop = 1125 Pa
orifice_coefficient = 0.606873163265
mass_flow = 0.564363239934 kg/s
k_to_kv(-1, 0.1): status=257 kind=invalid_input field=k
reason=must be finite and greater than 0
```
