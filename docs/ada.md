**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/cobol/README.md)

# Ada library

`ricemath_fluid_fittings` is an Ada 2022 library for pipe flow design. It
tells you how much pressure a pipe fitting wastes. It also tells you how much
fluid flows past a meter that you read. It has the same functions as the Rust
crate, except the batch functions. The library needs no other library.

Use it when you design a pipe system and you need the loss of a bend, a
valve, an orifice plate or a nozzle. The home page is
https://ricemath.com/fluidfittings.

## Install

The library is not in the Alire index yet. Use a copy of this repository:

```sh
git clone https://github.com/ricemath/ricemath-fluid-fittings.git
```

With Alire, add the crate from the copy. The crate name is in `ada/alire.toml`:

```sh
alr with ricemath_fluid_fittings --use=<path of the copy>/ada
```

Or build with the project file:

```sh
cd ricemath-fluid-fittings
gprbuild -P ada/ricemath_fluid_fittings.gpr
```

The build writes to `target/ada`. In your own project file, add
`with "ricemath_fluid_fittings";` when you use Alire. When you use the project
file directly, add `with "path/to/ada/ricemath_fluid_fittings.gpr";`.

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
with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Fluid_Fittings;
with Ricemath_Fluid_Fittings.Flow;
with Ricemath_Fluid_Fittings.Valve;

package body Guide
  with SPARK_Mode => Off
is
   --  The example of docs/ada.md uses text output and IEEE arithmetic.
   use Ricemath_Fluid_Fittings;
   package Valve_64 is new Ricemath_Fluid_Fittings.Valve (Long_Float);
   package Flow_64 is new Ricemath_Fluid_Fittings.Flow (Long_Float);
   LF : constant Character := Ada.Characters.Latin_1.LF;

   function Image (Value : Long_Float) return String;

   function Image (Value : Long_Float) return String is
      Text : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Text, Value, Aft => 4, Exp => 0);
      return Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both);
   end Image;

   function Output return String is
      Gauge : constant Meter := (Kind => Orifice, Arrangement => Flange);
      K     : constant Valve_64.N.Result := Valve_64.Cv_To_K (10.0, 0.1);
      Flow  : constant Flow_64.N.Result :=
        Flow_64.Mass_Flow (Gauge, 0.1, 0.05, 20_000.0, 998.0, 0.001, 1.0);
      Bad   : constant Valve_64.N.Result := Valve_64.Cv_To_K (0.0, 0.1);
   begin
      return
        "Cv_To_K (10) = "
        & (if K.Success then Image (K.Value) else Display (K.Fault))
        & LF
        & "Mass_Flow = "
        & (if Flow.Success then Image (Flow.Value) else Display (Flow.Fault))
        & " kg/s"
        & LF
        & "Cv_To_K (0) failed: "
        & (if Bad.Success then "no error" else Display (Bad.Fault));
   end Output;
end Guide;
```

It prints this text:

<!-- expected output of ada/examples/guide.adb -->
```text
Cv_To_K (10) = 2137.0023
Mass_Flow = 7.7674 kg/s
Cv_To_K (0) failed: invalid input cv: must be finite and greater than 0
```

## Functions

Each example below uses `Gauge` from the Use section. It also uses an
instance such as `Valve_64`, made with
`package Valve_64 is new Ricemath_Fluid_Fittings.Valve (Long_Float);`.

**Valve and flow coefficients**

### Cv_To_Kv

**In plain words:** Changes a US valve rating (Cv) into the metric rating (Kv). You need it when a data sheet gives Cv and your design uses Kv.

**Package:** `Ricemath_Fluid_Fittings.Valve`

**Ada call:**

```ada
function Cv_To_Kv (Cv : Real) return N.Result;
```

**Inputs:**
- `Cv` (US gallons per minute at 1 psi): US flow coefficient; more than 0

**Result:** The metric flow coefficient Kv, in cubic metres per hour at 1 bar.

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

**Example:**

```ada
Result : constant Valve_64.N.Result := Valve_64.Cv_To_Kv (10.0);
```

### Kv_To_Cv

**In plain words:** Changes a metric valve rating (Kv) into the US rating (Cv). You need it when a data sheet gives Kv and your design uses Cv.

**Package:** `Ricemath_Fluid_Fittings.Valve`

**Ada call:**

```ada
function Kv_To_Cv (Kv : Real) return N.Result;
```

**Inputs:**
- `Kv` (cubic metres per hour at 1 bar): metric flow coefficient; more than 0

**Result:** The US flow coefficient Cv.

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

**Example:**

```ada
Result : constant Valve_64.N.Result := Valve_64.Kv_To_Cv (8.0);
```

### K_To_Kv

**In plain words:** Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a valve data sheet.

**Package:** `Ricemath_Fluid_Fittings.Valve`

**Ada call:**

```ada
function K_To_Kv (K, D : Real) return N.Result;
```

**Inputs:**
- `K` (no unit): loss coefficient; more than 0
- `D` (metres): inside diameter of the pipe; more than 0

**Result:** The metric flow coefficient Kv.

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

**Example:**

```ada
Result : constant Valve_64.N.Result := Valve_64.K_To_Kv (0.5, 0.1);
```

### Kv_To_K

**In plain words:** Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. Use it to add the valve to a pipe loss sum.

**Package:** `Ricemath_Fluid_Fittings.Valve`

**Ada call:**

```ada
function Kv_To_K (Kv, D : Real) return N.Result;
```

**Inputs:**
- `Kv` (cubic metres per hour at 1 bar): metric flow coefficient; more than 0
- `D` (metres): inside diameter of the pipe; more than 0

**Result:** The loss coefficient K (no unit).

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

**Example:**

```ada
Result : constant Valve_64.N.Result := Valve_64.Kv_To_K (80.0, 0.1);
```

### K_To_Cv

**In plain words:** Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a US valve data sheet.

**Package:** `Ricemath_Fluid_Fittings.Valve`

**Ada call:**

```ada
function K_To_Cv (K, D : Real) return N.Result;
```

**Inputs:**
- `K` (no unit): loss coefficient; more than 0
- `D` (metres): inside diameter of the pipe; more than 0

**Result:** The US flow coefficient Cv.

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

**Example:**

```ada
Result : constant Valve_64.N.Result := Valve_64.K_To_Cv (0.5, 0.1);
```

### Cv_To_K

**In plain words:** Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. Use it to add the valve to a pipe loss sum.

**Package:** `Ricemath_Fluid_Fittings.Valve`

**Ada call:**

```ada
function Cv_To_K (Cv, D : Real) return N.Result;
```

**Inputs:**
- `Cv` (US gallons per minute at 1 psi): US flow coefficient; more than 0
- `D` (metres): inside diameter of the pipe; more than 0

**Result:** The loss coefficient K (no unit).

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

**Example:**

```ada
Result : constant Valve_64.N.Result := Valve_64.Cv_To_K (90.0, 0.1);
```

### Change_K_Basis

**In plain words:** Moves a loss coefficient K from one pipe size to another. You need it when K is given for one pipe and you work with the other pipe.

**Package:** `Ricemath_Fluid_Fittings.Basis`

**Ada call:**

```ada
function Change_K_Basis (K1, D1, D2 : Real) return N.Result;
```

**Inputs:**
- `K1` (no unit): loss coefficient for the old pipe; 0 or more
- `D1` (any one length unit): old pipe diameter; more than 0
- `D2` (same unit): new pipe diameter; more than 0

**Result:** The loss coefficient K for the new pipe (no unit).

**It fails when:** `k1` is below 0, a diameter is 0 or less, or an input is not finite.

**Example:**

```ada
Result : constant Basis_64.N.Result := Basis_64.Change_K_Basis (0.5, 0.05, 0.1);
```

### Pressure_Drop

**In plain words:** Tells you how much pressure a fitting takes from the flow. Use it when you know K, the fluid density and the speed.

**Package:** `Ricemath_Fluid_Fittings.Basis`

**Ada call:**

```ada
function Pressure_Drop (K, Rho, V : Real) return N.Result;
```

**Inputs:**
- `K` (no unit): loss coefficient; 0 or more
- `Rho` (kg/m^3): fluid density; more than 0
- `V` (m/s): fluid speed in the pipe; any finite number

**Result:** The pressure drop in pascals (Pa).

**It fails when:** `k` is below 0, `rho` is 0 or less, or an input is not finite.

**Example:**

```ada
Result : constant Basis_64.N.Result := Basis_64.Pressure_Drop (0.5, 998.0, 2.0);
```

### K_From_Pressure_Drop

**In plain words:** Tells you the loss coefficient K of a fitting from a pressure drop that you measured. Use it to turn a test result into a K value.

**Package:** `Ricemath_Fluid_Fittings.Basis`

**Ada call:**

```ada
function K_From_Pressure_Drop (Dp, Rho, V : Real) return N.Result;
```

**Inputs:**
- `Dp` (Pa): measured pressure drop; 0 or more
- `Rho` (kg/m^3): fluid density; more than 0
- `V` (m/s): fluid speed; not 0

**Result:** The loss coefficient K (no unit).

**It fails when:** `dp` is below 0, `rho` is 0 or less, `v` is 0, or an input is not finite.

**Example:**

```ada
Result : constant Basis_64.N.Result := Basis_64.K_From_Pressure_Drop (5000.0, 998.0, 2.0);
```

**Sudden and gradual changes of pipe size**

### Expansion_Sudden

**In plain words:** Tells you the loss when a pipe gets wider in one step. You need it when a small pipe ends in a large pipe or a tank.

**Package:** `Ricemath_Fluid_Fittings.Expansion`

**Ada call:**

```ada
function Expansion_Sudden (D1, D2 : Real) return N.Result;
```

**Inputs:**
- `D1` (any one length unit): small pipe diameter; more than 0
- `D2` (same unit): large pipe diameter; more than 0 and not less than `d1`

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is smaller than `d1`, or an input is not finite.

**Example:**

```ada
Result : constant Expansion_64.N.Result := Expansion_64.Expansion_Sudden (0.05, 0.1);
```

### Contraction_Sudden

**In plain words:** Tells you the loss when a pipe gets narrower in one step. You need it when a large pipe or a tank feeds a small pipe.

**Package:** `Ricemath_Fluid_Fittings.Contraction`

**Ada call:**

```ada
function Contraction_Sudden (D1, D2 : Real) return N.Result;
```

**Inputs:**
- `D1` (any one length unit): large pipe diameter; more than 0
- `D2` (same unit): small pipe diameter; more than 0 and not more than `d1`

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is larger than `d1`, or an input is not finite.

**Example:**

```ada
Result : constant Contraction_64.N.Result := Contraction_64.Contraction_Sudden (0.1, 0.05);
```

### Contraction_Rounded

**In plain words:** Tells you the loss when a pipe gets narrower and the edge is rounded. A rounded edge gives a lower loss than a sharp edge.

**Package:** `Ricemath_Fluid_Fittings.Contraction`

**Ada call:**

```ada
function Contraction_Rounded (D1, D2, Rc : Real) return N.Result;
```

**Inputs:**
- `D1` (any one length unit): large pipe diameter; more than 0
- `D2` (same unit): small pipe diameter; more than 0 and not more than `d1`
- `Rc` (same unit): radius of the rounded edge; from 0 to `d2`

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is larger than `d1`, `rc` is below 0 or above `d2`, or an input is not finite.

**Example:**

```ada
Result : constant Contraction_64.N.Result := Contraction_64.Contraction_Rounded (0.1, 0.05, 0.02);
```

### Contraction_Conical

**In plain words:** Tells you the loss in a tapered reducer, where a pipe narrows along a cone. You need it for a standard reducer fitting.

**Package:** `Ricemath_Fluid_Fittings.Contraction`

**Ada call:**

```ada
function Contraction_Conical (D1, D2, Angle, Fd : Real) return N.Result;
```

**Inputs:**
- `D1` (any one length unit): large pipe diameter; more than 0
- `D2` (same unit): small pipe diameter; more than 0 and not more than `d1`
- `Angle` (degrees): full angle of the cone; more than 0 and up to 180
- `Fd` (no unit): Darcy friction factor that you give; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is larger than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite.

**Example:**

```ada
Result : constant Contraction_64.N.Result := Contraction_64.Contraction_Conical (0.1, 0.05, 30.0, 0.02);
```

### Contraction_Beveled

**In plain words:** Tells you the loss when a pipe narrows through a short bevel (a sloped cut). You need it when the step has a sloped edge.

**Package:** `Ricemath_Fluid_Fittings.Contraction`

**Ada call:**

```ada
function Contraction_Beveled (D1, D2, L, Angle : Real) return N.Result;
```

**Inputs:**
- `D1` (any one length unit): large pipe diameter; more than 0
- `D2` (same unit): small pipe diameter; more than 0 and not more than `d1`
- `L` (same unit): length of the bevel; 0 or more
- `Angle` (degrees): full angle of the bevel; more than 0 and below 180

**Result:** The loss coefficient K (no unit), for the speed in the small pipe. It is 0 when `d1` equals `d2`.

**It fails when:** A diameter is 0 or less, `d2` is larger than `d1`, `l` is below 0, `angle` is outside its range, or an input is not finite.

**Example:**

```ada
Result : constant Contraction_64.N.Result := Contraction_64.Contraction_Beveled (0.1, 0.05, 0.03, 30.0);
```

### Diffuser_Conical

**In plain words:** Tells you the loss in a cone that makes a pipe wider along its length. You need it to size a gradual widening.

**Package:** `Ricemath_Fluid_Fittings.Diffuser`

**Ada call:**

```ada
function Diffuser_Conical (D1, D2, Angle, Fd : Real) return N.Result;
```

**Inputs:**
- `D1` (any one length unit): small pipe diameter; more than 0
- `D2` (same unit): large pipe diameter; more than 0 and not less than `d1`
- `Angle` (degrees): full angle of the cone; more than 0 and up to 180
- `Fd` (no unit): Darcy friction factor that you give; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is smaller than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite.

**Example:**

```ada
Result : constant Diffuser_64.N.Result := Diffuser_64.Diffuser_Conical (0.05, 0.1, 10.0, 0.02);
```

### Diffuser_Curved

**In plain words:** Tells you the loss in a widening pipe with curved walls. You need it when the change is smooth and not a straight cone.

**Package:** `Ricemath_Fluid_Fittings.Diffuser`

**Ada call:**

```ada
function Diffuser_Curved (D1, D2, L : Real) return N.Result;
```

**Inputs:**
- `D1` (any one length unit): small pipe diameter; more than 0
- `D2` (same unit): large pipe diameter; more than 0 and not less than `d1`
- `L` (same unit): length of the widening; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is smaller than `d1`, `l` is below 0, or an input is not finite.

**Example:**

```ada
Result : constant Diffuser_64.N.Result := Diffuser_64.Diffuser_Curved (0.05, 0.1, 0.3);
```

### Diffuser_Pipe_Reducer

**In plain words:** Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end.

**Package:** `Ricemath_Fluid_Fittings.Diffuser`

**Ada call:**

```ada
function Diffuser_Pipe_Reducer (D1, D2, L, Fd1, Fd2 : Real) return N.Result;
```

**Inputs:**
- `D1` (any one length unit): small pipe diameter; more than 0
- `D2` (same unit): large pipe diameter; more than `d1`
- `L` (same unit): length of the reducer; more than 0
- `Fd1` (no unit): Darcy friction factor at the small end; 0 or more
- `Fd2` (no unit): Darcy friction factor at the large end; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d1` is not smaller than `d2`, `l` is 0 or less, a friction factor is below 0, or an input is not finite.

**Example:**

```ada
Result : constant Diffuser_64.N.Result := Diffuser_64.Diffuser_Pipe_Reducer (0.05, 0.1, 0.3, 0.02, 0.02);
```

**Pipe entrances, exits and bends**

### Entrance_Sharp

**In plain words:** Tells you the loss when a fluid enters a pipe through a sharp square edge. It takes no input, because the loss has one fixed value.

**Package:** `Ricemath_Fluid_Fittings.Entrance`

**Ada call:**

```ada
function Entrance_Sharp return Real;
```

**Inputs:**
- No input.

**Result:** The loss coefficient K (no unit). It is 0.57.

It returns a `Real`, not a `Result`.

**It fails when:** It does not fail.

**Example:**

```ada
Loss : constant Long_Float := Entrance_64.Entrance_Sharp;
```

### Entrance_Rounded

**In plain words:** Tells you the loss when a fluid enters a pipe through a rounded edge. Rounding the edge lowers the loss.

**Package:** `Ricemath_Fluid_Fittings.Entrance`

**Ada call:**

```ada
function Entrance_Rounded (D, Rc : Real) return N.Result;
```

**Inputs:**
- `D` (any one length unit): pipe diameter; more than 0
- `Rc` (same unit): radius of the rounded edge; 0 or more; a radius larger than `d` gives the value 0.03

**Result:** The loss coefficient K (no unit).

**It fails when:** `d` is 0 or less, `rc` is below 0, or an input is not finite.

**Example:**

```ada
Result : constant Entrance_64.N.Result := Entrance_64.Entrance_Rounded (0.1, 0.02);
```

### Entrance_Angled

**In plain words:** Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. You need it for an entrance that is cut at a slant.

**Package:** `Ricemath_Fluid_Fittings.Entrance`

**Ada call:**

```ada
function Entrance_Angled (Angle : Real) return N.Result;
```

**Inputs:**
- `Angle` (degrees): angle of the cut; more than 0 and up to 90

**Result:** The loss coefficient K (no unit).

**It fails when:** `angle` is 0 or less, above 90, or not finite.

**Example:**

```ada
Result : constant Entrance_64.N.Result := Entrance_64.Entrance_Angled (30.0);
```

### Entrance_Beveled

**In plain words:** Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall).

**Package:** `Ricemath_Fluid_Fittings.Entrance`

**Ada call:**

```ada
function Entrance_Beveled (D, L, Angle : Real) return N.Result;
```

**Inputs:**
- `D` (any one length unit): pipe diameter; more than 0
- `L` (same unit): length of the bevel; 0 or more
- `Angle` (degrees): angle of the bevel; from 0 to 90

**Result:** The loss coefficient K (no unit).

**It fails when:** `d` is 0 or less, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite.

**Example:**

```ada
Result : constant Entrance_64.N.Result := Entrance_64.Entrance_Beveled (0.1, 0.03, 30.0);
```

### Entrance_Beveled_Orifice

**In plain words:** Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge.

**Package:** `Ricemath_Fluid_Fittings.Entrance`

**Ada call:**

```ada
function Entrance_Beveled_Orifice (D, D_O, L, Angle : Real) return N.Result;
```

**Inputs:**
- `D` (any one length unit): pipe diameter; more than 0
- `D_O` (same unit): hole diameter; more than 0 and not more than `d`
- `L` (same unit): length of the bevel; 0 or more
- `Angle` (degrees): angle of the bevel; from 0 to 90

**Result:** The loss coefficient K (no unit).

**It fails when:** A diameter is 0 or less, `d_o` is larger than `d`, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite.

**Example:**

```ada
Result : constant Entrance_64.N.Result := Entrance_64.Entrance_Beveled_Orifice (0.1, 0.05, 0.03, 30.0);
```

### Entrance_Distance

**In plain words:** Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. You need it for a pipe that is not flush with the tank wall.

**Package:** `Ricemath_Fluid_Fittings.Entrance`

**Ada call:**

```ada
function Entrance_Distance (D, T : Real) return N.Result;
```

**Inputs:**
- `D` (any one length unit): pipe diameter; more than 0
- `T` (same unit): distance that the pipe sticks into the tank; 0 or more

**Result:** The loss coefficient K (no unit).

**It fails when:** `d` is 0 or less, `t` is below 0, or an input is not finite.

**Example:**

```ada
Result : constant Entrance_64.N.Result := Entrance_64.Entrance_Distance (0.1, 0.01);
```

### Exit_Normal

**In plain words:** Tells you the loss when a fluid leaves a pipe into a large tank. It takes no input, because the loss has one fixed value.

**Package:** `Ricemath_Fluid_Fittings.Entrance`

**Ada call:**

```ada
function Exit_Normal return Real;
```

**Inputs:**
- No input.

**Result:** The loss coefficient K (no unit). It is 1.

It returns a `Real`, not a `Result`.

**It fails when:** It does not fail.

**Example:**

```ada
Loss : constant Long_Float := Entrance_64.Exit_Normal;
```

### Bend_Rounded

**In plain words:** Tells you the loss in a smooth bend. You need it to add an elbow or a curved pipe to a loss sum.

**Package:** `Ricemath_Fluid_Fittings.Bend`

**Ada call:**

```ada
function Bend_Rounded (D, Rc, Angle, Fd : Real) return N.Result;
```

**Inputs:**
- `D` (any one length unit): pipe diameter; more than 0
- `Rc` (same unit): radius of the bend; more than 0
- `Angle` (degrees): turn angle of the bend; more than 0 and up to 180
- `Fd` (no unit): Darcy friction factor that you give; 0 or more

**Result:** The loss coefficient K (no unit).

**It fails when:** `d` or `rc` is 0 or less, `angle` is outside its range, `fd` is below 0, or an input is not finite.

**Example:**

```ada
Result : constant Bend_64.N.Result := Bend_64.Bend_Rounded (0.1, 0.2, 90.0, 0.02);
```

### Bend_Miter

**In plain words:** Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together.

**Package:** `Ricemath_Fluid_Fittings.Bend`

**Ada call:**

```ada
function Bend_Miter (Angle : Real) return N.Result;
```

**Inputs:**
- `Angle` (degrees): turn angle of the bend; more than 0 and up to 180

**Result:** The loss coefficient K (no unit).

**It fails when:** `angle` is outside its range or not finite.

**Example:**

```ada
Result : constant Bend_64.N.Result := Bend_64.Bend_Miter (45.0);
```

**Meters**

### Orifice_Coefficient

**In plain words:** Tells you the discharge coefficient of an orifice plate. It tells you how much of the ideal flow really passes. You need it to turn a pressure difference into a flow.

**Package:** `Ricemath_Fluid_Fittings.Orifice_Plate`

**Ada call:**

```ada
function Orifice_Coefficient (D, D_O, Re_D : Real;
```

**Inputs:**
- `D` (metres): pipe diameter; more than 0
- `D_O` (metres): hole diameter; more than 0 and less than `d`
- `Re_D` (no unit): Reynolds number of the pipe flow; more than 0
- `Taps`: where the pressure taps are (`Corner`, `Flange` or `DAndHalfD`)

**Result:** The discharge coefficient (no unit).

**It fails when:** A diameter is 0 or less, `d_o` is not smaller than `d`, `re_d` is 0 or less, or an input is not finite.

**Example:**

```ada
Result : constant Orifice_Plate_64.N.Result := Orifice_Plate_64.Orifice_Coefficient ();
```

### Orifice_Expansibility

**In plain words:** Tells you the expansion factor of a gas that flows through an orifice plate. The gas gets thinner as its pressure falls. This factor corrects for that.

**Package:** `Ricemath_Fluid_Fittings.Orifice_Plate`

**Ada call:**

```ada
function Orifice_Expansibility (D, D_O, P1, P2, Kappa : Real) return N.Result;
```

**Inputs:**
- `D` (any one length unit): pipe diameter; more than 0
- `D_O` (same unit): hole diameter; more than 0 and not more than `d`
- `P1` (any one pressure unit): pressure before the plate; more than 0
- `P2` (same unit): pressure after the plate; more than 0 and not more than `p1`
- `Kappa` (no unit): isentropic exponent of the gas; more than 0

**Result:** The expansibility factor (no unit).

**It fails when:** A diameter or pressure is 0 or less, `d_o` is larger than `d`, `p2` is larger than `p1`, `kappa` is 0 or less, or an input is not finite.

**Example:**

```ada
Result : constant Orifice_Plate_64.N.Result := Orifice_Plate_64.Orifice_Expansibility (0.1, 0.05, 200_000.0, 190_000.0, 1.4);
```

### Orifice_Pressure_Loss

**In plain words:** Tells you how much pressure the orifice plate takes from the flow for good. This differs from the pressure difference that you measure across it.

**Package:** `Ricemath_Fluid_Fittings.Orifice_Plate`

**Ada call:**

```ada
function Orifice_Pressure_Loss (D, D_O, C, Dp : Real) return N.Result;
```

**Inputs:**
- `D` (metres): pipe diameter; more than 0
- `D_O` (metres): hole diameter; more than 0 and not more than `d`
- `C` (no unit): discharge coefficient; more than 0
- `Dp` (Pa): measured pressure difference; 0 or more

**Result:** The permanent pressure loss in pascals (Pa).

**It fails when:** A diameter or `c` is 0 or less, `d_o` is larger than `d`, `dp` is below 0, or an input is not finite.

**Example:**

```ada
Result : constant Orifice_Plate_64.N.Result := Orifice_Plate_64.Orifice_Pressure_Loss (0.1, 0.05, 0.6, 5000.0);
```

### Orifice_Loss_Coefficient

**In plain words:** Tells you the loss coefficient K of an orifice plate. You need it to add the plate to a pipe loss sum.

**Package:** `Ricemath_Fluid_Fittings.Orifice_Plate`

**Ada call:**

```ada
function Orifice_Loss_Coefficient (D, D_O, C : Real) return N.Result;
```

**Inputs:**
- `D` (any one length unit): pipe diameter; more than 0
- `D_O` (same unit): hole diameter; more than 0 and not more than `d`
- `C` (no unit): discharge coefficient; more than 0

**Result:** The loss coefficient K (no unit), for the speed in the pipe.

**It fails when:** A diameter or `c` is 0 or less, `d_o` is larger than `d`, or an input is not finite.

**Example:**

```ada
Result : constant Orifice_Plate_64.N.Result := Orifice_Plate_64.Orifice_Loss_Coefficient (0.1, 0.05, 0.6);
```

### Orifice_Quarter_Circle_Coefficient

**In plain words:** Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. It is made for slow, thick fluids.

**Package:** `Ricemath_Fluid_Fittings.Orifice_Plate`

**Ada call:**

```ada
function Orifice_Quarter_Circle_Coefficient (D, D_O : Real) return N.Result;
```

**Inputs:**
- `D` (metres): pipe diameter; more than 0
- `D_O` (metres): hole diameter; more than 0 and less than `d`

**Result:** The discharge coefficient (no unit). The function does not check the range of use.

**It fails when:** A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite.

**Example:**

```ada
Result : constant Orifice_Plate_64.N.Result := Orifice_Plate_64.Orifice_Quarter_Circle_Coefficient (0.1, 0.05);
```

### Orifice_Coefficient_From_Loss

**In plain words:** Tells you the discharge coefficient of an orifice when you know its loss coefficient K. It is the reverse of `orifice_loss_coefficient`.

**Package:** `Ricemath_Fluid_Fittings.Orifice_Plate`

**Ada call:**

```ada
function Orifice_Coefficient_From_Loss (D, D_O, K : Real) return N.Result;
```

**Inputs:**
- `D` (any one length unit): pipe diameter; more than 0
- `D_O` (same unit): hole diameter; more than 0 and less than `d`
- `K` (no unit): loss coefficient; more than 0

**Result:** The discharge coefficient (no unit).

**It fails when:** A diameter or `k` is 0 or less, `d_o` is not smaller than `d`, or an input is not finite.

**Example:**

```ada
Result : constant Orifice_Plate_64.N.Result := Orifice_Plate_64.Orifice_Coefficient_From_Loss (0.1, 0.05, 5.0);
```

### Isa_1932_Nozzle_Coefficient

**In plain words:** Tells you the discharge coefficient of an ISA 1932 nozzle. You need it to turn a pressure difference into a flow.

**Package:** `Ricemath_Fluid_Fittings.Nozzle`

**Ada call:**

```ada
function Isa_1932_Nozzle_Coefficient (D, D_O, Re_D : Real) return N.Result;
```

**Inputs:**
- `D` (any one length unit): pipe diameter; more than 0
- `D_O` (same unit): throat diameter; more than 0 and not more than `d`
- `Re_D` (no unit): Reynolds number of the pipe flow; more than 0

**Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard.

**It fails when:** A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite.

**Example:**

```ada
Result : constant Nozzle_64.N.Result := Nozzle_64.Isa_1932_Nozzle_Coefficient (0.1, 0.05, 100_000.0);
```

### Long_Radius_Nozzle_Coefficient

**In plain words:** Tells you the discharge coefficient of a long radius nozzle. You need it to turn a pressure difference into a flow.

**Package:** `Ricemath_Fluid_Fittings.Nozzle`

**Ada call:**

```ada
function Long_Radius_Nozzle_Coefficient (D, D_O, Re_D : Real) return N.Result;
```

**Inputs:**
- `D` (any one length unit): pipe diameter; more than 0
- `D_O` (same unit): throat diameter; more than 0 and not more than `d`
- `Re_D` (no unit): Reynolds number of the pipe flow; more than 0

**Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard.

**It fails when:** A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite.

**Example:**

```ada
Result : constant Nozzle_64.N.Result := Nozzle_64.Long_Radius_Nozzle_Coefficient (0.1, 0.05, 100_000.0);
```

### Venturi_Nozzle_Coefficient

**In plain words:** Tells you the discharge coefficient of a venturi nozzle. It does not depend on the Reynolds number, so it takes no flow input.

**Package:** `Ricemath_Fluid_Fittings.Nozzle`

**Ada call:**

```ada
function Venturi_Nozzle_Coefficient (D, D_O : Real) return N.Result;
```

**Inputs:**
- `D` (any one length unit): pipe diameter; more than 0
- `D_O` (same unit): throat diameter; more than 0 and less than `d`

**Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard.

**It fails when:** A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite.

**Example:**

```ada
Result : constant Nozzle_64.N.Result := Nozzle_64.Venturi_Nozzle_Coefficient (0.1, 0.05);
```

### Nozzle_Expansibility

**In plain words:** Tells you the expansion factor of a gas that flows through a nozzle. The gas gets thinner as its pressure falls. This factor corrects for that.

**Package:** `Ricemath_Fluid_Fittings.Nozzle`

**Ada call:**

```ada
function Nozzle_Expansibility (D, D_O, P1, P2, Kappa : Real) return N.Result;
```

**Inputs:**
- `D` (any one length unit): pipe diameter; more than 0
- `D_O` (same unit): throat diameter; more than 0 and less than `d`
- `P1` (any one pressure unit): pressure before the nozzle; more than 0
- `P2` (same unit): pressure after the nozzle; more than 0 and not more than `p1`
- `Kappa` (no unit): isentropic exponent of the gas; more than 1

**Result:** The expansibility factor (no unit).

**It fails when:** A diameter or pressure is 0 or less, `d_o` is not smaller than `d`, `p2` is larger than `p1`, `kappa` is 1 or less, or an input is not finite. It also fails when the result is not finite.

**Example:**

```ada
Result : constant Nozzle_64.N.Result := Nozzle_64.Nozzle_Expansibility (0.1, 0.05, 200_000.0, 190_000.0, 1.4);
```

### Mass_Flow

**In plain words:** Tells you how much fluid flows in a pipe when you measured the pressure difference across a meter. Use it to read a flow from a meter gauge.

**Package:** `Ricemath_Fluid_Fittings.Flow`

**Ada call:**

```ada
function Mass_Flow (Instrument : Meter;
```

**Inputs:**
- `Instrument`: the kind of meter
- `D` (metres): pipe diameter; more than 0
- `D_O` (metres): throat or hole diameter; more than 0 and less than `d`
- `Dp` (Pa): measured pressure difference; more than 0
- `Rho` (kg/m^3): fluid density before the meter; more than 0
- `Mu` (Pa s): dynamic viscosity; more than 0
- `Expansibility` (no unit): expansion factor; more than 0 and up to 1 (use 1 for a liquid)

**Result:** The mass flow in kilograms per second (kg/s).

**It fails when:** An input is out of range or not finite, `d_o` is not smaller than `d`, the coefficient function fails, or the repeated solution does not settle in 100 steps.

**Example:**

```ada
Result : constant Flow_64.N.Result := Flow_64.Mass_Flow (Gauge, 0.1, 0.05, 20_000.0, 998.0, 0.001, 1.0);
```

### Differential_Pressure

**In plain words:** Tells you the pressure difference that a meter shows for a given flow. Use it to check what a gauge must read.

**Package:** `Ricemath_Fluid_Fittings.Flow`

**Ada call:**

```ada
function Differential_Pressure (Instrument : Meter;
```

**Inputs:**
- `Instrument`: the kind of meter
- `D` (metres): pipe diameter; more than 0
- `D_O` (metres): throat or hole diameter; more than 0 and less than `d`
- `Qm` (kg/s): mass flow; more than 0
- `Rho` (kg/m^3): fluid density before the meter; more than 0
- `Mu` (Pa s): dynamic viscosity; more than 0
- `Expansibility` (no unit): expansion factor; more than 0 and up to 1 (use 1 for a liquid)

**Result:** The pressure difference in pascals (Pa).

**It fails when:** An input is out of range or not finite, `d_o` is not smaller than `d`, or the coefficient function fails.

**Example:**

```ada
Result : constant Flow_64.N.Result := Flow_64.Differential_Pressure (Gauge, 0.1, 0.05, 2.0, 998.0, 0.001, 1.0);
```

## Measured inputs

A call can take measured inputs. A measured input has a `Value` and a
`Std_Dev` in the unit of the value. For a temperature, the deviation is a
difference. The plain calls do not change. Both forms are shown here.

```ada
package U is new Ricemath_Fluid_Fittings.Uncertain (Long_Float);
Plain   : constant Basis_64.N.Result := Basis_64.Change_K_Basis (0.5, 0.1, 0.05);
Counted : constant U.Call_Result :=
  U.Change_K_Basis ((0.5, 0.01), (0.1, 0.001), (0.05, 0.001));
```

The arguments keep the plain order. An input with no deviation uses
`U.Exact (Value)`. The result holds the value, `Std_Dev` and the gradient.
Correlation is the identity unless you pass a matrix as the last argument.
`Note_Of (Result)` gives a `Note`; `Image (Note)` is empty, or reads
`near_limit: d2` when two standard deviations leave the range of an input.
Reading an unavailable output raises `Unavailable`.

### Meter functions with measured inputs

These twelve functions take measured inputs in the plain argument order:
`Orifice_Coefficient` (the taps come after the three measured values),
`Orifice_Expansibility`, `Orifice_Pressure_Loss`, `Orifice_Loss_Coefficient`,
`Orifice_Quarter_Circle_Coefficient`, `Orifice_Coefficient_From_Loss`,
`Isa_1932_Nozzle_Coefficient`, `Long_Radius_Nozzle_Coefficient`,
`Venturi_Nozzle_Coefficient`, `Nozzle_Expansibility`, `Mass_Flow` and
`Differential_Pressure` (the meter comes first). `Mass_Flow` takes
`Epsilon` where the plain call takes `Expansibility`. For an orifice meter
the coefficient has a corner at `D` = 0.07112 m: within two standard
deviations of it the result has the note `near_limit: d`.

A plain call and a call with an uncertainty, for the same function:

```ada
Plain   : constant Orifice_64.N.Result :=
  Orifice_64.Orifice_Quarter_Circle_Coefficient (0.1, 0.05);
Counted : constant U.Call_Result :=
  U.Orifice_Quarter_Circle_Coefficient ((0.1, 0.0005), (0.05, 0.0005));
```

```ada
Plain   : constant Flow_64.N.Result :=
  Flow_64.Mass_Flow (Gauge, 0.1, 0.05, 10_000.0, 998.0, 0.001, 1.0);
Counted : constant U.Call_Result :=
  U.Mass_Flow
    (Gauge, (0.1, 0.0005), (0.05, 0.0005), (10_000.0, 100.0),
     Exact (998.0), Exact (0.001), Exact (1.0));
```

The same pattern holds for the other ten functions: give each input a
`(Value, Std_Dev)` pair, or `U.Exact (Value)` for an input with no deviation.

## Release notes

Version 0.1.1: the first Ada version. It has the public functions of the Rust
crate for valves, basis changes, sudden expansions, contractions, diffusers,
entrances, exits, bends, orifice plates, nozzles and meter flow. It has no
batch functions.

## Licence

MIT or Apache Licence 2.0, at your option.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
