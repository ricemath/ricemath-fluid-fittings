# ricemath-fluid-fittings

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library is a set of small calculations for pipes. Water, oil, air and other fluids flow through pipes. A pipe is not always straight and smooth. It has bends, valves, and places where it gets wider or narrower. Each of these parts takes some pressure away from the flow. This library tells you how much. A plant designer, a plumber or a student uses it to choose a pump or a pipe size. For example, you have a bend with a known turn angle and radius, and you want to know how much pressure it takes. You call `bend_rounded` with the pipe size, the radius and the angle, and it gives you a number that you use in your pressure sum. The library also helps you read a flow meter. You give it the pressure difference that the meter shows, and it gives you the flow.

## Words to know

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


## Valve and flow coefficients

These functions change one way of rating a valve into another way.

### cv_to_kv

**In plain words:** Changes a US valve rating (Cv) into the metric rating (Kv). You need it when a data sheet gives Cv and your design uses Kv.

**Inputs:**
- `cv` (US gallons per minute at 1 psi): US flow coefficient; more than 0

**Result:** The metric flow coefficient Kv, in cubic metres per hour at 1 bar.

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

**Method:** Multiplies by a fixed unit factor.

### kv_to_cv

**In plain words:** Changes a metric valve rating (Kv) into the US rating (Cv). You need it when a data sheet gives Kv and your design uses Cv.

**Inputs:**
- `kv` (cubic metres per hour at 1 bar): metric flow coefficient; more than 0

**Result:** The US flow coefficient Cv.

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

**Method:** Divides by the same fixed unit factor.

### k_to_kv

**In plain words:** Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a valve data sheet.

**Inputs:**
- `k` (no unit): loss coefficient; more than 0
- `d` (metres): inside diameter of the pipe; more than 0

**Result:** The metric flow coefficient Kv.

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

**Method:** Uses the link between K, the pipe area and the Kv definition.

### kv_to_k

**In plain words:** Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. Use it to add the valve to a pipe loss sum.

**Inputs:**
- `kv` (cubic metres per hour at 1 bar): metric flow coefficient; more than 0
- `d` (metres): inside diameter of the pipe; more than 0

**Result:** The loss coefficient K (no unit).

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

**Method:** Uses the link between K, the pipe area and the Kv definition.

### k_to_cv

**In plain words:** Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a US valve data sheet.

**Inputs:**
- `k` (no unit): loss coefficient; more than 0
- `d` (metres): inside diameter of the pipe; more than 0

**Result:** The US flow coefficient Cv.

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

**Method:** Uses the link between K, the pipe area and the Cv definition.

### cv_to_k

**In plain words:** Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. Use it to add the valve to a pipe loss sum.

**Inputs:**
- `cv` (US gallons per minute at 1 psi): US flow coefficient; more than 0
- `d` (metres): inside diameter of the pipe; more than 0

**Result:** The loss coefficient K (no unit).

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

**Method:** Uses the link between K, the pipe area and the Cv definition.

## Pressure drop and basis

These functions link a loss coefficient to a pressure drop. They also move a loss coefficient from one pipe size to another.

### change_k_basis

**In plain words:** Moves a loss coefficient K from one pipe size to another. You need it when K is given for one pipe and you work with the other pipe.

**Inputs:**
- `k1` (no unit): loss coefficient for the old pipe; 0 or more
- `d1` (any one length unit): old pipe diameter; more than 0
- `d2` (same unit): new pipe diameter; more than 0

**Result:** The loss coefficient K for the new pipe (no unit).

**It fails when:** `k1` is below 0, a diameter is 0 or less, or an input is not finite.

**Method:** Multiplies K by the fourth power of the diameter ratio.

### pressure_drop

**In plain words:** Tells you how much pressure a fitting takes from the flow. Use it when you know K, the fluid density and the speed.

**Inputs:**
- `k` (no unit): loss coefficient; 0 or more
- `rho` (kg/m^3): fluid density; more than 0
- `v` (m/s): fluid speed in the pipe; any finite number

**Result:** The pressure drop in pascals (Pa).

**It fails when:** `k` is below 0, `rho` is 0 or less, or an input is not finite.

**Method:** Half of K times density times speed squared.

### k_from_pressure_drop

**In plain words:** Tells you the loss coefficient K of a fitting from a pressure drop that you measured. Use it to turn a test result into a K value.

**Inputs:**
- `dp` (Pa): measured pressure drop; 0 or more
- `rho` (kg/m^3): fluid density; more than 0
- `v` (m/s): fluid speed; not 0

**Result:** The loss coefficient K (no unit).

**It fails when:** `dp` is below 0, `rho` is 0 or less, `v` is 0, or an input is not finite.

**Method:** Twice the pressure drop divided by density times speed squared.

## Sudden and gradual changes of pipe size

These functions give the loss coefficient K when a pipe gets wider or narrower. Each K refers to the speed in the pipe that the function names.

### expansion_sudden

**In plain words:** Tells you the loss when a pipe gets wider in one step. You need it when a small pipe ends in a large pipe or a tank.

**Inputs:**
- `d1` (any one length unit): small pipe diameter; more than 0
- `d2` (same unit): large pipe diameter; more than 0 and not less than `d1`

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is smaller than `d1`, or an input is not finite.

**Method:** Borda-Carnot momentum balance.

### contraction_sudden

**In plain words:** Tells you the loss when a pipe gets narrower in one step. You need it when a large pipe or a tank feeds a small pipe.

**Inputs:**
- `d1` (any one length unit): large pipe diameter; more than 0
- `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is larger than `d1`, or an input is not finite.

**Method:** A curve fit of the loss against the diameter ratio.

### contraction_rounded

**In plain words:** Tells you the loss when a pipe gets narrower and the edge is rounded. A rounded edge gives a lower loss than a sharp edge.

**Inputs:**
- `d1` (any one length unit): large pipe diameter; more than 0
- `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`
- `rc` (same unit): radius of the rounded edge; from 0 to `d2`

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is larger than `d1`, `rc` is below 0 or above `d2`, or an input is not finite.

**Method:** A curve fit against the diameter ratio and the edge radius.

### contraction_conical

**In plain words:** Tells you the loss in a tapered reducer, where a pipe narrows along a cone. You need it for a standard reducer fitting.

**Inputs:**
- `d1` (any one length unit): large pipe diameter; more than 0
- `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`
- `angle` (degrees): full angle of the cone; more than 0 and up to 180
- `fd` (no unit): Darcy friction factor that you give; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is larger than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite.

**Method:** A curve fit that uses the cone angle and the friction factor.

### contraction_beveled

**In plain words:** Tells you the loss when a pipe narrows through a short bevel (a sloped cut). You need it when the step has a sloped edge.

**Inputs:**
- `d1` (any one length unit): large pipe diameter; more than 0
- `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`
- `l` (same unit): length of the bevel; 0 or more
- `angle` (degrees): full angle of the bevel; more than 0 and below 180

**Result:** The loss coefficient K (no unit), for the speed in the small pipe. It is 0 when `d1` equals `d2`.

**It fails when:** A diameter is 0 or less, `d2` is larger than `d1`, `l` is below 0, `angle` is outside its range, or an input is not finite.

**Method:** A curve fit that uses the bevel length and angle.

### diffuser_conical

**In plain words:** Tells you the loss in a cone that makes a pipe wider along its length. You need it to size a gradual widening.

**Inputs:**
- `d1` (any one length unit): small pipe diameter; more than 0
- `d2` (same unit): large pipe diameter; more than 0 and not less than `d1`
- `angle` (degrees): full angle of the cone; more than 0 and up to 180
- `fd` (no unit): Darcy friction factor that you give; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is smaller than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite.

**Method:** A curve fit with one branch for small angles and one for large angles.

### diffuser_curved

**In plain words:** Tells you the loss in a widening pipe with curved walls. You need it when the change is smooth and not a straight cone.

**Inputs:**
- `d1` (any one length unit): small pipe diameter; more than 0
- `d2` (same unit): large pipe diameter; more than 0 and not less than `d1`
- `l` (same unit): length of the widening; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is smaller than `d1`, `l` is below 0, or an input is not finite.

**Method:** A curve fit against the diameter ratio and the length.

### diffuser_pipe_reducer

**In plain words:** Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end.

**Inputs:**
- `d1` (any one length unit): small pipe diameter; more than 0
- `d2` (same unit): large pipe diameter; more than `d1`
- `l` (same unit): length of the reducer; more than 0
- `fd1` (no unit): Darcy friction factor at the small end; 0 or more
- `fd2` (no unit): Darcy friction factor at the large end; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d1` is not smaller than `d2`, `l` is 0 or less, a friction factor is below 0, or an input is not finite.

**Method:** A curve fit that uses the diameter ratio, the length and the two friction factors.

## Pipe entrances and exits

These functions give the loss coefficient K where a fluid enters a pipe from a tank or leaves a pipe into a tank.

### entrance_sharp

**In plain words:** Tells you the loss when a fluid enters a pipe through a sharp square edge. It takes no input, because the loss has one fixed value.

**Inputs:**
- No input.

**Result:** The loss coefficient K (no unit). It is 0.5.

**It fails when:** It does not fail.

**Method:** Returns the fixed value for a sharp-edged entrance.

### entrance_rounded

**In plain words:** Tells you the loss when a fluid enters a pipe through a rounded edge. Rounding the edge lowers the loss.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `rc` (same unit): radius of the rounded edge; 0 or more; a radius larger than `d` gives the value 0.03

**Result:** The loss coefficient K (no unit).

**It fails when:** `d` is 0 or less, `rc` is below 0, or an input is not finite.

**Method:** A curve fit against the radius divided by the diameter.

### entrance_angled

**In plain words:** Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. You need it for an entrance that is cut at a slant.

**Inputs:**
- `angle` (degrees): angle of the cut; more than 0 and up to 90

**Result:** The loss coefficient K (no unit).

**It fails when:** `angle` is 0 or less, above 90, or not finite.

**Method:** A formula that uses the cosine of the angle.

### entrance_beveled

**In plain words:** Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall).

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `l` (same unit): length of the bevel; 0 or more
- `angle` (degrees): angle of the bevel; from 0 to 90

**Result:** The loss coefficient K (no unit).

**It fails when:** `d` is 0 or less, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite.

**Method:** A curve fit that uses the bevel length, the pipe diameter and the angle.

### entrance_beveled_orifice

**In plain words:** Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): hole diameter; more than 0 and not more than `d`
- `l` (same unit): length of the bevel; 0 or more
- `angle` (degrees): angle of the bevel; from 0 to 90

**Result:** The loss coefficient K (no unit).

**It fails when:** A diameter is 0 or less, `d_o` is larger than `d`, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite.

**Method:** A curve fit that uses the diameter ratio, the bevel length and the angle.

### entrance_distance

**In plain words:** Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. You need it for a pipe that is not flush with the tank wall.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `t` (same unit): distance that the pipe sticks into the tank; 0 or more

**Result:** The loss coefficient K (no unit).

**It fails when:** `d` is 0 or less, `t` is below 0, or an input is not finite.

**Method:** A curve fit against the distance divided by the diameter.

### exit_normal

**In plain words:** Tells you the loss when a fluid leaves a pipe into a large tank. It takes no input, because the loss has one fixed value.

**Inputs:**
- No input.

**Result:** The loss coefficient K (no unit). It is 1.

**It fails when:** It does not fail.

**Method:** Returns the fixed value for an exit into a large space.

## Pipe bends

These functions give the loss coefficient K of a bend, for the speed in the pipe.

### bend_rounded

**In plain words:** Tells you the loss in a smooth bend. You need it to add an elbow or a curved pipe to a loss sum.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `rc` (same unit): radius of the bend; more than 0
- `angle` (degrees): turn angle of the bend; more than 0 and up to 180
- `fd` (no unit): Darcy friction factor that you give; 0 or more

**Result:** The loss coefficient K (no unit).

**It fails when:** `d` or `rc` is 0 or less, `angle` is outside its range, `fd` is below 0, or an input is not finite.

**Method:** A curve fit that uses the radius, the angle and the friction factor.

### bend_miter

**In plain words:** Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together.

**Inputs:**
- `angle` (degrees): turn angle of the bend; more than 0 and up to 180

**Result:** The loss coefficient K (no unit).

**It fails when:** `angle` is outside its range or not finite.

**Method:** A curve fit against the angle.

## Orifice plates

An orifice plate is a flat plate with a round hole. You fit it in a pipe to measure flow. These functions give its coefficients.

### orifice_coefficient

**In plain words:** Tells you the discharge coefficient of an orifice plate. It tells you how much of the ideal flow really passes. You need it to turn a pressure difference into a flow.

**Inputs:**
- `d` (metres): pipe diameter; more than 0
- `d_o` (metres): hole diameter; more than 0 and less than `d`
- `re_d` (no unit): Reynolds number of the pipe flow; more than 0
- `taps`: where the pressure taps are (`Corner`, `Flange` or `DAndHalfD`)

**Result:** The discharge coefficient (no unit).

**It fails when:** A diameter is 0 or less, `d_o` is not smaller than `d`, `re_d` is 0 or less, or an input is not finite.

**Method:** The Reader-Harris/Gallagher equation of ISO 5167-2.

### orifice_expansibility

**In plain words:** Tells you the expansion factor of a gas that flows through an orifice plate. The gas gets thinner as its pressure falls. This factor corrects for that.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): hole diameter; more than 0 and not more than `d`
- `p1` (any one pressure unit): pressure before the plate; more than 0
- `p2` (same unit): pressure after the plate; more than 0 and not more than `p1`
- `kappa` (no unit): isentropic exponent of the gas; more than 0

**Result:** The expansibility factor (no unit).

**It fails when:** A diameter or pressure is 0 or less, `d_o` is larger than `d`, `p2` is larger than `p1`, `kappa` is 0 or less, or an input is not finite.

**Method:** The formula of ISO 5167-2.

### orifice_pressure_loss

**In plain words:** Tells you how much pressure the orifice plate takes from the flow for good. This differs from the pressure difference that you measure across it.

**Inputs:**
- `d` (metres): pipe diameter; more than 0
- `d_o` (metres): hole diameter; more than 0 and not more than `d`
- `c` (no unit): discharge coefficient; more than 0
- `dp` (Pa): measured pressure difference; 0 or more

**Result:** The permanent pressure loss in pascals (Pa).

**It fails when:** A diameter or `c` is 0 or less, `d_o` is larger than `d`, `dp` is below 0, or an input is not finite.

**Method:** The formula of ISO 5167-2.

### orifice_loss_coefficient

**In plain words:** Tells you the loss coefficient K of an orifice plate. You need it to add the plate to a pipe loss sum.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): hole diameter; more than 0 and not more than `d`
- `c` (no unit): discharge coefficient; more than 0

**Result:** The loss coefficient K (no unit), for the speed in the pipe.

**It fails when:** A diameter or `c` is 0 or less, `d_o` is larger than `d`, or an input is not finite.

**Method:** The formula of ISO 5167-2.

### orifice_quarter_circle_coefficient

**In plain words:** Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. It is made for slow, thick fluids.

**Inputs:**
- `d` (metres): pipe diameter; more than 0
- `d_o` (metres): hole diameter; more than 0 and less than `d`

**Result:** The discharge coefficient (no unit). The function does not check the range of use.

**It fails when:** A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite.

**Method:** A fit against the diameter ratio, as in ISO 15377.

### orifice_coefficient_from_loss

**In plain words:** Tells you the discharge coefficient of an orifice when you know its loss coefficient K. It is the reverse of `orifice_loss_coefficient`.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): hole diameter; more than 0 and less than `d`
- `k` (no unit): loss coefficient; more than 0

**Result:** The discharge coefficient (no unit).

**It fails when:** A diameter or `k` is 0 or less, `d_o` is not smaller than `d`, or an input is not finite.

**Method:** Solves the loss formula of the orifice for the coefficient.

## Nozzles and venturi nozzles

A nozzle is a smooth, shaped throat that you fit in a pipe to measure flow. These functions give its coefficients.

### isa_1932_nozzle_coefficient

**In plain words:** Tells you the discharge coefficient of an ISA 1932 nozzle. You need it to turn a pressure difference into a flow.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): throat diameter; more than 0 and not more than `d`
- `re_d` (no unit): Reynolds number of the pipe flow; more than 0

**Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard.

**It fails when:** A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite.

**Method:** The equation of ISO 5167-3.

### long_radius_nozzle_coefficient

**In plain words:** Tells you the discharge coefficient of a long radius nozzle. You need it to turn a pressure difference into a flow.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): throat diameter; more than 0 and not more than `d`
- `re_d` (no unit): Reynolds number of the pipe flow; more than 0

**Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard.

**It fails when:** A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite.

**Method:** The equation of ISO 5167-3.

### venturi_nozzle_coefficient

**In plain words:** Tells you the discharge coefficient of a venturi nozzle. It does not depend on the Reynolds number, so it takes no flow input.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): throat diameter; more than 0 and less than `d`

**Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard.

**It fails when:** A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite.

**Method:** The equation of ISO 5167-3.

### nozzle_expansibility

**In plain words:** Tells you the expansion factor of a gas that flows through a nozzle. The gas gets thinner as its pressure falls. This factor corrects for that.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): throat diameter; more than 0 and less than `d`
- `p1` (any one pressure unit): pressure before the nozzle; more than 0
- `p2` (same unit): pressure after the nozzle; more than 0 and not more than `p1`
- `kappa` (no unit): isentropic exponent of the gas; more than 1

**Result:** The expansibility factor (no unit).

**It fails when:** A diameter or pressure is 0 or less, `d_o` is not smaller than `d`, `p2` is larger than `p1`, `kappa` is 1 or less, or an input is not finite. It also fails when the result is not finite.

**Method:** The formula of ISO 5167-3.

## Flow through a meter

These functions link the flow in a pipe to the pressure difference across a meter. A meter is an orifice plate or a nozzle. You choose it with `Meter` (`Orifice(taps)`, `Isa1932Nozzle`, `LongRadiusNozzle` or `VenturiNozzle`).

### mass_flow

**In plain words:** Tells you how much fluid flows in a pipe when you measured the pressure difference across a meter. Use it to read a flow from a meter gauge.

**Inputs:**
- `meter`: the kind of meter
- `d` (metres): pipe diameter; more than 0
- `d_o` (metres): throat or hole diameter; more than 0 and less than `d`
- `dp` (Pa): measured pressure difference; more than 0
- `rho` (kg/m^3): fluid density before the meter; more than 0
- `mu` (Pa s): dynamic viscosity; more than 0
- `epsilon` (no unit): expansion factor; more than 0 and up to 1 (use 1 for a liquid)

**Result:** The mass flow in kilograms per second (kg/s).

**It fails when:** An input is out of range or not finite, `d_o` is not smaller than `d`, the coefficient function fails, or the repeated solution does not settle in 100 steps.

**Method:** Repeats a guess of the flow until the discharge coefficient and the flow agree.

### differential_pressure

**In plain words:** Tells you the pressure difference that a meter shows for a given flow. Use it to check what a gauge must read.

**Inputs:**
- `meter`: the kind of meter
- `d` (metres): pipe diameter; more than 0
- `d_o` (metres): throat or hole diameter; more than 0 and less than `d`
- `qm` (kg/s): mass flow; more than 0
- `rho` (kg/m^3): fluid density before the meter; more than 0
- `mu` (Pa s): dynamic viscosity; more than 0
- `epsilon` (no unit): expansion factor; more than 0 and up to 1 (use 1 for a liquid)

**Result:** The pressure difference in pascals (Pa).

**It fails when:** An input is out of range or not finite, `d_o` is not smaller than `d`, or the coefficient function fails.

**Method:** Solves the meter flow equation directly for the pressure difference.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### expansion_sudden_batch

**In plain words:** Runs `expansion_sudden` for many pairs of diameters in one call. You need it for lists of inputs.

**Inputs:**
- `d1`, `d2`: Slices of equal length, and an output slice of the same length.

**Result:** One result for each lane, with the bits of the scalar function.

**It fails when:** A slice has a different length (nothing is written). A bad lane gives its own error in the output.

**Method:** Each lane calls the scalar function. The scalar kernel is in use.

### change_k_basis_batch

**In plain words:** Runs `change_k_basis` for many lanes in one call.

**Inputs:**
- `k1`, `d1`, `d2`: Slices of equal length, and an output slice of the same length.

**Result:** One result for each lane.

**It fails when:** A slice has a different length (nothing is written). A bad lane gives its own error in the output.

**Method:** Each lane calls the scalar function. The scalar kernel is in use.

### pressure_drop_batch

**In plain words:** Runs `pressure_drop` for many lanes in one call.

**Inputs:**
- `k`, `rho`, `v`: Slices of equal length, and an output slice of the same length.

**Result:** One result for each lane.

**It fails when:** A slice has a different length (nothing is written). A bad lane gives its own error in the output.

**Method:** Each lane calls the scalar function. The scalar kernel is in use.

### k_from_pressure_drop_batch

**In plain words:** Runs `k_from_pressure_drop` for many lanes in one call.

**Inputs:**
- `dp`, `rho`, `v`: Slices of equal length, and an output slice of the same length.

**Result:** One result for each lane.

**It fails when:** A slice has a different length (nothing is written). A bad lane gives its own error in the output.

**Method:** Each lane calls the scalar function. The scalar kernel is in use.

### batch_kernel

**In plain words:** Tells you which kernel the batch functions use.

**Inputs:**
- none

**Result:** The text `scalar`.

**It fails when:** It does not fail.

**Method:** Each lane calls the scalar function. The scalar kernel is in use.
