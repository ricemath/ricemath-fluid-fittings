# ricemath-fluid-fittings for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/cobol/README.md)

## What this library does

This library is a set of small calculations for pipes. Water, oil, air and other fluids flow through pipes. Bends, valves and changes of pipe size take some pressure away from the flow. The library tells you how much. It also reads a flow from a meter, such as an orifice plate or a nozzle.

This page is for Visual Basic .NET (VB.NET) on .NET 10 or newer. A Visual Basic program calls the assembly `RiceMath.FluidFittings`, which is the C# package of this library. There is no second wrapper. Visual Basic for Applications (VBA) in Office is not covered here. For Excel, read the page [Excel](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md).

## Install

You need the .NET 10 SDK and a Rust toolchain. The package is not on a package index. Run this step in a copy of this repository to build the C library:

```sh
cargo build --release -p ricemath-fluid-fittings-capi
```

Add a project reference to the C# assembly in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="csharp/src/RiceMath.FluidFittings.csproj" />
</ItemGroup>
```

Write the path from your project to the copy of this repository. Set the environment variable `RICEMATH_FLUID_FITTINGS_LIB` to the path of the built C library, for example `export RICEMATH_FLUID_FITTINGS_LIB=$PWD/target/release/libricemath_fluid_fittings_capi.so`. The file is `libricemath_fluid_fittings_capi.dylib` on macOS and `ricemath_fluid_fittings_capi.dll` on Windows.

## Quick start

A program that gets a result, a result with a standard deviation, and an error:

```vb
Imports System.Globalization
Imports RiceMath.FluidFittings

Module Example
    Sub Main()
        Dim c As CultureInfo = CultureInfo.InvariantCulture
        Console.WriteLine(FluidFittings.CvToK(10.0, 0.05).ToString("F6", c))
        Console.WriteLine(FluidFittings.ExpansionSudden(0.05, 0.1).ToString("F6", c))
        Dim flow As Double = FluidFittings.MassFlow(Meter.OrificeCorner, 0.1, 0.05, 100.0, 998.0, 0.001, 1.0)
        Console.WriteLine(flow.ToString("F6", c) & " kg/s")
        Dim r As UncertainResult = FluidFittings.CvToK(New Measured(10.0, 0.5), Measured.Exact(0.05))
        Console.WriteLine(r.StdDev.ToString("F6", c))
        Console.WriteLine(FluidFittings.BendMiter(New Measured(179.0, 1.0)))
        Try
            FluidFittings.ContractionSudden(-0.1, 0.05)
        Catch e As FluidFittingsException
            Console.WriteLine(e.Kind.ToString())
            Console.WriteLine(e.Field)
            Console.WriteLine(e.Reason)
        End Try
    End Sub
End Module
```

Output:

```text
133.562642
0.562500
0.563810 kg/s
13.356264
2.979692 +/- 0.0006167979 (near_limit: angle)
InvalidInput
d1
must be finite and greater than 0
```

Write `10.0`, not `10`, for a `Double`. A whole number such as `10` can pick the `Single` form of the method.

## Errors

When the C library rejects an input, the method throws `FluidFittingsException`. Your program goes on. Catch it with `Try` and `Catch`. The exception has these parts:

- `Kind`: an `ErrorKind`, one of `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic` and `UnknownError`;
- `Field`: the name of the argument that is wrong, or an empty text;
- `ArgumentPosition`: the place of that argument, from 0, or -1;
- `Reason`: the reason in words, or an empty text;
- `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`: each is `Nothing` when the library gives no such number.

The example above shows an error. Its last three lines are the `Kind`, the `Field` and the `Reason`.

## Numbers with a standard deviation

Use this part only if you have a standard deviation for your inputs. A measured number is `New Measured(value, stdDev)`, in the unit of the value. `Measured.Exact(x)` is an exact input (standard deviation 0). Give one `Measured` for each real input, in the order of the plain call. The result is an `UncertainResult` with `Value`, `StdDev`, `Gradient` and `Warnings`. `Value` has the same bits as the plain result.

A note such as `near_limit: angle` means that the nominal value plus or minus 2 standard deviations leaves the range of that input. The result is complete. Read `Warnings`, or print the result: the note is in the text. A nominal value outside the range is an error, as in the plain call. A negative, infinite or NaN standard deviation throws `FluidFittingsException` with `Kind` equal to `ErrorKind.InvalidStdDev` and `Field` equal to `std_dev`.

For correlated inputs, call the method with the ending `Propagate`. It takes an array of values, an array of standard deviations, and an optional correlation matrix.

## Functions

Each function is a shared method of `FluidFittings`, in PascalCase. A method with `Double` arguments returns a `Double`. A method with `Single` arguments has the same name and computes in single precision. The meter and the taps are the enums `Meter` and `Taps`. `FluidFittings.Version` gives the version of the library as text. The two methods without inputs use `EntranceSharpF32()` and `ExitNormalF32()` for single precision.

Not in this language: errorKind, errorKindName. The package reads the status code inside the exception; use `Kind`.

| Function | What it does |
|---|---|
| `ChangeKBasis` | Moves a loss coefficient K from one pipe size to another. |
| `KFromPressureDrop` | Tells you the loss coefficient K of a fitting from a pressure drop that you measured. |
| `PressureDrop` | Tells you how much pressure a fitting takes from the flow. |
| `BendMiter` | Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together. |
| `BendRounded` | Tells you the loss in a smooth bend. |
| `ContractionBeveled` | Tells you the loss when a pipe narrows through a short bevel (a sloped cut). |
| `ContractionConical` | Tells you the loss in a tapered reducer, where a pipe narrows along a cone. |
| `ContractionRounded` | Tells you the loss when a pipe gets narrower and the edge is rounded. |
| `ContractionSudden` | Tells you the loss when a pipe gets narrower in one step. |
| `DiffuserConical` | Tells you the loss in a cone that makes a pipe wider along its length. |
| `DiffuserCurved` | Tells you the loss in a widening pipe with curved walls. |
| `DiffuserPipeReducer` | Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end. |
| `EntranceAngled` | Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. |
| `EntranceBeveled` | Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall). |
| `EntranceBeveledOrifice` | Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge. |
| `EntranceDistance` | Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. |
| `EntranceRounded` | Tells you the loss when a fluid enters a pipe through a rounded edge. |
| `EntranceSharp` | Tells you the loss when a fluid enters a pipe through a sharp square edge. |
| `ExitNormal` | Tells you the loss when a fluid leaves a pipe into a large tank. |
| `ExpansionSudden` | Tells you the loss when a pipe gets wider in one step. |
| `DifferentialPressure` | Tells you the pressure difference that a meter shows for a given flow. |
| `MassFlow` | Tells you how much fluid flows in a pipe when you measured the pressure difference across a meter. |
| `Isa1932NozzleCoefficient` | Tells you the discharge coefficient of an ISA 1932 nozzle. |
| `LongRadiusNozzleCoefficient` | Tells you the discharge coefficient of a long radius nozzle. |
| `NozzleExpansibility` | Tells you the expansion factor of a gas that flows through a nozzle. |
| `VenturiNozzleCoefficient` | Tells you the discharge coefficient of a venturi nozzle. |
| `OrificeCoefficient` | Tells you the discharge coefficient of an orifice plate. |
| `OrificeCoefficientFromLoss` | Tells you the discharge coefficient of an orifice when you know its loss coefficient K. |
| `OrificeExpansibility` | Tells you the expansion factor of a gas that flows through an orifice plate. |
| `OrificeLossCoefficient` | Tells you the loss coefficient K of an orifice plate. |
| `OrificePressureLoss` | Tells you how much pressure the orifice plate takes from the flow for good. |
| `OrificeQuarterCircleCoefficient` | Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. |
| `CvToK` | Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. |
| `CvToKv` | Changes a US valve rating (Cv) into the metric rating (Kv). |
| `KToCv` | Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. |
| `KToKv` | Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. |
| `KvToCv` | Changes a metric valve rating (Kv) into the US rating (Cv). |
| `KvToK` | Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. |

### ChangeKBasis

**In plain words:** Moves a loss coefficient K from one pipe size to another. You need it when K is given for one pipe and you work with the other pipe.

**Inputs:**
- `k1` (no unit): loss coefficient for the old pipe; 0 or more
- `d1` (any one length unit): old pipe diameter; more than 0
- `d2` (same unit): new pipe diameter; more than 0

**Result:** The loss coefficient K for the new pipe (no unit).

**It fails when:** `k1` is below 0, a diameter is 0 or less, or an input is not finite.

Call it as `FluidFittings.ChangeKBasis(...)` with `double` arguments, or with `float` arguments for single precision.

### KFromPressureDrop

**In plain words:** Tells you the loss coefficient K of a fitting from a pressure drop that you measured. Use it to turn a test result into a K value.

**Inputs:**
- `dp` (Pa): measured pressure drop; 0 or more
- `rho` (kg/m^3): fluid density; more than 0
- `v` (m/s): fluid speed; not 0

**Result:** The loss coefficient K (no unit).

**It fails when:** `dp` is below 0, `rho` is 0 or less, `v` is 0, or an input is not finite.

Call it as `FluidFittings.KFromPressureDrop(...)` with `double` arguments, or with `float` arguments for single precision.

### PressureDrop

**In plain words:** Tells you how much pressure a fitting takes from the flow. Use it when you know K, the fluid density and the speed.

**Inputs:**
- `k` (no unit): loss coefficient; 0 or more
- `rho` (kg/m^3): fluid density; more than 0
- `v` (m/s): fluid speed in the pipe; any finite number

**Result:** The pressure drop in pascals (Pa).

**It fails when:** `k` is below 0, `rho` is 0 or less, or an input is not finite.

Call it as `FluidFittings.PressureDrop(...)` with `double` arguments, or with `float` arguments for single precision.

### BendMiter

**In plain words:** Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together.

**Inputs:**
- `angle` (degrees): turn angle of the bend; more than 0 and up to 180

**Result:** The loss coefficient K (no unit).

**It fails when:** `angle` is outside its range or not finite.

Call it as `FluidFittings.BendMiter(...)` with `double` arguments, or with `float` arguments for single precision.

### BendRounded

**In plain words:** Tells you the loss in a smooth bend. You need it to add an elbow or a curved pipe to a loss sum.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `rc` (same unit): radius of the bend; more than 0
- `angle` (degrees): turn angle of the bend; more than 0 and up to 180
- `fd` (no unit): Darcy friction factor that you give; 0 or more

**Result:** The loss coefficient K (no unit).

**It fails when:** `d` or `rc` is 0 or less, `angle` is outside its range, `fd` is below 0, or an input is not finite.

Call it as `FluidFittings.BendRounded(...)` with `double` arguments, or with `float` arguments for single precision.

### ContractionBeveled

**In plain words:** Tells you the loss when a pipe narrows through a short bevel (a sloped cut). You need it when the step has a sloped edge.

**Inputs:**
- `d1` (any one length unit): large pipe diameter; more than 0
- `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`
- `l` (same unit): length of the bevel; 0 or more
- `angle` (degrees): full angle of the bevel; more than 0 and below 180

**Result:** The loss coefficient K (no unit), for the speed in the small pipe. It is 0 when `d1` equals `d2`.

**It fails when:** A diameter is 0 or less, `d2` is larger than `d1`, `l` is below 0, `angle` is outside its range, or an input is not finite.

Call it as `FluidFittings.ContractionBeveled(...)` with `double` arguments, or with `float` arguments for single precision.

### ContractionConical

**In plain words:** Tells you the loss in a tapered reducer, where a pipe narrows along a cone. You need it for a standard reducer fitting.

**Inputs:**
- `d1` (any one length unit): large pipe diameter; more than 0
- `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`
- `angle` (degrees): full angle of the cone; more than 0 and up to 180
- `fd` (no unit): Darcy friction factor that you give; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is larger than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite.

Call it as `FluidFittings.ContractionConical(...)` with `double` arguments, or with `float` arguments for single precision.

### ContractionRounded

**In plain words:** Tells you the loss when a pipe gets narrower and the edge is rounded. A rounded edge gives a lower loss than a sharp edge.

**Inputs:**
- `d1` (any one length unit): large pipe diameter; more than 0
- `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`
- `rc` (same unit): radius of the rounded edge; from 0 to `d2`

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is larger than `d1`, `rc` is below 0 or above `d2`, or an input is not finite.

Call it as `FluidFittings.ContractionRounded(...)` with `double` arguments, or with `float` arguments for single precision.

### ContractionSudden

**In plain words:** Tells you the loss when a pipe gets narrower in one step. You need it when a large pipe or a tank feeds a small pipe.

**Inputs:**
- `d1` (any one length unit): large pipe diameter; more than 0
- `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is larger than `d1`, or an input is not finite.

Call it as `FluidFittings.ContractionSudden(...)` with `double` arguments, or with `float` arguments for single precision.

### DiffuserConical

**In plain words:** Tells you the loss in a cone that makes a pipe wider along its length. You need it to size a gradual widening.

**Inputs:**
- `d1` (any one length unit): small pipe diameter; more than 0
- `d2` (same unit): large pipe diameter; more than 0 and not less than `d1`
- `angle` (degrees): full angle of the cone; more than 0 and up to 180
- `fd` (no unit): Darcy friction factor that you give; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is smaller than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite.

Call it as `FluidFittings.DiffuserConical(...)` with `double` arguments, or with `float` arguments for single precision.

### DiffuserCurved

**In plain words:** Tells you the loss in a widening pipe with curved walls. You need it when the change is smooth and not a straight cone.

**Inputs:**
- `d1` (any one length unit): small pipe diameter; more than 0
- `d2` (same unit): large pipe diameter; more than 0 and not less than `d1`
- `l` (same unit): length of the widening; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is smaller than `d1`, `l` is below 0, or an input is not finite.

Call it as `FluidFittings.DiffuserCurved(...)` with `double` arguments, or with `float` arguments for single precision.

### DiffuserPipeReducer

**In plain words:** Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end.

**Inputs:**
- `d1` (any one length unit): small pipe diameter; more than 0
- `d2` (same unit): large pipe diameter; more than `d1`
- `l` (same unit): length of the reducer; more than 0
- `fd1` (no unit): Darcy friction factor at the small end; 0 or more
- `fd2` (no unit): Darcy friction factor at the large end; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d1` is not smaller than `d2`, `l` is 0 or less, a friction factor is below 0, or an input is not finite.

Call it as `FluidFittings.DiffuserPipeReducer(...)` with `double` arguments, or with `float` arguments for single precision.

### EntranceAngled

**In plain words:** Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. You need it for an entrance that is cut at a slant.

**Inputs:**
- `angle` (degrees): angle of the cut; more than 0 and up to 90

**Result:** The loss coefficient K (no unit).

**It fails when:** `angle` is 0 or less, above 90, or not finite.

Call it as `FluidFittings.EntranceAngled(...)` with `double` arguments, or with `float` arguments for single precision.

### EntranceBeveled

**In plain words:** Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall).

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `l` (same unit): length of the bevel; 0 or more
- `angle` (degrees): angle of the bevel; from 0 to 90

**Result:** The loss coefficient K (no unit).

**It fails when:** `d` is 0 or less, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite.

Call it as `FluidFittings.EntranceBeveled(...)` with `double` arguments, or with `float` arguments for single precision.

### EntranceBeveledOrifice

**In plain words:** Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `dO` (same unit): hole diameter; more than 0 and not more than `d`
- `l` (same unit): length of the bevel; 0 or more
- `angle` (degrees): angle of the bevel; from 0 to 90

**Result:** The loss coefficient K (no unit).

**It fails when:** A diameter is 0 or less, `dO` is larger than `d`, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite.

Call it as `FluidFittings.EntranceBeveledOrifice(...)` with `double` arguments, or with `float` arguments for single precision.

### EntranceDistance

**In plain words:** Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. You need it for a pipe that is not flush with the tank wall.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `t` (same unit): distance that the pipe sticks into the tank; 0 or more

**Result:** The loss coefficient K (no unit).

**It fails when:** `d` is 0 or less, `t` is below 0, or an input is not finite.

Call it as `FluidFittings.EntranceDistance(...)` with `double` arguments, or with `float` arguments for single precision.

### EntranceRounded

**In plain words:** Tells you the loss when a fluid enters a pipe through a rounded edge. Rounding the edge lowers the loss.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `rc` (same unit): radius of the rounded edge; 0 or more; a radius larger than `d` gives the value 0.03

**Result:** The loss coefficient K (no unit).

**It fails when:** `d` is 0 or less, `rc` is below 0, or an input is not finite.

Call it as `FluidFittings.EntranceRounded(...)` with `double` arguments, or with `float` arguments for single precision.

### EntranceSharp

**In plain words:** Tells you the loss when a fluid enters a pipe through a sharp square edge. It takes no input, because the loss has one fixed value.

**Inputs:**
- No input.

**Result:** The loss coefficient K (no unit). It is 0.57.

**It fails when:** It does not fail.

Call it as `FluidFittings.EntranceSharp(...)` with `double` arguments, or with `float` arguments for single precision.

### ExitNormal

**In plain words:** Tells you the loss when a fluid leaves a pipe into a large tank. It takes no input, because the loss has one fixed value.

**Inputs:**
- No input.

**Result:** The loss coefficient K (no unit). It is 1.

**It fails when:** It does not fail.

Call it as `FluidFittings.ExitNormal(...)` with `double` arguments, or with `float` arguments for single precision.

### ExpansionSudden

**In plain words:** Tells you the loss when a pipe gets wider in one step. You need it when a small pipe ends in a large pipe or a tank.

**Inputs:**
- `d1` (any one length unit): small pipe diameter; more than 0
- `d2` (same unit): large pipe diameter; more than 0 and not less than `d1`

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is smaller than `d1`, or an input is not finite.

Call it as `FluidFittings.ExpansionSudden(...)` with `double` arguments, or with `float` arguments for single precision.

### DifferentialPressure

Withdrawn: see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.

**In plain words:** Tells you the pressure difference that a meter shows for a given flow. Use it to check what a gauge must read.

**Inputs:**
- `meter`: the kind of meter
- `d` (metres): pipe diameter; more than 0
- `dO` (metres): throat or hole diameter; more than 0 and less than `d`
- `qm` (kg/s): mass flow; more than 0
- `rho` (kg/m^3): fluid density before the meter; more than 0
- `mu` (Pa s): dynamic viscosity; more than 0
- `epsilon` (no unit): expansion factor; more than 0 and up to 1 (use 1 for a liquid)

**Result:** The pressure difference in pascals (Pa).

**It fails when:** An input is out of range or not finite, `dO` is not smaller than `d`, or the coefficient function fails.

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Call it as `FluidFittings.DifferentialPressure(...)` with `double` arguments, or with `float` arguments for single precision.

### MassFlow

Withdrawn: see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.

**In plain words:** Tells you how much fluid flows in a pipe when you measured the pressure difference across a meter. Use it to read a flow from a meter gauge.

**Inputs:**
- `meter`: the kind of meter
- `d` (metres): pipe diameter; more than 0
- `dO` (metres): throat or hole diameter; more than 0 and less than `d`
- `dp` (Pa): measured pressure difference; more than 0
- `rho` (kg/m^3): fluid density before the meter; more than 0
- `mu` (Pa s): dynamic viscosity; more than 0
- `epsilon` (no unit): expansion factor; more than 0 and up to 1 (use 1 for a liquid)

**Result:** The mass flow in kilograms per second (kg/s).

**It fails when:** An input is out of range or not finite, `dO` is not smaller than `d`, the coefficient function fails, or the repeated solution does not settle in 100 steps.

Call it as `FluidFittings.MassFlow(...)` with `double` arguments, or with `float` arguments for single precision.

### Isa1932NozzleCoefficient

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

**In plain words:** Tells you the discharge coefficient of an ISA 1932 nozzle. You need it to turn a pressure difference into a flow.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `dO` (same unit): throat diameter; more than 0 and not more than `d`
- `reD` (no unit): Reynolds number of the pipe flow; more than 0

**Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard.

**It fails when:** A diameter or `reD` is 0 or less, `dO` is larger than `d`, or an input is not finite.

Call it as `FluidFittings.Isa1932NozzleCoefficient(...)` with `double` arguments, or with `float` arguments for single precision.

### LongRadiusNozzleCoefficient

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

**In plain words:** Tells you the discharge coefficient of a long radius nozzle. You need it to turn a pressure difference into a flow.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `dO` (same unit): throat diameter; more than 0 and not more than `d`
- `reD` (no unit): Reynolds number of the pipe flow; more than 0

**Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard.

**It fails when:** A diameter or `reD` is 0 or less, `dO` is larger than `d`, or an input is not finite.

Call it as `FluidFittings.LongRadiusNozzleCoefficient(...)` with `double` arguments, or with `float` arguments for single precision.

### NozzleExpansibility

**In plain words:** Tells you the expansion factor of a gas that flows through a nozzle. The gas gets thinner as its pressure falls. This factor corrects for that.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `dO` (same unit): throat diameter; more than 0 and less than `d`
- `p1` (any one pressure unit): pressure before the nozzle; more than 0
- `p2` (same unit): pressure after the nozzle; more than 0 and not more than `p1`
- `kappa` (no unit): isentropic exponent of the gas; more than 1

**Result:** The expansibility factor (no unit).

**It fails when:** A diameter or pressure is 0 or less, `dO` is not smaller than `d`, `p2` is larger than `p1`, `kappa` is 1 or less, or an input is not finite. It also fails when the result is not finite.

Call it as `FluidFittings.NozzleExpansibility(...)` with `double` arguments, or with `float` arguments for single precision.

### VenturiNozzleCoefficient

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

**In plain words:** Tells you the discharge coefficient of a venturi nozzle. It does not depend on the Reynolds number, so it takes no flow input.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `dO` (same unit): throat diameter; more than 0 and less than `d`

**Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard.

**It fails when:** A diameter is 0 or less, `dO` is not smaller than `d`, or an input is not finite.

Call it as `FluidFittings.VenturiNozzleCoefficient(...)` with `double` arguments, or with `float` arguments for single precision.

### OrificeCoefficient

**In plain words:** Tells you the discharge coefficient of an orifice plate. It tells you how much of the ideal flow really passes. You need it to turn a pressure difference into a flow.

**Inputs:**
- `d` (metres): pipe diameter; more than 0
- `dO` (metres): hole diameter; more than 0 and less than `d`
- `reD` (no unit): Reynolds number of the pipe flow; more than 0
- `taps`: where the pressure taps are (`Corner`, `Flange` or `DAndHalfD`)

**Result:** The discharge coefficient (no unit).

**It fails when:** A diameter is 0 or less, `dO` is not smaller than `d`, `reD` is 0 or less, or an input is not finite.

Call it as `FluidFittings.OrificeCoefficient(...)` with `double` arguments, or with `float` arguments for single precision.

### OrificeCoefficientFromLoss

**In plain words:** Tells you the discharge coefficient of an orifice when you know its loss coefficient K. It is the reverse of `orifice_loss_coefficient`.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `dO` (same unit): hole diameter; more than 0 and less than `d`
- `k` (no unit): loss coefficient; more than 0

**Result:** The discharge coefficient (no unit).

**It fails when:** A diameter or `k` is 0 or less, `dO` is not smaller than `d`, or an input is not finite.

Call it as `FluidFittings.OrificeCoefficientFromLoss(...)` with `double` arguments, or with `float` arguments for single precision.

### OrificeExpansibility

**In plain words:** Tells you the expansion factor of a gas that flows through an orifice plate. The gas gets thinner as its pressure falls. This factor corrects for that.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `dO` (same unit): hole diameter; more than 0 and not more than `d`
- `p1` (any one pressure unit): pressure before the plate; more than 0
- `p2` (same unit): pressure after the plate; more than 0 and not more than `p1`
- `kappa` (no unit): isentropic exponent of the gas; more than 0

**Result:** The expansibility factor (no unit).

**It fails when:** A diameter or pressure is 0 or less, `dO` is larger than `d`, `p2` is larger than `p1`, `kappa` is 0 or less, or an input is not finite.

Call it as `FluidFittings.OrificeExpansibility(...)` with `double` arguments, or with `float` arguments for single precision.

### OrificeLossCoefficient

**In plain words:** Tells you the loss coefficient K of an orifice plate. You need it to add the plate to a pipe loss sum.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `dO` (same unit): hole diameter; more than 0 and not more than `d`
- `c` (no unit): discharge coefficient; more than 0

**Result:** The loss coefficient K (no unit), for the speed in the pipe.

**It fails when:** A diameter or `c` is 0 or less, `dO` is larger than `d`, or an input is not finite.

Call it as `FluidFittings.OrificeLossCoefficient(...)` with `double` arguments, or with `float` arguments for single precision.

### OrificePressureLoss

**In plain words:** Tells you how much pressure the orifice plate takes from the flow for good. This differs from the pressure difference that you measure across it.

**Inputs:**
- `d` (metres): pipe diameter; more than 0
- `dO` (metres): hole diameter; more than 0 and not more than `d`
- `c` (no unit): discharge coefficient; more than 0
- `dp` (Pa): measured pressure difference; 0 or more

**Result:** The permanent pressure loss in pascals (Pa).

**It fails when:** A diameter or `c` is 0 or less, `dO` is larger than `d`, `dp` is below 0, or an input is not finite.

Call it as `FluidFittings.OrificePressureLoss(...)` with `double` arguments, or with `float` arguments for single precision.

### OrificeQuarterCircleCoefficient

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

**In plain words:** Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. It is made for slow, thick fluids.

**Inputs:**
- `d` (metres): pipe diameter; more than 0
- `dO` (metres): hole diameter; more than 0 and less than `d`

**Result:** The discharge coefficient (no unit). The function does not check the range of use.

**It fails when:** A diameter is 0 or less, `dO` is not smaller than `d`, or an input is not finite.

Call it as `FluidFittings.OrificeQuarterCircleCoefficient(...)` with `double` arguments, or with `float` arguments for single precision.

### CvToK

**In plain words:** Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. Use it to add the valve to a pipe loss sum.

**Inputs:**
- `cv` (US gallons per minute at 1 psi): US flow coefficient; more than 0
- `d` (metres): inside diameter of the pipe; more than 0

**Result:** The loss coefficient K (no unit).

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

Call it as `FluidFittings.CvToK(...)` with `double` arguments, or with `float` arguments for single precision.

### CvToKv

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

**In plain words:** Changes a US valve rating (Cv) into the metric rating (Kv). You need it when a data sheet gives Cv and your design uses Kv.

**Inputs:**
- `cv` (US gallons per minute at 1 psi): US flow coefficient; more than 0

**Result:** The metric flow coefficient Kv, in cubic metres per hour at 1 bar.

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

Call it as `FluidFittings.CvToKv(...)` with `double` arguments, or with `float` arguments for single precision.

### KToCv

**In plain words:** Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a US valve data sheet.

**Inputs:**
- `k` (no unit): loss coefficient; more than 0
- `d` (metres): inside diameter of the pipe; more than 0

**Result:** The US flow coefficient Cv.

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

Call it as `FluidFittings.KToCv(...)` with `double` arguments, or with `float` arguments for single precision.

### KToKv

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

**In plain words:** Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a valve data sheet.

**Inputs:**
- `k` (no unit): loss coefficient; more than 0
- `d` (metres): inside diameter of the pipe; more than 0

**Result:** The metric flow coefficient Kv.

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

Call it as `FluidFittings.KToKv(...)` with `double` arguments, or with `float` arguments for single precision.

### KvToCv

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

**In plain words:** Changes a metric valve rating (Kv) into the US rating (Cv). You need it when a data sheet gives Kv and your design uses Cv.

**Inputs:**
- `kv` (cubic metres per hour at 1 bar): metric flow coefficient; more than 0

**Result:** The US flow coefficient Cv.

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

Call it as `FluidFittings.KvToCv(...)` with `double` arguments, or with `float` arguments for single precision.

### KvToK

**Withdrawn.** This function is withdrawn and nobody works on it. See the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The binding stays.

**In plain words:** Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. Use it to add the valve to a pipe loss sum.

**Inputs:**
- `kv` (cubic metres per hour at 1 bar): metric flow coefficient; more than 0
- `d` (metres): inside diameter of the pipe; more than 0

**Result:** The loss coefficient K (no unit).

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

Call it as `FluidFittings.KvToK(...)` with `double` arguments, or with `float` arguments for single precision.


## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
