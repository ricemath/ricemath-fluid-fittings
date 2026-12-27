# ricemath-fluid-fittings for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/cobol/README.md)

## What this library does

This library is a set of small calculations for pipes. Water, oil, air and other fluids flow through pipes. Bends, valves and changes of pipe size take some pressure away from the flow. The library tells you how much. It also reads a flow from a meter, such as an orifice plate or a nozzle.

The Java package is `com.ricemath.fluidfittings`. It calls the C library `ricemath_fluid_fittings_capi` through the Foreign Function and Memory API of Java. It uses no JNI and no other package. You need Java 22 or later.

## Install

Until the package is on Maven Central, build it from the source. You need Java 22 or later and a Rust toolchain. Run these steps in a copy of this repository:

```sh
cargo build --release -p ricemath-fluid-fittings-capi
mkdir -p out/classes
javac --release 22 -d out/classes $(find java/src/main/java -name '*.java')
jar --create --file out/ricemath-fluid-fittings.jar -C out/classes .
```

The C library is in `target/release/`: `libricemath_fluid_fittings_capi.so` on Linux, `libricemath_fluid_fittings_capi.dylib` on macOS and `ricemath_fluid_fittings_capi.dll` on Windows. This jar does not include it. Put `out/ricemath-fluid-fittings.jar` on your class path. Set the system property `ricemath.fluid-fittings.lib` to the path of the C library, for example:

```sh
java --enable-native-access=ALL-UNNAMED -Dricemath.fluid-fittings.lib=target/release/libricemath_fluid_fittings_capi.so -cp out/ricemath-fluid-fittings.jar:. YourProgram
```

When the package is on Maven Central, this command installs it. Add the dependency with Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-fluid-fittings</artifactId>
  <version>0.1.2</version>
</dependency>
```

When the package is on Maven Central, you can also use Gradle:

```groovy
implementation 'com.ricemath:ricemath-fluid-fittings:0.1.2'
```

Run Java with `--enable-native-access=ALL-UNNAMED`. The jar includes the C library;
you do not need a separate native installation on these platforms:

| System | Architectures |
|---|---|
| Linux (glibc) | x86_64, aarch64 |
| macOS | x86_64, aarch64 |
| Windows | x86_64 |

The loader selects `native/<os>-<arch>/<file>` in the jar, extracts it into a private
temporary directory, and unloads and removes it when the process exits normally.
Forced termination can leave temporary files behind. Windows aarch64 is not bundled.

To use your own compatible C library, set the system property
`ricemath.fluid-fittings.lib` to its path, or set `RICEMATH_FLUID_FITTINGS_LIB`.
The property takes priority over the environment variable; both override the jar.
A missing platform produces an error naming the platform and the property.

Build locally with `mvn -f java/pom.xml package` after placing native libraries under
`java/src/main/resources/native/<os>-<arch>/`. The offline gate uses `javac` and `jar`
to build and replay a jar for the current platform without Maven downloads.

The Maven workflow builds all five native targets on their corresponding runners,
then replays the combined jar on every platform. A manual run builds and tests.
Publishing requires a matching `v<version>` tag, the `maven-central` environment,
and its `MAVEN_CENTRAL_USERNAME`, `MAVEN_CENTRAL_PASSWORD`, `MAVEN_GPG_KEY` (an
ASCII-armored private signing key), and `MAVEN_GPG_PASSPHRASE` secrets. An existing
Maven Central version is skipped. No credentials are included in the jar.

## Quick start

A program that gets a result:

```java
import com.ricemath.fluidfittings.FluidFittings;
import com.ricemath.fluidfittings.Meter;

public class Example {
    public static void main(String[] args) {
        System.out.println(String.format("%.6f", FluidFittings.cvToK(10.0, 0.05)));
        System.out.println(String.format("%.6f", FluidFittings.expansionSudden(0.05, 0.1)));
        double flow = FluidFittings.massFlow(Meter.ORIFICE_CORNER, 0.1, 0.05, 100.0, 998.0, 1e-3, 1.0);
        System.out.println(String.format("%.6f kg/s", flow));
    }
}
```

Output:

```text
133.562642
0.562500
0.563810 kg/s
```

Write `10.0`, not `10`, for a `double`. A whole number such as `10` picks the `float` form of the method.

## Errors

When the C library rejects an input, the method throws `FluidFittingsException`. It is an unchecked exception. Your program goes on. The exception has these parts:

- `kind()`: an `ErrorKind`, one of `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC` and `UNKNOWN_ERROR`;
- `field()`: the name of the argument that is wrong, or an empty text;
- `argumentPosition()`: the place of that argument, from 0, or -1;
- `reason()`: the reason in words, or an empty text;
- `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()`, each with a `has...()` method that says if the number is valid.

A program that shows an error:

```java
import com.ricemath.fluidfittings.FluidFittings;
import com.ricemath.fluidfittings.FluidFittingsException;

public class ErrorExample {
    public static void main(String[] args) {
        try {
            FluidFittings.contractionSudden(-0.1, 0.05);
        } catch (FluidFittingsException e) {
            System.out.println(e.kind());
            System.out.println(e.field());
            System.out.println(e.reason());
        }
    }
}
```

Output:

```text
INVALID_INPUT
d1
must be finite and greater than 0
```

## Uncertain inputs

Every plain method that takes `double` inputs has a method of the same name that takes `Measured` inputs. A `Measured` is a value with its standard deviation. The method returns a `MeasuredResult`: the value, its standard deviation, the gradient for each input and a list of warnings. The plain calls do not change: they still return a bare `double` or `float`, with the same bits as before, and they need no cast.

### Plain and measured calls side by side

```java
import com.ricemath.fluidfittings.FluidFittings;
import com.ricemath.fluidfittings.Measured;
import com.ricemath.fluidfittings.MeasuredResult;

public class MeasuredExample {
    public static void main(String[] args) {
        double plain = FluidFittings.cvToK(10.0, 0.05);
        MeasuredResult measured = FluidFittings.cvToK(new Measured(10.0, 0.5), Measured.exact(0.05));
        System.out.println(String.format("%.6f", plain));
        System.out.println(String.format("%.6f", measured.value()));
        System.out.println(String.format("%.6f", measured.stdDev()));
        System.out.println(String.format("%.6f", measured.gradients()[0]));
    }
}
```

Output:

```text
133.562642
133.562642
13.356264
-26.712528
```

The plain calls do not change. The value of the measured call has the same bits as the plain call. For an input that you know exactly, use `Measured.exact(10.0)`; its standard deviation is 0, so the result has a standard deviation of 0 when all inputs are exact. A plain `double` argument does not mix with a `Measured` argument in one call: wrap it with `Measured.exact`.

### Warnings and unavailable outputs

When an input is within two standard deviations of a limit or a corner of its range, the call still gives the result. `warnings()` then holds `near_limit: <input>`, and one `WARNING` line goes to the `java.util.logging` logger. For example, `FluidFittings.entranceAngled(new Measured(89.9, 0.1)).warnings()` is `[near_limit: angle]`.

When the nominal value is outside its range, the method throws `FluidFittingsException` with the same input name and reason as the plain call. For example, `FluidFittings.entranceAngled(new Measured(-1.0, 0.1))` throws `INVALID_INPUT` with `field()` equal to `angle`.

When the C library cannot give an output, `isAvailable()` is false. Then `value()` and `stdDev()` throw `FluidFittingsException` with `kind()` equal to `UNAVAILABLE` and `field()` equal to the name of the output.

## Functions

Each function is a static method of `FluidFittings`. A method with `double` arguments returns a `double`. A method with `float` arguments has the same name and computes in single precision. It returns a `float`. The meter and the taps are the enums `Meter` and `Taps`. No function takes an array or a callback, and none returns a struct. `FluidFittings.version()` gives the version of the library as text.

The two methods without inputs use `entranceSharpF32()` and `exitNormalF32()` for single precision. Java cannot overload a method by its return type alone.

Not in this language: errorKind, errorKindName. The C library uses them to name a status code. The package reads the status code inside the exception and never gives a number to you; use `kind()`.

Every other function of the C library has a method. The sections below give the inputs, the units and the result of each.

### changeKBasis

**In plain words:** Moves a loss coefficient K from one pipe size to another. You need it when K is given for one pipe and you work with the other pipe.

**Inputs:**
- `k1` (no unit): loss coefficient for the old pipe; 0 or more
- `d1` (any one length unit): old pipe diameter; more than 0
- `d2` (same unit): new pipe diameter; more than 0

**Result:** The loss coefficient K for the new pipe (no unit).

**It fails when:** `k1` is below 0, a diameter is 0 or less, or an input is not finite.

Call it as `FluidFittings.changeKBasis(...)` with `double` arguments, or with `float` arguments for single precision.

### kFromPressureDrop

**In plain words:** Tells you the loss coefficient K of a fitting from a pressure drop that you measured. Use it to turn a test result into a K value.

**Inputs:**
- `dp` (Pa): measured pressure drop; 0 or more
- `rho` (kg/m^3): fluid density; more than 0
- `v` (m/s): fluid speed; not 0

**Result:** The loss coefficient K (no unit).

**It fails when:** `dp` is below 0, `rho` is 0 or less, `v` is 0, or an input is not finite.

Call it as `FluidFittings.kFromPressureDrop(...)` with `double` arguments, or with `float` arguments for single precision.

### pressureDrop

**In plain words:** Tells you how much pressure a fitting takes from the flow. Use it when you know K, the fluid density and the speed.

**Inputs:**
- `k` (no unit): loss coefficient; 0 or more
- `rho` (kg/m^3): fluid density; more than 0
- `v` (m/s): fluid speed in the pipe; any finite number

**Result:** The pressure drop in pascals (Pa).

**It fails when:** `k` is below 0, `rho` is 0 or less, or an input is not finite.

Call it as `FluidFittings.pressureDrop(...)` with `double` arguments, or with `float` arguments for single precision.

### bendMiter

**In plain words:** Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together.

**Inputs:**
- `angle` (degrees): turn angle of the bend; more than 0 and up to 180

**Result:** The loss coefficient K (no unit).

**It fails when:** `angle` is outside its range or not finite.

Call it as `FluidFittings.bendMiter(...)` with `double` arguments, or with `float` arguments for single precision.

### bendRounded

**In plain words:** Tells you the loss in a smooth bend. You need it to add an elbow or a curved pipe to a loss sum.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `rc` (same unit): radius of the bend; more than 0
- `angle` (degrees): turn angle of the bend; more than 0 and up to 180
- `fd` (no unit): Darcy friction factor that you give; 0 or more

**Result:** The loss coefficient K (no unit).

**It fails when:** `d` or `rc` is 0 or less, `angle` is outside its range, `fd` is below 0, or an input is not finite.

Call it as `FluidFittings.bendRounded(...)` with `double` arguments, or with `float` arguments for single precision.

### contractionBeveled

**In plain words:** Tells you the loss when a pipe narrows through a short bevel (a sloped cut). You need it when the step has a sloped edge.

**Inputs:**
- `d1` (any one length unit): large pipe diameter; more than 0
- `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`
- `l` (same unit): length of the bevel; 0 or more
- `angle` (degrees): full angle of the bevel; more than 0 and below 180

**Result:** The loss coefficient K (no unit), for the speed in the small pipe. It is 0 when `d1` equals `d2`.

**It fails when:** A diameter is 0 or less, `d2` is larger than `d1`, `l` is below 0, `angle` is outside its range, or an input is not finite.

Call it as `FluidFittings.contractionBeveled(...)` with `double` arguments, or with `float` arguments for single precision.

### contractionConical

**In plain words:** Tells you the loss in a tapered reducer, where a pipe narrows along a cone. You need it for a standard reducer fitting.

**Inputs:**
- `d1` (any one length unit): large pipe diameter; more than 0
- `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`
- `angle` (degrees): full angle of the cone; more than 0 and up to 180
- `fd` (no unit): Darcy friction factor that you give; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is larger than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite.

Call it as `FluidFittings.contractionConical(...)` with `double` arguments, or with `float` arguments for single precision.

### contractionRounded

**In plain words:** Tells you the loss when a pipe gets narrower and the edge is rounded. A rounded edge gives a lower loss than a sharp edge.

**Inputs:**
- `d1` (any one length unit): large pipe diameter; more than 0
- `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`
- `rc` (same unit): radius of the rounded edge; from 0 to `d2`

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is larger than `d1`, `rc` is below 0 or above `d2`, or an input is not finite.

Call it as `FluidFittings.contractionRounded(...)` with `double` arguments, or with `float` arguments for single precision.

### contractionSudden

**In plain words:** Tells you the loss when a pipe gets narrower in one step. You need it when a large pipe or a tank feeds a small pipe.

**Inputs:**
- `d1` (any one length unit): large pipe diameter; more than 0
- `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is larger than `d1`, or an input is not finite.

Call it as `FluidFittings.contractionSudden(...)` with `double` arguments, or with `float` arguments for single precision.

### diffuserConical

**In plain words:** Tells you the loss in a cone that makes a pipe wider along its length. You need it to size a gradual widening.

**Inputs:**
- `d1` (any one length unit): small pipe diameter; more than 0
- `d2` (same unit): large pipe diameter; more than 0 and not less than `d1`
- `angle` (degrees): full angle of the cone; more than 0 and up to 180
- `fd` (no unit): Darcy friction factor that you give; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is smaller than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite.

Call it as `FluidFittings.diffuserConical(...)` with `double` arguments, or with `float` arguments for single precision.

### diffuserCurved

**In plain words:** Tells you the loss in a widening pipe with curved walls. You need it when the change is smooth and not a straight cone.

**Inputs:**
- `d1` (any one length unit): small pipe diameter; more than 0
- `d2` (same unit): large pipe diameter; more than 0 and not less than `d1`
- `l` (same unit): length of the widening; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is smaller than `d1`, `l` is below 0, or an input is not finite.

Call it as `FluidFittings.diffuserCurved(...)` with `double` arguments, or with `float` arguments for single precision.

### diffuserPipeReducer

**In plain words:** Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end.

**Inputs:**
- `d1` (any one length unit): small pipe diameter; more than 0
- `d2` (same unit): large pipe diameter; more than `d1`
- `l` (same unit): length of the reducer; more than 0
- `fd1` (no unit): Darcy friction factor at the small end; 0 or more
- `fd2` (no unit): Darcy friction factor at the large end; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d1` is not smaller than `d2`, `l` is 0 or less, a friction factor is below 0, or an input is not finite.

Call it as `FluidFittings.diffuserPipeReducer(...)` with `double` arguments, or with `float` arguments for single precision.

### entranceAngled

**In plain words:** Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. You need it for an entrance that is cut at a slant.

**Inputs:**
- `angle` (degrees): angle of the cut; more than 0 and up to 90

**Result:** The loss coefficient K (no unit).

**It fails when:** `angle` is 0 or less, above 90, or not finite.

Call it as `FluidFittings.entranceAngled(...)` with `double` arguments, or with `float` arguments for single precision.

### entranceBeveled

**In plain words:** Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall).

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `l` (same unit): length of the bevel; 0 or more
- `angle` (degrees): angle of the bevel; from 0 to 90

**Result:** The loss coefficient K (no unit).

**It fails when:** `d` is 0 or less, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite.

Call it as `FluidFittings.entranceBeveled(...)` with `double` arguments, or with `float` arguments for single precision.

### entranceBeveledOrifice

**In plain words:** Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `dO` (same unit): hole diameter; more than 0 and not more than `d`
- `l` (same unit): length of the bevel; 0 or more
- `angle` (degrees): angle of the bevel; from 0 to 90

**Result:** The loss coefficient K (no unit).

**It fails when:** A diameter is 0 or less, `dO` is larger than `d`, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite.

Call it as `FluidFittings.entranceBeveledOrifice(...)` with `double` arguments, or with `float` arguments for single precision.

### entranceDistance

**In plain words:** Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. You need it for a pipe that is not flush with the tank wall.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `t` (same unit): distance that the pipe sticks into the tank; 0 or more

**Result:** The loss coefficient K (no unit).

**It fails when:** `d` is 0 or less, `t` is below 0, or an input is not finite.

Call it as `FluidFittings.entranceDistance(...)` with `double` arguments, or with `float` arguments for single precision.

### entranceRounded

**In plain words:** Tells you the loss when a fluid enters a pipe through a rounded edge. Rounding the edge lowers the loss.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `rc` (same unit): radius of the rounded edge; 0 or more; a radius larger than `d` gives the value 0.03

**Result:** The loss coefficient K (no unit).

**It fails when:** `d` is 0 or less, `rc` is below 0, or an input is not finite.

Call it as `FluidFittings.entranceRounded(...)` with `double` arguments, or with `float` arguments for single precision.

### entranceSharp

**In plain words:** Tells you the loss when a fluid enters a pipe through a sharp square edge. It takes no input, because the loss has one fixed value.

**Inputs:**
- No input.

**Result:** The loss coefficient K (no unit). It is 0.57.

**It fails when:** It does not fail.

Call it as `FluidFittings.entranceSharp(...)` with `double` arguments, or with `float` arguments for single precision.

### exitNormal

**In plain words:** Tells you the loss when a fluid leaves a pipe into a large tank. It takes no input, because the loss has one fixed value.

**Inputs:**
- No input.

**Result:** The loss coefficient K (no unit). It is 1.

**It fails when:** It does not fail.

Call it as `FluidFittings.exitNormal(...)` with `double` arguments, or with `float` arguments for single precision.

### expansionSudden

**In plain words:** Tells you the loss when a pipe gets wider in one step. You need it when a small pipe ends in a large pipe or a tank.

**Inputs:**
- `d1` (any one length unit): small pipe diameter; more than 0
- `d2` (same unit): large pipe diameter; more than 0 and not less than `d1`

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is smaller than `d1`, or an input is not finite.

Call it as `FluidFittings.expansionSudden(...)` with `double` arguments, or with `float` arguments for single precision.

### differentialPressure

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

Call it as `FluidFittings.differentialPressure(...)` with `double` arguments, or with `float` arguments for single precision.

### massFlow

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

Call it as `FluidFittings.massFlow(...)` with `double` arguments, or with `float` arguments for single precision.

### isa1932NozzleCoefficient

**Withdrawn:** This function is withdrawn. It stays in the library, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

**In plain words:** Tells you the discharge coefficient of an ISA 1932 nozzle. You need it to turn a pressure difference into a flow.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `dO` (same unit): throat diameter; more than 0 and not more than `d`
- `reD` (no unit): Reynolds number of the pipe flow; more than 0

**Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard.

**It fails when:** A diameter or `reD` is 0 or less, `dO` is larger than `d`, or an input is not finite.

Call it as `FluidFittings.isa1932NozzleCoefficient(...)` with `double` arguments, or with `float` arguments for single precision.

### longRadiusNozzleCoefficient

**Withdrawn:** This function is withdrawn. It stays in the library, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

**In plain words:** Tells you the discharge coefficient of a long radius nozzle. You need it to turn a pressure difference into a flow.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `dO` (same unit): throat diameter; more than 0 and not more than `d`
- `reD` (no unit): Reynolds number of the pipe flow; more than 0

**Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard.

**It fails when:** A diameter or `reD` is 0 or less, `dO` is larger than `d`, or an input is not finite.

Call it as `FluidFittings.longRadiusNozzleCoefficient(...)` with `double` arguments, or with `float` arguments for single precision.

### nozzleExpansibility

**In plain words:** Tells you the expansion factor of a gas that flows through a nozzle. The gas gets thinner as its pressure falls. This factor corrects for that.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `dO` (same unit): throat diameter; more than 0 and less than `d`
- `p1` (any one pressure unit): pressure before the nozzle; more than 0
- `p2` (same unit): pressure after the nozzle; more than 0 and not more than `p1`
- `kappa` (no unit): isentropic exponent of the gas; more than 1

**Result:** The expansibility factor (no unit).

**It fails when:** A diameter or pressure is 0 or less, `dO` is not smaller than `d`, `p2` is larger than `p1`, `kappa` is 1 or less, or an input is not finite. It also fails when the result is not finite.

Call it as `FluidFittings.nozzleExpansibility(...)` with `double` arguments, or with `float` arguments for single precision.

### venturiNozzleCoefficient

**Withdrawn:** This function is withdrawn. It stays in the library, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

**In plain words:** Tells you the discharge coefficient of a venturi nozzle. It does not depend on the Reynolds number, so it takes no flow input.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `dO` (same unit): throat diameter; more than 0 and less than `d`

**Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard.

**It fails when:** A diameter is 0 or less, `dO` is not smaller than `d`, or an input is not finite.

Call it as `FluidFittings.venturiNozzleCoefficient(...)` with `double` arguments, or with `float` arguments for single precision.

### orificeCoefficient

**In plain words:** Tells you the discharge coefficient of an orifice plate. It tells you how much of the ideal flow really passes. You need it to turn a pressure difference into a flow.

**Inputs:**
- `d` (metres): pipe diameter; more than 0
- `dO` (metres): hole diameter; more than 0 and less than `d`
- `reD` (no unit): Reynolds number of the pipe flow; more than 0
- `taps`: where the pressure taps are (`Corner`, `Flange` or `DAndHalfD`)

**Result:** The discharge coefficient (no unit).

**It fails when:** A diameter is 0 or less, `dO` is not smaller than `d`, `reD` is 0 or less, or an input is not finite.

Call it as `FluidFittings.orificeCoefficient(...)` with `double` arguments, or with `float` arguments for single precision.

### orificeCoefficientFromLoss

**In plain words:** Tells you the discharge coefficient of an orifice when you know its loss coefficient K. It is the reverse of `orifice_loss_coefficient`.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `dO` (same unit): hole diameter; more than 0 and less than `d`
- `k` (no unit): loss coefficient; more than 0

**Result:** The discharge coefficient (no unit).

**It fails when:** A diameter or `k` is 0 or less, `dO` is not smaller than `d`, or an input is not finite.

Call it as `FluidFittings.orificeCoefficientFromLoss(...)` with `double` arguments, or with `float` arguments for single precision.

### orificeExpansibility

**In plain words:** Tells you the expansion factor of a gas that flows through an orifice plate. The gas gets thinner as its pressure falls. This factor corrects for that.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `dO` (same unit): hole diameter; more than 0 and not more than `d`
- `p1` (any one pressure unit): pressure before the plate; more than 0
- `p2` (same unit): pressure after the plate; more than 0 and not more than `p1`
- `kappa` (no unit): isentropic exponent of the gas; more than 0

**Result:** The expansibility factor (no unit).

**It fails when:** A diameter or pressure is 0 or less, `dO` is larger than `d`, `p2` is larger than `p1`, `kappa` is 0 or less, or an input is not finite.

Call it as `FluidFittings.orificeExpansibility(...)` with `double` arguments, or with `float` arguments for single precision.

### orificeLossCoefficient

**In plain words:** Tells you the loss coefficient K of an orifice plate. You need it to add the plate to a pipe loss sum.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `dO` (same unit): hole diameter; more than 0 and not more than `d`
- `c` (no unit): discharge coefficient; more than 0

**Result:** The loss coefficient K (no unit), for the speed in the pipe.

**It fails when:** A diameter or `c` is 0 or less, `dO` is larger than `d`, or an input is not finite.

Call it as `FluidFittings.orificeLossCoefficient(...)` with `double` arguments, or with `float` arguments for single precision.

### orificePressureLoss

**In plain words:** Tells you how much pressure the orifice plate takes from the flow for good. This differs from the pressure difference that you measure across it.

**Inputs:**
- `d` (metres): pipe diameter; more than 0
- `dO` (metres): hole diameter; more than 0 and not more than `d`
- `c` (no unit): discharge coefficient; more than 0
- `dp` (Pa): measured pressure difference; 0 or more

**Result:** The permanent pressure loss in pascals (Pa).

**It fails when:** A diameter or `c` is 0 or less, `dO` is larger than `d`, `dp` is below 0, or an input is not finite.

Call it as `FluidFittings.orificePressureLoss(...)` with `double` arguments, or with `float` arguments for single precision.

### orificeQuarterCircleCoefficient

**Withdrawn:** This function is withdrawn. It stays in the library, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

**In plain words:** Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. It is made for slow, thick fluids.

**Inputs:**
- `d` (metres): pipe diameter; more than 0
- `dO` (metres): hole diameter; more than 0 and less than `d`

**Result:** The discharge coefficient (no unit). The function does not check the range of use.

**It fails when:** A diameter is 0 or less, `dO` is not smaller than `d`, or an input is not finite.

Call it as `FluidFittings.orificeQuarterCircleCoefficient(...)` with `double` arguments, or with `float` arguments for single precision.

### cvToK

**In plain words:** Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. Use it to add the valve to a pipe loss sum.

**Inputs:**
- `cv` (US gallons per minute at 1 psi): US flow coefficient; more than 0
- `d` (metres): inside diameter of the pipe; more than 0

**Result:** The loss coefficient K (no unit).

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

Call it as `FluidFittings.cvToK(...)` with `double` arguments, or with `float` arguments for single precision.

### cvToKv

**Withdrawn:** This function is withdrawn. It stays in the library, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

**In plain words:** Changes a US valve rating (Cv) into the metric rating (Kv). You need it when a data sheet gives Cv and your design uses Kv.

**Inputs:**
- `cv` (US gallons per minute at 1 psi): US flow coefficient; more than 0

**Result:** The metric flow coefficient Kv, in cubic metres per hour at 1 bar.

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

Call it as `FluidFittings.cvToKv(...)` with `double` arguments, or with `float` arguments for single precision.

### kToCv

**In plain words:** Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a US valve data sheet.

**Inputs:**
- `k` (no unit): loss coefficient; more than 0
- `d` (metres): inside diameter of the pipe; more than 0

**Result:** The US flow coefficient Cv.

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

Call it as `FluidFittings.kToCv(...)` with `double` arguments, or with `float` arguments for single precision.

### kToKv

**Withdrawn:** This function is withdrawn. It stays in the library, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

**In plain words:** Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a valve data sheet.

**Inputs:**
- `k` (no unit): loss coefficient; more than 0
- `d` (metres): inside diameter of the pipe; more than 0

**Result:** The metric flow coefficient Kv.

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

Call it as `FluidFittings.kToKv(...)` with `double` arguments, or with `float` arguments for single precision.

### kvToCv

**Withdrawn:** This function is withdrawn. It stays in the library, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

**In plain words:** Changes a metric valve rating (Kv) into the US rating (Cv). You need it when a data sheet gives Kv and your design uses Cv.

**Inputs:**
- `kv` (cubic metres per hour at 1 bar): metric flow coefficient; more than 0

**Result:** The US flow coefficient Cv.

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

Call it as `FluidFittings.kvToCv(...)` with `double` arguments, or with `float` arguments for single precision.

### kvToK

**Withdrawn:** This function is withdrawn. It stays in the library, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

**In plain words:** Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. Use it to add the valve to a pipe loss sum.

**Inputs:**
- `kv` (cubic metres per hour at 1 bar): metric flow coefficient; more than 0
- `d` (metres): inside diameter of the pipe; more than 0

**Result:** The loss coefficient K (no unit).

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

Call it as `FluidFittings.kvToK(...)` with `double` arguments, or with `float` arguments for single precision.

## Threads

The methods keep no state. You can call them from more than one thread at the same time.

## Release notes

- First release of the Java package. It has a method for each function of the library, in `double` and `float` forms.

More about the Java package is at https://github.com/ricemath/ricemath-fluid-fittings/tree/main/java .

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
