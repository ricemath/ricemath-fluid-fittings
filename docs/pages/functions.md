# ricemath-fluid-fittings

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/cobol/README.md)

## In plain words

Withdrawn: see [WITHDRAWN.md](../WITHDRAWN.md). These functions give no value: `cv_to_kv`, `isa_1932_nozzle_coefficient`, `kv_to_k`.

This library tells you how much pressure a [pipe fitting](https://en.wikipedia.org/wiki/Piping_and_plumbing_fitting) costs a flowing fluid. It also turns the pressure difference across a [flow meter](https://en.wikipedia.org/wiki/Flow_measurement) into a flow.

**What you can do with it:**

- Find the <abbr title="A number with no unit. It says what share of the flow's dynamic pressure a fitting takes away.">loss coefficient</abbr> K of a bend: [bend_rounded](#bend_rounded) or [bend_miter](#bend_miter).
- Find K where a pipe gets wider or narrower: [expansion_sudden](#expansion_sudden), [diffuser_conical](#diffuser_conical), [contraction_sudden](#contraction_sudden) or [contraction_conical](#contraction_conical).
- Find K where a fluid enters or leaves a pipe: [entrance_sharp](#entrance_sharp), [entrance_rounded](#entrance_rounded) or [exit_normal](#exit_normal).
- Turn K into a pressure drop in pascals with [pressure_drop](#pressure_drop). Turn a measured drop back into K with [k_from_pressure_drop](#k_from_pressure_drop).
- Move K to another pipe size with [change_k_basis](#change_k_basis).
- Change a valve rating between K, Kv and Cv: [cv_to_kv](#cv_to_kv), [kv_to_k](#kv_to_k) and the other four.
- Get the discharge coefficient of an orifice plate or a nozzle: [orifice_coefficient](#orifice_coefficient) or [isa_1932_nozzle_coefficient](#isa_1932_nozzle_coefficient).
- Read the mass flow from a meter with [mass_flow](#mass_flow). Predict the pressure difference of a given flow with [differential_pressure](#differential_pressure).
- Run many lanes in one call: [expansion_sudden_batch](#expansion_sudden_batch) and the other batch functions.

For number inputs, the plain `name` form uses `f64` by default; generic functions also accept `f32` directly. A generated `name_f32` form takes `f32` and rounds its result once, while `name_u` takes measured numbers and `name_ratio` takes integers and exact ratios. A ratio result is exact when `docs/number-forms.tsv` gives a formula; otherwise it rounds each ratio once to `f64`. An integer that `f64` cannot hold is an error. For example, `pressure_drop(0.5_f64, 1000.0, 2.0)` gives `1000.0`; `pressure_drop(0.5_f32, 1000.0, 2.0)` gives `1000.0_f32`; `pressure_drop_u(Measured::exact(0.5), Measured::exact(1000.0), Measured::exact(2.0))` gives value `1000.0` and standard deviation `0.0`; and `pressure_drop_ratio((1, 2), 1000_i64, 2_i64)` gives `1000.0`.

**Who uses it:**

- Process and plant engineers, who add up the losses of all the bends and valves of a line to choose a [pump](https://en.wikipedia.org/wiki/Pump).
- Plumbing and [HVAC](https://en.wikipedia.org/wiki/Heating,_ventilation,_and_air_conditioning) designers, who check that a water or air line still delivers enough flow.
- Instrument engineers, who set up and check orifice-plate and nozzle flow meters for gas, water and oil.
- Students of fluid mechanics, who check the minor-loss part of a homework or lab calculation.

**Main topics:**

- [Minor losses in pipe flow](https://en.wikipedia.org/wiki/Minor_losses_in_pipe_flow): each fitting takes some pressure, and the loss coefficient K says how much.
- [Dynamic pressure](https://en.wikipedia.org/wiki/Dynamic_pressure): the pressure that moving fluid carries. A loss takes a share K of it.
- [Flow coefficient](https://en.wikipedia.org/wiki/Flow_coefficient): the Kv and Cv ratings that valve data sheets use.
- [Borda-Carnot equation](https://en.wikipedia.org/wiki/Borda%E2%80%93Carnot_equation): the loss of a sudden widening of a pipe.
- [Diffuser](https://en.wikipedia.org/wiki/Diffuser_%28thermodynamics%29): a gradual widening that slows the flow with less loss.
- [Elbow](https://en.wikipedia.org/wiki/Elbow_%28piping%29): a bend in a pipe, smooth or mitered.
- [Orifice plate](https://en.wikipedia.org/wiki/Orifice_plate): a plate with a round hole that you fit in a pipe to measure flow.
- [Nozzle](https://en.wikipedia.org/wiki/Nozzle) and [Venturi effect](https://en.wikipedia.org/wiki/Venturi_effect): a smooth, shaped throat that you fit in a pipe to measure flow.
- [Discharge coefficient](https://en.wikipedia.org/wiki/Discharge_coefficient): how much of the ideal flow really passes through a meter.
- [Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number): tells you if the flow is smooth or turbulent. The meter coefficients depend on it.
- [Darcy friction factor](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae): how much wall friction a pipe has. Some functions need it from you.
- [Heat capacity ratio](https://en.wikipedia.org/wiki/Heat_capacity_ratio) (the isentropic exponent): used to correct a gas flow that expands as its pressure falls.
- [Fixed-point iteration](https://en.wikipedia.org/wiki/Fixed-point_iteration): the repeat-and-refine method that finds the flow of a meter.

**A worked example.** Water (1000 kg/m^3) flows at 2 m/s through a fitting with K = 0.5. The fitting takes 1000 Pa. A pipe that widens from 0.05 m to 0.1 m has K = 0.5625. A valve with Cv 10 has Kv 8.649776554423017. A valve with Kv 400 in a 0.1 m pipe has K = 0.9992974456102975.

```rust
use ricemath_fluid_fittings::{cv_to_kv, expansion_sudden, kv_to_k, pressure_drop};

let dp = pressure_drop(0.5_f64, 1000.0, 2.0).unwrap();  // 1000.0 Pa
let k_step = expansion_sudden(0.05_f64, 0.1).unwrap();  // 0.5625
let kv = cv_to_kv(10.0_f64).unwrap();                   // 8.649776554423017
let k_valve = kv_to_k(400.0_f64, 0.1).unwrap();         // 0.9992974456102975
```

## Words to know

- **[Fitting](https://en.wikipedia.org/wiki/Piping_and_plumbing_fitting):** a part of a pipe system that is not a straight pipe, such as a bend, a valve or a reducer.
- **[Loss coefficient (K)](https://en.wikipedia.org/wiki/Minor_losses_in_pipe_flow):** a number with no unit that says how much pressure a fitting takes. A bigger K means a bigger loss. The pressure drop is K times the [dynamic pressure](https://en.wikipedia.org/wiki/Dynamic_pressure) rho v^2 / 2.
- **[Pressure drop](https://en.wikipedia.org/wiki/Pressure_drop):** the pressure that the flow loses when it goes through a part. The unit is the [pascal](https://en.wikipedia.org/wiki/Pascal_%28unit%29) (Pa).
- **[Diameter](https://en.wikipedia.org/wiki/Diameter):** the width of the inside of a pipe.
- **[Reducer](https://en.wikipedia.org/wiki/Piping_and_plumbing_fitting):** a fitting that makes a pipe narrower. A [diffuser](https://en.wikipedia.org/wiki/Diffuser_%28thermodynamics%29) makes it wider.
- **Contraction and expansion:** a contraction is a change to a narrower pipe. An expansion is a change to a wider pipe.
- **Entrance and exit:** the places where the fluid goes into a pipe from a tank, and out of a pipe into a tank.
- **<abbr title="A cut that slopes the sharp corner of an edge.">Bevel</abbr>:** a sloped cut on an edge. See also [chamfer](https://en.wikipedia.org/wiki/Chamfer).
- **[Miter](https://en.wikipedia.org/wiki/Miter_joint) bend:** a sharp corner made of two pipe ends that are cut at an angle and joined.
- **[Darcy friction factor](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae) (fd):** a number with no unit that says how much the pipe wall rubs on the flow. You give it to the functions that need it.
- **[Cv and Kv](https://en.wikipedia.org/wiki/Flow_coefficient):** two ratings of a valve. They say how much flow the valve passes at a set pressure drop. Cv uses US units (gallons per minute at 1 psi). Kv uses metric units (cubic metres per hour at 1 bar).
- **[Density](https://en.wikipedia.org/wiki/Density) (rho):** the mass of the fluid in each cubic metre, in kg/m^3.
- **[Viscosity](https://en.wikipedia.org/wiki/Viscosity) (mu):** how thick the fluid is, in pascal seconds (Pa s). Honey has a high viscosity.
- **[Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number) (Re):** a number with no unit that tells you if the flow is smooth or turbulent. It depends on speed, pipe size, density and viscosity.
- **[Orifice plate](https://en.wikipedia.org/wiki/Orifice_plate):** a flat plate with a round hole that you fit in a pipe to measure flow.
- **[Nozzle](https://en.wikipedia.org/wiki/Nozzle) and [venturi nozzle](https://en.wikipedia.org/wiki/Venturi_effect):** a smooth, shaped throat that you fit in a pipe to measure flow.
- **<abbr title="A small hole in the pipe wall where you measure the pressure before or after a meter.">Taps</abbr>:** the small holes in the pipe wall where you measure the pressure before and after a meter. `Corner`, `Flange` and `DAndHalfD` name three standard places.
- **<abbr title="The pressure before the meter minus the pressure after it.">Differential pressure</abbr>:** the pressure difference across a meter. A [differential pressure meter](https://en.wikipedia.org/wiki/Flow_measurement) turns it into a flow.
- **[Discharge coefficient](https://en.wikipedia.org/wiki/Discharge_coefficient) (C):** a number with no unit that says how much of the ideal flow really passes through a meter.
- **<abbr title="A number from 0 to 1 that corrects for a gas that gets thinner as its pressure falls. For a liquid it is 1.">Expansibility factor</abbr> (epsilon):** the correction for a gas that gets thinner as its pressure falls. For a liquid, use 1.
- **[Isentropic exponent](https://en.wikipedia.org/wiki/Heat_capacity_ratio) (kappa):** a property of a gas that says how it heats and cools when you press it or let it expand.
- **[Mass flow](https://en.wikipedia.org/wiki/Mass_flow_rate):** how many kilograms of fluid pass each second (kg/s).
- **<abbr title="The hole or throat diameter divided by the pipe diameter.">Beta</abbr>:** the hole or throat diameter divided by the pipe diameter.
- **<abbr title="A formula that was fitted to measurements. It is not derived from first principles.">Correlation</abbr>:** a fitted formula (an [empirical relationship](https://en.wikipedia.org/wiki/Empirical_relationship)). Most fitting functions here use one.
- **<abbr title="One set of inputs in a batch call: the same position in every input slice.">Lane</abbr>:** one set of inputs in a batch function.
- **<abbr title="The international standard series for flow meters that use a pressure difference.">ISO 5167</abbr>:** the international standard for flow meters that use a pressure difference. The orifice and nozzle functions follow its equations.

## How the parts fit together

Withdrawn: see [WITHDRAWN.md](../WITHDRAWN.md). These functions give no value: `cv_to_kv`, `isa_1932_nozzle_coefficient`, `k_to_kv`, `kv_to_cv`, `kv_to_k`.

![Map of the function groups: fitting functions give K, pressure_drop turns K into pascals, meter coefficient functions feed mass_flow and differential_pressure.](../images/call-map.svg)

The usual order of calls is:

1. Find K for each part of the line. Use the entrance, exit, expansion, contraction, diffuser and bend functions. For a valve, use [cv_to_k](#cv_to_k) or [kv_to_k](#kv_to_k).
2. Check which pipe each K refers to. Use [change_k_basis](#change_k_basis) when two parts refer to different pipes.
3. Turn each K into a pressure drop with [pressure_drop](#pressure_drop), then add them. If you measured a drop, use [k_from_pressure_drop](#k_from_pressure_drop).
4. For a meter, get the discharge coefficient (and for a gas the expansibility factor). Then call [mass_flow](#mass_flow) or [differential_pressure](#differential_pressure).

The function groups:

- **Valve and flow coefficients** ([cv_to_kv](#cv_to_kv), [kv_to_cv](#kv_to_cv), [k_to_kv](#k_to_kv), [kv_to_k](#kv_to_k), [k_to_cv](#k_to_cv), [cv_to_k](#cv_to_k)): they change one way of rating a valve into another. The pipe diameter links K to Kv and Cv.
- **Pressure drop and basis** ([pressure_drop](#pressure_drop), [k_from_pressure_drop](#k_from_pressure_drop), [change_k_basis](#change_k_basis)): they connect K to pascals and to the pipe size. All the K functions end here.
- **Size changes** ([expansion_sudden](#expansion_sudden), the contraction functions and the diffuser functions): use a sudden function for a step and a conical, rounded, bevelled or curved function for a gradual change.
- **Entrances and exit** ([entrance_sharp](#entrance_sharp) and the other entrance functions, [exit_normal](#exit_normal)): use an entrance function for flow into a pipe and `exit_normal` for flow out.
- **Bends** ([bend_rounded](#bend_rounded) or [bend_miter](#bend_miter)): choose by the shape of the bend.
- **Orifice plates and nozzles** ([orifice_coefficient](#orifice_coefficient), [isa_1932_nozzle_coefficient](#isa_1932_nozzle_coefficient) and the others): they give the discharge coefficient. The two expansibility functions ([orifice_expansibility](#orifice_expansibility), [nozzle_expansibility](#nozzle_expansibility)) give epsilon for a gas.
- **Flow through a meter** ([mass_flow](#mass_flow), [differential_pressure](#differential_pressure)): they call the coefficient function of the `Meter` that you choose. `mass_flow` repeats a guess until the flow settles. `differential_pressure` is direct.
- **Permanent loss of a plate** ([orifice_pressure_loss](#orifice_pressure_loss), [orifice_loss_coefficient](#orifice_loss_coefficient), [orifice_coefficient_from_loss](#orifice_coefficient_from_loss)): they price the meter itself in the pressure sum.
- **Batch functions** ([expansion_sudden_batch](#expansion_sudden_batch), [change_k_basis_batch](#change_k_basis_batch), [pressure_drop_batch](#pressure_drop_batch), [k_from_pressure_drop_batch](#k_from_pressure_drop_batch), [batch_kernel](#batch_kernel)): the same as the scalar functions, but for lists.

Which one to use instead of which:

- A step in diameter: [expansion_sudden](#expansion_sudden) or [contraction_sudden](#contraction_sudden). A cone: [diffuser_conical](#diffuser_conical) or [contraction_conical](#contraction_conical).
- A sharp pipe inlet: [entrance_sharp](#entrance_sharp). A rounded inlet: [entrance_rounded](#entrance_rounded).
- Pressure loss of a plate from a measured drop: [orifice_pressure_loss](#orifice_pressure_loss). From a loss coefficient K: [pressure_drop](#pressure_drop) with [orifice_loss_coefficient](#orifice_loss_coefficient).

## Valve and flow coefficients

These functions change one way of rating a valve into another way.

### cv_to_kv

**Withdrawn:** see [WITHDRAWN.md](../WITHDRAWN.md). This function gives no value.

**In plain words:** Changes a US valve rating (Cv) into the metric rating (Kv). You need it when a data sheet gives Cv and your design uses Kv.

**More detail:** Cv and Kv rate the same valve in two unit systems. Cv is the flow of water in US gallons per minute at a pressure drop of 1 psi. Kv is the flow of water in cubic metres per hour at a pressure drop of 1 bar. The function multiplies Cv by the fixed factor 0.8649776554..., which it builds from the exact definitions of the gallon, the pound-force and the psi. Example: Cv 10 gives Kv 8.649776554423017.

**How it fits:** Use [kv_to_cv](#kv_to_cv) to go back. To use the valve in a pipe loss sum, call [cv_to_k](#cv_to_k) with the pipe diameter.

**Inputs:**
- `cv` (US gallons per minute at 1 psi): US flow coefficient; more than 0

**Result:** The metric flow coefficient Kv, in cubic metres per hour at 1 bar.

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

**Method:** Multiplies by a fixed unit factor.

**Sources:** closed; withdrawn (docs/WITHDRAWN.md).

### kv_to_cv

**Withdrawn:** see [WITHDRAWN.md](../WITHDRAWN.md). This function gives no value.

**In plain words:** Changes a metric valve rating (Kv) into the US rating (Cv). You need it when a data sheet gives Kv and your design uses Cv.

**More detail:** This is the reverse of [cv_to_kv](#cv_to_kv). It divides Kv by the same fixed factor 0.8649776554.... Both ratings describe water through the same valve. Only the units differ. Example: Kv 10 gives Cv 11.560992283536564.

**How it fits:** Use [cv_to_kv](#cv_to_kv) to go the other way. To use the valve in a pipe loss sum, call [kv_to_k](#kv_to_k) with the pipe diameter.

**Inputs:**
- `kv` (cubic metres per hour at 1 bar): metric flow coefficient; more than 0

**Result:** The US flow coefficient Cv.

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

**Method:** Divides by the same fixed unit factor.

**Sources:** closed; withdrawn (docs/WITHDRAWN.md).

### k_to_kv

**Withdrawn:** see [WITHDRAWN.md](../WITHDRAWN.md). This function gives no value.

**In plain words:** Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a valve data sheet.

**More detail:** A fitting with a large K lets little water pass, so its Kv is small. The function asks this: how many cubic metres per hour of water pass this fitting at a pressure drop of 1 bar? The answer is Kv = 900 pi d^2 sqrt(200 / K). Here 3600 seconds per hour times the pipe area gives the factor 900 pi d^2, and sqrt(200 / K) is the water speed in m/s at which K gives a drop of 1 bar. Example: K = 1 in a pipe of 0.1 m gives Kv 399.859464434253.

**How it fits:** Use [kv_to_k](#kv_to_k) to go back. For the US rating, use [k_to_cv](#k_to_cv). K itself comes from the fitting functions, for example [bend_rounded](#bend_rounded) or [expansion_sudden](#expansion_sudden).

**Inputs:**
- `k` (no unit): loss coefficient; more than 0
- `d` (metres): inside diameter of the pipe; more than 0

**Result:** The metric flow coefficient Kv.

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

**Method:** Uses the link between K, the pipe area and the Kv definition.

**Sources:** closed; withdrawn (docs/WITHDRAWN.md).

### kv_to_k

**Withdrawn:** see [WITHDRAWN.md](../WITHDRAWN.md). This function gives no value.

**In plain words:** Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. Use it to add the valve to a pipe loss sum.

**More detail:** This is the reverse of [k_to_kv](#k_to_kv): K = 200 (900 pi d^2 / Kv)^2. A valve with a big Kv passes much water, so its K is small. The K refers to the water speed in the pipe of diameter d. Example: Kv 400 in a pipe of 0.1 m gives K 0.9992974456102975.

**How it fits:** Give the K to [pressure_drop](#pressure_drop) to get the pressure loss in pascals. For a US rating, use [cv_to_k](#cv_to_k). To refer the K to another pipe, use [change_k_basis](#change_k_basis).

**Inputs:**
- `kv` (cubic metres per hour at 1 bar): metric flow coefficient; more than 0
- `d` (metres): inside diameter of the pipe; more than 0

**Result:** The loss coefficient K (no unit).

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

**Method:** Uses the link between K, the pipe area and the Kv definition.

**Sources:** closed; withdrawn (docs/WITHDRAWN.md).

### k_to_cv

Withdrawn: see [WITHDRAWN.md](../WITHDRAWN.md). These functions give no value: `k_to_kv`.

**In plain words:** Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a US valve data sheet.

**More detail:** This works like [k_to_kv](#k_to_kv), but it gives the rating in US units: US gallons per minute at a drop of 1 psi. A larger K gives a smaller Cv. The pipe diameter d must be in metres. Example: K = 1 in a pipe of 0.1 m gives Cv 462.2772182823463.

**How it fits:** Use [cv_to_k](#cv_to_k) to go back. For the metric rating, use [k_to_kv](#k_to_kv).

**Inputs:**
- `k` (no unit): loss coefficient; more than 0
- `d` (metres): inside diameter of the pipe; more than 0

**Result:** The US flow coefficient Cv.

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

**Method:** Uses the link between K, the pipe area and the Cv definition.

**Sources:** NASA (2014), KSC-STD-Z-0017: eq. 1, p. 19; formula; read directly. Method: `docs/methods/valve.md#k_to_cv`. Status: complete.

### cv_to_k

Withdrawn: see [WITHDRAWN.md](../WITHDRAWN.md). These functions give no value: `kv_to_k`.

**In plain words:** Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. Use it to add the valve to a pipe loss sum.

**More detail:** This is the reverse of [k_to_cv](#k_to_cv). It turns the rating of a valve into a loss coefficient that refers to the water speed in the pipe of diameter d. The diameter must be in metres, not in inches. Example: Cv 462 in a pipe of 0.1 m gives K 1.0012004391918439.

**How it fits:** Give the K to [pressure_drop](#pressure_drop) to get the pressure loss in pascals. For a metric rating, use [kv_to_k](#kv_to_k).

**Inputs:**
- `cv` (US gallons per minute at 1 psi): US flow coefficient; more than 0
- `d` (metres): inside diameter of the pipe; more than 0

**Result:** The loss coefficient K (no unit).

**It fails when:** An input is not a finite number (NaN or infinity), or it is outside the range above.

**Method:** Uses the link between K, the pipe area and the Cv definition.

**Sources:** NASA (2014), KSC-STD-Z-0017: eq. 1, p. 19; formula; read directly. Method: `docs/methods/valve.md#cv_to_k`. Status: complete.

## Pressure drop and basis

These functions link a loss coefficient to a pressure drop. They also move a loss coefficient from one pipe size to another.

### change_k_basis

**In plain words:** Moves a loss coefficient K from one pipe size to another. You need it when K is given for one pipe and you work with the other pipe.

**More detail:** A loss coefficient K belongs to one pipe size, because it refers to the speed in that pipe. The same flow runs slower in a wider pipe. By the [continuity equation](https://en.wikipedia.org/wiki/Continuity_equation) the speed changes with 1 / d^2. The pressure drop must stay the same, so K2 = K1 (d2 / d1)^4. Example: K = 1 for a pipe of 0.1 m becomes K = 16 for a pipe of 0.2 m. Either diameter may be the larger one.

**How it fits:** Call it after a function that gives K for one pipe, and before [pressure_drop](#pressure_drop) when you want the speed of the other pipe. For example, [expansion_sudden](#expansion_sudden) refers K to the small pipe, and this function refers it to the large pipe.

**Inputs:**
- `k1` (no unit): loss coefficient for the old pipe; 0 or more
- `d1` (any one length unit): old pipe diameter; more than 0
- `d2` (same unit): new pipe diameter; more than 0

**Result:** The loss coefficient K for the new pipe (no unit).

**It fails when:** `k1` is below 0, a diameter is 0 or less, or an input is not finite.

**Method:** Multiplies K by the fourth power of the diameter ratio.

**Sources:** derived in this repository. Method: `docs/methods/basis.md#change_k_basis`. Status: complete.

### pressure_drop

**In plain words:** Tells you how much pressure a fitting takes from the flow. Use it when you know K, the fluid density and the speed.

**More detail:** The formula is dp = K rho v^2 / 2. The part rho v^2 / 2 is the [dynamic pressure](https://en.wikipedia.org/wiki/Dynamic_pressure): the pressure that the moving fluid carries. K says what share of it the fitting takes. The speed v is squared, so a speed of 0 or a negative speed is allowed. Use the speed in the pipe that K refers to. Example: K = 0.5 in water of 1000 kg/m^3 at 2 m/s takes 1000 Pa.

**How it fits:** Get K from a fitting function, for example [bend_rounded](#bend_rounded), [entrance_sharp](#entrance_sharp) or [orifice_loss_coefficient](#orifice_loss_coefficient). Use [k_from_pressure_drop](#k_from_pressure_drop) for the reverse, and [change_k_basis](#change_k_basis) if K refers to another pipe.

**Inputs:**
- `k` (no unit): loss coefficient; 0 or more
- `rho` (kg/m^3): fluid density; more than 0
- `v` (m/s): fluid speed in the pipe; any finite number

**Result:** The pressure drop in pascals (Pa).

**It fails when:** `k` is below 0, `rho` is 0 or less, or an input is not finite.

**Method:** Half of K times density times speed squared.

**Sources:** definition in this repository. Method: `docs/methods/basis.md#pressure_drop`. Status: complete.

### k_from_pressure_drop

Withdrawn: see [WITHDRAWN.md](../WITHDRAWN.md). These functions give no value: `k_to_kv`.

**In plain words:** Tells you the loss coefficient K of a fitting from a pressure drop that you measured. Use it to turn a test result into a K value.

**More detail:** This is the reverse of [pressure_drop](#pressure_drop): K = 2 dp / (rho v^2). Measure the pressure drop across the fitting at a known speed, and you get its K. The speed must not be 0, because the formula divides by it. Either sign of the speed is allowed. Example: dp = 1000 Pa in water of 1000 kg/m^3 at 2 m/s gives K = 0.5.

**How it fits:** Use the K with [change_k_basis](#change_k_basis) to refer it to another pipe, or with [k_to_kv](#k_to_kv) to state it as a valve rating.

**Inputs:**
- `dp` (Pa): measured pressure drop; 0 or more
- `rho` (kg/m^3): fluid density; more than 0
- `v` (m/s): fluid speed; not 0

**Result:** The loss coefficient K (no unit).

**It fails when:** `dp` is below 0, `rho` is 0 or less, `v` is 0, or an input is not finite.

**Method:** Twice the pressure drop divided by density times speed squared.

**Sources:** definition in this repository. Method: `docs/methods/basis.md#k_from_pressure_drop`. Status: complete.

## Sudden and gradual changes of pipe size

These functions give the loss coefficient K when a pipe gets wider or narrower. Each K refers to the speed in the pipe that the function names.

![Four ways a pipe changes size: a sudden expansion, a conical diffuser, a sudden contraction and a conical contraction. The drawing shows the diameters d1 and d2 and the cone angle. Illustration, not to scale.](../images/pipe-size-changes.svg)

### expansion_sudden

**In plain words:** Tells you the loss when a pipe gets wider in one step. You need it when a small pipe ends in a large pipe or a tank.

**More detail:** The fluid leaves the small pipe as a fast jet and then slows down in the large pipe. A momentum balance gives the loss, the [Borda-Carnot equation](https://en.wikipedia.org/wiki/Borda%E2%80%93Carnot_equation): K = (1 - (d1 / d2)^2)^2. K refers to the speed in the small pipe, and equal diameters give exactly 0. Example: d1 = 0.05 m and d2 = 0.1 m give K = 0.5625. When the large pipe is very large, K goes to 1, the value of [exit_normal](#exit_normal).

**How it fits:** For a gradual widening, use [diffuser_conical](#diffuser_conical), [diffuser_curved](#diffuser_curved) or [diffuser_pipe_reducer](#diffuser_pipe_reducer). For the matching narrowing, use [contraction_sudden](#contraction_sudden). To refer K to the large pipe, use [change_k_basis](#change_k_basis).

**Inputs:**
- `d1` (any one length unit): small pipe diameter; more than 0
- `d2` (same unit): large pipe diameter; more than 0 and not less than `d1`

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is smaller than `d1`, or an input is not finite.

**Method:** Borda-Carnot momentum balance.

**Sources:** derived in this repository. Method: `docs/methods/expansion.md#expansion_sudden`. Status: complete.

### contraction_sudden

**In plain words:** Tells you the loss when a pipe gets narrower in one step. You need it when a large pipe or a tank feeds a small pipe.

**More detail:** The flow cannot turn the sharp corner. It squeezes into a narrow jet and then spreads out again, and the spreading wastes pressure. The function uses a fitted formula (an empirical correlation) of the diameter ratio b = d2 / d1. K refers to the speed in the small pipe. Equal diameters give exactly 0, and a very small b gives a value near the sharp entrance, 0.570. The function does not check the range where the fit is valid.

**How it fits:** Use [contraction_rounded](#contraction_rounded) when the edge is rounded, [contraction_conical](#contraction_conical) or [contraction_beveled](#contraction_beveled) when the step is a slope, and [expansion_sudden](#expansion_sudden) for the opposite step.

**Inputs:**
- `d1` (any one length unit): large pipe diameter; more than 0
- `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is larger than `d1`, or an input is not finite.

**Method:** A curve fit of the loss against the diameter ratio.

**Sources:** Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: `docs/methods/contraction.md#contraction_sudden`. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.

### contraction_rounded

**In plain words:** Tells you the loss when a pipe gets narrower and the edge is rounded. A rounded edge gives a lower loss than a sharp edge.

**More detail:** The rounded edge lets the flow turn smoothly, so it squeezes less. The function uses the ratio r = rc / d2 of the edge radius to the small diameter, and r may be at most 1. With rc = 0 it gives the same K as [contraction_sudden](#contraction_sudden). At rc = d2, K is small but not zero when d2 is below d1. K refers to the speed in the small pipe. The function does not check the range where the fit is valid.

**How it fits:** Use [contraction_sudden](#contraction_sudden) for a sharp edge and [contraction_conical](#contraction_conical) for a tapered reducer. To refer K to the large pipe, use [change_k_basis](#change_k_basis).

**Inputs:**
- `d1` (any one length unit): large pipe diameter; more than 0
- `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`
- `rc` (same unit): radius of the rounded edge; from 0 to `d2`

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is larger than `d1`, `rc` is below 0 or above `d2`, or an input is not finite.

**Method:** A curve fit against the diameter ratio and the edge radius.

**Sources:** Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: `docs/methods/contraction.md#contraction_rounded`. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.

### contraction_conical

**In plain words:** Tells you the loss in a tapered reducer, where a pipe narrows along a cone. You need it for a standard reducer fitting.

**More detail:** The loss has two parts: the squeeze at the cone and the friction on the cone wall. The friction part uses the [Darcy friction factor](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae) fd that you give. The angle is the full angle of the cone, not the half angle. With angle = 180 degrees and fd = 0, the result equals [contraction_sudden](#contraction_sudden). Equal diameters give exactly 0. K refers to the speed in the small pipe.

**How it fits:** Use [contraction_sudden](#contraction_sudden) for an abrupt step and [contraction_rounded](#contraction_rounded) for a rounded edge. The matching widening is [diffuser_conical](#diffuser_conical).

**Inputs:**
- `d1` (any one length unit): large pipe diameter; more than 0
- `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`
- `angle` (degrees): full angle of the cone; more than 0 and up to 180
- `fd` (no unit): Darcy friction factor that you give; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is larger than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite.

**Method:** A curve fit that uses the cone angle and the friction factor.

**Sources:** Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: `docs/methods/contraction.md#contraction_conical`. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.

### contraction_beveled

**In plain words:** Tells you the loss when a pipe narrows through a short bevel (a sloped cut). You need it when the step has a sloped edge.

**More detail:** A bevel cuts the sharp corner of the step into a slope. The bevel has a length l and a full angle. The function weighs how much of the step the slope covers, and it blends between the sudden contraction and the conical case. With l = 0 it gives exactly the same result as [contraction_sudden](#contraction_sudden). The code does not reject a bevel that is too long for the step. K refers to the speed in the small pipe.

**How it fits:** Use [contraction_sudden](#contraction_sudden) for no bevel and [contraction_conical](#contraction_conical) for a long taper with wall friction.

**Inputs:**
- `d1` (any one length unit): large pipe diameter; more than 0
- `d2` (same unit): small pipe diameter; more than 0 and not more than `d1`
- `l` (same unit): length of the bevel; 0 or more
- `angle` (degrees): full angle of the bevel; more than 0 and below 180

**Result:** The loss coefficient K (no unit), for the speed in the small pipe. It is 0 when `d1` equals `d2`.

**It fails when:** A diameter is 0 or less, `d2` is larger than `d1`, `l` is below 0, `angle` is outside its range, or an input is not finite.

**Method:** A curve fit that uses the bevel length and angle.

**Sources:** Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: `docs/methods/contraction.md#contraction_beveled`. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.

### diffuser_conical

**In plain words:** Tells you the loss in a cone that makes a pipe wider along its length. You need it to size a gradual widening.

**More detail:** A gentle cone slows the flow with less loss than a sudden step. The function uses a fitted formula with three branches: a full cone angle up to 20 degrees, from above 20 to 60 degrees, and above 60 degrees. The wall friction part, which uses fd, applies only up to 60 degrees. The branches do not join exactly at 20 degrees (about 0.5 percent), which is a property of the fit. At 180 degrees and a diameter ratio d1 / d2 of at least 0.5, K is 1.005 times the K of [expansion_sudden](#expansion_sudden). K refers to the speed in the small pipe.

**How it fits:** Use [expansion_sudden](#expansion_sudden) for an abrupt step. The matching narrowing is [contraction_conical](#contraction_conical). Use [change_k_basis](#change_k_basis) to refer K to the large pipe.

**Inputs:**
- `d1` (any one length unit): small pipe diameter; more than 0
- `d2` (same unit): large pipe diameter; more than 0 and not less than `d1`
- `angle` (degrees): full angle of the cone; more than 0 and up to 180
- `fd` (no unit): Darcy friction factor that you give; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is smaller than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite.

**Method:** A curve fit with one branch for small angles and one for large angles.

**Sources:** Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: `docs/methods/diffuser.md#diffuser_conical`. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.

### diffuser_curved

**In plain words:** Tells you the loss in a widening pipe with curved walls. You need it when the change is smooth and not a straight cone.

**More detail:** The result is the sudden-expansion loss (1 - b^2)^2, with b = d1 / d2, times two correction factors. One factor depends on the length l divided by d1. The other depends on b^2. Equal diameters give exactly 0. K refers to the speed in the small pipe. The function does not check the range where the fit is valid.

**How it fits:** Compare it with [diffuser_conical](#diffuser_conical) for a straight cone and with [expansion_sudden](#expansion_sudden) for a step.

**Inputs:**
- `d1` (any one length unit): small pipe diameter; more than 0
- `d2` (same unit): large pipe diameter; more than 0 and not less than `d1`
- `l` (same unit): length of the widening; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d2` is smaller than `d1`, `l` is below 0, or an input is not finite.

**Method:** A curve fit against the diameter ratio and the length.

**Sources:** Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: `docs/methods/diffuser.md#diffuser_curved`. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.

### diffuser_pipe_reducer

**In plain words:** Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end.

**More detail:** In this fit, the whole loss is wall friction. The formula adds a friction term for the small end, a friction term along the sloped wall and a friction term for the large end. The two friction factors fd1 and fd2 are the Darcy friction factors at the two ends. With fd1 = 0 and fd2 = 0, K is 0. The length l must be more than 0. K refers to the speed in the small pipe.

**How it fits:** Use [diffuser_conical](#diffuser_conical) when you know the cone angle, and [diffuser_curved](#diffuser_curved) for curved walls. For the same reducer used the normal way, use [contraction_conical](#contraction_conical).

**Inputs:**
- `d1` (any one length unit): small pipe diameter; more than 0
- `d2` (same unit): large pipe diameter; more than `d1`
- `l` (same unit): length of the reducer; more than 0
- `fd1` (no unit): Darcy friction factor at the small end; 0 or more
- `fd2` (no unit): Darcy friction factor at the large end; 0 or more

**Result:** The loss coefficient K (no unit), for the speed in the small pipe.

**It fails when:** A diameter is 0 or less, `d1` is not smaller than `d2`, `l` is 0 or less, a friction factor is below 0, or an input is not finite.

**Method:** A curve fit that uses the diameter ratio, the length and the two friction factors.

**Sources:** Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: `docs/methods/diffuser.md#diffuser_pipe_reducer`. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.

## Pipe entrances and exits

These functions give the loss coefficient K where a fluid enters a pipe from a tank or leaves a pipe into a tank.

### entrance_sharp

**In plain words:** Tells you the loss when a fluid enters a pipe through a sharp square edge. It takes no input, because the loss has one fixed value.

**More detail:** A sharp edge makes the flow squeeze into a narrow jet inside the pipe, and the jet then spreads out. This costs 0.57 of the dynamic pressure of the pipe flow. The value is a constant of the library. It does not check the flow regime. Rounding or bevelling the edge lowers the loss.

**How it fits:** Use [entrance_rounded](#entrance_rounded) or [entrance_beveled](#entrance_beveled) for other edges. Do not use it for an exit: use [exit_normal](#exit_normal). Give the K to [pressure_drop](#pressure_drop).

**Inputs:**
- No input.

**Result:** The loss coefficient K (no unit). It is 0.57.

**It fails when:** It does not fail.

**Method:** Returns the fixed value for a sharp-edged entrance.

**Sources:** Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: `docs/methods/entrance.md#entrance_sharp`. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.

### entrance_rounded

**In plain words:** Tells you the loss when a fluid enters a pipe through a rounded edge. Rounding the edge lowers the loss.

**More detail:** The function uses the ratio r = rc / d of the edge radius to the pipe diameter. A larger r gives a smaller K. For r above 1, K is 0.03. With rc = 0 the result is 0.5700 to four digits, so it is almost, but not exactly, the value of [entrance_sharp](#entrance_sharp). The formula is a fit, and the function does not check the range where it is valid.

**How it fits:** Use [entrance_sharp](#entrance_sharp) for a square edge and [entrance_beveled](#entrance_beveled) for a sloped edge. Give the K to [pressure_drop](#pressure_drop).

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `rc` (same unit): radius of the rounded edge; 0 or more; a radius larger than `d` gives the value 0.03

**Result:** The loss coefficient K (no unit).

**It fails when:** `d` is 0 or less, `rc` is below 0, or an input is not finite.

**Method:** A curve fit against the radius divided by the diameter.

**Sources:** Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: `docs/methods/entrance.md#entrance_rounded`. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.

### entrance_angled

**In plain words:** Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. You need it for an entrance that is cut at a slant.

**More detail:** The formula is K = 0.57 + c (0.30 + 0.20 c), with c = cos(angle). At 90 degrees the cut is square, c is close to 0, and K is 0.57, the value of [entrance_sharp](#entrance_sharp). A smaller angle gives a larger K. The angle is in degrees. An angle of 0 is not allowed.

**How it fits:** Use [entrance_sharp](#entrance_sharp) for the square case and [entrance_beveled](#entrance_beveled) for a bevel on the pipe wall.

**Inputs:**
- `angle` (degrees): angle of the cut; more than 0 and up to 90

**Result:** The loss coefficient K (no unit).

**It fails when:** `angle` is 0 or less, above 90, or not finite.

**Method:** A formula that uses the cosine of the angle.

**Sources:** Idelchik, I. E. (any edition), Handbook of Hydraulic Resistance: missing; formula; not read. Method: `docs/methods/entrance.md#entrance_angled`. Status: gap: only the book is named (Idelchik, edition not known) and it was not read; the correlation was recalled; the function stays in the gap list.

### entrance_beveled

**In plain words:** Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall).

**More detail:** The bevel has a length l and an angle. The function uses x = l / d and a = angle / 90. With l = 0, the result is 0.5700 to four digits for every allowed angle, which is almost the value of [entrance_sharp](#entrance_sharp). In the usual range, a longer bevel lowers K. An angle of 0 is allowed. The formula is a fit, and the function does not check the range where it is valid.

**How it fits:** Use [entrance_rounded](#entrance_rounded) for a curved edge and [entrance_angled](#entrance_angled) for a slanted pipe end. For a bevel in an orifice plate, use [entrance_beveled_orifice](#entrance_beveled_orifice).

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `l` (same unit): length of the bevel; 0 or more
- `angle` (degrees): angle of the bevel; from 0 to 90

**Result:** The loss coefficient K (no unit).

**It fails when:** `d` is 0 or less, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite.

**Method:** A curve fit that uses the bevel length, the pipe diameter and the angle.

**Sources:** Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: `docs/methods/entrance.md#entrance_beveled`. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.

### entrance_beveled_orifice

**In plain words:** Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge.

**More detail:** The fluid goes from a large space through a hole of diameter d_o into the pipe of diameter d. This K refers to the speed in the hole, not to the speed in the pipe. The function uses b = d_o / d and the bevel length divided by d_o. The result adds two parts: one for the flow into the hole, with the bevel, and one for the widening from the hole to the pipe. The formula is a fit, and the function does not check the range where it is valid.

**How it fits:** Use [entrance_beveled](#entrance_beveled) when there is no plate. For the loss of a plate in a metering run, see [orifice_loss_coefficient](#orifice_loss_coefficient). Use [change_k_basis](#change_k_basis) to refer K to the pipe.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): hole diameter; more than 0 and not more than `d`
- `l` (same unit): length of the bevel; 0 or more
- `angle` (degrees): angle of the bevel; from 0 to 90

**Result:** The loss coefficient K (no unit).

**It fails when:** A diameter is 0 or less, `d_o` is larger than `d`, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite.

**Method:** A curve fit that uses the diameter ratio, the bevel length and the angle.

**Sources:** Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: `docs/methods/entrance.md#entrance_beveled_orifice`. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.

### entrance_distance

**In plain words:** Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. You need it for a pipe that is not flush with the tank wall.

**More detail:** The function uses the ratio r = t / d of the distance t to the pipe diameter. For r above 0.05, K is 0.57, the value of [entrance_sharp](#entrance_sharp). For r of 0.05 or less, K is a cubic polynomial of r. At t = 0, K is 1.12. Example: d = 0.1 m and t = 0.01 m give K = 0.57.

**How it fits:** Compare it with [entrance_sharp](#entrance_sharp) and [entrance_rounded](#entrance_rounded). Give the K to [pressure_drop](#pressure_drop).

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `t` (same unit): distance that the pipe sticks into the tank; 0 or more

**Result:** The loss coefficient K (no unit).

**It fails when:** `d` is 0 or less, `t` is below 0, or an input is not finite.

**Method:** A curve fit against the distance divided by the diameter.

**Sources:** Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: `docs/methods/entrance.md#entrance_distance`. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.

### exit_normal

**In plain words:** Tells you the loss when a fluid leaves a pipe into a large tank. It takes no input, because the loss has one fixed value.

**More detail:** The fluid slows to rest in the tank, so the pipe loses all of its velocity head. This gives K = 1: the whole dynamic pressure of the pipe flow is lost. The value is also the limit of [expansion_sudden](#expansion_sudden) when the large pipe is very large.

**How it fits:** Use [entrance_sharp](#entrance_sharp) for flow that enters a pipe. Give the K to [pressure_drop](#pressure_drop).

**Inputs:**
- No input.

**Result:** The loss coefficient K (no unit). It is 1.

**It fails when:** It does not fail.

**Method:** Returns the fixed value for an exit into a large space.

**Sources:** derived in this repository. Method: `docs/methods/entrance.md#exit_normal`. Status: complete.

## Pipe bends

These functions give the loss coefficient K of a bend, for the speed in the pipe.

### bend_rounded

**In plain words:** Tells you the loss in a smooth bend. You need it to add an elbow or a curved pipe to a loss sum.

**More detail:** The formula uses the radius ratio r = rc / d, the turn angle and the [Darcy friction factor](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae) fd that you give. With fd = 0, only the term 0.10 sin(angle / 2) is left. Angles are in degrees. Example: d = 0.1 m, rc = 0.15 m, a 90 degree turn and fd = 0 give K = 0.0707 (0.10 divided by the square root of 2). The function does not check the range where the fit is valid.

**How it fits:** Use [bend_miter](#bend_miter) for a corner made of cut pipes. Give the K to [pressure_drop](#pressure_drop) to get the pressure loss.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `rc` (same unit): radius of the bend; more than 0
- `angle` (degrees): turn angle of the bend; more than 0 and up to 180
- `fd` (no unit): Darcy friction factor that you give; 0 or more

**Result:** The loss coefficient K (no unit).

**It fails when:** `d` or `rc` is 0 or less, `angle` is outside its range, `fd` is below 0, or an input is not finite.

**Method:** A curve fit that uses the radius, the angle and the friction factor.

**Sources:** Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: `docs/methods/bend.md#bend_rounded`. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.

### bend_miter

**In plain words:** Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together.

**More detail:** A [miter joint](https://en.wikipedia.org/wiki/Miter_joint) joins two pipe ends that are cut at an angle. The formula is K = 0.42 s + 2.56 s^3, with s = sin(angle / 2). The angle is the turn angle in degrees. Example: a 90 degree turn gives K of about 1.202. The function does not check the range where the fit is valid.

**How it fits:** Use [bend_rounded](#bend_rounded) for a smooth bend. Give the K to [pressure_drop](#pressure_drop).

**Inputs:**
- `angle` (degrees): turn angle of the bend; more than 0 and up to 180

**Result:** The loss coefficient K (no unit).

**It fails when:** `angle` is outside its range or not finite.

**Method:** A curve fit against the angle.

**Sources:** Rennels, D. C., Hudson, H. M. (2012), Pipe Flow: A Practical and Comprehensive Guide: missing; formula; not read. Method: `docs/methods/bend.md#bend_miter`. Status: gap: only the book is named and it was not read (Rennels and Hudson 2012; the correlation was recalled); the function stays in the gap list.

## Orifice plates

An orifice plate is a flat plate with a round hole. You fit it in a pipe to measure flow. These functions give its coefficients.

![An orifice plate and a venturi nozzle in a pipe, with the pipe diameter d, the hole or throat diameter d_o and the two pressure taps p1 and p2. Illustration, not to scale.](../images/flow-meters.svg)

### orifice_coefficient

Withdrawn: see [WITHDRAWN.md](../WITHDRAWN.md). These functions give no value: `isa_1932_nozzle_coefficient`.

**In plain words:** Tells you the discharge coefficient of an orifice plate. It tells you how much of the ideal flow really passes. You need it to turn a pressure difference into a flow.

**More detail:** The discharge coefficient C is the real flow divided by the ideal flow. The function uses the equation of Reader-Harris and Sattary (NSFMW 1996, paper 24, eq. 11a and 11b). C depends on beta = d_o / d, on the pipe [Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number) and on where the taps are. Give the diameters in metres. Example: d = 0.1 m, d_o = 0.05 m, Re = 1e6 and corner taps give C of about 0.604. The code docs recall these ranges of the standard but do not check them: pipe 50 mm to 1000 mm, hole at least 12.5 mm, beta 0.1 to 0.75 and Re at least 5000.

**How it fits:** Use [orifice_expansibility](#orifice_expansibility) for gas. Then give C to [mass_flow](#mass_flow), which calls this function itself, or to [orifice_pressure_loss](#orifice_pressure_loss) and [orifice_loss_coefficient](#orifice_loss_coefficient). For a nozzle, use [isa_1932_nozzle_coefficient](#isa_1932_nozzle_coefficient).

**Inputs:**
- `d` (metres): pipe diameter; more than 0
- `d_o` (metres): hole diameter; more than 0 and less than `d`
- `re_d` (no unit): Reynolds number of the pipe flow; more than 0
- `taps`: where the pressure taps are (`Corner`, `Flange` or `DAndHalfD`)

**Result:** The discharge coefficient (no unit).

**It fails when:** A diameter is 0 or less, `d_o` is not smaller than `d`, `re_d` is 0 or less, or an input is not finite.

**Method:** The orifice discharge coefficient equation of Reader-Harris and Sattary (NSFMW 1996, paper 24, eq. 11a and 11b).

**Sources:** Reader-Harris, Sattary (1996), The orifice plate discharge coefficient equation: eq. 11a and 11b, p. 6; formula; read directly. Method: `docs/methods/orifice.md#orifice_coefficient`. Status: complete.

### orifice_expansibility

**In plain words:** Tells you the expansion factor of a gas that flows through an orifice plate. The gas gets thinner as its pressure falls. This factor corrects for that.

**More detail:** A liquid keeps its density when its pressure falls, but a gas does not. The factor epsilon is 1 for no pressure change and falls below 1 as p2 / p1 falls. The formula is epsilon = 1 - (0.351 + 0.256 beta^4 + 0.93 beta^8) (1 - (p2 / p1)^(1 / kappa)), with beta = d_o / d. Here kappa is the [isentropic exponent](https://en.wikipedia.org/wiki/Heat_capacity_ratio) of the gas. Use absolute pressures, not gauge pressures. With p2 = p1 the result is exactly 1, and the code docs recall that the standard covers p2 / p1 of at least 0.75 (not checked).

**How it fits:** Pass the result as `epsilon` to [mass_flow](#mass_flow) or [differential_pressure](#differential_pressure). For a nozzle, use [nozzle_expansibility](#nozzle_expansibility). The discharge coefficient of the same plate is [orifice_coefficient](#orifice_coefficient).

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): hole diameter; more than 0 and not more than `d`
- `p1` (any one pressure unit): pressure before the plate; more than 0
- `p2` (same unit): pressure after the plate; more than 0 and not more than `p1`
- `kappa` (no unit): isentropic exponent of the gas; more than 0

**Result:** The expansibility factor (no unit).

**It fails when:** A diameter or pressure is 0 or less, `d_o` is larger than `d`, `p2` is larger than `p1`, `kappa` is 0 or less, or an input is not finite.

**Method:** The formula of ISO 5167-2.

**Sources:** Reader-Harris (1998), The revision of ISO 5167 - an update: eq. 8, p. 5; formula; read directly. Method: `docs/methods/orifice.md#orifice_expansibility`. Status: complete.

### orifice_pressure_loss

**In plain words:** Tells you how much pressure the orifice plate takes from the flow for good. This differs from the pressure difference that you measure across it.

**More detail:** The pressure that you measure across a plate is larger than the pressure that the plate takes for good, because part of it comes back downstream. The function gives the permanent part: (q - C beta^2) / (q + C beta^2) times dp, with q = sqrt(1 - beta^4 (1 - C^2)). The result is never more than dp. It is 0 when d_o = d or dp = 0. Example: d = 0.1 m, d_o = 0.05 m, C = 0.6 and dp = 1000 Pa give a permanent loss of about 734.5 Pa.

**How it fits:** Take C from [orifice_coefficient](#orifice_coefficient). For a loss coefficient that does not depend on the flow, use [orifice_loss_coefficient](#orifice_loss_coefficient). The dp can come from [differential_pressure](#differential_pressure).

**Inputs:**
- `d` (metres): pipe diameter; more than 0
- `d_o` (metres): hole diameter; more than 0 and not more than `d`
- `c` (no unit): discharge coefficient; more than 0
- `dp` (Pa): measured pressure difference; 0 or more

**Result:** The permanent pressure loss in pascals (Pa).

**It fails when:** A diameter or `c` is 0 or less, `d_o` is larger than `d`, `dp` is below 0, or an input is not finite.

**Method:** The formula of ISO 5167-2.

**Sources:** NASA (2014), KSC-STD-Z-0017: eq. 20, p. 24; see-also; read directly. Method: `docs/methods/orifice.md#orifice_pressure_loss`. Status: complete.

### orifice_loss_coefficient

**In plain words:** Tells you the loss coefficient K of an orifice plate. You need it to add the plate to a pipe loss sum.

**More detail:** This is the permanent loss of the plate written as a loss coefficient K that refers to the speed in the pipe: K = (sqrt(1 - beta^4 (1 - C^2)) / (C beta^2) - 1)^2. It does not depend on the flow once you have C. With d_o = d it gives exactly 0. Example: d = 0.1 m, d_o = 0.05 m and C = 0.6 give K of about 30.6.

**How it fits:** Take C from [orifice_coefficient](#orifice_coefficient). Give K to [pressure_drop](#pressure_drop) for the loss in pascals, or use [orifice_pressure_loss](#orifice_pressure_loss) when you know dp. The reverse is [orifice_coefficient_from_loss](#orifice_coefficient_from_loss).

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): hole diameter; more than 0 and not more than `d`
- `c` (no unit): discharge coefficient; more than 0

**Result:** The loss coefficient K (no unit), for the speed in the pipe.

**It fails when:** A diameter or `c` is 0 or less, `d_o` is larger than `d`, or an input is not finite.

**Method:** The formula of ISO 5167-2.

**Sources:** NASA (2014), KSC-STD-Z-0017: eq. 20, p. 24; formula; read directly. Method: `docs/methods/orifice.md#orifice_loss_coefficient`. Status: complete.

### orifice_quarter_circle_coefficient

**Withdrawn:** see [WITHDRAWN.md](../WITHDRAWN.md). This function gives no value.

**In plain words:** Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. It is made for slow, thick fluids.

**More detail:** A quarter-circle orifice has a rounded inlet edge. It works well at a low Reynolds number, where a square-edged plate does not. The function uses a cubic polynomial of beta = d_o / d: C = ((1.5084 beta - 1.16158) beta + 0.3309) beta + 0.73823. This is the equation of ISO 15377 as recalled in the code docs. Example: d = 0.1 m and d_o = 0.05 m give C of about 0.8018. The function does not check the range of use.

**How it fits:** For a square-edged plate, use [orifice_coefficient](#orifice_coefficient). To turn the discharge coefficient into a loss coefficient, use [orifice_loss_coefficient](#orifice_loss_coefficient).

**Inputs:**
- `d` (metres): pipe diameter; more than 0
- `d_o` (metres): hole diameter; more than 0 and less than `d`

**Result:** The discharge coefficient (no unit). The function does not check the range of use.

**It fails when:** A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite.

**Method:** A fit against the diameter ratio, as in ISO 15377.

**Sources:** closed; withdrawn (docs/WITHDRAWN.md).

### orifice_coefficient_from_loss

**In plain words:** Tells you the discharge coefficient of an orifice when you know its loss coefficient K. It is the reverse of `orifice_loss_coefficient`.

**More detail:** The function solves the loss formula of [orifice_loss_coefficient](#orifice_loss_coefficient) for C: C = sqrt((1 - beta^4) / (beta^4 (K + 2 sqrt(K)))). K refers to the speed in the pipe. Use it when a handbook gives the loss of a plate as a K and you need C for a flow calculation. The hole must be smaller than the pipe.

**How it fits:** Use [orifice_loss_coefficient](#orifice_loss_coefficient) to go the other way. See [orifice_pressure_loss](#orifice_pressure_loss) for the permanent loss in pascals.

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): hole diameter; more than 0 and less than `d`
- `k` (no unit): loss coefficient; more than 0

**Result:** The discharge coefficient (no unit).

**It fails when:** A diameter or `k` is 0 or less, `d_o` is not smaller than `d`, or an input is not finite.

**Method:** Solves the loss formula of the orifice for the coefficient.

**Sources:** NASA (2014), KSC-STD-Z-0017: eq. 20, p. 24; see-also; read directly. Method: `docs/methods/orifice.md#orifice_coefficient_from_loss`. Status: complete.

## Nozzles and venturi nozzles

A nozzle is a smooth, shaped throat that you fit in a pipe to measure flow. These functions give its coefficients.

### isa_1932_nozzle_coefficient

**Withdrawn:** see [WITHDRAWN.md](../WITHDRAWN.md). This function gives no value.

**In plain words:** Tells you the discharge coefficient of an ISA 1932 nozzle. You need it to turn a pressure difference into a flow.

**More detail:** An ISA 1932 nozzle is a smooth, rounded inlet with a short straight throat. The function uses the equation of ISO 5167-3. C depends on beta = d_o / d and on the pipe Reynolds number. Example: d = 1, d_o = 0.5 and Re = 1e6 give C = 0.9765576289900618. The code docs recall that the standard covers beta from 0.3 to 0.8 and Re from 2e4 to 1e7. The function does not check these limits.

**How it fits:** Give C to [mass_flow](#mass_flow), which calls this function itself. For gas, add [nozzle_expansibility](#nozzle_expansibility). Other nozzles are [long_radius_nozzle_coefficient](#long_radius_nozzle_coefficient) and [venturi_nozzle_coefficient](#venturi_nozzle_coefficient).

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): throat diameter; more than 0 and not more than `d`
- `re_d` (no unit): Reynolds number of the pipe flow; more than 0

**Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard.

**It fails when:** A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite.

**Method:** The equation of ISO 5167-3.

**Sources:** closed; withdrawn (docs/WITHDRAWN.md).

### long_radius_nozzle_coefficient

**Withdrawn:** see [WITHDRAWN.md](../WITHDRAWN.md). This function gives no value.

**In plain words:** Tells you the discharge coefficient of a long radius nozzle. You need it to turn a pressure difference into a flow.

**More detail:** A long radius nozzle has a long, smoothly curved inlet. The function uses the equation of ISO 5167-3: C = 0.9965 - 0.00653 sqrt(beta 1e6 / Re), with beta = d_o / d. Example: d = 1, d_o = 0.5 and Re = 1e6 give C = 0.9918825927188519. The code docs recall that the standard covers beta from 0.2 to 0.8 and Re from 1e4 to 1e7. The function does not check these limits.

**How it fits:** Give C to [mass_flow](#mass_flow), which calls this function itself. For gas, add [nozzle_expansibility](#nozzle_expansibility). Other nozzles are [isa_1932_nozzle_coefficient](#isa_1932_nozzle_coefficient) and [venturi_nozzle_coefficient](#venturi_nozzle_coefficient).

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): throat diameter; more than 0 and not more than `d`
- `re_d` (no unit): Reynolds number of the pipe flow; more than 0

**Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard.

**It fails when:** A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite.

**Method:** The equation of ISO 5167-3.

**Sources:** closed; withdrawn (docs/WITHDRAWN.md).

### venturi_nozzle_coefficient

**Withdrawn:** see [WITHDRAWN.md](../WITHDRAWN.md). This function gives no value.

**In plain words:** Tells you the discharge coefficient of a venturi nozzle. It does not depend on the Reynolds number, so it takes no flow input.

**More detail:** A venturi nozzle has a smooth inlet cone and an outlet cone, as in the [Venturi effect](https://en.wikipedia.org/wiki/Venturi_effect). The function uses the equation of ISO 5167-3: C = 0.9858 - 0.196 beta^4.5, with beta = d_o / d. Example: d = 1 and d_o = 0.5 give C = 0.9771379419304648. The code docs recall that the standard covers beta from 0.316 to 0.775 and Re from 1.5e5 to 2e6. Because the function has no Reynolds input, you must check the flow range yourself.

**How it fits:** Give C to [mass_flow](#mass_flow). For gas, add [nozzle_expansibility](#nozzle_expansibility). Other nozzles are [isa_1932_nozzle_coefficient](#isa_1932_nozzle_coefficient) and [long_radius_nozzle_coefficient](#long_radius_nozzle_coefficient).

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): throat diameter; more than 0 and less than `d`

**Result:** The discharge coefficient (no unit). The function does not check the range of use of the standard.

**It fails when:** A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite.

**Method:** The equation of ISO 5167-3.

**Sources:** closed; withdrawn (docs/WITHDRAWN.md).

### nozzle_expansibility

Withdrawn: see [WITHDRAWN.md](../WITHDRAWN.md). These functions give no value: `isa_1932_nozzle_coefficient`, `long_radius_nozzle_coefficient`, `venturi_nozzle_coefficient`.

**In plain words:** Tells you the expansion factor of a gas that flows through a nozzle. The gas gets thinner as its pressure falls. This factor corrects for that.

**More detail:** A liquid keeps its density when its pressure falls, but a gas does not. The factor epsilon is 1 when p2 = p1 and falls below 1 as p2 / p1 falls. The formula of ISO 5167-3 uses beta = d_o / d, the pressure ratio and the [isentropic exponent](https://en.wikipedia.org/wiki/Heat_capacity_ratio) kappa, which must be more than 1. Use absolute pressures. The function writes the ratio in a form that stays exact when p2 is very near p1. The code docs recall that the standard covers p2 / p1 of at least 0.75, and the function does not check it.

**How it fits:** Pass the result as `epsilon` to [mass_flow](#mass_flow) or [differential_pressure](#differential_pressure). For an orifice plate, use [orifice_expansibility](#orifice_expansibility). The discharge coefficients are [isa_1932_nozzle_coefficient](#isa_1932_nozzle_coefficient), [long_radius_nozzle_coefficient](#long_radius_nozzle_coefficient) and [venturi_nozzle_coefficient](#venturi_nozzle_coefficient).

**Inputs:**
- `d` (any one length unit): pipe diameter; more than 0
- `d_o` (same unit): throat diameter; more than 0 and less than `d`
- `p1` (any one pressure unit): pressure before the nozzle; more than 0
- `p2` (same unit): pressure after the nozzle; more than 0 and not more than `p1`
- `kappa` (no unit): isentropic exponent of the gas; more than 1

**Result:** The expansibility factor (no unit).

**It fails when:** A diameter or pressure is 0 or less, `d_o` is not smaller than `d`, `p2` is larger than `p1`, `kappa` is 1 or less, or an input is not finite. It also fails when the result is not finite.

**Method:** The formula of ISO 5167-3.

**Sources:** US Government (2026), 40 CFR 1065.640, flow meter calibration calculations: eq. 1065.640-6 and 1065.640-7; formula; read directly. Method: `docs/methods/nozzle.md#nozzle_expansibility`. Status: complete.

## Flow through a meter

Withdrawn: see [WITHDRAWN.md](../WITHDRAWN.md). The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.

These functions link the flow in a pipe to the pressure difference across a meter. A meter is an orifice plate or a nozzle. You choose it with `Meter` (`Orifice(taps)`, `Isa1932Nozzle`, `LongRadiusNozzle` or `VenturiNozzle`).

### mass_flow

Withdrawn: see [WITHDRAWN.md](../WITHDRAWN.md). The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.

**In plain words:** Tells you how much fluid flows in a pipe when you measured the pressure difference across a meter. Use it to read a flow from a meter gauge.

**More detail:** The flow follows qm = C epsilon (pi / 4) d_o^2 sqrt(2 dp rho) / sqrt(1 - beta^4), with beta = d_o / d. The discharge coefficient C depends on the Reynolds number, and the Reynolds number depends on the flow. So the function guesses the flow, finds C for that flow, makes a better flow, and repeats. This is a [fixed-point iteration](https://en.wikipedia.org/wiki/Fixed-point_iteration). It usually needs about 10 steps (one for the venturi nozzle) and gives an error after 100. Example: a venturi nozzle with d = 0.1 m, d_o = 0.05 m, dp = 100 Pa, rho = 998 kg/m^3, mu = 0.001 Pa s and epsilon = 1 gives about 0.885 kg/s.

**How it fits:** Choose the coefficient with `meter`. For gas, get epsilon from [orifice_expansibility](#orifice_expansibility) or [nozzle_expansibility](#nozzle_expansibility). The direct reverse is [differential_pressure](#differential_pressure).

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

**Sources:** Reader-Harris, Hodges, Rushworth (2008), Title not recorded (NSFMW 2008, paper 12): eq. 1; formula; read directly. Method: `docs/methods/flow.md#mass_flow`. Status: complete.

### differential_pressure

Withdrawn: see [WITHDRAWN.md](../WITHDRAWN.md). The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.

**In plain words:** Tells you the pressure difference that a meter shows for a given flow. Use it to check what a gauge must read.

**More detail:** This is the reverse of [mass_flow](#mass_flow). The flow is known, so the Reynolds number and the discharge coefficient C follow directly. No repeat is needed. The formula is dp = (qm / (C h))^2 / (2 rho), with h = epsilon (pi / 4) d_o^2 / sqrt(1 - beta^4). Example: feed the mass flow of the example of mass_flow back in, and you get dp = 100 Pa again, within rounding.

**How it fits:** Choose the coefficient with `meter`. For gas, get epsilon from [orifice_expansibility](#orifice_expansibility) or [nozzle_expansibility](#nozzle_expansibility). The reverse is [mass_flow](#mass_flow).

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

**Sources:** Reader-Harris, Hodges, Rushworth (2008), Title not recorded (NSFMW 2008, paper 12): eq. 1; formula; read directly. Method: `docs/methods/flow.md#differential_pressure`. Status: complete.

## Numbers with an uncertainty (optional)

The type `Measured` is shared by the ricemath libraries. In Rust it is the type of `ricemath_core::measured`, so a measured value of one library goes into a `_u` function of another with no conversion.

The calls above take plain numbers and need nothing from this section. If you know how exact each input is, use the `_u` form of a function: it takes one measured number `Measured::new(value, std_dev)` for each input, in the order of the plain function, and gives the same value as the plain call with its `std_dev` and an optional warning. `Measured::exact(value)` has `std_dev` 0. The `_propagate` form also gives the partial derivatives and takes an optional correlation matrix for linked inputs.

```rust
use ricemath_fluid_fittings::expansion::expansion_sudden_u;
use ricemath_fluid_fittings::uncertain::Measured;
let plain = ricemath_fluid_fittings::expansion_sudden(0.05_f64, 0.1).unwrap();
let r = expansion_sudden_u(Measured::new(0.05_f64, 0.001).unwrap(), Measured::new(0.1, 0.001).unwrap()).unwrap();
assert_eq!(r.value, plain);
assert!(r.std_dev > 0.0);
```

A warning `near_limit: <input>` means the value plus or minus 2 standard deviations leaves the range of that input, or reaches a place where the formula changes in a way that does not change the result (a corner). The result is still complete. Where the formula changes in a way that does change the result (a jump), or where the slope is infinite, the output is unavailable and the call gives an error that says why. Never a wrong `+/-`.

The C library has the same `_propagate` form as `rm_fluidfittings_<name>_propagate` for every function in this section. It takes flat arrays `value`, `std_dev` and an optional row-major `corr` (NULL means no link), and returns the value, the standard deviation, a note and an optional gradient. See the C guide for the exact call.

The functions `entrance_sharp`, `exit_normal`, the `_batch` functions and `batch_kernel` take plain numbers only. Read [numbers with an uncertainty](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/guide/numbers-with-an-uncertainty.md) for what a standard deviation means, how a warning looks and what to do with an unavailable output.

The `_u` form of each function:

- `cv_to_kv_u(cv)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `kv_to_cv_u(kv)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `k_to_kv_u(k, d)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `kv_to_k_u(kv, d)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `k_to_cv_u(k, d)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `cv_to_k_u(cv, d)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `change_k_basis_u(k1, d1, d2)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `pressure_drop_u(k, rho, v)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `k_from_pressure_drop_u(dp, rho, v)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `expansion_sudden_u(d1, d2)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `contraction_sudden_u(d1, d2)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `contraction_rounded_u(d1, d2, rc)`: `rc` near 0: the slope is large; at `rc = 0` with an uncertain input the output is unavailable.
- `contraction_conical_u(d1, d2, angle, fd)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `contraction_beveled_u(d1, d2, l, angle)`: Jump: equal diameters give 0 but a slightly smaller `d2` does not, so within 2 standard deviations of `d2 = d1` the output is unavailable.
- `diffuser_conical_u(d1, d2, angle, fd)`: Corner (warning): `d1 / d2 = 0.5`, and the angles 20 and 60 degrees where the two sides join; jump (unavailable): a branch of the angle that has an infinite slope at the join, for example 20 degrees with `d1 / d2` below 0.5, or 60 degrees.
- `diffuser_curved_u(d1, d2, l)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `diffuser_pipe_reducer_u(d1, d2, l, fd1, fd2)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `entrance_rounded_u(d, rc)`: Corner (warning): `rc / d = 1`; `rc = 0`: the slope is infinite, so an uncertain `rc` there is unavailable.
- `entrance_angled_u(angle)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `entrance_beveled_u(d, l, angle)`: `l = 0` or `angle = 0` with an uncertain input: the slope is infinite, so the output is unavailable.
- `entrance_beveled_orifice_u(d, d_o, l, angle)`: `l = 0` or `angle = 0` with an uncertain input: the slope is infinite, so the output is unavailable.
- `entrance_distance_u(d, t)`: Corner (warning): `t / d = 0.05`.
- `bend_rounded_u(d, rc, angle, fd)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `bend_miter_u(angle)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `orifice_coefficient_u(d, d_o, re_d (and the taps))`: Corner (warning): `d = 0.07112 m`.
- `orifice_expansibility_u(d, d_o, p1, p2, kappa)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `orifice_pressure_loss_u(d, d_o, c, dp)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `orifice_loss_coefficient_u(d, d_o, c)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `orifice_quarter_circle_coefficient_u(d, d_o)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `orifice_coefficient_from_loss_u(d, d_o, k)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `isa_1932_nozzle_coefficient_u(d, d_o, re_d)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `long_radius_nozzle_coefficient_u(d, d_o, re_d)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `venturi_nozzle_coefficient_u(d, d_o)`: Warns when an input is within 2 standard deviations of its range; no seam inside the range.
- `nozzle_expansibility_u(d, d_o, p1, p2, kappa)`: `p2 / p1 = 1`: a corner, handled by the warning.
- `mass_flow_u(meter, d, d_o, dp, rho, mu, epsilon)`: Inherits the corner of the orifice coefficient.
- `differential_pressure_u(meter, d, d_o, qm, rho, mu, epsilon)`: Inherits the corner of the orifice coefficient.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### expansion_sudden_batch

**In plain words:** Runs `expansion_sudden` for many pairs of diameters in one call. You need it for lists of inputs.

**More detail:** A lane is one set of inputs: the same position in every input slice. Each lane gives the same bits, or the same error, as the scalar function for that element. All slices and the output slice must have one length. If they do not, the function writes nothing and gives a length-mismatch error. The error of a bad lane goes into its own place in the output slice.

**How it fits:** Use [expansion_sudden](#expansion_sudden) for one pair. See [batch_kernel](#batch_kernel) for the kernel in use.

**Inputs:**
- `d1`, `d2`: Slices of equal length, and an output slice of the same length.

**Result:** One result for each lane, with the bits of the scalar function.

**It fails when:** A slice has a different length (nothing is written). A bad lane gives its own error in the output.

**Method:** Each lane calls the scalar function. The scalar kernel is in use.

### change_k_basis_batch

**In plain words:** Runs `change_k_basis` for many lanes in one call.

**More detail:** A lane is one set of inputs: the same position in every input slice. Each lane gives the same bits, or the same error, as the scalar function for that element. All slices and the output slice must have one length. If they do not, the function writes nothing and gives a length-mismatch error. The error of a bad lane goes into its own place in the output slice.

**How it fits:** Use [change_k_basis](#change_k_basis) for one lane. See [batch_kernel](#batch_kernel) for the kernel in use.

**Inputs:**
- `k1`, `d1`, `d2`: Slices of equal length, and an output slice of the same length.

**Result:** One result for each lane.

**It fails when:** A slice has a different length (nothing is written). A bad lane gives its own error in the output.

**Method:** Each lane calls the scalar function. The scalar kernel is in use.

### pressure_drop_batch

**In plain words:** Runs `pressure_drop` for many lanes in one call.

**More detail:** A lane is one set of inputs: the same position in every input slice. Each lane gives the same bits, or the same error, as the scalar function for that element. All slices and the output slice must have one length. If they do not, the function writes nothing and gives a length-mismatch error. The error of a bad lane goes into its own place in the output slice.

**How it fits:** Use [pressure_drop](#pressure_drop) for one lane. See [batch_kernel](#batch_kernel) for the kernel in use.

**Inputs:**
- `k`, `rho`, `v`: Slices of equal length, and an output slice of the same length.

**Result:** One result for each lane.

**It fails when:** A slice has a different length (nothing is written). A bad lane gives its own error in the output.

**Method:** Each lane calls the scalar function. The scalar kernel is in use.

### k_from_pressure_drop_batch

**In plain words:** Runs `k_from_pressure_drop` for many lanes in one call.

**More detail:** A lane is one set of inputs: the same position in every input slice. Each lane gives the same bits, or the same error, as the scalar function for that element. All slices and the output slice must have one length. If they do not, the function writes nothing and gives a length-mismatch error. The error of a bad lane goes into its own place in the output slice.

**How it fits:** Use [k_from_pressure_drop](#k_from_pressure_drop) for one lane. See [batch_kernel](#batch_kernel) for the kernel in use.

**Inputs:**
- `dp`, `rho`, `v`: Slices of equal length, and an output slice of the same length.

**Result:** One result for each lane.

**It fails when:** A slice has a different length (nothing is written). A bad lane gives its own error in the output.

**Method:** Each lane calls the scalar function. The scalar kernel is in use.

### batch_kernel

**In plain words:** Tells you which kernel the batch functions use.

**More detail:** A kernel is the inner loop that runs the lanes. The text says which one is active. With the `simd` feature, the library can use NEON on ARM64, or AVX2 on a processor that has it (found at run time, with `std`). Without them it uses the scalar kernel, which calls the scalar function for each lane. Every kernel gives the same results.

**How it fits:** Read it before you time the [batch functions](#expansion_sudden_batch), for example [pressure_drop_batch](#pressure_drop_batch).

**Inputs:**
- none

**Result:** The text `scalar` when the `simd` feature is off. With the `simd` feature on, the text `neon` on ARM64 when the processor supports it, or `avx2` on x86_64 when the processor has AVX2 and the `std` feature is on. Otherwise the text `scalar`.

**It fails when:** It does not fail.

**Method:** It only reports the name; it runs no lanes. The batch functions use the kernel named here.

**Sources:** definition in this repository. Method: `docs/methods/batch.md#batch_kernel`. Status: complete.
