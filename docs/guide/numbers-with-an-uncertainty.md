# Numbers with an uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/cobol/README.md)

Use this page when you know how exact your inputs are, and you want the same for the result. If you do not, you can skip it: every function works with plain numbers, as the other guides show.

## When to use it

Use an uncertain call when your inputs are measurements, for example a pipe diameter read with a caliper or a differential pressure read from a gauge. The uncertain call gives the result and its `std_dev`: the standard deviation of the result, in the unit of the result.

A `std_dev` is the usual spread of a measured number. Give it in the unit of the number. For a temperature, give a difference of temperatures. A `std_dev` of 0 means that the input is exact. When all inputs are exact, the result has a `std_dev` of 0. A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.

## Without uncertainty nothing changes

The plain call keeps its name, its arguments, its result type and its error messages. The value of an uncertain call has the same bits as the plain call. The plain call is not slower, takes no new argument and needs nothing more to install.

## From plain to uncertain

Change each input that you measured into one measured number: a value and its `std_dev`, in the order of the plain function. Take the function `change_k_basis(k1, d1, d2)` with `k1` = 0.5 (`std_dev` 0.05), `d1` = 0.025 m (`std_dev` 0.0005 m) and an exact `d2` = 0.05 m.

Rust, plain call and uncertain call:

<table>
<tr><th>Plain</th><th>Uncertain</th></tr>
<tr><td>

```rust
use ricemath_fluid_fittings::change_k_basis;

let plain = change_k_basis(0.5_f64, 0.025, 0.05)?;
println!("plain = {plain}");
```

</td><td>

```rust
use ricemath_fluid_fittings::basis::change_k_basis_u;
use ricemath_fluid_fittings::uncertain::Measured;

let k1 = Measured::new(0.5_f64, 0.05)?;
let d1 = Measured::new(0.025, 0.0005)?;
let r = change_k_basis_u(k1, d1, Measured::exact(0.05))?;
println!("U = {}", r.value);
println!("equal = {}", plain == r.value);
println!("std_dev = {:.4}", r.std_dev);
```

</td></tr>
</table>

```text
plain = 8
U = 8
equal = true
std_dev = 1.0245
```

Python, the same call with an uncertain number from your uncertainty package:

```python
import pyrmathfluidfittings as ff

plain = ff.pressure_drop(0.5, 1000.0, 2.0)
k = measured(nominal=0.5, std_dev=0.05)  # an uncertain number from your uncertainty package
result = ff.pressure_drop(k, 1000.0, 2.0)
print(plain)
print(result.nominal == plain)
print(result.std_dev)
```

```text
1000.0
True
100.0
```

Go, plain call and `U` call:

```go
plain, err := fluidfittings.ChangeKBasis(0.5, 0.025, 0.05)
k1 := fluidfittings.Measured[float64]{Value: 0.5, StdDev: 0.05}
d1 := fluidfittings.Measured[float64]{Value: 0.025, StdDev: 0.0005}
result, err := fluidfittings.ChangeKBasisU(k1, d1, fluidfittings.Exact(0.05))
fmt.Printf("std_dev = %.4g\n", result.StdDev)
```

```text
std_dev = 1.024
```

Perl, plain call and call with records. The inputs count as independent:

```perl
my $plain = change_k_basis( 0.5, 0.025, 0.05 );
my $r     = change_k_basis( { value => 0.5, std_dev => 0.05 },
    { value => 0.025, std_dev => 0.0005 }, 0.05 );
printf "std_dev = %.4g\n", $r->{std_dev};
```

```text
std_dev = 1.024
```

JavaScript, plain call and call with records. The inputs count as independent:

```js
const plain = m.f64.changeKBasis(0.5, 0.1, 0.05);
const measured = m.f64.changeKBasis(0.5, { value: 0.1, stdDev: 0.001 }, 0.05);
console.log(plain, measured.value, measured.stdDev);
```

MATLAB and Octave take the same measured inputs and count them as independent. Java uses `new Measured(10.0, 0.5)` in place of `10.0`. C# uses `new Measured(10.0, 0.5)` in place of `10.0`, and `Measured.Exact(10.0)` for an exact input. Excel has the `_U` formulas. Each language page shows its own call with its output.

## A warning

A warning `near_limit` means that the nominal value plus or minus 2 standard deviations of an input leaves the range of that input. You get the full result and a warning that names the input. It is not a failure. A nominal value outside the range is an error, as in the plain call.

In Rust the warning is in the result:

```rust
use ricemath_fluid_fittings::basis::pressure_drop_u;
use ricemath_fluid_fittings::uncertain::Measured;

let w = pressure_drop_u(Measured::exact(0.5_f64), Measured::new(1.0, 0.6)?, Measured::exact(2.0))?;
println!("{w}");
```

```text
1 +/- 0.6 (warning: near_limit: rho)
```

Java gives `[near_limit: angle]` in `warnings()`. C# gives `near_limit: angle` in `Warnings` and in `ToString()`. Perl gives the input name in the key `near_limit`. Python issues a `NearLimitWarning`. JavaScript writes the text to `warnings` and to `console.warn`.

Some functions change their formula at a place inside the range. Near such a corner, where the two sides give nearly the same value, you get the result with the warning, and the larger `std_dev` of the two sides.

## An output that is unavailable

Near a jump, where the value changes in a step, no `std_dev` is correct. That output is unavailable, with the reason. The other outputs of the same call are normal. A function with one output gives an error. The call never gives a wrong `std_dev`.

When this happens, move the nominal value away from the jump, or reduce its `std_dev`, or use the plain call and check both sides of the jump yourself. Each function that has a corner or a jump is named in [the function pages](../pages/functions.md).

## Correlated inputs

By default the inputs count as independent. When two inputs move together, for example two diameters read with one caliper, the result can have a different `std_dev`. The variance of the result is the sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`: `g` are the partial derivatives, `u` the standard deviations and `r` the correlation matrix. The matrix is the identity when you give none. The `_propagate` form of each function takes the correlation matrix and returns the gradient `g`.

## The method is first order

The `std_dev` comes from the slope of the function at the nominal point. It is exact for a straight line and an approximation for a curve. For a large `std_dev` (more than a few percent of the value), check the answer: call the plain function at the nominal value plus and minus 2 `std_dev`, and compare.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The type `Measured` is shared by the ricemath libraries. In Rust it is the type of `ricemath_core::measured`, so a measured value of one library goes into a `_u` function of another with no conversion.
