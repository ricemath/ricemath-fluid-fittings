# pyrmathfluidfittings

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/cobol/README.md)

This library is a set of small calculations for pipes. Water, oil, air and other fluids flow through pipes. A pipe is not always straight and smooth. It has bends, valves, and places where it gets wider or narrower. Each of these parts takes some pressure away from the flow. This library tells you how much. A plant designer, a plumber or a student uses it to choose a pump or a pipe size. For example, you have a bend with a known turn angle and radius, and you want to know how much pressure it takes. You call `bend_rounded` with the pipe size, the radius and the angle, and it gives you a number that you use in your pressure sum. The library also helps you read a flow meter. You give it the pressure difference that the meter shows, and it gives you the flow.

This page is for people who write Python. You do not need to know Rust.

## Install

```sh
pip install pyrmathfluidfittings
```

- Python: CPython 3.11 or later (one wheel works for all these versions).
- Platforms: Linux (manylinux), macOS and Windows.
- A wheel needs no other package.
- Import line: `import pyrmathfluidfittings as ff`

More information is in the [install guide](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/python-notes.md). How the package finds its native library is in the [Python guide](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/python.md).

## Quick start

A program that gets a result:

```python
import pyrmathfluidfittings as ff

print(f"{ff.cv_to_k(10.0, 0.05):.15g}")
print(f"{ff.expansion_sudden(0.05, 0.1):.15g}")
flow = ff.mass_flow(0, 0.1, 0.05, 100.0, 998.0, 1e-3, 1.0)
print(f"{flow:.15g} kg/s")
```

Output:

```text
133.56264158929
0.5625
0.563809855062128 kg/s
```

The first argument of `mass_flow` is the meter code. Code 0 is an orifice plate with corner taps.

A program that shows an error:

```python
import pyrmathfluidfittings as ff

try:
    ff.contraction_sudden(-0.1, 0.05)
except ValueError as error:
    print(type(error).__name__)
    print(error.name)
    print(error.reason)
```

Output:

```text
InvalidInputError
d1
must be finite and greater than 0
```

## Functions

Withdrawn: see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). These functions give no value: `cv_to_kv`, `isa_1932_nozzle_coefficient`, `k_to_kv`, `kv_to_cv`, `kv_to_k`, `long_radius_nozzle_coefficient`, `orifice_quarter_circle_coefficient`, `venturi_nozzle_coefficient`.

Each function takes numbers and returns a `float`. No function returns a struct or an object.
Each function also has an `_f32` form with the same arguments. The `_f32` form calculates in single precision (about 7 digits) and returns a Python `float`.

A loss-coefficient function takes all lengths in one common unit. Angles are in degrees. Pressures are in pascals (Pa).

Index:

- [`change_k_basis`](#change_k_basis)
- [`k_from_pressure_drop`](#k_from_pressure_drop)
- [`pressure_drop`](#pressure_drop)
- [`bend_miter`](#bend_miter)
- [`bend_rounded`](#bend_rounded)
- [`contraction_beveled`](#contraction_beveled)
- [`contraction_conical`](#contraction_conical)
- [`contraction_rounded`](#contraction_rounded)
- [`contraction_sudden`](#contraction_sudden)
- [`diffuser_conical`](#diffuser_conical)
- [`diffuser_curved`](#diffuser_curved)
- [`diffuser_pipe_reducer`](#diffuser_pipe_reducer)
- [`entrance_angled`](#entrance_angled)
- [`entrance_beveled`](#entrance_beveled)
- [`entrance_beveled_orifice`](#entrance_beveled_orifice)
- [`entrance_distance`](#entrance_distance)
- [`entrance_rounded`](#entrance_rounded)
- [`entrance_sharp`](#entrance_sharp)
- [`exit_normal`](#exit_normal)
- [`expansion_sudden`](#expansion_sudden)
- [`differential_pressure`](#differential_pressure)
- [`mass_flow`](#mass_flow)
- [`isa_1932_nozzle_coefficient`](#isa_1932_nozzle_coefficient) (withdrawn, see the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md))
- [`long_radius_nozzle_coefficient`](#long_radius_nozzle_coefficient) (withdrawn, see the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md))
- [`nozzle_expansibility`](#nozzle_expansibility)
- [`venturi_nozzle_coefficient`](#venturi_nozzle_coefficient) (withdrawn, see the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md))
- [`orifice_coefficient`](#orifice_coefficient)
- [`orifice_coefficient_from_loss`](#orifice_coefficient_from_loss)
- [`orifice_expansibility`](#orifice_expansibility)
- [`orifice_loss_coefficient`](#orifice_loss_coefficient)
- [`orifice_pressure_loss`](#orifice_pressure_loss)
- [`orifice_quarter_circle_coefficient`](#orifice_quarter_circle_coefficient) (withdrawn, see the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md))
- [`cv_to_k`](#cv_to_k)
- [`cv_to_kv`](#cv_to_kv) (withdrawn, see the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md))
- [`k_to_cv`](#k_to_cv)
- [`k_to_kv`](#k_to_kv) (withdrawn, see the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md))
- [`kv_to_cv`](#kv_to_cv) (withdrawn, see the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md))
- [`kv_to_k`](#kv_to_k) (withdrawn, see the [notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md))

### `change_k_basis`

- **In plain words:** Moves a loss coefficient K from one pipe size to another. You need it when K is given for one pipe and you work with the other pipe.

- **Call:** `def change_k_basis(k1: float, d1: float, d2: float) -> float`. The single-precision form is `change_k_basis_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k1` | `float` | no unit | loss coefficient for the old pipe | 0 or more |
  | `d1` | `float` | any one length unit | old pipe diameter | more than 0 |
  | `d2` | `float` | same unit | new pipe diameter | more than 0 |

- **Result:** a `float`. The loss coefficient K for the new pipe (no unit).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `k1` is below 0, a diameter is 0 or less, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.change_k_basis(0.5, 0.1, 0.05):.15g}")
  ```

  Output:

  ```text
  0.03125
  ```

- **Method:** Multiplies K by the fourth power of the diameter ratio.

### `k_from_pressure_drop`

- **In plain words:** Tells you the loss coefficient K of a fitting from a pressure drop that you measured. Use it to turn a test result into a K value.

- **Call:** `def k_from_pressure_drop(dp: float, rho: float, v: float) -> float`. The single-precision form is `k_from_pressure_drop_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dp` | `float` | Pa | measured pressure drop | 0 or more |
  | `rho` | `float` | kg/m^3 | fluid density | more than 0 |
  | `v` | `float` | m/s | fluid speed | not 0 |

- **Result:** a `float`. The loss coefficient K (no unit).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `dp` is below 0, `rho` is 0 or less, `v` is 0, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.k_from_pressure_drop(1000.0, 998.0, 2.0):.15g}")
  ```

  Output:

  ```text
  0.501002004008016
  ```

- **Method:** Twice the pressure drop divided by density times speed squared.

### `pressure_drop`

- **In plain words:** Tells you how much pressure a fitting takes from the flow. Use it when you know K, the fluid density and the speed.

- **Call:** `def pressure_drop(k: float, rho: float, v: float) -> float`. The single-precision form is `pressure_drop_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `float` | no unit | loss coefficient | 0 or more |
  | `rho` | `float` | kg/m^3 | fluid density | more than 0 |
  | `v` | `float` | m/s | fluid speed in the pipe | any finite number |

- **Result:** a `float`. The pressure drop in pascals (Pa).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `k` is below 0, `rho` is 0 or less, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.pressure_drop(0.5, 998.0, 2.0):.15g}")
  ```

  Output:

  ```text
  998
  ```

- **Method:** Half of K times density times speed squared.

### `bend_miter`

- **In plain words:** Tells you the loss in a miter bend, which is a sharp corner made of two cut pipes joined together.

- **Call:** `def bend_miter(angle: float) -> float`. The single-precision form is `bend_miter_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `angle` | `float` | degrees | turn angle of the bend | more than 0 and up to 180 |

- **Result:** a `float`. The loss coefficient K (no unit).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `angle` is outside its range or not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.bend_miter(45.0):.15g}")
  ```

  Output:

  ```text
  0.304196330927087
  ```

- **Method:** A curve fit against the angle.

### `bend_rounded`

- **In plain words:** Tells you the loss in a smooth bend. You need it to add an elbow or a curved pipe to a loss sum.

- **Call:** `def bend_rounded(d: float, rc: float, angle: float, fd: float) -> float`. The single-precision form is `bend_rounded_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `float` | any one length unit | pipe diameter | more than 0 |
  | `rc` | `float` | same unit | radius of the bend | more than 0 |
  | `angle` | `float` | degrees | turn angle of the bend | more than 0 and up to 180 |
  | `fd` | `float` | no unit | Darcy friction factor that you give | 0 or more |

- **Result:** a `float`. The loss coefficient K (no unit).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `d` or `rc` is 0 or less, `angle` is outside its range, `fd` is below 0, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.bend_rounded(0.1, 0.15, 90.0, 0.02):.15g}")
  ```

  Output:

  ```text
  0.242591880943951
  ```

- **Method:** A curve fit that uses the radius, the angle and the friction factor.

### `contraction_beveled`

- **In plain words:** Tells you the loss when a pipe narrows through a short bevel (a sloped cut). You need it when the step has a sloped edge.

- **Call:** `def contraction_beveled(d1: float, d2: float, l: float, angle: float) -> float`. The single-precision form is `contraction_beveled_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d1` | `float` | any one length unit | large pipe diameter | more than 0 |
  | `d2` | `float` | same unit | small pipe diameter | more than 0 and not more than `d1` |
  | `l` | `float` | same unit | length of the bevel | 0 or more |
  | `angle` | `float` | degrees | full angle of the bevel | more than 0 and below 180 |

- **Result:** a `float`. The loss coefficient K (no unit), for the speed in the small pipe. It is 0 when `d1` equals `d2`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: A diameter is 0 or less, `d2` is larger than `d1`, `l` is below 0, `angle` is outside its range, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.contraction_beveled(0.1, 0.05, 0.02, 30.0):.15g}")
  ```

  Output:

  ```text
  0.354312614042636
  ```

- **Method:** A curve fit that uses the bevel length and angle.

### `contraction_conical`

- **In plain words:** Tells you the loss in a tapered reducer, where a pipe narrows along a cone. You need it for a standard reducer fitting.

- **Call:** `def contraction_conical(d1: float, d2: float, angle: float, fd: float) -> float`. The single-precision form is `contraction_conical_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d1` | `float` | any one length unit | large pipe diameter | more than 0 |
  | `d2` | `float` | same unit | small pipe diameter | more than 0 and not more than `d1` |
  | `angle` | `float` | degrees | full angle of the cone | more than 0 and up to 180 |
  | `fd` | `float` | no unit | Darcy friction factor that you give | 0 or more |

- **Result:** a `float`. The loss coefficient K (no unit), for the speed in the small pipe.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: A diameter is 0 or less, `d2` is larger than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.contraction_conical(0.1, 0.05, 30.0, 0.02):.15g}")
  ```

  Output:

  ```text
  0.0503002770154537
  ```

- **Method:** A curve fit that uses the cone angle and the friction factor.

### `contraction_rounded`

- **In plain words:** Tells you the loss when a pipe gets narrower and the edge is rounded. A rounded edge gives a lower loss than a sharp edge.

- **Call:** `def contraction_rounded(d1: float, d2: float, rc: float) -> float`. The single-precision form is `contraction_rounded_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d1` | `float` | any one length unit | large pipe diameter | more than 0 |
  | `d2` | `float` | same unit | small pipe diameter | more than 0 and not more than `d1` |
  | `rc` | `float` | same unit | radius of the rounded edge | from 0 to `d2` |

- **Result:** a `float`. The loss coefficient K (no unit), for the speed in the small pipe.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: A diameter is 0 or less, `d2` is larger than `d1`, `rc` is below 0 or above `d2`, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.contraction_rounded(0.1, 0.05, 0.01):.15g}")
  ```

  Output:

  ```text
  0.0876511145484148
  ```

- **Method:** A curve fit against the diameter ratio and the edge radius.

### `contraction_sudden`

- **In plain words:** Tells you the loss when a pipe gets narrower in one step. You need it when a large pipe or a tank feeds a small pipe.

- **Call:** `def contraction_sudden(d1: float, d2: float) -> float`. The single-precision form is `contraction_sudden_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d1` | `float` | any one length unit | large pipe diameter | more than 0 |
  | `d2` | `float` | same unit | small pipe diameter | more than 0 and not more than `d1` |

- **Result:** a `float`. The loss coefficient K (no unit), for the speed in the small pipe.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: A diameter is 0 or less, `d2` is larger than `d1`, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.contraction_sudden(0.1, 0.05):.15g}")
  ```

  Output:

  ```text
  0.49558047845393
  ```

- **Method:** A curve fit of the loss against the diameter ratio.

### `diffuser_conical`

- **In plain words:** Tells you the loss in a cone that makes a pipe wider along its length. You need it to size a gradual widening.

- **Call:** `def diffuser_conical(d1: float, d2: float, angle: float, fd: float) -> float`. The single-precision form is `diffuser_conical_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d1` | `float` | any one length unit | small pipe diameter | more than 0 |
  | `d2` | `float` | same unit | large pipe diameter | more than 0 and not less than `d1` |
  | `angle` | `float` | degrees | full angle of the cone | more than 0 and up to 180 |
  | `fd` | `float` | no unit | Darcy friction factor that you give | 0 or more |

- **Result:** a `float`. The loss coefficient K (no unit), for the speed in the small pipe.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: A diameter is 0 or less, `d2` is smaller than `d1`, `angle` is outside its range, `fd` is below 0, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.diffuser_conical(0.05, 0.1, 10.0, 0.02):.15g}")
  ```

  Output:

  ```text
  0.0925992112710121
  ```

- **Method:** A curve fit with one branch for small angles and one for large angles.

### `diffuser_curved`

- **In plain words:** Tells you the loss in a widening pipe with curved walls. You need it when the change is smooth and not a straight cone.

- **Call:** `def diffuser_curved(d1: float, d2: float, l: float) -> float`. The single-precision form is `diffuser_curved_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d1` | `float` | any one length unit | small pipe diameter | more than 0 |
  | `d2` | `float` | same unit | large pipe diameter | more than 0 and not less than `d1` |
  | `l` | `float` | same unit | length of the widening | 0 or more |

- **Result:** a `float`. The loss coefficient K (no unit), for the speed in the small pipe.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: A diameter is 0 or less, `d2` is smaller than `d1`, `l` is below 0, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.diffuser_curved(0.05, 0.1, 0.3):.15g}")
  ```

  Output:

  ```text
  0.717283125000001
  ```

- **Method:** A curve fit against the diameter ratio and the length.

### `diffuser_pipe_reducer`

- **In plain words:** Tells you the loss in a pipe reducer that is used backwards, so that the flow goes from the small end to the large end.

- **Call:** `def diffuser_pipe_reducer(d1: float, d2: float, l: float, fd1: float, fd2: float) -> float`. The single-precision form is `diffuser_pipe_reducer_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d1` | `float` | any one length unit | small pipe diameter | more than 0 |
  | `d2` | `float` | same unit | large pipe diameter | more than `d1` |
  | `l` | `float` | same unit | length of the reducer | more than 0 |
  | `fd1` | `float` | no unit | Darcy friction factor at the small end | 0 or more |
  | `fd2` | `float` | no unit | Darcy friction factor at the large end | 0 or more |

- **Result:** a `float`. The loss coefficient K (no unit), for the speed in the small pipe.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: A diameter is 0 or less, `d1` is not smaller than `d2`, `l` is 0 or less, a friction factor is below 0, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.diffuser_pipe_reducer(0.05, 0.1, 0.3, 0.02, 0.02):.15g}")
  ```

  Output:

  ```text
  0.0338363909226931
  ```

- **Method:** A curve fit that uses the diameter ratio, the length and the two friction factors.

### `entrance_angled`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a cut that is not square to the pipe. You need it for an entrance that is cut at a slant.

- **Call:** `def entrance_angled(angle: float) -> float`. The single-precision form is `entrance_angled_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `angle` | `float` | degrees | angle of the cut | more than 0 and up to 90 |

- **Result:** a `float`. The loss coefficient K (no unit).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `angle` is 0 or less, above 90, or not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.entrance_angled(45.0):.15g}")
  ```

  Output:

  ```text
  0.882132034355964
  ```

- **Method:** A formula that uses the cosine of the angle.

### `entrance_beveled`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a bevelled edge (a sloped cut on the wall).

- **Call:** `def entrance_beveled(d: float, l: float, angle: float) -> float`. The single-precision form is `entrance_beveled_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `float` | any one length unit | pipe diameter | more than 0 |
  | `l` | `float` | same unit | length of the bevel | 0 or more |
  | `angle` | `float` | degrees | angle of the bevel | from 0 to 90 |

- **Result:** a `float`. The loss coefficient K (no unit).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `d` is 0 or less, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.entrance_beveled(0.1, 0.02, 30.0):.15g}")
  ```

  Output:

  ```text
  0.320961655274078
  ```

- **Method:** A curve fit that uses the bevel length, the pipe diameter and the angle.

### `entrance_beveled_orifice`

- **In plain words:** Tells you the loss when a fluid enters through a bevelled hole in a plate, such as an orifice plate with a cut edge.

- **Call:** `def entrance_beveled_orifice(d: float, d_o: float, l: float, angle: float) -> float`. The single-precision form is `entrance_beveled_orifice_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `float` | any one length unit | pipe diameter | more than 0 |
  | `d_o` | `float` | same unit | hole diameter | more than 0 and not more than `d` |
  | `l` | `float` | same unit | length of the bevel | 0 or more |
  | `angle` | `float` | degrees | angle of the bevel | from 0 to 90 |

- **Result:** a `float`. The loss coefficient K (no unit).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: A diameter is 0 or less, `d_o` is larger than `d`, `l` is below 0, `angle` is outside 0 to 90, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.entrance_beveled_orifice(0.1, 0.05, 0.02, 30.0):.15g}")
  ```

  Output:

  ```text
  1.56788182711583
  ```

- **Method:** A curve fit that uses the diameter ratio, the bevel length and the angle.

### `entrance_distance`

- **In plain words:** Tells you the loss when a pipe sticks into a tank, so that its end is inside the wall. You need it for a pipe that is not flush with the tank wall.

- **Call:** `def entrance_distance(d: float, t: float) -> float`. The single-precision form is `entrance_distance_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `float` | any one length unit | pipe diameter | more than 0 |
  | `t` | `float` | same unit | distance that the pipe sticks into the tank | 0 or more |

- **Result:** a `float`. The loss coefficient K (no unit).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `d` is 0 or less, `t` is below 0, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.entrance_distance(0.1, 0.05):.15g}")
  ```

  Output:

  ```text
  0.57
  ```

- **Method:** A curve fit against the distance divided by the diameter.

### `entrance_rounded`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a rounded edge. Rounding the edge lowers the loss.

- **Call:** `def entrance_rounded(d: float, rc: float) -> float`. The single-precision form is `entrance_rounded_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `float` | any one length unit | pipe diameter | more than 0 |
  | `rc` | `float` | same unit | radius of the rounded edge | 0 or more; a radius larger than `d` gives the value 0.03 |

- **Result:** a `float`. The loss coefficient K (no unit).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `d` is 0 or less, `rc` is below 0, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.entrance_rounded(0.1, 0.02):.15g}")
  ```

  Output:

  ```text
  0.11461966865143
  ```

- **Method:** A curve fit against the radius divided by the diameter.

### `entrance_sharp`

- **In plain words:** Tells you the loss when a fluid enters a pipe through a sharp square edge. It takes no input, because the loss has one fixed value.

- **Call:** `def entrance_sharp() -> float`. The single-precision form is `entrance_sharp_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|

- **Result:** a `float`. The loss coefficient K (no unit). It is 0.57.
- **Errors:**

  - This function has no input, so it raises no error.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.entrance_sharp():.15g}")
  ```

  Output:

  ```text
  0.57
  ```

- **Method:** Returns the fixed value for a sharp-edged entrance.

### `exit_normal`

- **In plain words:** Tells you the loss when a fluid leaves a pipe into a large tank. It takes no input, because the loss has one fixed value.

- **Call:** `def exit_normal() -> float`. The single-precision form is `exit_normal_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|

- **Result:** a `float`. The loss coefficient K (no unit). It is 1.
- **Errors:**

  - This function has no input, so it raises no error.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.exit_normal():.15g}")
  ```

  Output:

  ```text
  1
  ```

- **Method:** Returns the fixed value for an exit into a large space.

### `expansion_sudden`

- **In plain words:** Tells you the loss when a pipe gets wider in one step. You need it when a small pipe ends in a large pipe or a tank.

- **Call:** `def expansion_sudden(d1: float, d2: float) -> float`. The single-precision form is `expansion_sudden_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d1` | `float` | any one length unit | small pipe diameter | more than 0 |
  | `d2` | `float` | same unit | large pipe diameter | more than 0 and not less than `d1` |

- **Result:** a `float`. The loss coefficient K (no unit), for the speed in the small pipe.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: A diameter is 0 or less, `d2` is smaller than `d1`, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.expansion_sudden(0.05, 0.1):.15g}")
  ```

  Output:

  ```text
  0.5625
  ```

- **Method:** Borda-Carnot momentum balance.

### `differential_pressure`

Withdrawn: see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.

- **In plain words:** Tells you the pressure difference that a meter shows for a given flow. Use it to check what a gauge must read.

- **Call:** `def differential_pressure(meter: float, d: float, d_o: float, qm: float, rho: float, mu: float, epsilon: float) -> float`. The single-precision form is `differential_pressure_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `meter` | `float` | none | integer code: 0 orifice with corner taps, 1 orifice with flange taps, 2 orifice with D and D/2 taps, 3 ISA 1932 nozzle, 4 long radius nozzle, 5 venturi nozzle (codes 3, 4 and 5 are withdrawn, see the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md)) | 0 to 5; a whole number |
  | `d` | `float` | metres | pipe diameter | more than 0 |
  | `d_o` | `float` | metres | throat or hole diameter | more than 0 and less than `d` |
  | `qm` | `float` | kg/s | mass flow | more than 0 |
  | `rho` | `float` | kg/m^3 | fluid density before the meter | more than 0 |
  | `mu` | `float` | Pa s | dynamic viscosity | more than 0 |
  | `epsilon` | `float` | no unit | expansion factor | more than 0 and up to 1 (use 1 for a liquid) |

- **Result:** a `float`. The pressure difference in pascals (Pa).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is out of range or not finite, `d_o` is not smaller than `d`, or the coefficient function fails. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.differential_pressure(0, 0.1, 0.05, 0.563809855062128, 998.0, 1e-3, 1.0):.15g}")
  ```

  Output:

  ```text
  100
  ```

- **Method:** Solves the meter flow equation directly for the pressure difference.

### `mass_flow`

Withdrawn: see [WITHDRAWN.md](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md). The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.

- **In plain words:** Tells you how much fluid flows in a pipe when you measured the pressure difference across a meter. Use it to read a flow from a meter gauge.

- **Call:** `def mass_flow(meter: float, d: float, d_o: float, dp: float, rho: float, mu: float, epsilon: float) -> float`. The single-precision form is `mass_flow_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `meter` | `float` | none | integer code: 0 orifice with corner taps, 1 orifice with flange taps, 2 orifice with D and D/2 taps, 3 ISA 1932 nozzle, 4 long radius nozzle, 5 venturi nozzle (codes 3, 4 and 5 are withdrawn, see the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md)) | 0 to 5; a whole number |
  | `d` | `float` | metres | pipe diameter | more than 0 |
  | `d_o` | `float` | metres | throat or hole diameter | more than 0 and less than `d` |
  | `dp` | `float` | Pa | measured pressure difference | more than 0 |
  | `rho` | `float` | kg/m^3 | fluid density before the meter | more than 0 |
  | `mu` | `float` | Pa s | dynamic viscosity | more than 0 |
  | `epsilon` | `float` | no unit | expansion factor | more than 0 and up to 1 (use 1 for a liquid) |

- **Result:** a `float`. The mass flow in kilograms per second (kg/s).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is out of range or not finite, `d_o` is not smaller than `d`, the coefficient function fails, or the repeated solution does not settle in 100 steps. Correction: read `error.name` and `error.reason`, then correct that argument.
  - `NoConvergenceError` (also an `ArithmeticError`). Cause: the repeated solution does not settle in 100 steps. Correction: check that the inputs describe a real flow.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.mass_flow(0, 0.1, 0.05, 100.0, 998.0, 1e-3, 1.0):.15g}")
  ```

  Output:

  ```text
  0.563809855062128
  ```

- **Method:** Repeats a guess of the flow until the discharge coefficient and the flow agree.

### `isa_1932_nozzle_coefficient`

- **Withdrawn:** This function is withdrawn. It stays in the package, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

- **In plain words:** Tells you the discharge coefficient of an ISA 1932 nozzle. You need it to turn a pressure difference into a flow.

- **Call:** `def isa_1932_nozzle_coefficient(d: float, d_o: float, re_d: float) -> float`. The single-precision form is `isa_1932_nozzle_coefficient_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `float` | any one length unit | pipe diameter | more than 0 |
  | `d_o` | `float` | same unit | throat diameter | more than 0 and not more than `d` |
  | `re_d` | `float` | no unit | Reynolds number of the pipe flow | more than 0 |

- **Result:** a `float`. The discharge coefficient (no unit). The function does not check the range of use of the standard.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:** None. This function gives no value, so this page shows no printed number.

- **Method:** The equation of ISO 5167-3.

### `long_radius_nozzle_coefficient`

- **Withdrawn:** This function is withdrawn. It stays in the package, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

- **In plain words:** Tells you the discharge coefficient of a long radius nozzle. You need it to turn a pressure difference into a flow.

- **Call:** `def long_radius_nozzle_coefficient(d: float, d_o: float, re_d: float) -> float`. The single-precision form is `long_radius_nozzle_coefficient_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `float` | any one length unit | pipe diameter | more than 0 |
  | `d_o` | `float` | same unit | throat diameter | more than 0 and not more than `d` |
  | `re_d` | `float` | no unit | Reynolds number of the pipe flow | more than 0 |

- **Result:** a `float`. The discharge coefficient (no unit). The function does not check the range of use of the standard.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:** None. This function gives no value, so this page shows no printed number.

- **Method:** The equation of ISO 5167-3.

### `nozzle_expansibility`

- **In plain words:** Tells you the expansion factor of a gas that flows through a nozzle. The gas gets thinner as its pressure falls. This factor corrects for that.

- **Call:** `def nozzle_expansibility(d: float, d_o: float, p1: float, p2: float, kappa: float) -> float`. The single-precision form is `nozzle_expansibility_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `float` | any one length unit | pipe diameter | more than 0 |
  | `d_o` | `float` | same unit | throat diameter | more than 0 and less than `d` |
  | `p1` | `float` | any one pressure unit | pressure before the nozzle | more than 0 |
  | `p2` | `float` | same unit | pressure after the nozzle | more than 0 and not more than `p1` |
  | `kappa` | `float` | no unit | isentropic exponent of the gas | more than 1 |

- **Result:** a `float`. The expansibility factor (no unit).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: A diameter or pressure is 0 or less, `d_o` is not smaller than `d`, `p2` is larger than `p1`, `kappa` is 1 or less, or an input is not finite. It also raises an error when the result is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.nozzle_expansibility(0.1, 0.05, 200000.0, 190000.0, 1.4):.15g}")
  ```

  Output:

  ```text
  0.970563399218139
  ```

- **Method:** The formula of ISO 5167-3.

### `venturi_nozzle_coefficient`

- **Withdrawn:** This function is withdrawn. It stays in the package, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

- **In plain words:** Tells you the discharge coefficient of a venturi nozzle. It does not depend on the Reynolds number, so it takes no flow input.

- **Call:** `def venturi_nozzle_coefficient(d: float, d_o: float) -> float`. The single-precision form is `venturi_nozzle_coefficient_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `float` | any one length unit | pipe diameter | more than 0 |
  | `d_o` | `float` | same unit | throat diameter | more than 0 and less than `d` |

- **Result:** a `float`. The discharge coefficient (no unit). The function does not check the range of use of the standard.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:** None. This function gives no value, so this page shows no printed number.

- **Method:** The equation of ISO 5167-3.

### `orifice_coefficient`

- **In plain words:** Tells you the discharge coefficient of an orifice plate. It tells you how much of the ideal flow really passes. You need it to turn a pressure difference into a flow.

- **Call:** `def orifice_coefficient(d: float, d_o: float, re_d: float, taps: float) -> float`. The single-precision form is `orifice_coefficient_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `float` | metres | pipe diameter | more than 0 |
  | `d_o` | `float` | metres | hole diameter | more than 0 and less than `d` |
  | `re_d` | `float` | no unit | Reynolds number of the pipe flow | more than 0 |
  | `taps` | `float` | none | integer code: 0 corner taps, 1 flange taps, 2 D and D/2 taps | 0 to 2; a whole number |

- **Result:** a `float`. The discharge coefficient (no unit).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: A diameter is 0 or less, `d_o` is not smaller than `d`, `re_d` is 0 or less, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.orifice_coefficient(0.1, 0.05, 1e5, 0):.15g}")
  ```

  Output:

  ```text
  0.606873163264967
  ```

- **Method:** The Reader-Harris/Gallagher equation of ISO 5167-2.

### `orifice_coefficient_from_loss`

- **In plain words:** Tells you the discharge coefficient of an orifice when you know its loss coefficient K. It is the reverse of `orifice_loss_coefficient`.

- **Call:** `def orifice_coefficient_from_loss(d: float, d_o: float, k: float) -> float`. The single-precision form is `orifice_coefficient_from_loss_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `float` | any one length unit | pipe diameter | more than 0 |
  | `d_o` | `float` | same unit | hole diameter | more than 0 and less than `d` |
  | `k` | `float` | no unit | loss coefficient | more than 0 |

- **Result:** a `float`. The discharge coefficient (no unit).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: A diameter or `k` is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.orifice_coefficient_from_loss(0.1, 0.05, 3.0):.15g}")
  ```

  Output:

  ```text
  1.52332139605822
  ```

- **Method:** Solves the loss formula of the orifice for the coefficient.

### `orifice_expansibility`

- **In plain words:** Tells you the expansion factor of a gas that flows through an orifice plate. The gas gets thinner as its pressure falls. This factor corrects for that.

- **Call:** `def orifice_expansibility(d: float, d_o: float, p1: float, p2: float, kappa: float) -> float`. The single-precision form is `orifice_expansibility_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `float` | any one length unit | pipe diameter | more than 0 |
  | `d_o` | `float` | same unit | hole diameter | more than 0 and not more than `d` |
  | `p1` | `float` | any one pressure unit | pressure before the plate | more than 0 |
  | `p2` | `float` | same unit | pressure after the plate | more than 0 and not more than `p1` |
  | `kappa` | `float` | no unit | isentropic exponent of the gas | more than 0 |

- **Result:** a `float`. The expansibility factor (no unit).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: A diameter or pressure is 0 or less, `d_o` is larger than `d`, `p2` is larger than `p1`, `kappa` is 0 or less, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.orifice_expansibility(0.1, 0.05, 200000.0, 190000.0, 1.4):.15g}")
  ```

  Output:

  ```text
  0.986666478738554
  ```

- **Method:** The formula of ISO 5167-2.

### `orifice_loss_coefficient`

- **In plain words:** Tells you the loss coefficient K of an orifice plate. You need it to add the plate to a pipe loss sum.

- **Call:** `def orifice_loss_coefficient(d: float, d_o: float, c: float) -> float`. The single-precision form is `orifice_loss_coefficient_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `float` | any one length unit | pipe diameter | more than 0 |
  | `d_o` | `float` | same unit | hole diameter | more than 0 and not more than `d` |
  | `c` | `float` | no unit | discharge coefficient | more than 0 |

- **Result:** a `float`. The loss coefficient K (no unit), for the speed in the pipe.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: A diameter or `c` is 0 or less, `d_o` is larger than `d`, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.orifice_loss_coefficient(0.1, 0.05, 0.6):.15g}")
  ```

  Output:

  ```text
  30.6027213718231
  ```

- **Method:** The formula of ISO 5167-2.

### `orifice_pressure_loss`

- **In plain words:** Tells you how much pressure the orifice plate takes from the flow for good. This differs from the pressure difference that you measure across it.

- **Call:** `def orifice_pressure_loss(d: float, d_o: float, c: float, dp: float) -> float`. The single-precision form is `orifice_pressure_loss_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `float` | metres | pipe diameter | more than 0 |
  | `d_o` | `float` | metres | hole diameter | more than 0 and not more than `d` |
  | `c` | `float` | no unit | discharge coefficient | more than 0 |
  | `dp` | `float` | Pa | measured pressure difference | 0 or more |

- **Result:** a `float`. The permanent pressure loss in pascals (Pa).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: A diameter or `c` is 0 or less, `d_o` is larger than `d`, `dp` is below 0, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.orifice_pressure_loss(0.1, 0.05, 0.6, 10000.0):.15g}")
  ```

  Output:

  ```text
  7344.65312923753
  ```

- **Method:** The formula of ISO 5167-2.

### `orifice_quarter_circle_coefficient`

- **Withdrawn:** This function is withdrawn. It stays in the package, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

- **In plain words:** Tells you the discharge coefficient of a quarter-circle orifice, a plate with a rounded hole edge. It is made for slow, thick fluids.

- **Call:** `def orifice_quarter_circle_coefficient(d: float, d_o: float) -> float`. The single-precision form is `orifice_quarter_circle_coefficient_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `float` | metres | pipe diameter | more than 0 |
  | `d_o` | `float` | metres | hole diameter | more than 0 and less than `d` |

- **Result:** a `float`. The discharge coefficient (no unit). The function does not check the range of use.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:** None. This function gives no value, so this page shows no printed number.

- **Method:** A fit against the diameter ratio, as in ISO 15377.

### `cv_to_k`

- **In plain words:** Tells you the loss coefficient K of a valve when you know its US rating (Cv) and the pipe size. Use it to add the valve to a pipe loss sum.

- **Call:** `def cv_to_k(cv: float, d: float) -> float`. The single-precision form is `cv_to_k_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cv` | `float` | US gallons per minute at 1 psi | US flow coefficient | more than 0 |
  | `d` | `float` | metres | inside diameter of the pipe | more than 0 |

- **Result:** a `float`. The loss coefficient K (no unit).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is not a finite number (NaN or infinity), or it is outside the range above. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.cv_to_k(20.0, 0.05):.15g}")
  ```

  Output:

  ```text
  33.3906603973225
  ```

- **Method:** Uses the link between K, the pipe area and the Cv definition.

### `cv_to_kv`

- **Withdrawn:** This function is withdrawn. It stays in the package, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

- **In plain words:** Changes a US valve rating (Cv) into the metric rating (Kv). You need it when a data sheet gives Cv and your design uses Kv.

- **Call:** `def cv_to_kv(cv: float) -> float`. The single-precision form is `cv_to_kv_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cv` | `float` | US gallons per minute at 1 psi | US flow coefficient | more than 0 |

- **Result:** a `float`. The metric flow coefficient Kv, in cubic metres per hour at 1 bar.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is not a finite number (NaN or infinity), or it is outside the range above. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:** None. This function gives no value, so this page shows no printed number.

- **Method:** Multiplies by a fixed unit factor.

### `k_to_cv`

- **In plain words:** Tells you the US valve rating (Cv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a US valve data sheet.

- **Call:** `def k_to_cv(k: float, d: float) -> float`. The single-precision form is `k_to_cv_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `float` | no unit | loss coefficient | more than 0 |
  | `d` | `float` | metres | inside diameter of the pipe | more than 0 |

- **Result:** a `float`. The US flow coefficient Cv.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is not a finite number (NaN or infinity), or it is outside the range above. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:**

  ```python
  import pyrmathfluidfittings as ff

  print(f"{ff.k_to_cv(2.5, 0.05):.15g}")
  ```

  Output:

  ```text
  73.0924460089523
  ```

- **Method:** Uses the link between K, the pipe area and the Cv definition.

### `k_to_kv`

- **Withdrawn:** This function is withdrawn. It stays in the package, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

- **In plain words:** Tells you the metric valve rating (Kv) of a fitting when you know its loss coefficient K. Use it to compare a fitting with a valve data sheet.

- **Call:** `def k_to_kv(k: float, d: float) -> float`. The single-precision form is `k_to_kv_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `float` | no unit | loss coefficient | more than 0 |
  | `d` | `float` | metres | inside diameter of the pipe | more than 0 |

- **Result:** a `float`. The metric flow coefficient Kv.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is not a finite number (NaN or infinity), or it is outside the range above. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:** None. This function gives no value, so this page shows no printed number.

- **Method:** Uses the link between K, the pipe area and the Kv definition.

### `kv_to_cv`

- **Withdrawn:** This function is withdrawn. It stays in the package, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

- **In plain words:** Changes a metric valve rating (Kv) into the US rating (Cv). You need it when a data sheet gives Kv and your design uses Cv.

- **Call:** `def kv_to_cv(kv: float) -> float`. The single-precision form is `kv_to_cv_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `kv` | `float` | cubic metres per hour at 1 bar | metric flow coefficient | more than 0 |

- **Result:** a `float`. The US flow coefficient Cv.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is not a finite number (NaN or infinity), or it is outside the range above. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:** None. This function gives no value, so this page shows no printed number.

- **Method:** Divides by the same fixed unit factor.

### `kv_to_k`

- **Withdrawn:** This function is withdrawn. It stays in the package, nobody works on it, and a later version returns an error for each call. Use another function. The reason is in the [withdrawn notice](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/WITHDRAWN.md).

- **In plain words:** Tells you the loss coefficient K of a valve when you know its metric rating (Kv) and the pipe size. Use it to add the valve to a pipe loss sum.

- **Call:** `def kv_to_k(kv: float, d: float) -> float`. The single-precision form is `kv_to_k_f32`, with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `kv` | `float` | cubic metres per hour at 1 bar | metric flow coefficient | more than 0 |
  | `d` | `float` | metres | inside diameter of the pipe | more than 0 |

- **Result:** a `float`. The loss coefficient K (no unit).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: An input is not a finite number (NaN or infinity), or it is outside the range above. Correction: read `error.name` and `error.reason`, then correct that argument.

- **Example:** None. This function gives no value, so this page shows no printed number.

- **Method:** Uses the link between K, the pipe area and the Kv definition.

## Errors

A call that fails raises an exception. It returns no value. All error classes derive from `FluidFittingsError`.

| Class | Built-in base class | Cause |
|---|---|---|
| `InvalidInputError` | `ValueError` | An argument is out of range or not a finite number. |
| `NoValueError` | `ArithmeticError` | The formula has no value for these arguments. |
| `NoConvergenceError` | `ArithmeticError` | A repeated solution did not settle. |
| `NullPointerError` | none | An internal error. Report it on the issues page. |
| `PanicError` | none | An internal error. Report it on the issues page. |
| `UnknownError` | none | An internal error. Report it on the issues page. |

`LibraryNotFoundError` derives from `OSError`. The import raises it when the package cannot load its native library.

An error has these attributes: `status`, `kind`, `kind_name`, `name` (the name of the argument), `reason` (a sentence) and `position` (the place of the argument, or `None`). Some errors also have `expected`, `found`, `index`, `expected_value` and `found_value`.

```python
import pyrmathfluidfittings as ff

try:
    ff.k_to_cv(-1.0, 0.1)
except ff.InvalidInputError as error:
    print(error.kind_name, error.name, error.position)
    print(error.reason)
```

Output:

```text
invalid_input k 0
must be finite and greater than 0
```

## Number types

- Pass a Python `float` or `int` for each value argument.
- Each result is a Python `float`.
- A selector argument (`meter` or `taps`) is a whole-number code. The table of the function gives the codes.
- A function that ends in `_f32` calculates in single precision. Use it when you need to match single-precision results from another language.
- A function that ends in `_ratio` takes `int`, `fractions.Fraction` or `float` arguments. With only `int` and `Fraction` the library rounds each ratio once. With a `float` beside an `int`, the plain function runs and each `int` is checked: an `int` above 2**53 is a `ValueError`. With `numpy.float32` in all arguments, the `_f32` function runs (the package does not import numpy). A `bool` is a `TypeError`.
- A function that ends in `_i64` takes `int` arguments only. An `int` above 2**53 is an `InvalidInputError`.
- A result is always a `float`: no function here has an exact `Fraction` result.

```python
from fractions import Fraction
import pyrmathfluidfittings as ff

ff.change_k_basis_ratio(1, Fraction(1, 10), Fraction(1, 5))  # 16.0
ff.change_k_basis_i64(1, 1, 2)  # 16.0
ff.change_k_basis_f32(1.0, 0.1, 0.2)  # 16.0 (single precision)
```

These functions have no such form: `entrance_sharp` and `exit_normal` (no real parameter), and
`batch_kernel`, `expansion_sudden_batch`, `change_k_basis_batch`, `pressure_drop_batch` and
`k_from_pressure_drop_batch` (batch results are output slices; the Python binding does not have them).

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/docs/validation-report.json) has a line for each function that has reference rows, for double and for single precision, with the number of rows, the number of error rows and the largest error.

- Each result was compared with a high-precision calculation of the same formula (60 digits). A second check used 100 digits.
- 2,068 double-precision rows and 2,034 single-precision rows were also compared with values from the Python package `fluids` 1.3.1. This check is partial: some rows have no value there.
- Other checks test properties, for example round trips, limits, scaling and rising or falling results.
- The largest error against the high-precision calculation is 27.98 (double precision) and 17.93 (single precision). The unit is machine epsilon times scale, not percent.
- The Python package gives the same bits as the Rust core for every row.

These numbers compare calculations with formulas. They do not compare predictions with measurements. The library claims no measurement accuracy.

Not in this language: batch_kernel, change_k_basis_batch, expansion_sudden_batch, k_from_pressure_drop_batch, pressure_drop_batch

The batch functions are in the Rust library only.

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/CHANGELOG.md) has all notes.

- **0.1.2 (2026-12-14):** New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- **0.1.1 (2026-12-09, PyPI):** the first release of this package. It has all 32 functions in double and single precision.

## Help

Questions and faults: the [issues page](https://github.com/ricemath/ricemath-fluid-fittings/issues).
## Uncertain inputs

A function also takes an uncertain number in place of a plain number. An uncertain number is any object with a numeric `nominal` and a numeric `std_dev` (zero or more, finite), and with the `+`, `-` and `*` operators that your uncertainty package gives it. The plain call does not change. It still takes plain numbers and returns a plain `float` with the same bits as before. The package `pyrmathuncertain` is not imported unless you use it.

### Plain and uncertain calls side by side

The plain call does not change. Both calls below use the same function name and the same argument order. The uncertain call changes only the measured inputs, here `k`.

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

- The nominal result has the bits of the plain result.
- The result is built from the derivatives of the C library and the operators of your object. When two calls use one uncertain input, subtract their results and the standard deviation is that of the combined derivative, not that of two independent values.
- The function raises the error class of the binding, with the name of the input or output in `error.name`, when the C function gives an error. A bad `std_dev` (negative, infinite or NaN) raises `InvalidInputError` with `std_dev` in the message. An output that cannot be found raises `NoValueError`.
- Near a corner or an input limit, the call returns the result and issues a `NearLimitWarning` (a `UserWarning`).


## Platforms and packages

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows with Python 3.11 or later | wheels (abi3) | on PyPI |
| Other platforms that have Rust (for example FreeBSD, riscv64 or ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t | wheels built for 3.14t | built by the release workflow; not on PyPI yet |

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-fittings/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
