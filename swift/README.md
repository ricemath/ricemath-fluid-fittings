# ricemath-fluid-fittings for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/cobol/README.md)

## Functions

<!-- functions:start -->

| Function | Inputs with units | Result with unit |
|---|---|---|
| `cvToKv` (Double, Float, Measured) | `cv` (US gallons per minute at 1 psi) | The metric flow coefficient Kv, in cubic metres per hour at 1 bar. |
| `kvToCv` (Double, Float, Measured) | `kv` (cubic metres per hour at 1 bar) | The US flow coefficient Cv. |
| `kToKv` (Double, Float, Measured) | `k` (no unit), `d` (metres) | The metric flow coefficient Kv. |
| `kvToK` (Double, Float, Measured) | `kv` (cubic metres per hour at 1 bar), `d` (metres) | The loss coefficient K (no unit). |
| `kToCv` (Double, Float, Measured) | `k` (no unit), `d` (metres) | The US flow coefficient Cv. |
| `cvToK` (Double, Float, Measured) | `cv` (US gallons per minute at 1 psi), `d` (metres) | The loss coefficient K (no unit). |
| `changeKBasis` (Double, Float, Measured) | `k1` (no unit), `d1` (any one length unit), `d2` (same unit) | The loss coefficient K for the new pipe (no unit). |
| `pressureDrop` (Double, Float, Measured) | `k` (no unit), `rho` (kg/m^3), `v` (m/s) | The pressure drop in pascals (Pa). |
| `kFromPressureDrop` (Double, Float, Measured) | `dp` (Pa), `rho` (kg/m^3), `v` (m/s) | The loss coefficient K (no unit). |
| `expansionSudden` (Double, Float, Measured) | `d1` (any one length unit), `d2` (same unit) | The loss coefficient K (no unit), for the speed in the small pipe. |
| `entranceSharp` (Double, Float) | none | The loss coefficient K (no unit). It is 0.57. |
| `exitNormal` (Double, Float) | none | The loss coefficient K (no unit). It is 1. |
| `entranceRounded` (Double, Float, Measured) | `d` (any one length unit), `rc` (same unit) | The loss coefficient K (no unit). |
| `entranceAngled` (Double, Float, Measured) | `angle` (degrees) | The loss coefficient K (no unit). |
| `entranceBeveled` (Double, Float, Measured) | `d` (any one length unit), `l` (same unit), `angle` (degrees) | The loss coefficient K (no unit). |
| `entranceDistance` (Double, Float, Measured) | `d` (any one length unit), `t` (same unit) | The loss coefficient K (no unit). |
| `contractionSudden` (Double, Float, Measured) | `d1` (any one length unit), `d2` (same unit) | The loss coefficient K (no unit), for the speed in the small pipe. |
| `contractionRounded` (Double, Float, Measured) | `d1` (any one length unit), `d2` (same unit), `rc` (same unit) | The loss coefficient K (no unit), for the speed in the small pipe. |
| `contractionConical` (Double, Float, Measured) | `d1` (any one length unit), `d2` (same unit), `angle` (degrees), `fd` (no unit) | The loss coefficient K (no unit), for the speed in the small pipe. |
| `diffuserConical` (Double, Float, Measured) | `d1` (any one length unit), `d2` (same unit), `angle` (degrees), `fd` (no unit) | The loss coefficient K (no unit), for the speed in the small pipe. |
| `bendRounded` (Double, Float, Measured) | `d` (any one length unit), `rc` (same unit), `angle` (degrees), `fd` (no unit) | The loss coefficient K (no unit). |
| `bendMiter` (Double, Float, Measured) | `angle` (degrees) | The loss coefficient K (no unit). |
| `orificeExpansibility` (Double, Float, Measured) | `d` (any one length unit), `d_o` (same unit), `p1` (any one pressure unit), `p2` (same unit), `kappa` (no unit) | The expansibility factor (no unit). |
| `orificePressureLoss` (Double, Float, Measured) | `d` (metres), `d_o` (metres), `c` (no unit), `dp` (Pa) | The permanent pressure loss in pascals (Pa). |
| `orificeLossCoefficient` (Double, Float, Measured) | `d` (any one length unit), `d_o` (same unit), `c` (no unit) | The loss coefficient K (no unit), for the speed in the pipe. |
| `isa1932NozzleCoefficient` (Double, Float, Measured) | `d` (any one length unit), `d_o` (same unit), `re_d` (no unit) | The discharge coefficient (no unit). The function does not check the range of use of the standard. |
| `longRadiusNozzleCoefficient` (Double, Float, Measured) | `d` (any one length unit), `d_o` (same unit), `re_d` (no unit) | The discharge coefficient (no unit). The function does not check the range of use of the standard. |
| `venturiNozzleCoefficient` (Double, Float, Measured) | `d` (any one length unit), `d_o` (same unit) | The discharge coefficient (no unit). The function does not check the range of use of the standard. |
| `nozzleExpansibility` (Double, Float, Measured) | `d` (any one length unit), `d_o` (same unit), `p1` (any one pressure unit), `p2` (same unit), `kappa` (no unit) | The expansibility factor (no unit). |
| `orificeCoefficient` (Double, Float) | `d` (metres), `d_o` (metres), `re_d` (no unit) | The discharge coefficient (no unit). |
| `massFlow` (Double, Float) | `d` (metres), `d_o` (metres), `dp` (Pa), `rho` (kg/m^3), `mu` (Pa s), `epsilon` (no unit) | The mass flow in kilograms per second (kg/s). |
| `differentialPressure` (Double, Float) | `d` (metres), `d_o` (metres), `qm` (kg/s), `rho` (kg/m^3), `mu` (Pa s), `epsilon` (no unit) | The pressure difference in pascals (Pa). |
| `contractionBeveled` (Double, Float, Measured) | `d1` (any one length unit), `d2` (same unit), `l` (same unit), `angle` (degrees) | The loss coefficient K (no unit), for the speed in the small pipe. It is 0 when `d1` equals `d2`. |
| `diffuserCurved` (Double, Float, Measured) | `d1` (any one length unit), `d2` (same unit), `l` (same unit) | The loss coefficient K (no unit), for the speed in the small pipe. |
| `diffuserPipeReducer` (Double, Float, Measured) | `d1` (any one length unit), `d2` (same unit), `l` (same unit), `fd1` (no unit), `fd2` (no unit) | The loss coefficient K (no unit), for the speed in the small pipe. |
| `entranceBeveledOrifice` (Double, Float, Measured) | `d` (any one length unit), `d_o` (same unit), `l` (same unit), `angle` (degrees) | The loss coefficient K (no unit). |
| `orificeQuarterCircleCoefficient` (Double, Float, Measured) | `d` (metres), `d_o` (metres) | The discharge coefficient (no unit). The function does not check the range of use. |
| `orificeCoefficientFromLoss` (Double, Float, Measured) | `d` (any one length unit), `d_o` (same unit), `k` (no unit) | The discharge coefficient (no unit). |

| Function | Inputs with units | Result |
|---|---|---|
| `cvToKvPropagate` | `cv` (US gallons per minute at 1 psi) | `Propagation`: value, standard deviation, note and gradient |
| `kvToCvPropagate` | `kv` (cubic metres per hour at 1 bar) | `Propagation`: value, standard deviation, note and gradient |
| `kToKvPropagate` | `k` (no unit), `d` (metres) | `Propagation`: value, standard deviation, note and gradient |
| `kvToKPropagate` | `kv` (cubic metres per hour at 1 bar), `d` (metres) | `Propagation`: value, standard deviation, note and gradient |
| `kToCvPropagate` | `k` (no unit), `d` (metres) | `Propagation`: value, standard deviation, note and gradient |
| `cvToKPropagate` | `cv` (US gallons per minute at 1 psi), `d` (metres) | `Propagation`: value, standard deviation, note and gradient |
| `changeKBasisPropagate` | `k1` (no unit), `d1` (any one length unit), `d2` (same unit) | `Propagation`: value, standard deviation, note and gradient |
| `pressureDropPropagate` | `k` (no unit), `rho` (kg/m^3), `v` (m/s) | `Propagation`: value, standard deviation, note and gradient |
| `kFromPressureDropPropagate` | `dp` (Pa), `rho` (kg/m^3), `v` (m/s) | `Propagation`: value, standard deviation, note and gradient |
| `expansionSuddenPropagate` | `d1` (any one length unit), `d2` (same unit) | `Propagation`: value, standard deviation, note and gradient |
| `entranceRoundedPropagate` | `d` (any one length unit), `rc` (same unit) | `Propagation`: value, standard deviation, note and gradient |
| `entranceAngledPropagate` | `angle` (degrees) | `Propagation`: value, standard deviation, note and gradient |
| `entranceBeveledPropagate` | `d` (any one length unit), `l` (same unit), `angle` (degrees) | `Propagation`: value, standard deviation, note and gradient |
| `entranceDistancePropagate` | `d` (any one length unit), `t` (same unit) | `Propagation`: value, standard deviation, note and gradient |
| `contractionSuddenPropagate` | `d1` (any one length unit), `d2` (same unit) | `Propagation`: value, standard deviation, note and gradient |
| `contractionRoundedPropagate` | `d1` (any one length unit), `d2` (same unit), `rc` (same unit) | `Propagation`: value, standard deviation, note and gradient |
| `contractionConicalPropagate` | `d1` (any one length unit), `d2` (same unit), `angle` (degrees), `fd` (no unit) | `Propagation`: value, standard deviation, note and gradient |
| `diffuserConicalPropagate` | `d1` (any one length unit), `d2` (same unit), `angle` (degrees), `fd` (no unit) | `Propagation`: value, standard deviation, note and gradient |
| `bendRoundedPropagate` | `d` (any one length unit), `rc` (same unit), `angle` (degrees), `fd` (no unit) | `Propagation`: value, standard deviation, note and gradient |
| `bendMiterPropagate` | `angle` (degrees) | `Propagation`: value, standard deviation, note and gradient |
| `orificeExpansibilityPropagate` | `d` (any one length unit), `d_o` (same unit), `p1` (any one pressure unit), `p2` (same unit), `kappa` (no unit) | `Propagation`: value, standard deviation, note and gradient |
| `orificePressureLossPropagate` | `d` (metres), `d_o` (metres), `c` (no unit), `dp` (Pa) | `Propagation`: value, standard deviation, note and gradient |
| `orificeLossCoefficientPropagate` | `d` (any one length unit), `d_o` (same unit), `c` (no unit) | `Propagation`: value, standard deviation, note and gradient |
| `isa1932NozzleCoefficientPropagate` | `d` (any one length unit), `d_o` (same unit), `re_d` (no unit) | `Propagation`: value, standard deviation, note and gradient |
| `longRadiusNozzleCoefficientPropagate` | `d` (any one length unit), `d_o` (same unit), `re_d` (no unit) | `Propagation`: value, standard deviation, note and gradient |
| `venturiNozzleCoefficientPropagate` | `d` (any one length unit), `d_o` (same unit) | `Propagation`: value, standard deviation, note and gradient |
| `nozzleExpansibilityPropagate` | `d` (any one length unit), `d_o` (same unit), `p1` (any one pressure unit), `p2` (same unit), `kappa` (no unit) | `Propagation`: value, standard deviation, note and gradient |
| `orificeCoefficientPropagate` | `d` (metres), `d_o` (metres), `re_d` (no unit) | `Propagation`: value, standard deviation, note and gradient |
| `massFlowPropagate` | `d` (metres), `d_o` (metres), `dp` (Pa), `rho` (kg/m^3), `mu` (Pa s), `epsilon` (no unit) | `Propagation`: value, standard deviation, note and gradient |
| `differentialPressurePropagate` | `d` (metres), `d_o` (metres), `qm` (kg/s), `rho` (kg/m^3), `mu` (Pa s), `epsilon` (no unit) | `Propagation`: value, standard deviation, note and gradient |
| `contractionBeveledPropagate` | `d1` (any one length unit), `d2` (same unit), `l` (same unit), `angle` (degrees) | `Propagation`: value, standard deviation, note and gradient |
| `diffuserCurvedPropagate` | `d1` (any one length unit), `d2` (same unit), `l` (same unit) | `Propagation`: value, standard deviation, note and gradient |
| `diffuserPipeReducerPropagate` | `d1` (any one length unit), `d2` (same unit), `l` (same unit), `fd1` (no unit), `fd2` (no unit) | `Propagation`: value, standard deviation, note and gradient |
| `entranceBeveledOrificePropagate` | `d` (any one length unit), `d_o` (same unit), `l` (same unit), `angle` (degrees) | `Propagation`: value, standard deviation, note and gradient |
| `orificeQuarterCircleCoefficientPropagate` | `d` (metres), `d_o` (metres) | `Propagation`: value, standard deviation, note and gradient |
| `orificeCoefficientFromLossPropagate` | `d` (any one length unit), `d_o` (same unit), `k` (no unit) | `Propagation`: value, standard deviation, note and gradient |

### cvToKv

**In plain words:** Changes a US valve rating (Cv) into the metric rating (Kv). You need it when a data sheet gives Cv and your design uses Kv.

### kvToCv

**In plain words:** Changes a metric valve rating (Kv) into the US rating (Cv). You need it when a data sheet gives Kv and your design uses Cv.

### kToKv

**In plain words:** Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a valve data sheet.

### kvToK

**In plain words:** Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. Use it to add the valve to a pipe loss sum.

### kToCv

**In plain words:** Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a US valve data sheet.

### cvToK

**In plain words:** Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. Use it to add the valve to a pipe loss sum.

### changeKBasis

**In plain words:** Moves a loss coefficient K from one pipe size to another. You need it when K is given for one pipe and you work with the other pipe.

### pressureDrop

**In plain words:** Tells you how much pressure a fitting takes from the flow. Use it when you know K, the fluid density and the speed.

### kFromPressureDrop

**In plain words:** Tells you the loss coefficient K of a fitting from a pressure drop that you measured. Use it to turn a test result into a K value.

### expansionSudden

**In plain words:** Tells you the loss when a pipe gets wider in one step. You need it when a small pipe ends in a large pipe or a tank.

### entranceSharp

**In plain words:** Tells you the loss when a fluid enters a pipe through a sharp square edge. It takes no input, because the loss has one fixed value.

### exitNormal

**In plain words:** Tells you the loss when a fluid leaves a pipe into a large tank. It takes no input, because the loss has one fixed value.

### entranceRounded

**In plain words:** Tells you the loss when a fluid enters a pipe through a rounded edge. Rounding the edge lowers the loss.

### entranceAngled

**In plain words:** Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. You need it for an entrance that is cut at a slant.

### entranceBeveled

**In plain words:** Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall).

### entranceDistance

**In plain words:** Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. You need it for a pipe that is not flush with the tank wall.

### contractionSudden

**In plain words:** Tells you the loss when a pipe gets narrower in one step. You need it when a large pipe or a tank feeds a small pipe.

### contractionRounded

**In plain words:** Tells you the loss when a pipe gets narrower and the edge is rounded. A rounded edge gives a lower loss than a sharp edge.

### contractionConical

**In plain words:** Tells you the loss in a tapered reducer, where a pipe narrows along a cone. You need it for a standard reducer fitting.

### diffuserConical

**In plain words:** Tells you the loss in a cone that makes a pipe wider along its length. You need it to size a gradual widening.

### bendRounded

**In plain words:** Tells you the loss in a smooth bend. You need it to add an elbow or a curved pipe to a loss sum.

### bendMiter

**In plain words:** Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together.

### orificeExpansibility

**In plain words:** Tells you the expansion factor of a gas that flows through an orifice plate. The gas gets thinner as its pressure falls. This factor corrects for that.

### orificePressureLoss

**In plain words:** Tells you how much pressure the orifice plate takes from the flow for good. This differs from the pressure difference that you measure across it.

### orificeLossCoefficient

**In plain words:** Tells you the loss coefficient K of an orifice plate. You need it to add the plate to a pipe loss sum.

### isa1932NozzleCoefficient

**In plain words:** Tells you the discharge coefficient of an ISA 1932 nozzle. You need it to turn a pressure difference into a flow.

### longRadiusNozzleCoefficient

**In plain words:** Tells you the discharge coefficient of a long radius nozzle. You need it to turn a pressure difference into a flow.

### venturiNozzleCoefficient

**In plain words:** Tells you the discharge coefficient of a venturi nozzle. It does not depend on the Reynolds number, so it takes no flow input.

### nozzleExpansibility

**In plain words:** Tells you the expansion factor of a gas that flows through a nozzle. The gas gets thinner as its pressure falls. This factor corrects for that.

### orificeCoefficient

**In plain words:** Tells you the discharge coefficient of an orifice plate. It tells you how much of the ideal flow really passes. You need it to turn a pressure difference into a flow.

### massFlow

**In plain words:** Tells you how much fluid flows in a pipe when you measured the pressure difference across a meter. Use it to read a flow from a meter gauge.

### differentialPressure

**In plain words:** Tells you the pressure difference that a meter shows for a given flow. Use it to check what a gauge must read.

### contractionBeveled

**In plain words:** Tells you the loss when a pipe narrows through a short bevel (a sloped cut). You need it when the step has a sloped edge.

### diffuserCurved

**In plain words:** Tells you the loss in a widening pipe with curved walls. You need it when the change is smooth and not a straight cone.

### diffuserPipeReducer

**In plain words:** Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end.

### entranceBeveledOrifice

**In plain words:** Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge.

### orificeQuarterCircleCoefficient

**In plain words:** Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. It is made for slow, thick fluids.

### orificeCoefficientFromLoss

**In plain words:** Tells you the discharge coefficient of an orifice when you know its loss coefficient K. It is the reverse of `orifice_loss_coefficient`.

<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
