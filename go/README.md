# fluidfittings, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/fluid-fittings.svg)](https://pkg.go.dev/ricemath.com/fluid-fittings)

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/cobol/README.md)

This library is a set of small calculations for pipes. Water, oil, air and other fluids flow through pipes. A pipe is not always straight and smooth. It has bends, valves, and places where it gets wider or narrower. Each of these parts takes some pressure away from the flow. This library tells you how much. A plant designer, a plumber or a student uses it to choose a pump or a pipe size. For example, you have a bend with a known turn angle and radius, and you want to know how much pressure it takes. You call `bend_rounded` with the pipe size, the radius and the angle, and it gives you a number that you use in your pressure sum. The library also helps you read a flow meter. You give it the pressure difference that the meter shows, and it gives you the flow.

This page is for the Go package `fluidfittings`. It has 38 functions. Each function works with `float64` and with `float32`.

## Install

Install it with `go get ricemath.com/fluid-fittings@v0.1.2`. Or build it from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-fluid-fittings.git
cd your-project
go mod edit -require=ricemath.com/fluid-fittings@v0.0.0
go mod edit -replace=ricemath.com/fluid-fittings=../ricemath-fluid-fittings/go
```

- Go version: 1.24 or later.
- Platforms: any platform that Go supports. The package is pure Go. It needs no cgo and no other module.
- To test the package, run `go test ./...` in the `go` folder of the checkout.

Import line:

```text
import fluidfittings "ricemath.com/fluid-fittings"
```

## Quick start

This program gets a result. It moves a loss coefficient (K) to another pipe size:

```go
package main

import (
	"fmt"

	fluidfittings "ricemath.com/fluid-fittings"
)

func main() {
	k, err := fluidfittings.ChangeKBasis(0.0, 0.025, 0.05)
	if err != nil {
		panic(err)
	}
	fmt.Printf("ChangeKBasis(0, 0.025, 0.05) = %.10g\n", k)
}
```

```text
ChangeKBasis(0, 0.025, 0.05) = 0
```

This program shows an error. A Cv value must be a finite number:

```go
package main

import (
	"errors"
	"fmt"
	"math"

	fluidfittings "ricemath.com/fluid-fittings"
)

func main() {
	_, err := fluidfittings.CvToK(math.NaN(), 0.05)
	fmt.Printf("errors.Is(err, ErrInvalidInput) = %t\n", errors.Is(err, fluidfittings.ErrInvalidInput))
	var invalid *fluidfittings.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("field=%s reason=%s\n", invalid.Name, invalid.Reason)
	}
	fmt.Printf("%v\n", err)
}
```

```text
errors.Is(err, ErrInvalidInput) = true
field=cv reason=must be finite and greater than 0
invalid input cv: must be finite and greater than 0
```

## Functions

A function name below links to its section. All functions are in the package `fluidfittings`.

| Name | What it does |
| --- | --- |
| [`CvToKv`](#cvtokv) | Changes a US valve rating (Cv) into the metric rating (Kv). Withdrawn: see the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). |
| [`KvToCv`](#kvtocv) | Changes a metric valve rating (Kv) into the US rating (Cv). Withdrawn: see the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). |
| [`KToKv`](#ktokv) | Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. Withdrawn: see the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). |
| [`KvToK`](#kvtok) | Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. Withdrawn: see the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). |
| [`KToCv`](#ktocv) | Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. |
| [`CvToK`](#cvtok) | Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. |
| [`ChangeKBasis`](#changekbasis) | Moves a loss coefficient K from one pipe size to another. |
| [`PressureDrop`](#pressuredrop) | Tells you how much pressure a fitting takes from the flow. |
| [`KFromPressureDrop`](#kfrompressuredrop) | Tells you the loss coefficient K of a fitting from a pressure drop that you measured. |
| [`ExpansionSudden`](#expansionsudden) | Tells you the loss when a pipe gets wider in one step. |
| [`ContractionSudden`](#contractionsudden) | Tells you the loss when a pipe gets narrower in one step. |
| [`ContractionRounded`](#contractionrounded) | Tells you the loss when a pipe gets narrower and the edge is rounded. |
| [`ContractionConical`](#contractionconical) | Tells you the loss in a tapered reducer, where a pipe narrows along a cone. |
| [`ContractionBeveled`](#contractionbeveled) | Tells you the loss when a pipe narrows through a short bevel (a sloped cut). |
| [`DiffuserConical`](#diffuserconical) | Tells you the loss in a cone that makes a pipe wider along its length. |
| [`DiffuserCurved`](#diffusercurved) | Tells you the loss in a widening pipe with curved walls. |
| [`DiffuserPipeReducer`](#diffuserpipereducer) | Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end. |
| [`EntranceSharp`](#entrancesharp) | Tells you the loss when a fluid enters a pipe through a sharp square edge. |
| [`EntranceRounded`](#entrancerounded) | Tells you the loss when a fluid enters a pipe through a rounded edge. |
| [`EntranceAngled`](#entranceangled) | Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. |
| [`EntranceBeveled`](#entrancebeveled) | Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall). |
| [`EntranceBeveledOrifice`](#entrancebeveledorifice) | Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge. |
| [`EntranceDistance`](#entrancedistance) | Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. |
| [`ExitNormal`](#exitnormal) | Tells you the loss when a fluid leaves a pipe into a large tank. |
| [`BendRounded`](#bendrounded) | Tells you the loss in a smooth bend. |
| [`BendMiter`](#bendmiter) | Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together. |
| [`OrificeCoefficient`](#orificecoefficient) | Tells you the discharge coefficient of an orifice plate. |
| [`OrificeExpansibility`](#orificeexpansibility) | Tells you the expansion factor of a gas that flows through an orifice plate. |
| [`OrificePressureLoss`](#orificepressureloss) | Tells you how much pressure the orifice plate takes from the flow for good. |
| [`OrificeLossCoefficient`](#orificelosscoefficient) | Tells you the loss coefficient K of an orifice plate. |
| [`OrificeQuarterCircleCoefficient`](#orificequartercirclecoefficient) | Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. Withdrawn: see the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). |
| [`OrificeCoefficientFromLoss`](#orificecoefficientfromloss) | Tells you the discharge coefficient of an orifice when you know its loss coefficient K. |
| [`Isa1932NozzleCoefficient`](#isa1932nozzlecoefficient) | Tells you the discharge coefficient of an ISA 1932 nozzle. Withdrawn: see the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). |
| [`LongRadiusNozzleCoefficient`](#longradiusnozzlecoefficient) | Tells you the discharge coefficient of a long radius nozzle. Withdrawn: see the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). |
| [`VenturiNozzleCoefficient`](#venturinozzlecoefficient) | Tells you the discharge coefficient of a venturi nozzle. Withdrawn: see the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). |
| [`NozzleExpansibility`](#nozzleexpansibility) | Tells you the expansion factor of a gas that flows through a nozzle. |
| [`MassFlow`](#massflow) | Tells you how much fluid flows in a pipe when you measured the pressure difference across a meter. |
| [`DifferentialPressure`](#differentialpressure) | Tells you the pressure difference that a meter shows for a given flow. |

### Words to know

- **Fitting:** a part of a pipe system that is not a straight pipe, such as a bend, a valve or a reducer.
- **Loss coefficient (K):** a number with no unit that says how much pressure a fitting takes. A bigger K means a bigger loss.
- **Pressure drop:** the pressure that the flow loses when it goes through a part. The unit is the pascal (Pa).
- **Diameter:** the width of the inside of a pipe.
- **Reducer:** a fitting that makes a pipe narrower. A diffuser makes it wider.
- **Contraction and expansion:** a contraction is a change to a narrower pipe. An expansion is a change to a wider pipe.
- **Entrance and exit:** the places where the fluid goes into a pipe from a tank, and out of a pipe into a tank.
- **Darcy friction factor (fd):** a number with no unit that says how rough the pipe wall is for the flow. You give it to the functions that need it.
- **Cv and Kv:** two ratings of a valve. They say how much flow the valve passes at a set pressure drop. Cv uses US units. Kv uses metric units.
- **Density (rho):** the mass of the fluid in each cubic metre, in kg/m^3.
- **Viscosity (mu):** how thick the fluid is, in pascal seconds (Pa s). Honey has a high viscosity.
- **Reynolds number (Re):** a number with no unit that tells you if the flow is smooth or turbulent. It depends on speed, pipe size, density and viscosity.
- **Orifice plate:** a flat plate with a round hole that you fit in a pipe to measure flow.
- **Nozzle and venturi nozzle:** a smooth, shaped throat that you fit in a pipe to measure flow.
- **Taps:** the small holes in the pipe wall where you measure the pressure before and after a meter.
- **Discharge coefficient (C):** a number with no unit that says how much of the ideal flow really passes through a meter.
- **Expansibility factor (epsilon):** a number that corrects for a gas that gets thinner as its pressure falls. For a liquid, use 1.
- **Isentropic exponent (kappa):** a property of a gas that says how it heats and cools when you press it or let it expand.
- **Mass flow:** how many kilograms of fluid pass each second (kg/s).
- **Beta:** the hole or throat diameter divided by the pipe diameter.

### `CvToKv`

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

- **In plain words:** Changes a US valve rating (Cv) into the metric rating (Kv). You need it when a data sheet gives Cv and your design uses Kv.

- **Call:** `CvToKv[T Float](cv T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cv` | `T` (`float64` or `float32`) | US gallons per minute at 1 psi | US flow coefficient | more than 0 |

- **Result:** `T` and an `error`. The metric flow coefficient Kv, in cubic metres per hour at 1 bar.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): An input is not a finite number (NaN or infinity), or it is outside the limits in the Inputs table. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.CvToKv(10.0)
if err != nil {
	panic(err)
}
fmt.Printf("CvToKv(10.0) = %.10g\n", result)
```

```text
CvToKv(10.0) = 8.649776554
```

- **Method:** Multiplies by a fixed unit factor.

### `KvToCv`

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

- **In plain words:** Changes a metric valve rating (Kv) into the US rating (Cv). You need it when a data sheet gives Kv and your design uses Cv.

- **Call:** `KvToCv[T Float](kv T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `kv` | `T` (`float64` or `float32`) | cubic metres per hour at 1 bar | metric flow coefficient | more than 0 |

- **Result:** `T` and an `error`. The US flow coefficient Cv.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): An input is not a finite number (NaN or infinity), or it is outside the limits in the Inputs table. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.KvToCv(10.0)
if err != nil {
	panic(err)
}
fmt.Printf("KvToCv(10.0) = %.10g\n", result)
```

```text
KvToCv(10.0) = 11.56099228
```

- **Method:** Divides by the same fixed unit factor.

### `KToKv`

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

- **In plain words:** Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a valve data sheet.

- **Call:** `KToKv[T Float](k, d T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | `T` (`float64` or `float32`) | no unit | loss coefficient | more than 0 |
| `d` | `T` (`float64` or `float32`) | metres | inside diameter of the pipe | more than 0 |

- **Result:** `T` and an `error`. The metric flow coefficient Kv.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): An input is not a finite number (NaN or infinity), or it is outside the limits in the Inputs table. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.KToKv(2.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("KToKv(2.0, 0.1) = %.10g\n", result)
```

```text
KToKv(2.0, 0.1) = 282.7433388
```

- **Method:** Uses the link between K, the pipe area and the Kv definition.

### `KvToK`

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

- **In plain words:** Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. Use it to add the valve to a pipe loss sum.

- **Call:** `KvToK[T Float](kv, d T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `kv` | `T` (`float64` or `float32`) | cubic metres per hour at 1 bar | metric flow coefficient | more than 0 |
| `d` | `T` (`float64` or `float32`) | metres | inside diameter of the pipe | more than 0 |

- **Result:** `T` and an `error`. The loss coefficient K (no unit).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): An input is not a finite number (NaN or infinity), or it is outside the limits in the Inputs table. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.KvToK(50.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("KvToK(50.0, 0.1) = %.10g\n", result)
```

```text
KvToK(50.0, 0.1) = 63.95503652
```

- **Method:** Uses the link between K, the pipe area and the Kv definition.

### `KToCv`

- **In plain words:** Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a US valve data sheet.

- **Call:** `KToCv[T Float](k, d T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | `T` (`float64` or `float32`) | no unit | loss coefficient | more than 0 |
| `d` | `T` (`float64` or `float32`) | metres | inside diameter of the pipe | more than 0 |

- **Result:** `T` and an `error`. The US flow coefficient Cv.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): An input is not a finite number (NaN or infinity), or it is outside the limits in the Inputs table. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.KToCv(2.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("KToCv(2.0, 0.1) = %.10g\n", result)
```

```text
KToCv(2.0, 0.1) = 326.8793558
```

- **Method:** Uses the link between K, the pipe area and the Cv definition.

### `CvToK`

- **In plain words:** Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. Use it to add the valve to a pipe loss sum.

- **Call:** `CvToK[T Float](cv, d T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `cv` | `T` (`float64` or `float32`) | US gallons per minute at 1 psi | US flow coefficient | more than 0 |
| `d` | `T` (`float64` or `float32`) | metres | inside diameter of the pipe | more than 0 |

- **Result:** `T` and an `error`. The loss coefficient K (no unit).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): An input is not a finite number (NaN or infinity), or it is outside the limits in the Inputs table. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.CvToK(50.0, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("CvToK(50.0, 0.1) = %.10g\n", result)
```

```text
CvToK(50.0, 0.1) = 85.48009062
```

- **Method:** Uses the link between K, the pipe area and the Cv definition.

### `ChangeKBasis`

- **In plain words:** Moves a loss coefficient K from one pipe size to another. You need it when K is given for one pipe and you work with the other pipe.

- **Call:** `ChangeKBasis[T Float](k1, d1, d2 T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k1` | `T` (`float64` or `float32`) | no unit | loss coefficient for the old pipe | 0 or more |
| `d1` | `T` (`float64` or `float32`) | any one length unit | old pipe diameter | more than 0 |
| `d2` | `T` (`float64` or `float32`) | same unit | new pipe diameter | more than 0 |

- **Result:** `T` and an `error`. The loss coefficient K for the new pipe (no unit).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): `k1` is below 0, a diameter is 0 or less, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.ChangeKBasis(0.5, 0.05, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("ChangeKBasis(0.5, 0.05, 0.1) = %.10g\n", result)
```

```text
ChangeKBasis(0.5, 0.05, 0.1) = 8
```

- **Method:** Multiplies K by the fourth power of the diameter ratio.

### `PressureDrop`

- **In plain words:** Tells you how much pressure a fitting takes from the flow. Use it when you know K, the fluid density and the speed.

- **Call:** `PressureDrop[T Float](k, rho, v T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | `T` (`float64` or `float32`) | no unit | loss coefficient | 0 or more |
| `rho` | `T` (`float64` or `float32`) | kg/m^3 | fluid density | more than 0 |
| `v` | `T` (`float64` or `float32`) | m/s | fluid speed in the pipe | any finite number |

- **Result:** `T` and an `error`. The pressure drop in pascals (Pa).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): `k` is below 0, `rho` is 0 or less, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.PressureDrop(2.0, 1000.0, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("PressureDrop(2.0, 1000.0, 3.0) = %.10g\n", result)
```

```text
PressureDrop(2.0, 1000.0, 3.0) = 9000
```

- **Method:** Half of K times density times speed squared.

### `KFromPressureDrop`

- **In plain words:** Tells you the loss coefficient K of a fitting from a pressure drop that you measured. Use it to turn a test result into a K value.

- **Call:** `KFromPressureDrop[T Float](dp, rho, v T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dp` | `T` (`float64` or `float32`) | Pa | measured pressure drop | 0 or more |
| `rho` | `T` (`float64` or `float32`) | kg/m^3 | fluid density | more than 0 |
| `v` | `T` (`float64` or `float32`) | m/s | fluid speed | not 0 |

- **Result:** `T` and an `error`. The loss coefficient K (no unit).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): `dp` is below 0, `rho` is 0 or less, `v` is 0, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.KFromPressureDrop(9000.0, 1000.0, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("KFromPressureDrop(9000.0, 1000.0, 3.0) = %.10g\n", result)
```

```text
KFromPressureDrop(9000.0, 1000.0, 3.0) = 2
```

- **Method:** Twice the pressure drop divided by density times speed squared.

### `ExpansionSudden`

- **In plain words:** Tells you the loss when a pipe gets wider in one step. You need it when a small pipe ends in a large pipe or a tank.

- **Call:** `ExpansionSudden[T Float](d1, d2 T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d1` | `T` (`float64` or `float32`) | any one length unit | small pipe diameter | more than 0 |
| `d2` | `T` (`float64` or `float32`) | same unit | large pipe diameter | more than 0 and not less than `d1` |

- **Result:** `T` and an `error`. The loss coefficient K (no unit), for the speed in the small pipe.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): A diameter is 0 or less, `d2` is smaller than `d1`, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.ExpansionSudden(0.05, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("ExpansionSudden(0.05, 0.1) = %.10g\n", result)
```

```text
ExpansionSudden(0.05, 0.1) = 0.5625
```

- **Method:** Borda-Carnot momentum balance.

### `ContractionSudden`

- **In plain words:** Tells you the loss when a pipe gets narrower in one step. You need it when a large pipe or a tank feeds a small pipe.

- **Call:** `ContractionSudden[T Float](d1, d2 T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d1` | `T` (`float64` or `float32`) | any one length unit | large pipe diameter | more than 0 |
| `d2` | `T` (`float64` or `float32`) | same unit | small pipe diameter | more than 0 and not more than `d1` |

- **Result:** `T` and an `error`. The loss coefficient K (no unit), for the speed in the small pipe.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): A diameter is 0 or less, `d2` is larger than `d1`, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.ContractionSudden(0.1, 0.05)
if err != nil {
	panic(err)
}
fmt.Printf("ContractionSudden(0.1, 0.05) = %.10g\n", result)
```

```text
ContractionSudden(0.1, 0.05) = 0.4955804785
```

- **Method:** A curve fit of the loss against the diameter ratio.

### `ContractionRounded`

- **In plain words:** Tells you the loss when a pipe gets narrower and the edge is rounded. A rounded edge gives a lower loss than a sharp edge.

- **Call:** `ContractionRounded[T Float](d1, d2, rc T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d1` | `T` (`float64` or `float32`) | any one length unit | large pipe diameter | more than 0 |
| `d2` | `T` (`float64` or `float32`) | same unit | small pipe diameter | more than 0 and not more than `d1` |
| `rc` | `T` (`float64` or `float32`) | same unit | radius of the rounded edge | from 0 to `d2` |

- **Result:** `T` and an `error`. The loss coefficient K (no unit), for the speed in the small pipe.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): A diameter is 0 or less, `d2` is larger than `d1`, `rc` is below 0 or above `d2`, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.ContractionRounded(0.1, 0.05, 0.01)
if err != nil {
	panic(err)
}
fmt.Printf("ContractionRounded(0.1, 0.05, 0.01) = %.10g\n", result)
```

```text
ContractionRounded(0.1, 0.05, 0.01) = 0.08765111455
```

- **Method:** A curve fit against the diameter ratio and the edge radius.

### `ContractionConical`

- **In plain words:** Tells you the loss in a tapered reducer, where a pipe narrows along a cone. You need it for a standard reducer fitting.

- **Call:** `ContractionConical[T Float](d1, d2, angle, fd T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d1` | `T` (`float64` or `float32`) | any one length unit | large pipe diameter | more than 0 |
| `d2` | `T` (`float64` or `float32`) | same unit | small pipe diameter | more than 0 and not more than `d1` |
| `angle` | `T` (`float64` or `float32`) | degrees | full angle of the cone | more than 0 and up to 180 |
| `fd` | `T` (`float64` or `float32`) | no unit | Darcy friction factor that you give | 0 or more |

- **Result:** `T` and an `error`. The loss coefficient K (no unit), for the speed in the small pipe.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): A diameter is 0 or less, `d2` is larger than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.ContractionConical(0.1, 0.05, 30.0, 0.02)
if err != nil {
	panic(err)
}
fmt.Printf("ContractionConical(0.1, 0.05, 30.0, 0.02) = %.10g\n", result)
```

```text
ContractionConical(0.1, 0.05, 30.0, 0.02) = 0.05030027702
```

- **Method:** A curve fit that uses the cone angle and the friction factor.

### `ContractionBeveled`

- **In plain words:** Tells you the loss when a pipe narrows through a short bevel (a sloped cut). You need it when the step has a sloped edge.

- **Call:** `ContractionBeveled[T Float](d1, d2, l, angle T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d1` | `T` (`float64` or `float32`) | any one length unit | large pipe diameter | more than 0 |
| `d2` | `T` (`float64` or `float32`) | same unit | small pipe diameter | more than 0 and not more than `d1` |
| `l` | `T` (`float64` or `float32`) | same unit | length of the bevel | 0 or more |
| `angle` | `T` (`float64` or `float32`) | degrees | full angle of the bevel | more than 0 and below 180 |

- **Result:** `T` and an `error`. The loss coefficient K (no unit), for the speed in the small pipe. It is 0 when `d1` equals `d2`.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): A diameter is 0 or less, `d2` is larger than `d1`, `l` is below 0, `angle` is outside its range, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.ContractionBeveled(0.1, 0.05, 0.02, 30.0)
if err != nil {
	panic(err)
}
fmt.Printf("ContractionBeveled(0.1, 0.05, 0.02, 30.0) = %.10g\n", result)
```

```text
ContractionBeveled(0.1, 0.05, 0.02, 30.0) = 0.354312614
```

- **Method:** A curve fit that uses the bevel length and angle.

### `DiffuserConical`

- **In plain words:** Tells you the loss in a cone that makes a pipe wider along its length. You need it to size a gradual widening.

- **Call:** `DiffuserConical[T Float](d1, d2, angle, fd T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d1` | `T` (`float64` or `float32`) | any one length unit | small pipe diameter | more than 0 |
| `d2` | `T` (`float64` or `float32`) | same unit | large pipe diameter | more than 0 and not less than `d1` |
| `angle` | `T` (`float64` or `float32`) | degrees | full angle of the cone | more than 0 and up to 180 |
| `fd` | `T` (`float64` or `float32`) | no unit | Darcy friction factor that you give | 0 or more |

- **Result:** `T` and an `error`. The loss coefficient K (no unit), for the speed in the small pipe.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): A diameter is 0 or less, `d2` is smaller than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.DiffuserConical(0.05, 0.1, 10.0, 0.02)
if err != nil {
	panic(err)
}
fmt.Printf("DiffuserConical(0.05, 0.1, 10.0, 0.02) = %.10g\n", result)
```

```text
DiffuserConical(0.05, 0.1, 10.0, 0.02) = 0.09259921127
```

- **Method:** A curve fit with one branch for small angles and one for large angles.

### `DiffuserCurved`

- **In plain words:** Tells you the loss in a widening pipe with curved walls. You need it when the change is smooth and not a straight cone.

- **Call:** `DiffuserCurved[T Float](d1, d2, l T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d1` | `T` (`float64` or `float32`) | any one length unit | small pipe diameter | more than 0 |
| `d2` | `T` (`float64` or `float32`) | same unit | large pipe diameter | more than 0 and not less than `d1` |
| `l` | `T` (`float64` or `float32`) | same unit | length of the widening | 0 or more |

- **Result:** `T` and an `error`. The loss coefficient K (no unit), for the speed in the small pipe.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): A diameter is 0 or less, `d2` is smaller than `d1`, `l` is below 0, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.DiffuserCurved(0.05, 0.1, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("DiffuserCurved(0.05, 0.1, 0.3) = %.10g\n", result)
```

```text
DiffuserCurved(0.05, 0.1, 0.3) = 0.717283125
```

- **Method:** A curve fit against the diameter ratio and the length.

### `DiffuserPipeReducer`

- **In plain words:** Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end.

- **Call:** `DiffuserPipeReducer[T Float](d1, d2, l, fd1, fd2 T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d1` | `T` (`float64` or `float32`) | any one length unit | small pipe diameter | more than 0 |
| `d2` | `T` (`float64` or `float32`) | same unit | large pipe diameter | more than `d1` |
| `l` | `T` (`float64` or `float32`) | same unit | length of the reducer | more than 0 |
| `fd1` | `T` (`float64` or `float32`) | no unit | Darcy friction factor at the small end | 0 or more |
| `fd2` | `T` (`float64` or `float32`) | no unit | Darcy friction factor at the large end | 0 or more |

- **Result:** `T` and an `error`. The loss coefficient K (no unit), for the speed in the small pipe.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): A diameter is 0 or less, `d1` is not smaller than `d2`, `l` is 0 or less, a friction factor is below 0, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.DiffuserPipeReducer(0.05, 0.1, 0.3, 0.02, 0.02)
if err != nil {
	panic(err)
}
fmt.Printf("DiffuserPipeReducer(0.05, 0.1, 0.3, 0.02, 0.02) = %.10g\n", result)
```

```text
DiffuserPipeReducer(0.05, 0.1, 0.3, 0.02, 0.02) = 0.03383639092
```

- **Method:** A curve fit that uses the diameter ratio, the length and the two friction factors.

### `EntranceSharp`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a sharp square edge. It takes no input, because the loss has one fixed value.

- **Call:** `EntranceSharp[T Float]() T`. Pass `float32` values to compute in single precision.
- **Inputs:**

This function takes no input.

- **Result:** `T`. The loss coefficient K (no unit). It is 0.57.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): It does not fail. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result := fluidfittings.EntranceSharp[float64]()
fmt.Printf("EntranceSharp() = %.10g\n", result)
```

```text
EntranceSharp() = 0.57
```

- **Method:** Returns the fixed value for a sharp-edged entrance.

### `EntranceRounded`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a rounded edge. Rounding the edge lowers the loss.

- **Call:** `EntranceRounded[T Float](d, rc T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `T` (`float64` or `float32`) | any one length unit | pipe diameter | more than 0 |
| `rc` | `T` (`float64` or `float32`) | same unit | radius of the rounded edge | 0 or more; a radius larger than `d` gives the value 0.03 |

- **Result:** `T` and an `error`. The loss coefficient K (no unit).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): `d` is 0 or less, `rc` is below 0, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.EntranceRounded(0.1, 0.02)
if err != nil {
	panic(err)
}
fmt.Printf("EntranceRounded(0.1, 0.02) = %.10g\n", result)
```

```text
EntranceRounded(0.1, 0.02) = 0.1146196687
```

- **Method:** A curve fit against the radius divided by the diameter.

### `EntranceAngled`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. You need it for an entrance that is cut at a slant.

- **Call:** `EntranceAngled[T Float](angle T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `angle` | `T` (`float64` or `float32`) | degrees | angle of the cut | more than 0 and up to 90 |

- **Result:** `T` and an `error`. The loss coefficient K (no unit).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): `angle` is 0 or less, above 90, or not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.EntranceAngled(30.0)
if err != nil {
	panic(err)
}
fmt.Printf("EntranceAngled(30.0) = %.10g\n", result)
```

```text
EntranceAngled(30.0) = 0.9798076211
```

- **Method:** A formula that uses the cosine of the angle.

### `EntranceBeveled`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall).

- **Call:** `EntranceBeveled[T Float](d, l, angle T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `T` (`float64` or `float32`) | any one length unit | pipe diameter | more than 0 |
| `l` | `T` (`float64` or `float32`) | same unit | length of the bevel | 0 or more |
| `angle` | `T` (`float64` or `float32`) | degrees | angle of the bevel | from 0 to 90 |

- **Result:** `T` and an `error`. The loss coefficient K (no unit).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): `d` is 0 or less, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.EntranceBeveled(0.1, 0.02, 30.0)
if err != nil {
	panic(err)
}
fmt.Printf("EntranceBeveled(0.1, 0.02, 30.0) = %.10g\n", result)
```

```text
EntranceBeveled(0.1, 0.02, 30.0) = 0.3209616553
```

- **Method:** A curve fit that uses the bevel length, the pipe diameter and the angle.

### `EntranceBeveledOrifice`

- **In plain words:** Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge.

- **Call:** `EntranceBeveledOrifice[T Float](d, do, l, angle T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `T` (`float64` or `float32`) | any one length unit | pipe diameter | more than 0 |
| `d_o` | `T` (`float64` or `float32`) | same unit | hole diameter | more than 0 and not more than `d` |
| `l` | `T` (`float64` or `float32`) | same unit | length of the bevel | 0 or more |
| `angle` | `T` (`float64` or `float32`) | degrees | angle of the bevel | from 0 to 90 |

- **Result:** `T` and an `error`. The loss coefficient K (no unit).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): A diameter is 0 or less, `d_o` is larger than `d`, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.EntranceBeveledOrifice(0.1, 0.05, 0.02, 30.0)
if err != nil {
	panic(err)
}
fmt.Printf("EntranceBeveledOrifice(0.1, 0.05, 0.02, 30.0) = %.10g\n", result)
```

```text
EntranceBeveledOrifice(0.1, 0.05, 0.02, 30.0) = 1.567881827
```

- **Method:** A curve fit that uses the diameter ratio, the bevel length and the angle.

### `EntranceDistance`

- **In plain words:** Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. You need it for a pipe that is not flush with the tank wall.

- **Call:** `EntranceDistance[T Float](d, t T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `T` (`float64` or `float32`) | any one length unit | pipe diameter | more than 0 |
| `t` | `T` (`float64` or `float32`) | same unit | distance that the pipe sticks into the tank | 0 or more |

- **Result:** `T` and an `error`. The loss coefficient K (no unit).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): `d` is 0 or less, `t` is below 0, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.EntranceDistance(0.1, 0.01)
if err != nil {
	panic(err)
}
fmt.Printf("EntranceDistance(0.1, 0.01) = %.10g\n", result)
```

```text
EntranceDistance(0.1, 0.01) = 0.57
```

- **Method:** A curve fit against the distance divided by the diameter.

### `ExitNormal`

- **In plain words:** Tells you the loss when a fluid leaves a pipe into a large tank. It takes no input, because the loss has one fixed value.

- **Call:** `ExitNormal[T Float]() T`. Pass `float32` values to compute in single precision.
- **Inputs:**

This function takes no input.

- **Result:** `T`. The loss coefficient K (no unit). It is 1.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): It does not fail. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result := fluidfittings.ExitNormal[float64]()
fmt.Printf("ExitNormal() = %.10g\n", result)
```

```text
ExitNormal() = 1
```

- **Method:** Returns the fixed value for an exit into a large space.

### `BendRounded`

- **In plain words:** Tells you the loss in a smooth bend. You need it to add an elbow or a curved pipe to a loss sum.

- **Call:** `BendRounded[T Float](d, rc, angle, fd T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `T` (`float64` or `float32`) | any one length unit | pipe diameter | more than 0 |
| `rc` | `T` (`float64` or `float32`) | same unit | radius of the bend | more than 0 |
| `angle` | `T` (`float64` or `float32`) | degrees | turn angle of the bend | more than 0 and up to 180 |
| `fd` | `T` (`float64` or `float32`) | no unit | Darcy friction factor that you give | 0 or more |

- **Result:** `T` and an `error`. The loss coefficient K (no unit).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): `d` or `rc` is 0 or less, `angle` is outside its range, `fd` is below 0, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.BendRounded(0.1, 0.15, 90.0, 0.02)
if err != nil {
	panic(err)
}
fmt.Printf("BendRounded(0.1, 0.15, 90.0, 0.02) = %.10g\n", result)
```

```text
BendRounded(0.1, 0.15, 90.0, 0.02) = 0.2425918809
```

- **Method:** A curve fit that uses the radius, the angle and the friction factor.

### `BendMiter`

- **In plain words:** Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together.

- **Call:** `BendMiter[T Float](angle T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `angle` | `T` (`float64` or `float32`) | degrees | turn angle of the bend | more than 0 and up to 180 |

- **Result:** `T` and an `error`. The loss coefficient K (no unit).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): `angle` is outside its range or not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.BendMiter(90.0)
if err != nil {
	panic(err)
}
fmt.Printf("BendMiter(90.0) = %.10g\n", result)
```

```text
BendMiter(90.0) = 1.202081528
```

- **Method:** A curve fit against the angle.

### `OrificeCoefficient`

- **In plain words:** Tells you the discharge coefficient of an orifice plate. It tells you how much of the ideal flow really passes. You need it to turn a pressure difference into a flow.

- **Call:** `OrificeCoefficient[T Float](d, do, reD T, taps Taps) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `T` (`float64` or `float32`) | metres | pipe diameter | more than 0 |
| `d_o` | `T` (`float64` or `float32`) | metres | hole diameter | more than 0 and less than `d` |
| `re_d` | `T` (`float64` or `float32`) | no unit | Reynolds number of the pipe flow | more than 0 |
| `taps` | `Taps` | none | where the pressure taps are | `TapsCorner`, `TapsFlange` or `TapsDAndHalfD` |

- **Result:** `T` and an `error`. The discharge coefficient (no unit).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): A diameter is 0 or less, `d_o` is not smaller than `d`, `re_d` is 0 or less, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.OrificeCoefficient(0.1, 0.05, 100000.0, fluidfittings.TapsCorner)
if err != nil {
	panic(err)
}
fmt.Printf("OrificeCoefficient(0.1, 0.05, 100000.0, TapsCorner) = %.10g\n", result)
```

```text
OrificeCoefficient(0.1, 0.05, 100000.0, TapsCorner) = 0.6068731633
```

- **Method:** The Reader-Harris/Gallagher equation of ISO 5167-2.

### `OrificeExpansibility`

- **In plain words:** Tells you the expansion factor of a gas that flows through an orifice plate. The gas gets thinner as its pressure falls. This factor corrects for that.

- **Call:** `OrificeExpansibility[T Float](d, do, p1, p2, kappa T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `T` (`float64` or `float32`) | any one length unit | pipe diameter | more than 0 |
| `d_o` | `T` (`float64` or `float32`) | same unit | hole diameter | more than 0 and not more than `d` |
| `p1` | `T` (`float64` or `float32`) | any one pressure unit | pressure before the plate | more than 0 |
| `p2` | `T` (`float64` or `float32`) | same unit | pressure after the plate | more than 0 and not more than `p1` |
| `kappa` | `T` (`float64` or `float32`) | no unit | isentropic exponent of the gas | more than 0 |

- **Result:** `T` and an `error`. The expansibility factor (no unit).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): A diameter or pressure is 0 or less, `d_o` is larger than `d`, `p2` is larger than `p1`, `kappa` is 0 or less, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.OrificeExpansibility(0.1, 0.05, 200000.0, 190000.0, 1.4)
if err != nil {
	panic(err)
}
fmt.Printf("OrificeExpansibility(0.1, 0.05, 200000.0, 190000.0, 1.4) = %.10g\n", result)
```

```text
OrificeExpansibility(0.1, 0.05, 200000.0, 190000.0, 1.4) = 0.9866664787
```

- **Method:** The formula of ISO 5167-2.

### `OrificePressureLoss`

- **In plain words:** Tells you how much pressure the orifice plate takes from the flow for good. This differs from the pressure difference that you measure across it.

- **Call:** `OrificePressureLoss[T Float](d, do, c, dp T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `T` (`float64` or `float32`) | metres | pipe diameter | more than 0 |
| `d_o` | `T` (`float64` or `float32`) | metres | hole diameter | more than 0 and not more than `d` |
| `c` | `T` (`float64` or `float32`) | no unit | discharge coefficient | more than 0 |
| `dp` | `T` (`float64` or `float32`) | Pa | measured pressure difference | 0 or more |

- **Result:** `T` and an `error`. The permanent pressure loss in pascals (Pa).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): A diameter or `c` is 0 or less, `d_o` is larger than `d`, `dp` is below 0, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.OrificePressureLoss(0.1, 0.05, 0.6, 5000.0)
if err != nil {
	panic(err)
}
fmt.Printf("OrificePressureLoss(0.1, 0.05, 0.6, 5000.0) = %.10g\n", result)
```

```text
OrificePressureLoss(0.1, 0.05, 0.6, 5000.0) = 3672.326565
```

- **Method:** The formula of ISO 5167-2.

### `OrificeLossCoefficient`

- **In plain words:** Tells you the loss coefficient K of an orifice plate. You need it to add the plate to a pipe loss sum.

- **Call:** `OrificeLossCoefficient[T Float](d, do, c T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `T` (`float64` or `float32`) | any one length unit | pipe diameter | more than 0 |
| `d_o` | `T` (`float64` or `float32`) | same unit | hole diameter | more than 0 and not more than `d` |
| `c` | `T` (`float64` or `float32`) | no unit | discharge coefficient | more than 0 |

- **Result:** `T` and an `error`. The loss coefficient K (no unit), for the speed in the pipe.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): A diameter or `c` is 0 or less, `d_o` is larger than `d`, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.OrificeLossCoefficient(0.1, 0.05, 0.6)
if err != nil {
	panic(err)
}
fmt.Printf("OrificeLossCoefficient(0.1, 0.05, 0.6) = %.10g\n", result)
```

```text
OrificeLossCoefficient(0.1, 0.05, 0.6) = 30.60272137
```

- **Method:** The formula of ISO 5167-2.

### `OrificeQuarterCircleCoefficient`

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

- **In plain words:** Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. It is made for slow, thick fluids.

- **Call:** `OrificeQuarterCircleCoefficient[T Float](d, do T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `T` (`float64` or `float32`) | metres | pipe diameter | more than 0 |
| `d_o` | `T` (`float64` or `float32`) | metres | hole diameter | more than 0 and less than `d` |

- **Result:** `T` and an `error`. The discharge coefficient (no unit). The function does not check the range of use.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.OrificeQuarterCircleCoefficient(0.1, 0.05)
if err != nil {
	panic(err)
}
fmt.Printf("OrificeQuarterCircleCoefficient(0.1, 0.05) = %.10g\n", result)
```

```text
OrificeQuarterCircleCoefficient(0.1, 0.05) = 0.801835
```

- **Method:** A fit against the diameter ratio, as in ISO 15377.

### `OrificeCoefficientFromLoss`

- **In plain words:** Tells you the discharge coefficient of an orifice when you know its loss coefficient K. It is the reverse of `orifice_loss_coefficient`.

- **Call:** `OrificeCoefficientFromLoss[T Float](d, do, k T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `T` (`float64` or `float32`) | any one length unit | pipe diameter | more than 0 |
| `d_o` | `T` (`float64` or `float32`) | same unit | hole diameter | more than 0 and less than `d` |
| `k` | `T` (`float64` or `float32`) | no unit | loss coefficient | more than 0 |

- **Result:** `T` and an `error`. The discharge coefficient (no unit).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): A diameter or `k` is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.OrificeCoefficientFromLoss(0.1, 0.05, 10.0)
if err != nil {
	panic(err)
}
fmt.Printf("OrificeCoefficientFromLoss(0.1, 0.05, 10.0) = %.10g\n", result)
```

```text
OrificeCoefficientFromLoss(0.1, 0.05, 10.0) = 0.9585724646
```

- **Method:** Solves the loss formula of the orifice for the coefficient.

### `Isa1932NozzleCoefficient`

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

- **In plain words:** Tells you the discharge coefficient of an ISA 1932 nozzle. You need it to turn a pressure difference into a flow.

- **Call:** `Isa1932NozzleCoefficient[T Float](d, do, reD T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `T` (`float64` or `float32`) | any one length unit | pipe diameter | more than 0 |
| `d_o` | `T` (`float64` or `float32`) | same unit | throat diameter | more than 0 and not more than `d` |
| `re_d` | `T` (`float64` or `float32`) | no unit | Reynolds number of the pipe flow | more than 0 |

- **Result:** `T` and an `error`. The discharge coefficient (no unit). The function does not check the range of use of the standard.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.Isa1932NozzleCoefficient(0.1, 0.05, 100000.0)
if err != nil {
	panic(err)
}
fmt.Printf("Isa1932NozzleCoefficient(0.1, 0.05, 100000.0) = %.10g\n", result)
```

```text
Isa1932NozzleCoefficient(0.1, 0.05, 100000.0) = 0.9732550602
```

- **Method:** The equation of ISO 5167-3.

### `LongRadiusNozzleCoefficient`

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

- **In plain words:** Tells you the discharge coefficient of a long radius nozzle. You need it to turn a pressure difference into a flow.

- **Call:** `LongRadiusNozzleCoefficient[T Float](d, do, reD T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `T` (`float64` or `float32`) | any one length unit | pipe diameter | more than 0 |
| `d_o` | `T` (`float64` or `float32`) | same unit | throat diameter | more than 0 and not more than `d` |
| `re_d` | `T` (`float64` or `float32`) | no unit | Reynolds number of the pipe flow | more than 0 |

- **Result:** `T` and an `error`. The discharge coefficient (no unit). The function does not check the range of use of the standard.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.LongRadiusNozzleCoefficient(0.1, 0.05, 100000.0)
if err != nil {
	panic(err)
}
fmt.Printf("LongRadiusNozzleCoefficient(0.1, 0.05, 100000.0) = %.10g\n", result)
```

```text
LongRadiusNozzleCoefficient(0.1, 0.05, 100000.0) = 0.9818984761
```

- **Method:** The equation of ISO 5167-3.

### `VenturiNozzleCoefficient`

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

- **In plain words:** Tells you the discharge coefficient of a venturi nozzle. It does not depend on the Reynolds number, so it takes no flow input.

- **Call:** `VenturiNozzleCoefficient[T Float](d, do T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `T` (`float64` or `float32`) | any one length unit | pipe diameter | more than 0 |
| `d_o` | `T` (`float64` or `float32`) | same unit | throat diameter | more than 0 and less than `d` |

- **Result:** `T` and an `error`. The discharge coefficient (no unit). The function does not check the range of use of the standard.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.VenturiNozzleCoefficient(0.1, 0.05)
if err != nil {
	panic(err)
}
fmt.Printf("VenturiNozzleCoefficient(0.1, 0.05) = %.10g\n", result)
```

```text
VenturiNozzleCoefficient(0.1, 0.05) = 0.9771379419
```

- **Method:** The equation of ISO 5167-3.

### `NozzleExpansibility`

- **In plain words:** Tells you the expansion factor of a gas that flows through a nozzle. The gas gets thinner as its pressure falls. This factor corrects for that.

- **Call:** `NozzleExpansibility[T Float](d, do, p1, p2, kappa T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `T` (`float64` or `float32`) | any one length unit | pipe diameter | more than 0 |
| `d_o` | `T` (`float64` or `float32`) | same unit | throat diameter | more than 0 and less than `d` |
| `p1` | `T` (`float64` or `float32`) | any one pressure unit | pressure before the nozzle | more than 0 |
| `p2` | `T` (`float64` or `float32`) | same unit | pressure after the nozzle | more than 0 and not more than `p1` |
| `kappa` | `T` (`float64` or `float32`) | no unit | isentropic exponent of the gas | more than 1 |

- **Result:** `T` and an `error`. The expansibility factor (no unit).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): A diameter or pressure is 0 or less, `d_o` is not smaller than `d`, `p2` is larger than `p1`, `kappa` is 1 or less, or an input is not finite. It also fails when the result is not finite. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.NozzleExpansibility(0.1, 0.05, 200000.0, 190000.0, 1.4)
if err != nil {
	panic(err)
}
fmt.Printf("NozzleExpansibility(0.1, 0.05, 200000.0, 190000.0, 1.4) = %.10g\n", result)
```

```text
NozzleExpansibility(0.1, 0.05, 200000.0, 190000.0, 1.4) = 0.9705633992
```

- **Method:** The formula of ISO 5167-3.

### `MassFlow`

Withdrawn: see [WITHDRAWN.md](../docs/WITHDRAWN.md). The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.

- **In plain words:** Tells you how much fluid flows in a pipe when you measured the pressure difference across a meter. Use it to read a flow from a meter gauge.

- **Call:** `MassFlow[T Float](meter Meter, d, do, dp, rho, mu, epsilon T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `meter` | `Meter` | none | the kind of meter | a `Meter` from `NewOrificeMeter`, `NewIsa1932NozzleMeter`, `NewLongRadiusNozzleMeter` or `NewVenturiNozzleMeter` |
| `d` | `T` (`float64` or `float32`) | metres | pipe diameter | more than 0 |
| `d_o` | `T` (`float64` or `float32`) | metres | throat or hole diameter | more than 0 and less than `d` |
| `dp` | `T` (`float64` or `float32`) | Pa | measured pressure difference | more than 0 |
| `rho` | `T` (`float64` or `float32`) | kg/m^3 | fluid density before the meter | more than 0 |
| `mu` | `T` (`float64` or `float32`) | Pa s | dynamic viscosity | more than 0 |
| `epsilon` | `T` (`float64` or `float32`) | no unit | expansion factor | more than 0 and up to 1 (use 1 for a liquid) |

- **Result:** `T` and an `error`. The mass flow in kilograms per second (kg/s).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): An input is out of range or not finite, `d_o` is not smaller than `d`, the coefficient function fails, or the repeated solution does not settle in 100 steps. Correct the input that the `Name` field gives.
- `ErrNoConvergence` (`*NoConvergenceError`): the repeated solution does not settle in 100 steps. Check that the inputs describe a real flow.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.MassFlow(fluidfittings.NewOrificeMeter(fluidfittings.TapsCorner), 0.1, 0.05, 100.0, 1000.0, 0.001, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("MassFlow(NewOrificeMeter(TapsCorner), 0.1, 0.05, 100.0, 1000.0, 0.001, 1.0) = %.10g\n", result)
```

```text
MassFlow(NewOrificeMeter(TapsCorner), 0.1, 0.05, 100.0, 1000.0, 0.001, 1.0) = 0.5643632399
```

- **Method:** Repeats a guess of the flow until the discharge coefficient and the flow agree.

### `DifferentialPressure`

Withdrawn: see [WITHDRAWN.md](../docs/WITHDRAWN.md). The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.

- **In plain words:** Tells you the pressure difference that a meter shows for a given flow. Use it to check what a gauge must read.

- **Call:** `DifferentialPressure[T Float](meter Meter, d, do, qm, rho, mu, epsilon T) (T, error)`. Pass `float32` values to compute in single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `meter` | `Meter` | none | the kind of meter | a `Meter` from `NewOrificeMeter`, `NewIsa1932NozzleMeter`, `NewLongRadiusNozzleMeter` or `NewVenturiNozzleMeter` |
| `d` | `T` (`float64` or `float32`) | metres | pipe diameter | more than 0 |
| `d_o` | `T` (`float64` or `float32`) | metres | throat or hole diameter | more than 0 and less than `d` |
| `qm` | `T` (`float64` or `float32`) | kg/s | mass flow | more than 0 |
| `rho` | `T` (`float64` or `float32`) | kg/m^3 | fluid density before the meter | more than 0 |
| `mu` | `T` (`float64` or `float32`) | Pa s | dynamic viscosity | more than 0 |
| `epsilon` | `T` (`float64` or `float32`) | no unit | expansion factor | more than 0 and up to 1 (use 1 for a liquid) |

- **Result:** `T` and an `error`. The pressure difference in pascals (Pa).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`): An input is out of range or not finite, `d_o` is not smaller than `d`, or the coefficient function fails. Correct the input that the `Name` field gives.
- `ErrNoValue` (`*NoValueError`): the result is not finite in the chosen type. Use inputs in a smaller range.

- **Example:**

```go
result, err := fluidfittings.DifferentialPressure(fluidfittings.NewOrificeMeter(fluidfittings.TapsCorner), 0.1, 0.05, 0.5, 1000.0, 0.001, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("DifferentialPressure(NewOrificeMeter(TapsCorner), 0.1, 0.05, 0.5, 1000.0, 0.001, 1.0) = %.10g\n", result)
```

```text
DifferentialPressure(NewOrificeMeter(TapsCorner), 0.1, 0.05, 0.5, 1000.0, 0.001, 1.0) = 78.08831597
```

- **Method:** Solves the meter flow equation directly for the pressure difference.

## Errors

- A calculation function returns `(value, error)`. `EntranceSharp` and `ExitNormal` return a value only.
- On success, `error` is `nil`. On failure, the value is zero.
- Use `errors.Is` with `ErrInvalidInput`, `ErrNoValue` or `ErrNoConvergence` to find the kind of error. It also works on an error that you wrapped with `fmt.Errorf` and `%w`.
- Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the fields. Do not parse the message text.

| Sentinel | Type for `errors.As` | Fields | Message |
| --- | --- | --- | --- |
| `ErrInvalidInput` | `*InvalidInputError` | `Name` (the input, for example `d_o` or `re_d`), `Reason` | `invalid input {Name}: {Reason}` |
| `ErrNoValue` | `*NoValueError` | `Reason` | `no value: {Reason}` |
| `ErrNoConvergence` | `*NoConvergenceError` | `Reason` | `no convergence: {Reason}` |

- Invalid input means an input is not finite or is out of its range. The function reports the first bad input.
- No value means that the result is not finite in the chosen type.
- No convergence means that the repeated solution of the meter flow did not settle in 100 steps.

## Number types

- Each calculation function is generic: `func Name[T Float](...)`. `Float` means `float32` or `float64`.
- All inputs of one call have the same type `T`, and the result has type `T`.
- With `float64` inputs, the function computes in double precision. With `float32` inputs, it computes in single precision. Single precision uses less memory and has fewer digits.
- An untyped constant such as `0.05` becomes `float64`. Write `float32(0.05)` to get single precision.
- `EntranceSharp` and `ExitNormal` have no input. Choose the type in brackets: `EntranceSharp[float32]()`.
- `Taps` and `Meter` are plain types, not generic. `Taps` is `TapsCorner`, `TapsFlange` or `TapsDAndHalfD`. A `Meter` has a `Kind` and, for an orifice, its `Taps`.
- A Go result can differ from the Rust result in the last bits.

## Accuracy

The checks compare each function with a slow, exact calculation that uses 60 digits (mpmath). A second check uses 100 digits. The checks hold 2,905 rows for `float64` and 2,857 rows for `float32`. 445 rows of each type test an error.

The largest error is 27.98 for `float64` and 17.93 for `float32`. The unit is machine epsilon times the size of the result, not percent. Machine epsilon is the smallest step between two numbers that the computer can tell apart. Each function has its own bound. The [validation report](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/validation-report.json) lists the largest error of each function.

These numbers show how well the code matches the formulas. They do not show how well a formula matches a real pipe.

The Go code takes the same arithmetic steps as the Rust code. The Go tests hold every row within the bound of that row.

Not in this language: batch_kernel, change_k_basis_batch, expansion_sudden_batch, k_from_pressure_drop_batch, pressure_drop_batch

The batch functions are in the Rust library only.

## Release notes

Newest first. These notes list what a Go user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/CHANGELOG.md).

### Unreleased

- The Go package is in the `go/` folder of the repository. Install it with `go get ricemath.com/fluid-fittings@v0.1.2`, or build it from a checkout.
- This page has a section for each function.

### 0.1.2

- First version of the Go package. It has all 38 functions on this page, for `float64` and `float32`.
- The Rust crate `ricemath-fluid-fittings` 0.1.1 is on crates.io (2026-12-08). The Go code is not in a registry.

### 0.1.0

- First release of the Rust crate (2026-12-08). It has 32 functions. The Go package has the same functions and some more.

## Help

To report a problem or ask a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-fluid-fittings/issues).

## Technical notes

Withdrawn: see [WITHDRAWN.md](../docs/WITHDRAWN.md). These functions give no value: `OrificeQuarterCircleCoefficient`.

These notes are for people who work on the Go package.

- A release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).
- Go `math` functions do not use the Rust `libm` algorithms. Go also computes `float32` transcendental functions in `float64` and then rounds. So results are not bit-identical to Rust.
- Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the product first, so no machine fuses the steps into one.
- The tests hold every fixture result within the bound of its fixture row: `abs(y - o) <= k * eps * scale`. A zero scale needs exact equality.
- The page examples run in `go/pages_test.go`. A test builds a program from each example block and compares its output with the text block after it.
- The optional package `ricemath.com/fluid-fittings/cgo` calls the Rust results through the C library. Build the static library first with `cargo build --release -p ricemath-fluid-fittings-capi`. It needs cgo. It has 32 functions, each in both precisions, with the suffix `F32` for `float32`. `ContractionBeveled`, `DiffuserCurved`, `DiffuserPipeReducer`, `EntranceBeveledOrifice`, `OrificeQuarterCircleCoefficient` and `OrificeCoefficientFromLoss` are only in the pure Go package.
- More: https://pkg.go.dev/ricemath.com/fluid-fittings and [docs/go.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/go.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
