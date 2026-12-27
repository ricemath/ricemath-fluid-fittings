# C library, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/cobol/README.md)

This library is a set of small calculations for pipes. Water, oil, air and other fluids flow through pipes. A pipe is not always straight and smooth. It has bends, valves, and places where it gets wider or narrower. Each of these parts takes some pressure away from the flow. This library tells you how much. A plant designer, a plumber or a student uses it to choose a pump or a pipe size. For example, you have a bend with a known turn angle and radius, and you want to know how much pressure it takes. You call `bend_rounded` with the pipe size, the radius and the angle, and it gives you a number that you use in your pressure sum. The library also helps you read a flow meter. You give it the pressure difference that the meter shows, and it gives you the flow.

The C library has one function for each of these calculations, in double precision (`double`) and in single precision (`float`). It has a static library, a shared library and one header. The header also works in C++.

## Install

The C library is in no package registry. To build it from a checkout, you need a Rust toolchain and a C compiler.

```sh
cargo build --release -p ricemath-fluid-fittings-capi
```

This makes `target/release/libricemath_fluid_fittings_capi.a` (static) and `target/release/libricemath_fluid_fittings_capi.so` (shared) on Linux. The header is `capi/include/ricemath_fluidfittings.h`. The library version is 0.1.2. The header needs a C99 compiler. Add this line to your program:

```c
#include "ricemath_fluidfittings.h"
```

Compile and link with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_fluid_fittings_capi.a -ldl -lpthread -lm
```

Compile and link with the shared library. Set `LD_LIBRARY_PATH` to run the program:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_fluid_fittings_capi -lm
LD_LIBRARY_PATH=target/release ./a.out
```

## Prebuilt archives

Get the archives from [GitHub Releases](https://github.com/ricemath/ricemath-fluid-fittings/releases).
A `v<version>` or `c-v<version>` tag starts the release workflow.
The tag version must match the root and C library `Cargo.toml` versions.
A manual workflow run builds artifacts only.

Each archive has the name `ricemath-fluid-fittings-capi-<version>-<target>.tar.gz`.
The Windows archive has the name `ricemath-fluid-fittings-capi-<version>-<target>.zip`.

| Target | System | Libraries |
|---|---|---|
| `x86_64-unknown-linux-gnu` | Linux, Intel or AMD 64-bit, glibc | `.so` and `.a` |
| `aarch64-unknown-linux-gnu` | Linux, Arm 64-bit, glibc | `.so` and `.a` |
| `x86_64-apple-darwin` | macOS, Intel 64-bit | `.dylib` and `.a` |
| `aarch64-apple-darwin` | macOS, Apple silicon | `.dylib` and `.a` |
| `x86_64-pc-windows-msvc` | Windows, Intel or AMD 64-bit, MSVC | `.dll` and `.dll.lib`; static `.lib` when produced |

Archives for a fixed processor level add `-<level>` after the target, for example
`ricemath-fluid-fittings-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3.tar.gz`.
The normal archive is first in the table and is the recommended one. It runs on every processor of its target.

| Archive | Target | Level | Use |
|---|---|---|---|
| `ricemath-fluid-fittings-capi-<version>-<target>` | all 6 targets above, including `aarch64-pc-windows-msvc` (Windows, Arm 64-bit) | baseline | Normal and recommended |
| `...-x86_64-unknown-linux-gnu-x86-64-v3` | `x86_64-unknown-linux-gnu` | `x86-64-v3` | Processors with AVX2, BMI2 and FMA |
| `...-x86_64-unknown-linux-gnu-x86-64-v4` | `x86_64-unknown-linux-gnu` | `x86-64-v4` | Processors with AVX-512 |
| `...-x86_64-pc-windows-msvc-x86-64-v3` | `x86_64-pc-windows-msvc` | `x86-64-v3` | Processors with AVX2, BMI2 and FMA |
| `...-x86_64-pc-windows-msvc-x86-64-v4` | `x86_64-pc-windows-msvc` | `x86-64-v4` | Processors with AVX-512 |

The level builds use `-C target-feature=-fma`, so the results have the same bits as the baseline build.
The release replays the reference results on each level library. If the build machine has no AVX-512, the `x86-64-v4` archive
is built and not run, and the release text says so.
To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`; it lists `x86-64-v3 (supported, searched)` and the like.
A program stops on a processor below the level of its archive.

Each archive contains `include/ricemath_fluidfittings.h`, the libraries in `lib/`, and `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.
The `.dll.lib` file is the import library for the Windows DLL.
Use a system runtime compatible with Ubuntu 24.04 or macOS 15 for those archives.

Download all ten archives and `SHA256SUMS.txt` from the same release.
Run this command in the download folder with GNU `sha256sum`:

```sh
sha256sum -c SHA256SUMS.txt
```

Each archive must show `OK`.
Extract the archive for your target after the check passes.
Use its `include/` and `lib/` paths when you compile and link your program.

## Quick start

This program gets a result. Save it as `prog.c`:

```c
#include "ricemath_fluidfittings.h"
#include <stdio.h>

int main(void) {
    double out = 0.0;
    int32_t code = rm_fluidfittings_cv_to_k(10.0, 0.05, &out, NULL);
    if (code == 0) { printf("cv_to_k(10, 0.05) = %.15g\n", out); }
    code = rm_fluidfittings_expansion_sudden(0.05, 0.1, &out, NULL);
    if (code == 0) { printf("expansion_sudden(0.05, 0.1) = %.15g\n", out); }
    return 0;
}
```

It prints:

```text
cv_to_k(10, 0.05) = 133.56264158929
expansion_sudden(0.05, 0.1) = 0.5625
```

This program shows an error. A call with a bad input returns a status that is not 0 and fills `detail`:

```c
#include "ricemath_fluidfittings.h"
#include <stdio.h>

int main(void) {
    double out = 0.0;
    rm_fluidfittings_error_detail d;
    int32_t code = rm_fluidfittings_k_to_cv(-1.0, 0.1, &out, &d);
    printf("code=%d kind=%d name=%s argument=%d\n", (int)code,
           (int)rm_fluidfittings_error_kind(code), rm_fluidfittings_error_kind_name(code), (int)(code / 256 - 1));
    printf("field=%s reason=%s\n", d.field, d.reason);
    return 0;
}
```

It prints:

```text
code=257 kind=1 name=invalid_input argument=0
field=k reason=must be finite and greater than 0
```

## Functions

The name of the double function is `rm_fluidfittings_<function>`. The name of the single precision function is `rm_fluidfittings_<function>_f32`.
The arguments are the inputs in the order of the tables below, then `out`, then `detail`.

| Group | Functions |
|---|---|
| Valve ratings | [`rm_fluidfittings_cv_to_kv`](#cv_to_kv), [`rm_fluidfittings_kv_to_cv`](#kv_to_cv), [`rm_fluidfittings_k_to_kv`](#k_to_kv), [`rm_fluidfittings_kv_to_k`](#kv_to_k), [`rm_fluidfittings_k_to_cv`](#k_to_cv), [`rm_fluidfittings_cv_to_k`](#cv_to_k) Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md) for `cv_to_kv`, `k_to_kv`, `kv_to_cv`, `kv_to_k`. |
| Pressure drop and basis | [`rm_fluidfittings_change_k_basis`](#change_k_basis), [`rm_fluidfittings_pressure_drop`](#pressure_drop), [`rm_fluidfittings_k_from_pressure_drop`](#k_from_pressure_drop) |
| Changes of pipe size | [`rm_fluidfittings_expansion_sudden`](#expansion_sudden), [`rm_fluidfittings_contraction_sudden`](#contraction_sudden), [`rm_fluidfittings_contraction_rounded`](#contraction_rounded), [`rm_fluidfittings_contraction_conical`](#contraction_conical), [`rm_fluidfittings_contraction_beveled`](#contraction_beveled), [`rm_fluidfittings_diffuser_conical`](#diffuser_conical), [`rm_fluidfittings_diffuser_curved`](#diffuser_curved), [`rm_fluidfittings_diffuser_pipe_reducer`](#diffuser_pipe_reducer) |
| Entrances and exits | [`rm_fluidfittings_entrance_sharp`](#entrance_sharp), [`rm_fluidfittings_entrance_rounded`](#entrance_rounded), [`rm_fluidfittings_entrance_angled`](#entrance_angled), [`rm_fluidfittings_entrance_beveled`](#entrance_beveled), [`rm_fluidfittings_entrance_beveled_orifice`](#entrance_beveled_orifice), [`rm_fluidfittings_entrance_distance`](#entrance_distance), [`rm_fluidfittings_exit_normal`](#exit_normal) |
| Bends | [`rm_fluidfittings_bend_rounded`](#bend_rounded), [`rm_fluidfittings_bend_miter`](#bend_miter) |
| Orifice plates | [`rm_fluidfittings_orifice_coefficient`](#orifice_coefficient), [`rm_fluidfittings_orifice_expansibility`](#orifice_expansibility), [`rm_fluidfittings_orifice_pressure_loss`](#orifice_pressure_loss), [`rm_fluidfittings_orifice_loss_coefficient`](#orifice_loss_coefficient), [`rm_fluidfittings_orifice_quarter_circle_coefficient`](#orifice_quarter_circle_coefficient), [`rm_fluidfittings_orifice_coefficient_from_loss`](#orifice_coefficient_from_loss) Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md) for `orifice_quarter_circle_coefficient`. |
| Nozzles | [`rm_fluidfittings_isa_1932_nozzle_coefficient`](#isa_1932_nozzle_coefficient), [`rm_fluidfittings_long_radius_nozzle_coefficient`](#long_radius_nozzle_coefficient), [`rm_fluidfittings_venturi_nozzle_coefficient`](#venturi_nozzle_coefficient), [`rm_fluidfittings_nozzle_expansibility`](#nozzle_expansibility) Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md) for `isa_1932_nozzle_coefficient`, `long_radius_nozzle_coefficient`, `venturi_nozzle_coefficient`. |
| Flow through a meter | [`rm_fluidfittings_mass_flow`](#mass_flow), [`rm_fluidfittings_differential_pressure`](#differential_pressure) |

### `cv_to_kv`

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). This function gives no value.

- **In plain words:** Changes a US valve rating (Cv) into the metric rating (Kv). You need it when a data sheet gives Cv and your design uses Kv.

- **Call:**

```c
int32_t rm_fluidfittings_cv_to_kv(double cv, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_cv_to_kv_f32(float cv, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cv` | `double` (`float` in the `_f32` form) | US gallons per minute at 1 psi | US flow coefficient | more than 0 |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The metric flow coefficient Kv, in cubic metres per hour at 1 bar. On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. An input is not a finite number (NaN or infinity), or it is outside the range above. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_cv_to_kv(10.0, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_cv_to_kv_f32(10.0f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=8.64977655442302
f32: code=0 out=8.64978
```

- **Method:** Multiplies by a fixed unit factor.

### `kv_to_cv`

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). This function gives no value.

- **In plain words:** Changes a metric valve rating (Kv) into the US rating (Cv). You need it when a data sheet gives Kv and your design uses Cv.

- **Call:**

```c
int32_t rm_fluidfittings_kv_to_cv(double kv, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_kv_to_cv_f32(float kv, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kv` | `double` (`float` in the `_f32` form) | cubic metres per hour at 1 bar | metric flow coefficient | more than 0 |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The US flow coefficient Cv. On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. An input is not a finite number (NaN or infinity), or it is outside the range above. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_kv_to_cv(8.65, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_kv_to_cv_f32(8.65f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=10.0002583252591
f32: code=0 out=10.0003
```

- **Method:** Divides by the same fixed unit factor.

### `k_to_kv`

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). This function gives no value.

- **In plain words:** Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a valve data sheet.

- **Call:**

```c
int32_t rm_fluidfittings_k_to_kv(double k, double d, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_k_to_kv_f32(float k, float d, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` (`float` in the `_f32` form) | no unit | loss coefficient | more than 0 |
| `d` | `double` (`float` in the `_f32` form) | metres | inside diameter of the pipe | more than 0 |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The metric flow coefficient Kv. On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. An input is not a finite number (NaN or infinity), or it is outside the range above. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_k_to_kv(2.5, 0.1, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_k_to_kv_f32(2.5f, 0.1f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=252.893330317466
f32: code=0 out=252.893
```

- **Method:** Uses the link between K, the pipe area and the Kv definition.

### `kv_to_k`

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). This function gives no value.

- **In plain words:** Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. Use it to add the valve to a pipe loss sum.

- **Call:**

```c
int32_t rm_fluidfittings_kv_to_k(double kv, double d, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_kv_to_k_f32(float kv, float d, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kv` | `double` (`float` in the `_f32` form) | cubic metres per hour at 1 bar | metric flow coefficient | more than 0 |
| `d` | `double` (`float` in the `_f32` form) | metres | inside diameter of the pipe | more than 0 |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K (no unit). On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. An input is not a finite number (NaN or infinity), or it is outside the range above. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_kv_to_k(50.0, 0.1, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_kv_to_k_f32(50.0f, 0.1f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=63.955036519059
f32: code=0 out=63.9551
```

- **Method:** Uses the link between K, the pipe area and the Kv definition.

### `k_to_cv`

- **In plain words:** Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a US valve data sheet.

- **Call:**

```c
int32_t rm_fluidfittings_k_to_cv(double k, double d, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_k_to_cv_f32(float k, float d, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` (`float` in the `_f32` form) | no unit | loss coefficient | more than 0 |
| `d` | `double` (`float` in the `_f32` form) | metres | inside diameter of the pipe | more than 0 |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The US flow coefficient Cv. On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. An input is not a finite number (NaN or infinity), or it is outside the range above. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_k_to_cv(2.5, 0.1, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_k_to_cv_f32(2.5f, 0.1f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=292.369784035809
f32: code=0 out=292.37
```

- **Method:** Uses the link between K, the pipe area and the Cv definition.

### `cv_to_k`

- **In plain words:** Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. Use it to add the valve to a pipe loss sum.

- **Call:**

```c
int32_t rm_fluidfittings_cv_to_k(double cv, double d, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_cv_to_k_f32(float cv, float d, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cv` | `double` (`float` in the `_f32` form) | US gallons per minute at 1 psi | US flow coefficient | more than 0 |
| `d` | `double` (`float` in the `_f32` form) | metres | inside diameter of the pipe | more than 0 |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K (no unit). On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. An input is not a finite number (NaN or infinity), or it is outside the range above. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_cv_to_k(50.0, 0.1, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_cv_to_k_f32(50.0f, 0.1f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=85.4800906171456
f32: code=0 out=85.4801
```

- **Method:** Uses the link between K, the pipe area and the Cv definition.

### `change_k_basis`

- **In plain words:** Moves a loss coefficient K from one pipe size to another. You need it when K is given for one pipe and you work with the other pipe.

- **Call:**

```c
int32_t rm_fluidfittings_change_k_basis(double k1, double d1, double d2, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_change_k_basis_f32(float k1, float d1, float d2, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k1` | `double` (`float` in the `_f32` form) | no unit | loss coefficient for the old pipe | 0 or more |
| `d1` | `double` (`float` in the `_f32` form) | any one length unit | old pipe diameter | more than 0 |
| `d2` | `double` (`float` in the `_f32` form) | same unit | new pipe diameter | more than 0 |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K for the new pipe (no unit). On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. `k1` is below 0, a diameter is 0 or less, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_change_k_basis(0.5, 0.1, 0.05, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_change_k_basis_f32(0.5f, 0.1f, 0.05f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.03125
f32: code=0 out=0.03125
```

- **Method:** Multiplies K by the fourth power of the diameter ratio.

### `pressure_drop`

- **In plain words:** Tells you how much pressure a fitting takes from the flow. Use it when you know K, the fluid density and the speed.

- **Call:**

```c
int32_t rm_fluidfittings_pressure_drop(double k, double rho, double v, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_pressure_drop_f32(float k, float rho, float v, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` (`float` in the `_f32` form) | no unit | loss coefficient | 0 or more |
| `rho` | `double` (`float` in the `_f32` form) | kg/m^3 | fluid density | more than 0 |
| `v` | `double` (`float` in the `_f32` form) | m/s | fluid speed in the pipe | any finite number |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The pressure drop in pascals (Pa). On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. `k` is below 0, `rho` is 0 or less, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_pressure_drop(0.5, 998.0, 2.0, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_pressure_drop_f32(0.5f, 998.0f, 2.0f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=998
f32: code=0 out=998
```

- **Method:** Half of K times density times speed squared.

### `k_from_pressure_drop`

- **In plain words:** Tells you the loss coefficient K of a fitting from a pressure drop that you measured. Use it to turn a test result into a K value.

- **Call:**

```c
int32_t rm_fluidfittings_k_from_pressure_drop(double dp, double rho, double v, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_k_from_pressure_drop_f32(float dp, float rho, float v, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dp` | `double` (`float` in the `_f32` form) | Pa | measured pressure drop | 0 or more |
| `rho` | `double` (`float` in the `_f32` form) | kg/m^3 | fluid density | more than 0 |
| `v` | `double` (`float` in the `_f32` form) | m/s | fluid speed | not 0 |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K (no unit). On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. `dp` is below 0, `rho` is 0 or less, `v` is 0, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_k_from_pressure_drop(998.0, 998.0, 2.0, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_k_from_pressure_drop_f32(998.0f, 998.0f, 2.0f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.5
f32: code=0 out=0.5
```

- **Method:** Twice the pressure drop divided by density times speed squared.

### `expansion_sudden`

- **In plain words:** Tells you the loss when a pipe gets wider in one step. You need it when a small pipe ends in a large pipe or a tank.

- **Call:**

```c
int32_t rm_fluidfittings_expansion_sudden(double d1, double d2, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_expansion_sudden_f32(float d1, float d2, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `double` (`float` in the `_f32` form) | any one length unit | small pipe diameter | more than 0 |
| `d2` | `double` (`float` in the `_f32` form) | same unit | large pipe diameter | more than 0 and not less than `d1` |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K (no unit), for the speed in the small pipe. On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. A diameter is 0 or less, `d2` is smaller than `d1`, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_expansion_sudden(0.05, 0.1, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_expansion_sudden_f32(0.05f, 0.1f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.5625
f32: code=0 out=0.5625
```

- **Method:** Borda-Carnot momentum balance.

### `contraction_sudden`

- **In plain words:** Tells you the loss when a pipe gets narrower in one step. You need it when a large pipe or a tank feeds a small pipe.

- **Call:**

```c
int32_t rm_fluidfittings_contraction_sudden(double d1, double d2, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_contraction_sudden_f32(float d1, float d2, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `double` (`float` in the `_f32` form) | any one length unit | large pipe diameter | more than 0 |
| `d2` | `double` (`float` in the `_f32` form) | same unit | small pipe diameter | more than 0 and not more than `d1` |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K (no unit), for the speed in the small pipe. On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. A diameter is 0 or less, `d2` is larger than `d1`, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_contraction_sudden(0.1, 0.05, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_contraction_sudden_f32(0.1f, 0.05f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.49558047845393
f32: code=0 out=0.49558
```

- **Method:** A curve fit of the loss against the diameter ratio.

### `contraction_rounded`

- **In plain words:** Tells you the loss when a pipe gets narrower and the edge is rounded. A rounded edge gives a lower loss than a sharp edge.

- **Call:**

```c
int32_t rm_fluidfittings_contraction_rounded(double d1, double d2, double rc, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_contraction_rounded_f32(float d1, float d2, float rc, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `double` (`float` in the `_f32` form) | any one length unit | large pipe diameter | more than 0 |
| `d2` | `double` (`float` in the `_f32` form) | same unit | small pipe diameter | more than 0 and not more than `d1` |
| `rc` | `double` (`float` in the `_f32` form) | same unit | radius of the rounded edge | from 0 to `d2` |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K (no unit), for the speed in the small pipe. On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. A diameter is 0 or less, `d2` is larger than `d1`, `rc` is below 0 or above `d2`, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_contraction_rounded(0.1, 0.05, 0.01, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_contraction_rounded_f32(0.1f, 0.05f, 0.01f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.0876511145484148
f32: code=0 out=0.0876511
```

- **Method:** A curve fit against the diameter ratio and the edge radius.

### `contraction_conical`

- **In plain words:** Tells you the loss in a tapered reducer, where a pipe narrows along a cone. You need it for a standard reducer fitting.

- **Call:**

```c
int32_t rm_fluidfittings_contraction_conical(double d1, double d2, double angle, double fd, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_contraction_conical_f32(float d1, float d2, float angle, float fd, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `double` (`float` in the `_f32` form) | any one length unit | large pipe diameter | more than 0 |
| `d2` | `double` (`float` in the `_f32` form) | same unit | small pipe diameter | more than 0 and not more than `d1` |
| `angle` | `double` (`float` in the `_f32` form) | degrees | full angle of the cone | more than 0 and up to 180 |
| `fd` | `double` (`float` in the `_f32` form) | no unit | Darcy friction factor that you give | 0 or more |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K (no unit), for the speed in the small pipe. On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. A diameter is 0 or less, `d2` is larger than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_contraction_conical(0.1, 0.05, 30.0, 0.02, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_contraction_conical_f32(0.1f, 0.05f, 30.0f, 0.02f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.0503002770154537
f32: code=0 out=0.0503003
```

- **Method:** A curve fit that uses the cone angle and the friction factor.

### `contraction_beveled`

- **In plain words:** Tells you the loss when a pipe narrows through a short bevel (a sloped cut). You need it when the step has a sloped edge.

- **Call:**

```c
int32_t rm_fluidfittings_contraction_beveled(double d1, double d2, double l, double angle, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_contraction_beveled_f32(float d1, float d2, float l, float angle, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `double` (`float` in the `_f32` form) | any one length unit | large pipe diameter | more than 0 |
| `d2` | `double` (`float` in the `_f32` form) | same unit | small pipe diameter | more than 0 and not more than `d1` |
| `l` | `double` (`float` in the `_f32` form) | same unit | length of the bevel | 0 or more |
| `angle` | `double` (`float` in the `_f32` form) | degrees | full angle of the bevel | more than 0 and below 180 |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K (no unit), for the speed in the small pipe. It is 0 when `d1` equals `d2`. On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. A diameter is 0 or less, `d2` is larger than `d1`, `l` is below 0, `angle` is outside its range, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_contraction_beveled(0.1, 0.05, 0.05, 30.0, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_contraction_beveled_f32(0.1f, 0.05f, 0.05f, 30.0f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.188066114204749
f32: code=0 out=0.188066
```

- **Method:** A curve fit that uses the bevel length and angle.

### `diffuser_conical`

- **In plain words:** Tells you the loss in a cone that makes a pipe wider along its length. You need it to size a gradual widening.

- **Call:**

```c
int32_t rm_fluidfittings_diffuser_conical(double d1, double d2, double angle, double fd, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_diffuser_conical_f32(float d1, float d2, float angle, float fd, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `double` (`float` in the `_f32` form) | any one length unit | small pipe diameter | more than 0 |
| `d2` | `double` (`float` in the `_f32` form) | same unit | large pipe diameter | more than 0 and not less than `d1` |
| `angle` | `double` (`float` in the `_f32` form) | degrees | full angle of the cone | more than 0 and up to 180 |
| `fd` | `double` (`float` in the `_f32` form) | no unit | Darcy friction factor that you give | 0 or more |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K (no unit), for the speed in the small pipe. On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. A diameter is 0 or less, `d2` is smaller than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_diffuser_conical(0.05, 0.1, 10.0, 0.02, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_diffuser_conical_f32(0.05f, 0.1f, 10.0f, 0.02f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.0925992112710121
f32: code=0 out=0.0925992
```

- **Method:** A curve fit with one branch for small angles and one for large angles.

### `diffuser_curved`

- **In plain words:** Tells you the loss in a widening pipe with curved walls. You need it when the change is smooth and not a straight cone.

- **Call:**

```c
int32_t rm_fluidfittings_diffuser_curved(double d1, double d2, double l, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_diffuser_curved_f32(float d1, float d2, float l, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `double` (`float` in the `_f32` form) | any one length unit | small pipe diameter | more than 0 |
| `d2` | `double` (`float` in the `_f32` form) | same unit | large pipe diameter | more than 0 and not less than `d1` |
| `l` | `double` (`float` in the `_f32` form) | same unit | length of the widening | 0 or more |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K (no unit), for the speed in the small pipe. On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. A diameter is 0 or less, `d2` is smaller than `d1`, `l` is below 0, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_diffuser_curved(0.05, 0.1, 0.3, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_diffuser_curved_f32(0.05f, 0.1f, 0.3f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.717283125000001
f32: code=0 out=0.717283
```

- **Method:** A curve fit against the diameter ratio and the length.

### `diffuser_pipe_reducer`

- **In plain words:** Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end.

- **Call:**

```c
int32_t rm_fluidfittings_diffuser_pipe_reducer(double d1, double d2, double l, double fd1, double fd2, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_diffuser_pipe_reducer_f32(float d1, float d2, float l, float fd1, float fd2, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `double` (`float` in the `_f32` form) | any one length unit | small pipe diameter | more than 0 |
| `d2` | `double` (`float` in the `_f32` form) | same unit | large pipe diameter | more than `d1` |
| `l` | `double` (`float` in the `_f32` form) | same unit | length of the reducer | more than 0 |
| `fd1` | `double` (`float` in the `_f32` form) | no unit | Darcy friction factor at the small end | 0 or more |
| `fd2` | `double` (`float` in the `_f32` form) | no unit | Darcy friction factor at the large end | 0 or more |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K (no unit), for the speed in the small pipe. On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. A diameter is 0 or less, `d1` is not smaller than `d2`, `l` is 0 or less, a friction factor is below 0, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_diffuser_pipe_reducer(0.05, 0.1, 0.3, 0.02, 0.02, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_diffuser_pipe_reducer_f32(0.05f, 0.1f, 0.3f, 0.02f, 0.02f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.0338363909226931
f32: code=0 out=0.0338364
```

- **Method:** A curve fit that uses the diameter ratio, the length and the two friction factors.

### `entrance_sharp`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a sharp square edge. It takes no input, because the loss has one fixed value.

- **Call:**

```c
int32_t rm_fluidfittings_entrance_sharp(double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_entrance_sharp_f32(float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

None. This function has no input.

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K (no unit). It is 0.57. On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. It does not fail. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_entrance_sharp(&out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_entrance_sharp_f32(&outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.57
f32: code=0 out=0.57
```

- **Method:** Returns the fixed value for a sharp-edged entrance.

### `entrance_rounded`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a rounded edge. Rounding the edge lowers the loss.

- **Call:**

```c
int32_t rm_fluidfittings_entrance_rounded(double d, double rc, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_entrance_rounded_f32(float d, float rc, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `double` (`float` in the `_f32` form) | any one length unit | pipe diameter | more than 0 |
| `rc` | `double` (`float` in the `_f32` form) | same unit | radius of the rounded edge | 0 or more; a radius larger than `d` gives the value 0.03 |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K (no unit). On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. `d` is 0 or less, `rc` is below 0, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_entrance_rounded(0.1, 0.02, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_entrance_rounded_f32(0.1f, 0.02f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.11461966865143
f32: code=0 out=0.11462
```

- **Method:** A curve fit against the radius divided by the diameter.

### `entrance_angled`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. You need it for an entrance that is cut at a slant.

- **Call:**

```c
int32_t rm_fluidfittings_entrance_angled(double angle, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_entrance_angled_f32(float angle, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `double` (`float` in the `_f32` form) | degrees | angle of the cut | more than 0 and up to 90 |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K (no unit). On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. `angle` is 0 or less, above 90, or not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_entrance_angled(30.0, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_entrance_angled_f32(30.0f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.979807621135331
f32: code=0 out=0.979808
```

- **Method:** A formula that uses the cosine of the angle.

### `entrance_beveled`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall).

- **Call:**

```c
int32_t rm_fluidfittings_entrance_beveled(double d, double l, double angle, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_entrance_beveled_f32(float d, float l, float angle, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `double` (`float` in the `_f32` form) | any one length unit | pipe diameter | more than 0 |
| `l` | `double` (`float` in the `_f32` form) | same unit | length of the bevel | 0 or more |
| `angle` | `double` (`float` in the `_f32` form) | degrees | angle of the bevel | from 0 to 90 |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K (no unit). On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. `d` is 0 or less, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_entrance_beveled(0.1, 0.05, 30.0, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_entrance_beveled_f32(0.1f, 0.05f, 30.0f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.219724390975306
f32: code=0 out=0.219724
```

- **Method:** A curve fit that uses the bevel length, the pipe diameter and the angle.

### `entrance_beveled_orifice`

- **In plain words:** Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge.

- **Call:**

```c
int32_t rm_fluidfittings_entrance_beveled_orifice(double d, double d_o, double l, double angle, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_entrance_beveled_orifice_f32(float d, float d_o, float l, float angle, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `double` (`float` in the `_f32` form) | any one length unit | pipe diameter | more than 0 |
| `d_o` | `double` (`float` in the `_f32` form) | same unit | hole diameter | more than 0 and not more than `d` |
| `l` | `double` (`float` in the `_f32` form) | same unit | length of the bevel | 0 or more |
| `angle` | `double` (`float` in the `_f32` form) | degrees | angle of the bevel | from 0 to 90 |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K (no unit). On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. A diameter is 0 or less, `d_o` is larger than `d`, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_entrance_beveled_orifice(0.1, 0.05, 0.05, 30.0, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_entrance_beveled_orifice_f32(0.1f, 0.05f, 0.05f, 30.0f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=1.36460057126866
f32: code=0 out=1.3646
```

- **Method:** A curve fit that uses the diameter ratio, the bevel length and the angle.

### `entrance_distance`

- **In plain words:** Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. You need it for a pipe that is not flush with the tank wall.

- **Call:**

```c
int32_t rm_fluidfittings_entrance_distance(double d, double t, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_entrance_distance_f32(float d, float t, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `double` (`float` in the `_f32` form) | any one length unit | pipe diameter | more than 0 |
| `t` | `double` (`float` in the `_f32` form) | same unit | distance that the pipe sticks into the tank | 0 or more |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K (no unit). On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. `d` is 0 or less, `t` is below 0, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_entrance_distance(0.1, 0.05, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_entrance_distance_f32(0.1f, 0.05f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.57
f32: code=0 out=0.57
```

- **Method:** A curve fit against the distance divided by the diameter.

### `exit_normal`

- **In plain words:** Tells you the loss when a fluid leaves a pipe into a large tank. It takes no input, because the loss has one fixed value.

- **Call:**

```c
int32_t rm_fluidfittings_exit_normal(double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_exit_normal_f32(float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

None. This function has no input.

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K (no unit). It is 1. On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. It does not fail. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_exit_normal(&out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_exit_normal_f32(&outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=1
f32: code=0 out=1
```

- **Method:** Returns the fixed value for an exit into a large space.

### `bend_rounded`

- **In plain words:** Tells you the loss in a smooth bend. You need it to add an elbow or a curved pipe to a loss sum.

- **Call:**

```c
int32_t rm_fluidfittings_bend_rounded(double d, double rc, double angle, double fd, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_bend_rounded_f32(float d, float rc, float angle, float fd, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `double` (`float` in the `_f32` form) | any one length unit | pipe diameter | more than 0 |
| `rc` | `double` (`float` in the `_f32` form) | same unit | radius of the bend | more than 0 |
| `angle` | `double` (`float` in the `_f32` form) | degrees | turn angle of the bend | more than 0 and up to 180 |
| `fd` | `double` (`float` in the `_f32` form) | no unit | Darcy friction factor that you give | 0 or more |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K (no unit). On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. `d` or `rc` is 0 or less, `angle` is outside its range, `fd` is below 0, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_bend_rounded(0.1, 0.2, 90.0, 0.02, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_bend_rounded_f32(0.1f, 0.2f, 90.0f, 0.02f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.218567762169934
f32: code=0 out=0.218568
```

- **Method:** A curve fit that uses the radius, the angle and the friction factor.

### `bend_miter`

- **In plain words:** Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together.

- **Call:**

```c
int32_t rm_fluidfittings_bend_miter(double angle, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_bend_miter_f32(float angle, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `double` (`float` in the `_f32` form) | degrees | turn angle of the bend | more than 0 and up to 180 |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K (no unit). On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. `angle` is outside its range or not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_bend_miter(45.0, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_bend_miter_f32(45.0f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.304196330927087
f32: code=0 out=0.304196
```

- **Method:** A curve fit against the angle.

### `orifice_coefficient`

- **In plain words:** Tells you the discharge coefficient of an orifice plate. It tells you how much of the ideal flow really passes. You need it to turn a pressure difference into a flow.

- **Call:**

```c
int32_t rm_fluidfittings_orifice_coefficient(double d, double d_o, double re_d, int32_t taps, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_orifice_coefficient_f32(float d, float d_o, float re_d, int32_t taps, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `double` (`float` in the `_f32` form) | metres | pipe diameter | more than 0 |
| `d_o` | `double` (`float` in the `_f32` form) | metres | hole diameter | more than 0 and less than `d` |
| `re_d` | `double` (`float` in the `_f32` form) | no unit | Reynolds number of the pipe flow | more than 0 |
| `taps` | `int32_t` | code | where the pressure taps are (`Corner`, `Flange` or `DAndHalfD`) | an integer code: 0 corner, 1 flange, 2 D and D/2 |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The discharge coefficient (no unit). On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. A diameter is 0 or less, `d_o` is not smaller than `d`, `re_d` is 0 or less, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_orifice_coefficient(0.1, 0.05, 100000.0, 1, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_orifice_coefficient_f32(0.1f, 0.05f, 100000.0f, 1, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.606201014815612
f32: code=0 out=0.606201
```

- **Method:** The Reader-Harris/Gallagher equation of ISO 5167-2.

### `orifice_expansibility`

- **In plain words:** Tells you the expansion factor of a gas that flows through an orifice plate. The gas gets thinner as its pressure falls. This factor corrects for that.

- **Call:**

```c
int32_t rm_fluidfittings_orifice_expansibility(double d, double d_o, double p1, double p2, double kappa, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_orifice_expansibility_f32(float d, float d_o, float p1, float p2, float kappa, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `double` (`float` in the `_f32` form) | any one length unit | pipe diameter | more than 0 |
| `d_o` | `double` (`float` in the `_f32` form) | same unit | hole diameter | more than 0 and not more than `d` |
| `p1` | `double` (`float` in the `_f32` form) | any one pressure unit | pressure before the plate | more than 0 |
| `p2` | `double` (`float` in the `_f32` form) | same unit | pressure after the plate | more than 0 and not more than `p1` |
| `kappa` | `double` (`float` in the `_f32` form) | no unit | isentropic exponent of the gas | more than 0 |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The expansibility factor (no unit). On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. A diameter or pressure is 0 or less, `d_o` is larger than `d`, `p2` is larger than `p1`, `kappa` is 0 or less, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_orifice_expansibility(0.1, 0.05, 200000.0, 190000.0, 1.4, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_orifice_expansibility_f32(0.1f, 0.05f, 200000.0f, 190000.0f, 1.4f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.986666478738554
f32: code=0 out=0.986667
```

- **Method:** The formula of ISO 5167-2.

### `orifice_pressure_loss`

- **In plain words:** Tells you how much pressure the orifice plate takes from the flow for good. This differs from the pressure difference that you measure across it.

- **Call:**

```c
int32_t rm_fluidfittings_orifice_pressure_loss(double d, double d_o, double c, double dp, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_orifice_pressure_loss_f32(float d, float d_o, float c, float dp, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `double` (`float` in the `_f32` form) | metres | pipe diameter | more than 0 |
| `d_o` | `double` (`float` in the `_f32` form) | metres | hole diameter | more than 0 and not more than `d` |
| `c` | `double` (`float` in the `_f32` form) | no unit | discharge coefficient | more than 0 |
| `dp` | `double` (`float` in the `_f32` form) | Pa | measured pressure difference | 0 or more |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The permanent pressure loss in pascals (Pa). On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. A diameter or `c` is 0 or less, `d_o` is larger than `d`, `dp` is below 0, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_orifice_pressure_loss(0.1, 0.05, 0.6, 5000.0, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_orifice_pressure_loss_f32(0.1f, 0.05f, 0.6f, 5000.0f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=3672.32656461877
f32: code=0 out=3672.33
```

- **Method:** The formula of ISO 5167-2.

### `orifice_loss_coefficient`

- **In plain words:** Tells you the loss coefficient K of an orifice plate. You need it to add the plate to a pipe loss sum.

- **Call:**

```c
int32_t rm_fluidfittings_orifice_loss_coefficient(double d, double d_o, double c, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_orifice_loss_coefficient_f32(float d, float d_o, float c, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `double` (`float` in the `_f32` form) | any one length unit | pipe diameter | more than 0 |
| `d_o` | `double` (`float` in the `_f32` form) | same unit | hole diameter | more than 0 and not more than `d` |
| `c` | `double` (`float` in the `_f32` form) | no unit | discharge coefficient | more than 0 |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The loss coefficient K (no unit), for the speed in the pipe. On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. A diameter or `c` is 0 or less, `d_o` is larger than `d`, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_orifice_loss_coefficient(0.1, 0.05, 0.6, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_orifice_loss_coefficient_f32(0.1f, 0.05f, 0.6f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=30.6027213718231
f32: code=0 out=30.6027
```

- **Method:** The formula of ISO 5167-2.

### `orifice_quarter_circle_coefficient`

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). This function gives no value.

- **In plain words:** Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. It is made for slow, thick fluids.

- **Call:**

```c
int32_t rm_fluidfittings_orifice_quarter_circle_coefficient(double d, double d_o, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_orifice_quarter_circle_coefficient_f32(float d, float d_o, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `double` (`float` in the `_f32` form) | metres | pipe diameter | more than 0 |
| `d_o` | `double` (`float` in the `_f32` form) | metres | hole diameter | more than 0 and less than `d` |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The discharge coefficient (no unit). The function does not check the range of use. On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_orifice_quarter_circle_coefficient(0.1, 0.05, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_orifice_quarter_circle_coefficient_f32(0.1f, 0.05f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.801835
f32: code=0 out=0.801835
```

- **Method:** A fit against the diameter ratio, as in ISO 15377.

### `orifice_coefficient_from_loss`

- **In plain words:** Tells you the discharge coefficient of an orifice when you know its loss coefficient K. It is the reverse of `orifice_loss_coefficient`.

- **Call:**

```c
int32_t rm_fluidfittings_orifice_coefficient_from_loss(double d, double d_o, double k, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_orifice_coefficient_from_loss_f32(float d, float d_o, float k, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `double` (`float` in the `_f32` form) | any one length unit | pipe diameter | more than 0 |
| `d_o` | `double` (`float` in the `_f32` form) | same unit | hole diameter | more than 0 and less than `d` |
| `k` | `double` (`float` in the `_f32` form) | no unit | loss coefficient | more than 0 |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The discharge coefficient (no unit). On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. A diameter or `k` is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_orifice_coefficient_from_loss(0.1, 0.05, 2.0, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_orifice_coefficient_from_loss_f32(0.1f, 0.05f, 2.0f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=1.76255545098536
f32: code=0 out=1.76256
```

- **Method:** Solves the loss formula of the orifice for the coefficient.

### `isa_1932_nozzle_coefficient`

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). This function gives no value.

- **In plain words:** Tells you the discharge coefficient of an ISA 1932 nozzle. You need it to turn a pressure difference into a flow.

- **Call:**

```c
int32_t rm_fluidfittings_isa_1932_nozzle_coefficient(double d, double d_o, double re_d, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_isa_1932_nozzle_coefficient_f32(float d, float d_o, float re_d, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `double` (`float` in the `_f32` form) | any one length unit | pipe diameter | more than 0 |
| `d_o` | `double` (`float` in the `_f32` form) | same unit | throat diameter | more than 0 and not more than `d` |
| `re_d` | `double` (`float` in the `_f32` form) | no unit | Reynolds number of the pipe flow | more than 0 |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The discharge coefficient (no unit). The function does not check the range of use of the standard. On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_isa_1932_nozzle_coefficient(0.1, 0.05, 100000.0, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_isa_1932_nozzle_coefficient_f32(0.1f, 0.05f, 100000.0f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.973255060187738
f32: code=0 out=0.973255
```

- **Method:** The equation of ISO 5167-3.

### `long_radius_nozzle_coefficient`

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). This function gives no value.

- **In plain words:** Tells you the discharge coefficient of a long radius nozzle. You need it to turn a pressure difference into a flow.

- **Call:**

```c
int32_t rm_fluidfittings_long_radius_nozzle_coefficient(double d, double d_o, double re_d, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_long_radius_nozzle_coefficient_f32(float d, float d_o, float re_d, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `double` (`float` in the `_f32` form) | any one length unit | pipe diameter | more than 0 |
| `d_o` | `double` (`float` in the `_f32` form) | same unit | throat diameter | more than 0 and not more than `d` |
| `re_d` | `double` (`float` in the `_f32` form) | no unit | Reynolds number of the pipe flow | more than 0 |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The discharge coefficient (no unit). The function does not check the range of use of the standard. On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_long_radius_nozzle_coefficient(0.1, 0.05, 100000.0, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_long_radius_nozzle_coefficient_f32(0.1f, 0.05f, 100000.0f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.981898476106926
f32: code=0 out=0.981898
```

- **Method:** The equation of ISO 5167-3.

### `venturi_nozzle_coefficient`

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). This function gives no value.

- **In plain words:** Tells you the discharge coefficient of a venturi nozzle. It does not depend on the Reynolds number, so it takes no flow input.

- **Call:**

```c
int32_t rm_fluidfittings_venturi_nozzle_coefficient(double d, double d_o, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_venturi_nozzle_coefficient_f32(float d, float d_o, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `double` (`float` in the `_f32` form) | any one length unit | pipe diameter | more than 0 |
| `d_o` | `double` (`float` in the `_f32` form) | same unit | throat diameter | more than 0 and less than `d` |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The discharge coefficient (no unit). The function does not check the range of use of the standard. On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_venturi_nozzle_coefficient(0.1, 0.05, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_venturi_nozzle_coefficient_f32(0.1f, 0.05f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.977137941930465
f32: code=0 out=0.977138
```

- **Method:** The equation of ISO 5167-3.

### `nozzle_expansibility`

- **In plain words:** Tells you the expansion factor of a gas that flows through a nozzle. The gas gets thinner as its pressure falls. This factor corrects for that.

- **Call:**

```c
int32_t rm_fluidfittings_nozzle_expansibility(double d, double d_o, double p1, double p2, double kappa, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_nozzle_expansibility_f32(float d, float d_o, float p1, float p2, float kappa, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `double` (`float` in the `_f32` form) | any one length unit | pipe diameter | more than 0 |
| `d_o` | `double` (`float` in the `_f32` form) | same unit | throat diameter | more than 0 and less than `d` |
| `p1` | `double` (`float` in the `_f32` form) | any one pressure unit | pressure before the nozzle | more than 0 |
| `p2` | `double` (`float` in the `_f32` form) | same unit | pressure after the nozzle | more than 0 and not more than `p1` |
| `kappa` | `double` (`float` in the `_f32` form) | no unit | isentropic exponent of the gas | more than 1 |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The expansibility factor (no unit). On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. A diameter or pressure is 0 or less, `d_o` is not smaller than `d`, `p2` is larger than `p1`, `kappa` is 1 or less, or an input is not finite. It also fails when the result is not finite. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_nozzle_expansibility(0.1, 0.05, 200000.0, 190000.0, 1.4, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_nozzle_expansibility_f32(0.1f, 0.05f, 200000.0f, 190000.0f, 1.4f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.970563399218139
f32: code=0 out=0.970563
```

- **Method:** The formula of ISO 5167-3.

### `mass_flow`

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.

- **In plain words:** Tells you how much fluid flows in a pipe when you measured the pressure difference across a meter. Use it to read a flow from a meter gauge.

- **Call:**

```c
int32_t rm_fluidfittings_mass_flow(int32_t meter, double d, double d_o, double dp, double rho, double mu, double epsilon, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_mass_flow_f32(int32_t meter, float d, float d_o, float dp, float rho, float mu, float epsilon, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `meter` | `int32_t` | code | the kind of meter | an integer code from 0 to 5: 0 orifice corner taps, 1 orifice flange taps, 2 orifice D and D/2 taps, 3 ISA 1932 nozzle, 4 long radius nozzle, 5 venturi nozzle |
| `d` | `double` (`float` in the `_f32` form) | metres | pipe diameter | more than 0 |
| `d_o` | `double` (`float` in the `_f32` form) | metres | throat or hole diameter | more than 0 and less than `d` |
| `dp` | `double` (`float` in the `_f32` form) | Pa | measured pressure difference | more than 0 |
| `rho` | `double` (`float` in the `_f32` form) | kg/m^3 | fluid density before the meter | more than 0 |
| `mu` | `double` (`float` in the `_f32` form) | Pa s | dynamic viscosity | more than 0 |
| `epsilon` | `double` (`float` in the `_f32` form) | no unit | expansion factor | more than 0 and up to 1 (use 1 for a liquid) |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The mass flow in kilograms per second (kg/s). On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. An input is out of range or not finite, `d_o` is not smaller than `d`, the coefficient function fails, or the repeated solution does not settle in 100 steps. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_mass_flow(5, 0.1, 0.05, 100.0, 998.0, 0.001, 1.0, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_mass_flow_f32(5, 0.1f, 0.05f, 100.0f, 998.0f, 0.001f, 1.0f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=0.885279479305701
f32: code=0 out=0.88528
```

- **Method:** Repeats a guess of the flow until the discharge coefficient and the flow agree.

### `differential_pressure`

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.

- **In plain words:** Tells you the pressure difference that a meter shows for a given flow. Use it to check what a gauge must read.

- **Call:**

```c
int32_t rm_fluidfittings_differential_pressure(int32_t meter, double d, double d_o, double qm, double rho, double mu, double epsilon, double *out, rm_fluidfittings_error_detail *detail);
int32_t rm_fluidfittings_differential_pressure_f32(int32_t meter, float d, float d_o, float qm, float rho, float mu, float epsilon, float *out, rm_fluidfittings_error_detail *detail);
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `meter` | `int32_t` | code | the kind of meter | an integer code from 0 to 5: 0 orifice corner taps, 1 orifice flange taps, 2 orifice D and D/2 taps, 3 ISA 1932 nozzle, 4 long radius nozzle, 5 venturi nozzle |
| `d` | `double` (`float` in the `_f32` form) | metres | pipe diameter | more than 0 |
| `d_o` | `double` (`float` in the `_f32` form) | metres | throat or hole diameter | more than 0 and less than `d` |
| `qm` | `double` (`float` in the `_f32` form) | kg/s | mass flow | more than 0 |
| `rho` | `double` (`float` in the `_f32` form) | kg/m^3 | fluid density before the meter | more than 0 |
| `mu` | `double` (`float` in the `_f32` form) | Pa s | dynamic viscosity | more than 0 |
| `epsilon` | `double` (`float` in the `_f32` form) | no unit | expansion factor | more than 0 and up to 1 (use 1 for a liquid) |

- `out` must not be null: a null `out` gives status 4 (`null_pointer`). The caller owns the memory of `out`.
- `detail` may be null. When it is not null, the caller owns it and it must be writable.
- The library keeps no pointer after the call.

- **Result:** The return value (`int32_t`) is the status: 0 for success. On success the result goes to `*out` (`double`, or `float` in the `_f32` form). The pressure difference in pascals (Pa). On any other status `*out` does not change.

- **Errors:** The call returns a status that is not 0. An input is out of range or not finite, `d_o` is not smaller than `d`, or the coefficient function fails. The kind is 1 (`invalid_input`), 2 (`no_value`) or 3 (`no_convergence`). The status is the kind plus 256 times (the argument position plus 1). Read `detail->field` and `detail->reason`, and correct the argument that `field` names.

- **Example:** Put the lines inside `main` of a program that includes `ricemath_fluidfittings.h` and `<stdio.h>`.

```c
double out = 0.0;
float outf = 0.0f;
int32_t code = rm_fluidfittings_differential_pressure(5, 0.1, 0.05, 0.9, 998.0, 0.001, 1.0, &out, NULL);
printf("f64: code=%d out=%.15g\n", (int)code, out);
code = rm_fluidfittings_differential_pressure_f32(5, 0.1f, 0.05f, 0.9f, 998.0f, 0.001f, 1.0f, &outf, NULL);
printf("f32: code=%d out=%.6g\n", (int)code, (double)outf);
```

Printed result:

```text
f64: code=0 out=103.353270515761
f32: code=0 out=103.353
```

- **Method:** Solves the meter flow equation directly for the pressure difference.

## Correlated propagation (optional)

Include `ricemath_fluid_fittings_uncertain.h` to use the `_propagate` form of a function. The plain functions and header do not change. Each export is named `rm_fluidfittings_<name>_propagate` and is declared for every in-scope function (`orifice_coefficient` also takes `taps` after `std_dev`, `mass_flow` and `differential_pressure` take `meter` first, as in the plain call).

```c
int32_t rm_fluidfittings_contraction_sudden_propagate(const double *value, const double *std_dev,
    const double *corr, double *out_value, double *out_std_dev, int32_t *out_note,
    double *out_grad, rm_fluidfittings_error_detail *detail);
```

- `value` and `std_dev` hold the real inputs in the order of the plain call. `std_dev` is in the units of the input (a temperature difference for a temperature). 0 means an exact input.
- `corr` is a row-major n by n correlation matrix, or NULL for the identity.
- The variance is the sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`.
- `out_grad` is NULL or row-major (outputs by inputs). It holds the derivative for every input, also an exact one.
- `out_value` has the bits of the plain result.
- A negative, infinite or NaN `std_dev`, an invalid nominal input, a required NULL pointer, or a jump that leaves no output returns a status as in the table below. `detail.field` names `std_dev` for a bad deviation. No output buffer changes on an error.
- Within two standard deviations of a range limit the call returns 0 and `out_note` is `1 + 256 * (k + 1)` (near_limit, input k).
- At a seam the call uses the largest standard deviation u from all side combinations. When the step s is at most `0.01 u`, the result is the complete winning gradient with `std_dev` `u + s` and a near_limit note. A larger step marks that output unavailable (note kind 2, NaN value and `std_dev`). When no output remains the call fails.
- The calls keep no shared state, so callers in different threads need no lock.

## Errors

A call returns 0 on success. Else it returns `kind + 256 * (k + 1)`, where `k` is the 0-based position of the bad argument. When no argument is named, the status is the kind alone.

| Kind | Name | Cause |
|---|---|---|
| 1 | `invalid_input` | An argument is not finite or is out of its limits. |
| 2 | `no_value` | The result is not finite. |
| 3 | `no_convergence` | An iteration did not settle. |
| 4 | `null_pointer` | `out` is null. |
| 5 | `panic` | A panic in the library. The library catches it. It does not cross the C boundary. |
| 6 | `unknown_error` | An error of an unknown kind. |

- `rm_fluidfittings_error_kind(code)` returns `code & 255`.
- `rm_fluidfittings_error_kind_name(code)` returns the name of the kind as a static string (`unknown` for a kind not in the table).
- `rm_fluidfittings_version()` returns the version of the library as a static string. Do not free returned strings.
- `detail` is a `rm_fluidfittings_error_detail` struct of 208 bytes. Its `field` member (`char[32]`) holds the name of the bad argument. Its `reason` member (`char[128]`) holds the detail text in UTF-8, with 0 at the end.
- `detail` may be null. Use one struct for each call in progress. It must not overlap another argument.

## Number types

- `double` and `float` for every number input and result. The `_f32` functions compute in `float`.
- `int32_t` for the status and for the codes `meter` and `taps`.
- Taps codes: `RM_FLUIDFITTINGS_TAPS_CORNER` 0, `RM_FLUIDFITTINGS_TAPS_FLANGE` 1, `RM_FLUIDFITTINGS_TAPS_D_AND_HALF_D` 2.
- Meter codes: `RM_FLUIDFITTINGS_METER_ORIFICE_CORNER` 0, `_ORIFICE_FLANGE` 1, `_ORIFICE_D_AND_HALF_D` 2, `_ISA_1932_NOZZLE` 3, `_LONG_RADIUS_NOZZLE` 4, `_VENTURI_NOZZLE` 5.
- Memory: the caller owns every pointer. `out` must be aligned, writable and not null. The library has no state, so calls may run at the same time. Each call uses its own `detail`.

## Accuracy

The checks compared the results of the library with reference values from formulas worked out with high-precision arithmetic (60 digits). The [validation report](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/validation-report.json) has a line for each function that has reference rows, for `f64` and for `f32`. Many rows also compare with the `fluids` Python package.
The largest error is 27.98 for `f64` and 17.93 for `f32`. The unit is machine epsilon times a scale for the function, not a percent. Machine epsilon is the smallest step between two numbers next to 1.
Each C result has the bits of the Rust result.
These values compare calculations with formulas. They do not compare predictions with measurements.

Not in this language: batch_kernel, change_k_basis_batch, expansion_sudden_batch, k_from_pressure_drop_batch, pressure_drop_batch

The batch functions are in the Rust library only.

## Release notes

Newest first. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/CHANGELOG.md) has all changes.

- Unreleased: plain-language pages for the library and for every function.
- 0.1.1: the C library (`capi/`) has a static library, a shared library and a header for every function, in `f64` and `f32`. You build it from a checkout.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-fluid-fittings/issues).

## Technical notes

- The C library is a thin layer over the Rust crate. It has no formula of its own, and it keeps no state.
- The header is made by `python3 -I tools/gen_capi.py`. Do not edit it by hand.
- A library for firmware (no_std, static) is built with: `cargo rustc --release -p ricemath-fluid-fittings-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf`. It holds a panic handler, so firmware links one Rust static library only.
- The status codes and the argument positions are stable for the bindings of .NET, Java, Perl and Ada.
- The layout of `detail` (offset, member): 0 `code` (int32), 4 `set` (uint32), 8 `expected` (uint64), 16 `found` (uint64), 24 `index` (uint64), 32 `expected_value` (double), 40 `found_value` (double), 48 `field`, 80 `reason`. The bits of `set` are `RM_FLUIDFITTINGS_DETAIL_EXPECTED`, `_FOUND`, `_INDEX`, `_EXPECTED_VALUE` and `_FOUND_VALUE`. No error of this version sets a bit.
- The example `capi/examples/example.c` is compiled by the gate against the static and the shared library. Its output must equal this block. The test `capi/tests/doc_examples.rs` runs each example of this page and compares its output with the block after it.

<!-- expected output of capi/examples/example.c -->
```text
cv_to_k(10, 0.05) = 133.56264158929
expansion_sudden(0.05, 0.1) = 0.5625
orifice_coefficient = 0.606201014815612
mass_flow = 0.563809855062128 kg/s
differential_pressure = 100 Pa
cv_to_k_f32(10, 0.05) = 133.563
k_to_cv(-1, 0.1): code=257 kind=1 name=invalid_input argument=0
field=k reason=must be finite and greater than 0
```

## Numbers with an uncertainty

Withdrawn: see [WITHDRAWN.md](WITHDRAWN.md). These functions give no value: `cv_to_kv`, `k_to_kv`, `kv_to_cv`, `kv_to_k`.

The optional header `ricemath_fluid_fittings_uncertain.h` adds a measured call for the functions below. This page of the manual covers the first group; the other functions follow in a later release. The plain header and the plain calls are unchanged.

A measured call has the name of the plain call plus `_u` (double) or `_f32_u` (float), for example `rm_fluid_fittings_cv_to_kv_u`. Each real input becomes an `rm_measured` (`value`, `std_dev`). The other arguments keep their place. The result is one `rm_measured_out` (`value`, `std_dev`, `note`). The error detail is last. Units are the units of the plain call, and `std_dev` has the unit of its value.

The functions with a measured call: `cv_to_kv`, `kv_to_cv`, `k_to_kv`, `kv_to_k`, `k_to_cv`, `cv_to_k`, `change_k_basis`, `pressure_drop`, `k_from_pressure_drop`, `expansion_sudden`, `entrance_rounded`, `entrance_angled`, `entrance_beveled`, `entrance_beveled_orifice`, `entrance_distance`, `contraction_sudden`, `contraction_rounded`, `contraction_conical`, `contraction_beveled`, `bend_rounded`, `bend_miter`, `diffuser_conical`, `diffuser_curved` and `diffuser_pipe_reducer`.

| Plain call | Measured call |
|---|---|
| `rm_fluidfittings_k_to_cv(k, d, &out, &detail)` | `rm_fluid_fittings_k_to_cv_u(k, d, &out, &detail)` with `rm_measured k, d` and `rm_measured_out out` |

```c
double plain;
rm_measured_out m;
rm_measured k = {2.0, 0.1}, d = {0.05, 0.001};
rm_fluidfittings_error_detail detail;
rm_fluidfittings_k_to_cv(2.0, 0.05, &plain, &detail);
if (rm_fluid_fittings_k_to_cv_u(k, d, &m, &detail) == 0 && m.note == 0) {
    /* m.value equals plain bit for bit; m.std_dev is the uncertainty of the result. */
}
```

Always read `note`, even when the status is 0. A note of 0 means nothing to report. Kind 1 (`near_limit`) means an input is within 2 standard deviations of a limit of its range; the result is still valid. A call with a note returns status 0. `rm_fluid_fittings_note_text` gives the text. When no result can be given (a jump of the only output) the status is not 0 and `*out` does not change. A negative or NaN `std_dev` is an invalid input and its detail field is `std_dev`.

The lower-level form is the `_propagate` call: it takes arrays of values and standard deviations, an optional correlation matrix and an optional gradient.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
