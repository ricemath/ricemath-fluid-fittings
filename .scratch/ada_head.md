@LANGUAGES@

# Ada library

`ricemath_fluid_fittings` is an Ada 2022 library for pipe flow design. It
tells you how much pressure a pipe fitting wastes. It also tells you how much
fluid flows past a meter that you read. It has the same functions as the Rust
crate, except the batch functions. The library needs no other library.

Use it when you design a pipe system and you need the loss of a bend, a
valve, an orifice plate or a nozzle. The home page is
https://ricemath.com/fluidfittings.

## Install

With Alire:

```sh
alr with ricemath_fluid_fittings
```

From a clone of the repository:

```sh
git clone @REPO@.git
cd ricemath-fluid-fittings
gprbuild -P ada/ricemath_fluid_fittings.gpr
```

The build writes to `target/ada`. In your own project file, add
`with "ricemath_fluid_fittings";` when you use Alire. When you use a clone,
add `with "path/to/ada/ricemath_fluid_fittings.gpr";`.

## Use

Each module is a generic package. You give it the float type. Use `Float`
for single precision or `Long_Float` for double precision. The library also
has the ready packages `Ricemath_Fluid_Fittings.Float_32` and
`Ricemath_Fluid_Fittings.Float_64`. They hold the `Result` type for each
precision.

```ada
with Ricemath_Fluid_Fittings.Valve;
package Valve_64 is new Ricemath_Fluid_Fittings.Valve (Long_Float);
```

Every function that can fail returns a `Result`. It is a record with the
field `Success`. When `Success` is `True`, the field `Value` holds the answer.
When `Success` is `False`, the field `Fault` holds an `Error`. Do not read
`Value` when `Success` is `False`: Ada raises `Constraint_Error`. Use
`Display (Fault)` to get a text for the user. `Entrance_Sharp` and
`Exit_Normal` take no input and return a plain `Real`.

The meter functions take a `Meter`. It is a record with a `Kind`:
`Orifice`, `Isa_1932_Nozzle`, `Long_Radius_Nozzle` or `Venturi_Nozzle`.
An orifice meter also has `Arrangement`, a `Taps` value: `Corner`, `Flange`
or `D_And_Half_D`.

```ada
Gauge : constant Ricemath_Fluid_Fittings.Meter :=
  (Kind => Ricemath_Fluid_Fittings.Orifice,
   Arrangement => Ricemath_Fluid_Fittings.Flange);
```

Units: lengths and diameters are in metres. Angles are in degrees. Pressure is
in Pa. Density is in kg/m^3. Dynamic viscosity is in Pa s. Velocity is in m/s.
Mass flow is in kg/s. K, the discharge coefficient, the expansion factor and
the Reynolds number have no unit. Kv is in m^3/h at 1 bar. Cv is in US
gallons per minute at 1 psi.

Limits: each function checks its inputs in the order of its signature. An
input must be a finite number. The range of each input is in its section.
The library does not check whether a correlation is valid for your inputs.

## Errors

| Kind | Meaning | Text |
| --- | --- | --- |
| `Invalid_Input` | An input is not finite, or it is out of range. | `invalid input <name>: <reason>` |
| `No_Value` | The result is not a finite number of the type. | `no value: <reason>` |
| `No_Convergence` | The flow solution did not settle in 100 steps. | `no convergence: <reason>` |

`Display (Fault)` gives the text of the last column. The name is the Rust
name of the input, for example `d_o`.

## Example

The program below is `ada/examples/guide.adb`. It changes a valve rating,
finds a flow, and shows one error. Build it with
`gprbuild -P ada/examples/examples.gpr`.

<!-- source of ada/examples/guide.adb -->
```ada
@GUIDE@
```

It prints this text:

<!-- expected output of ada/examples/guide.adb -->
```text
@EXPECTED@
```

## Functions

Each example below uses `Gauge` from the Use section. It also uses an
instance such as `Valve_64`, made with
`package Valve_64 is new Ricemath_Fluid_Fittings.Valve (Long_Float);`.

