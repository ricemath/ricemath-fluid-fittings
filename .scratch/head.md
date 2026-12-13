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

