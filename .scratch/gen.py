"""Generate the function reference page from plain-language descriptions."""

import sys
from pathlib import Path

BAD = "An input is not a finite number (NaN or infinity), or it is outside the range above."


def d(n: str, w: str) -> str:
    """Describe a positive length in any one unit."""
    return f"`{n}` (any one length unit): {w}; more than 0"


def same(n: str, w: str, extra: str = "more than 0") -> str:
    """Describe an input in the same unit as the preceding input."""
    return f"`{n}` (same unit): {w}; {extra}"


K0 = "`k` (no unit): loss coefficient; more than 0"
DM = "`d` (metres): inside diameter of the pipe; more than 0"
FD = "`fd` (no unit): Darcy friction factor that you give; 0 or more"
KOUT = "The loss coefficient K (no unit), for the speed in the small pipe."
G = []


def g(t: str, i: str, f: list[tuple[str, str, list[str], str, str, str]]) -> None:
    """Append a titled group of function descriptions."""
    G.append((t, i, f))


g(
    "Valve and flow coefficients",
    "These functions change one way of rating a valve into another way.",
    [
        (
            "cv_to_kv",
            (
                "Changes a US valve rating (Cv) into the metric rating (Kv). You need it "
                "when a data sheet gives Cv and your design uses Kv."
            ),
            ["`cv` (US gallons per minute at 1 psi): US flow coefficient; more than 0"],
            "The metric flow coefficient Kv, in cubic metres per hour at 1 bar.",
            BAD,
            "Multiplies by a fixed unit factor.",
        ),
        (
            "kv_to_cv",
            (
                "Changes a metric valve rating (Kv) into the US rating (Cv). You need it "
                "when a data sheet gives Kv and your design uses Cv."
            ),
            ["`kv` (cubic metres per hour at 1 bar): metric flow coefficient; more than 0"],
            "The US flow coefficient Cv.",
            BAD,
            "Divides by the same fixed unit factor.",
        ),
        (
            "k_to_kv",
            (
                "Tells you the metric valve rating (Kv) of a fitting when you know its loss "
                "coefficient K. Use it to compare a fitting with a valve data sheet."
            ),
            [K0, DM],
            "The metric flow coefficient Kv.",
            BAD,
            "Uses the link between K, the pipe area and the Kv definition.",
        ),
        (
            "kv_to_k",
            (
                "Tells you the loss coefficient K of a valve when you know its metric "
                "rating (Kv) and the pipe size. Use it to add the valve to a pipe loss sum."
            ),
            ["`kv` (cubic metres per hour at 1 bar): metric flow coefficient; more than 0", DM],
            "The loss coefficient K (no unit).",
            BAD,
            "Uses the link between K, the pipe area and the Kv definition.",
        ),
        (
            "k_to_cv",
            (
                "Tells you the US valve rating (Cv) of a fitting when you know its loss "
                "coefficient K. Use it to compare a fitting with a US valve data sheet."
            ),
            [K0, DM],
            "The US flow coefficient Cv.",
            BAD,
            "Uses the link between K, the pipe area and the Cv definition.",
        ),
        (
            "cv_to_k",
            (
                "Tells you the loss coefficient K of a valve when you know its US rating "
                "(Cv) and the pipe size. Use it to add the valve to a pipe loss sum."
            ),
            ["`cv` (US gallons per minute at 1 psi): US flow coefficient; more than 0", DM],
            "The loss coefficient K (no unit).",
            BAD,
            "Uses the link between K, the pipe area and the Cv definition.",
        ),
    ],
)
g(
    "Pressure drop and basis",
    (
        "These functions link a loss coefficient to a pressure drop. They also move "
        "a loss coefficient from one pipe size to another."
    ),
    [
        (
            "change_k_basis",
            (
                "Moves a loss coefficient K from one pipe size to another. You need it when "
                "K is given for one pipe and you work with the other pipe."
            ),
            [
                "`k1` (no unit): loss coefficient for the old pipe; 0 or more",
                d("d1", "old pipe diameter"),
                same("d2", "new pipe diameter"),
            ],
            "The loss coefficient K for the new pipe (no unit).",
            "`k1` is below 0, a diameter is 0 or less, or an input is not finite.",
            "Multiplies K by the fourth power of the diameter ratio.",
        ),
        (
            "pressure_drop",
            (
                "Tells you how much pressure a fitting takes from the flow. Use it when you "
                "know K, the fluid density and the speed."
            ),
            [
                "`k` (no unit): loss coefficient; 0 or more",
                "`rho` (kg/m^3): fluid density; more than 0",
                "`v` (m/s): fluid speed in the pipe; any finite number",
            ],
            "The pressure drop in pascals (Pa).",
            "`k` is below 0, `rho` is 0 or less, or an input is not finite.",
            "Half of K times density times speed squared.",
        ),
        (
            "k_from_pressure_drop",
            (
                "Tells you the loss coefficient K of a fitting from a pressure drop that "
                "you measured. Use it to turn a test result into a K value."
            ),
            [
                "`dp` (Pa): measured pressure drop; 0 or more",
                "`rho` (kg/m^3): fluid density; more than 0",
                "`v` (m/s): fluid speed; not 0",
            ],
            "The loss coefficient K (no unit).",
            "`dp` is below 0, `rho` is 0 or less, `v` is 0, or an input is not finite.",
            "Twice the pressure drop divided by density times speed squared.",
        ),
    ],
)
g(
    "Sudden and gradual changes of pipe size",
    (
        "These functions give the loss coefficient K when a pipe gets wider or "
        "narrower. Each K refers to the speed in the pipe that the function names."
    ),
    [
        (
            "expansion_sudden",
            (
                "Tells you the loss when a pipe gets wider in one step. You need it when a "
                "small pipe ends in a large pipe or a tank."
            ),
            [
                d("d1", "small pipe diameter"),
                same("d2", "large pipe diameter", "more than 0 and not less than `d1`"),
            ],
            "The loss coefficient K (no unit), for the speed in the small pipe.",
            "A diameter is 0 or less, `d2` is smaller than `d1`, or an input is not finite.",
            "Borda-Carnot momentum balance.",
        ),
        (
            "contraction_sudden",
            (
                "Tells you the loss when a pipe gets narrower in one step. You need it when "
                "a large pipe or a tank feeds a small pipe."
            ),
            [
                d("d1", "large pipe diameter"),
                same("d2", "small pipe diameter", "more than 0 and not more than `d1`"),
            ],
            KOUT,
            "A diameter is 0 or less, `d2` is larger than `d1`, or an input is not finite.",
            "A curve fit of the loss against the diameter ratio.",
        ),
        (
            "contraction_rounded",
            (
                "Tells you the loss when a pipe gets narrower and the edge is rounded. A "
                "rounded edge gives a lower loss than a sharp edge."
            ),
            [
                d("d1", "large pipe diameter"),
                same("d2", "small pipe diameter", "more than 0 and not more than `d1`"),
                same("rc", "radius of the rounded edge", "from 0 to `d2`"),
            ],
            KOUT,
            (
                "A diameter is 0 or less, `d2` is larger than `d1`, `rc` is below 0 or "
                "above `d2`, or an input is not finite."
            ),
            "A curve fit against the diameter ratio and the edge radius.",
        ),
        (
            "contraction_conical",
            (
                "Tells you the loss in a tapered reducer, where a pipe narrows along a "
                "cone. You need it for a standard reducer fitting."
            ),
            [
                d("d1", "large pipe diameter"),
                same("d2", "small pipe diameter", "more than 0 and not more than `d1`"),
                "`angle` (degrees): full angle of the cone; more than 0 and up to 180",
                FD,
            ],
            KOUT,
            (
                "A diameter is 0 or less, `d2` is larger than `d1`, `angle` is outside its "
                "range, `fd` is below 0, or an input is not finite."
            ),
            "A curve fit that uses the cone angle and the friction factor.",
        ),
        (
            "contraction_beveled",
            (
                "Tells you the loss when a pipe narrows through a short bevel (a sloped "
                "cut). You need it when the step has a sloped edge."
            ),
            [
                d("d1", "large pipe diameter"),
                same("d2", "small pipe diameter", "more than 0 and not more than `d1`"),
                same("l", "length of the bevel", "0 or more"),
                "`angle` (degrees): full angle of the bevel; more than 0 and below 180",
            ],
            KOUT + " It is 0 when `d1` equals `d2`.",
            (
                "A diameter is 0 or less, `d2` is larger than `d1`, `l` is below 0, `angle` "
                "is outside its range, or an input is not finite."
            ),
            "A curve fit that uses the bevel length and angle.",
        ),
        (
            "diffuser_conical",
            (
                "Tells you the loss in a cone that makes a pipe wider along its length. You "
                "need it to size a gradual widening."
            ),
            [
                d("d1", "small pipe diameter"),
                same("d2", "large pipe diameter", "more than 0 and not less than `d1`"),
                "`angle` (degrees): full angle of the cone; more than 0 and up to 180",
                FD,
            ],
            KOUT,
            (
                "A diameter is 0 or less, `d2` is smaller than `d1`, `angle` is outside its "
                "range, `fd` is below 0, or an input is not finite."
            ),
            "A curve fit with one branch for small angles and one for large angles.",
        ),
        (
            "diffuser_curved",
            (
                "Tells you the loss in a widening pipe with curved walls. You need it when "
                "the change is smooth and not a straight cone."
            ),
            [
                d("d1", "small pipe diameter"),
                same("d2", "large pipe diameter", "more than 0 and not less than `d1`"),
                same("l", "length of the widening", "0 or more"),
            ],
            KOUT,
            (
                "A diameter is 0 or less, `d2` is smaller than `d1`, `l` is below 0, or an "
                "input is not finite."
            ),
            "A curve fit against the diameter ratio and the length.",
        ),
        (
            "diffuser_pipe_reducer",
            (
                "Tells you the loss in a pipe reducer that is used backwards, so that the "
                "flow goes from the small end to the large end."
            ),
            [
                d("d1", "small pipe diameter"),
                same("d2", "large pipe diameter", "more than `d1`"),
                same("l", "length of the reducer", "more than 0"),
                "`fd1` (no unit): Darcy friction factor at the small end; 0 or more",
                "`fd2` (no unit): Darcy friction factor at the large end; 0 or more",
            ],
            KOUT,
            (
                "A diameter is 0 or less, `d1` is not smaller than `d2`, `l` is 0 or less, "
                "a friction factor is below 0, or an input is not finite."
            ),
            "A curve fit that uses the diameter ratio, the length and the two friction factors.",
        ),
    ],
)
g(
    "Pipe entrances and exits",
    (
        "These functions give the loss coefficient K where a fluid enters a pipe "
        "from a tank or leaves a pipe into a tank."
    ),
    [
        (
            "entrance_sharp",
            (
                "Tells you the loss when a fluid enters a pipe through a sharp square edge. "
                "It takes no input, because the loss has one fixed value."
            ),
            ["No input."],
            "The loss coefficient K (no unit). It is 0.5.",
            "It does not fail.",
            "Returns the fixed value for a sharp-edged entrance.",
        ),
        (
            "entrance_rounded",
            (
                "Tells you the loss when a fluid enters a pipe through a rounded edge. "
                "Rounding the edge lowers the loss."
            ),
            [
                d("d", "pipe diameter"),
                same(
                    "rc",
                    "radius of the rounded edge",
                    "0 or more; a radius larger than `d` gives the value 0.03",
                ),
            ],
            "The loss coefficient K (no unit).",
            "`d` is 0 or less, `rc` is below 0, or an input is not finite.",
            "A curve fit against the radius divided by the diameter.",
        ),
        (
            "entrance_angled",
            (
                "Tells you the loss when a fluid enters a pipe through a cut that is not "
                "square to the pipe. You need it for an entrance that is cut at a slant."
            ),
            ["`angle` (degrees): angle of the cut; more than 0 and up to 90"],
            "The loss coefficient K (no unit).",
            "`angle` is 0 or less, above 90, or not finite.",
            "A formula that uses the cosine of the angle.",
        ),
        (
            "entrance_beveled",
            (
                "Tells you the loss when a fluid enters a pipe through a bevelled edge (a "
                "sloped cut on the wall)."
            ),
            [
                d("d", "pipe diameter"),
                same("l", "length of the bevel", "0 or more"),
                "`angle` (degrees): angle of the bevel; from 0 to 90",
            ],
            "The loss coefficient K (no unit).",
            (
                "`d` is 0 or less, `l` is below 0, `angle` is outside 0 to 90, or an input "
                "is not finite."
            ),
            "A curve fit that uses the bevel length, the pipe diameter and the angle.",
        ),
        (
            "entrance_beveled_orifice",
            (
                "Tells you the loss when a fluid enters through a bevelled hole in a plate, "
                "such as an orifice plate with a cut edge."
            ),
            [
                d("d", "pipe diameter"),
                same("d_o", "hole diameter", "more than 0 and not more than `d`"),
                same("l", "length of the bevel", "0 or more"),
                "`angle` (degrees): angle of the bevel; from 0 to 90",
            ],
            "The loss coefficient K (no unit).",
            (
                "A diameter is 0 or less, `d_o` is larger than `d`, `l` is below 0, `angle` "
                "is outside 0 to 90, or an input is not finite."
            ),
            "A curve fit that uses the diameter ratio, the bevel length and the angle.",
        ),
        (
            "entrance_distance",
            (
                "Tells you the loss when a pipe sticks into a tank, so that its end is "
                "inside the wall. You need it for a pipe that is not flush with the tank "
                "wall."
            ),
            [
                d("d", "pipe diameter"),
                same("t", "distance that the pipe sticks into the tank", "0 or more"),
            ],
            "The loss coefficient K (no unit).",
            "`d` is 0 or less, `t` is below 0, or an input is not finite.",
            "A curve fit against the distance divided by the diameter.",
        ),
        (
            "exit_normal",
            (
                "Tells you the loss when a fluid leaves a pipe into a large tank. It takes "
                "no input, because the loss has one fixed value."
            ),
            ["No input."],
            "The loss coefficient K (no unit). It is 1.",
            "It does not fail.",
            "Returns the fixed value for an exit into a large space.",
        ),
    ],
)
g(
    "Pipe bends",
    "These functions give the loss coefficient K of a bend, for the speed in the pipe.",
    [
        (
            "bend_rounded",
            (
                "Tells you the loss in a smooth bend. You need it to add an elbow or a "
                "curved pipe to a loss sum."
            ),
            [
                d("d", "pipe diameter"),
                same("rc", "radius of the bend", "more than 0"),
                "`angle` (degrees): turn angle of the bend; more than 0 and up to 180",
                FD,
            ],
            "The loss coefficient K (no unit).",
            (
                "`d` or `rc` is 0 or less, `angle` is outside its range, `fd` is below 0, "
                "or an input is not finite."
            ),
            "A curve fit that uses the radius, the angle and the friction factor.",
        ),
        (
            "bend_miter",
            (
                "Tells you the loss in a miter bend, which is a sharp corner made of two "
                "cut pipes joined together."
            ),
            ["`angle` (degrees): turn angle of the bend; more than 0 and up to 180"],
            "The loss coefficient K (no unit).",
            "`angle` is outside its range or not finite.",
            "A curve fit against the angle.",
        ),
    ],
)
TH = same("d_o", "hole diameter", "more than 0 and less than `d`")
g(
    "Orifice plates",
    (
        "An orifice plate is a flat plate with a round hole. You fit it in a pipe "
        "to measure flow. These functions give its coefficients."
    ),
    [
        (
            "orifice_coefficient",
            (
                "Tells you the discharge coefficient of an orifice plate. It tells you how "
                "much of the ideal flow really passes. You need it to turn a pressure "
                "difference into a flow."
            ),
            [
                "`d` (metres): pipe diameter; more than 0",
                "`d_o` (metres): hole diameter; more than 0 and less than `d`",
                "`re_d` (no unit): Reynolds number of the pipe flow; more than 0",
                "`taps`: where the pressure taps are (`Corner`, `Flange` or `DAndHalfD`)",
            ],
            "The discharge coefficient (no unit).",
            (
                "A diameter is 0 or less, `d_o` is not smaller than `d`, `re_d` is 0 or "
                "less, or an input is not finite."
            ),
            "The Reader-Harris/Gallagher equation of ISO 5167-2.",
        ),
        (
            "orifice_expansibility",
            (
                "Tells you the expansion factor of a gas that flows through an orifice "
                "plate. The gas gets thinner as its pressure falls. This factor corrects "
                "for that."
            ),
            [
                d("d", "pipe diameter"),
                same("d_o", "hole diameter", "more than 0 and not more than `d`"),
                "`p1` (any one pressure unit): pressure before the plate; more than 0",
                same("p2", "pressure after the plate", "more than 0 and not more than `p1`"),
                "`kappa` (no unit): isentropic exponent of the gas; more than 0",
            ],
            "The expansibility factor (no unit).",
            (
                "A diameter or pressure is 0 or less, `d_o` is larger than `d`, `p2` is "
                "larger than `p1`, `kappa` is 0 or less, or an input is not finite."
            ),
            "The formula of ISO 5167-2.",
        ),
        (
            "orifice_pressure_loss",
            (
                "Tells you how much pressure the orifice plate takes from the flow for "
                "good. This differs from the pressure difference that you measure across it."
            ),
            [
                "`d` (metres): pipe diameter; more than 0",
                "`d_o` (metres): hole diameter; more than 0 and not more than `d`",
                "`c` (no unit): discharge coefficient; more than 0",
                "`dp` (Pa): measured pressure difference; 0 or more",
            ],
            "The permanent pressure loss in pascals (Pa).",
            (
                "A diameter or `c` is 0 or less, `d_o` is larger than `d`, `dp` is below 0, "
                "or an input is not finite."
            ),
            "The formula of ISO 5167-2.",
        ),
        (
            "orifice_loss_coefficient",
            (
                "Tells you the loss coefficient K of an orifice plate. You need it to add "
                "the plate to a pipe loss sum."
            ),
            [
                d("d", "pipe diameter"),
                same("d_o", "hole diameter", "more than 0 and not more than `d`"),
                "`c` (no unit): discharge coefficient; more than 0",
            ],
            "The loss coefficient K (no unit), for the speed in the pipe.",
            (
                "A diameter or `c` is 0 or less, `d_o` is larger than `d`, or an input is "
                "not finite."
            ),
            "The formula of ISO 5167-2.",
        ),
        (
            "orifice_quarter_circle_coefficient",
            (
                "Tells you the discharge coefficient of a quarter-circle orifice, a plate "
                "with a rounded hole edge. It is made for slow, thick fluids."
            ),
            [
                "`d` (metres): pipe diameter; more than 0",
                "`d_o` (metres): hole diameter; more than 0 and less than `d`",
            ],
            "The discharge coefficient (no unit). The function does not check the range of use.",
            "A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite.",
            "A fit against the diameter ratio, as in ISO 15377.",
        ),
        (
            "orifice_coefficient_from_loss",
            (
                "Tells you the discharge coefficient of an orifice when you know its loss "
                "coefficient K. It is the reverse of `orifice_loss_coefficient`."
            ),
            [d("d", "pipe diameter"), TH, "`k` (no unit): loss coefficient; more than 0"],
            "The discharge coefficient (no unit).",
            (
                "A diameter or `k` is 0 or less, `d_o` is not smaller than `d`, or an input "
                "is not finite."
            ),
            "Solves the loss formula of the orifice for the coefficient.",
        ),
    ],
)
NR = (
    "The discharge coefficient (no unit). The function does not check the range "
    "of use of the standard."
)
g(
    "Nozzles and venturi nozzles",
    (
        "A nozzle is a smooth, shaped throat that you fit in a pipe to measure "
        "flow. These functions give its coefficients."
    ),
    [
        (
            "isa_1932_nozzle_coefficient",
            (
                "Tells you the discharge coefficient of an ISA 1932 nozzle. You need it to "
                "turn a pressure difference into a flow."
            ),
            [
                d("d", "pipe diameter"),
                same("d_o", "throat diameter", "more than 0 and not more than `d`"),
                "`re_d` (no unit): Reynolds number of the pipe flow; more than 0",
            ],
            NR,
            (
                "A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input "
                "is not finite."
            ),
            "The equation of ISO 5167-3.",
        ),
        (
            "long_radius_nozzle_coefficient",
            (
                "Tells you the discharge coefficient of a long radius nozzle. You need it "
                "to turn a pressure difference into a flow."
            ),
            [
                d("d", "pipe diameter"),
                same("d_o", "throat diameter", "more than 0 and not more than `d`"),
                "`re_d` (no unit): Reynolds number of the pipe flow; more than 0",
            ],
            NR,
            (
                "A diameter or `re_d` is 0 or less, `d_o` is larger than `d`, or an input "
                "is not finite."
            ),
            "The equation of ISO 5167-3.",
        ),
        (
            "venturi_nozzle_coefficient",
            (
                "Tells you the discharge coefficient of a venturi nozzle. It does not "
                "depend on the Reynolds number, so it takes no flow input."
            ),
            [
                d("d", "pipe diameter"),
                same("d_o", "throat diameter", "more than 0 and less than `d`"),
            ],
            NR,
            "A diameter is 0 or less, `d_o` is not smaller than `d`, or an input is not finite.",
            "The equation of ISO 5167-3.",
        ),
        (
            "nozzle_expansibility",
            (
                "Tells you the expansion factor of a gas that flows through a nozzle. The "
                "gas gets thinner as its pressure falls. This factor corrects for that."
            ),
            [
                d("d", "pipe diameter"),
                same("d_o", "throat diameter", "more than 0 and less than `d`"),
                "`p1` (any one pressure unit): pressure before the nozzle; more than 0",
                same("p2", "pressure after the nozzle", "more than 0 and not more than `p1`"),
                "`kappa` (no unit): isentropic exponent of the gas; more than 1",
            ],
            "The expansibility factor (no unit).",
            (
                "A diameter or pressure is 0 or less, `d_o` is not smaller than `d`, `p2` "
                "is larger than `p1`, `kappa` is 1 or less, or an input is not finite. It "
                "also fails when the result is not finite."
            ),
            "The formula of ISO 5167-3.",
        ),
    ],
)
FI = [
    "`meter`: the kind of meter",
    "`d` (metres): pipe diameter; more than 0",
    "`d_o` (metres): throat or hole diameter; more than 0 and less than `d`",
]
FT = [
    "`rho` (kg/m^3): fluid density before the meter; more than 0",
    "`mu` (Pa s): dynamic viscosity; more than 0",
    "`epsilon` (no unit): expansion factor; more than 0 and up to 1 (use 1 for a liquid)",
]
g(
    "Flow through a meter",
    (
        "These functions link the flow in a pipe to the pressure difference across "
        "a meter. A meter is an orifice plate or a nozzle. You choose it with "
        "`Meter` (`Orifice(taps)`, `Isa1932Nozzle`, `LongRadiusNozzle` or "
        "`VenturiNozzle`)."
    ),
    [
        (
            "mass_flow",
            (
                "Tells you how much fluid flows in a pipe when you measured the pressure "
                "difference across a meter. Use it to read a flow from a meter gauge."
            ),
            [*FI, "`dp` (Pa): measured pressure difference; more than 0", *FT],
            "The mass flow in kilograms per second (kg/s).",
            (
                "An input is out of range or not finite, `d_o` is not smaller than `d`, the "
                "coefficient function fails, or the repeated solution does not settle in "
                "100 steps."
            ),
            "Repeats a guess of the flow until the discharge coefficient and the flow agree.",
        ),
        (
            "differential_pressure",
            (
                "Tells you the pressure difference that a meter shows for a given flow. Use "
                "it to check what a gauge must read."
            ),
            [*FI, "`qm` (kg/s): mass flow; more than 0", *FT],
            "The pressure difference in pascals (Pa).",
            (
                "An input is out of range or not finite, `d_o` is not smaller than `d`, or "
                "the coefficient function fails."
            ),
            "Solves the meter flow equation directly for the pressure difference.",
        ),
    ],
)
with Path(sys.argv[2]).open() as source:
    head = source.read()
out = [head]
for t, i, f in G:
    out.append(f"## {t}\n\n{i}\n")
    for n, p, ins, res, fl, me in f:
        out.append(
            f"### {n}\n\n**In plain words:** {p}\n\n**Inputs:**\n"
            + "\n".join("- " + x for x in ins)
            + f"\n\n**Result:** {res}\n\n**It fails when:** {fl}\n\n**Method:** {me}\n"
        )
with Path(sys.argv[1]).open("w") as destination:
    destination.write("\n".join(out))
print(sum(len(f) for _, _, f in G))
