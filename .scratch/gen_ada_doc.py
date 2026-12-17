"""Write docs/ada.md from docs/pages/functions.md and the Ada specs (one-off helper)."""

import re
import sys
from importlib import import_module
from pathlib import Path

ROOT = Path(sys.argv[1])
FUNCS = (ROOT / "docs/pages/functions.md").read_text()
# check_pages lives in tools/; import_module avoids a module import after this path edit.
sys.path.insert(0, str(ROOT / "tools"))
cp = import_module("check_pages")

REPO = "https://github.com/ricemath/ricemath-fluid-fittings"
MODULES = {
    "Valve": ["cv_to_kv", "kv_to_cv", "k_to_kv", "kv_to_k", "k_to_cv", "cv_to_k"],
    "Basis": ["change_k_basis", "pressure_drop", "k_from_pressure_drop"],
    "Expansion": ["expansion_sudden"],
    "Contraction": [
        "contraction_sudden", "contraction_rounded", "contraction_conical",
        "contraction_beveled",
    ],
    "Diffuser": ["diffuser_conical", "diffuser_curved", "diffuser_pipe_reducer"],
    "Entrance": [
        "entrance_sharp", "entrance_rounded", "entrance_angled",
        "entrance_beveled", "entrance_beveled_orifice", "entrance_distance",
        "exit_normal",
    ],
    "Bend": ["bend_rounded", "bend_miter"],
    "Orifice_Plate": [
        "orifice_coefficient", "orifice_expansibility", "orifice_pressure_loss",
        "orifice_loss_coefficient", "orifice_quarter_circle_coefficient",
        "orifice_coefficient_from_loss",
    ],
    "Nozzle": [
        "isa_1932_nozzle_coefficient", "long_radius_nozzle_coefficient",
        "venturi_nozzle_coefficient", "nozzle_expansibility",
    ],
    "Flow": ["mass_flow", "differential_pressure"],
}
GROUPS = [
    ("Valve and flow coefficients", ["Valve", "Basis"]),
    ("Sudden and gradual changes of pipe size", ["Expansion", "Contraction", "Diffuser"]),
    ("Pipe entrances, exits and bends", ["Entrance", "Bend"]),
    ("Meters", ["Orifice_Plate", "Nozzle", "Flow"]),
]
ARG = {
    "cv": "10.0", "kv": "8.0", "k": "0.5", "d": "0.1", "d1": "0.1", "d2": "0.05",
    "d_o": "0.05", "rc": "0.02", "angle": "30.0", "fd": "0.02", "fd1": "0.02",
    "fd2": "0.02", "l": "0.05", "t": "0.01", "c": "0.6", "dp": "5000.0",
    "rho": "998.0", "mu": "0.001", "v": "2.0", "re_d": "100_000.0",
    "qm": "1.0", "expansibility": "1.0", "instrument": "Gauge", "taps": "Flange",
    "p1": "200_000.0", "p2": "190_000.0", "kappa": "1.4", "beta": "0.5",
}
OVERRIDE = {
    "Expansion_Sudden": "0.05, 0.1",
    "Diffuser_Conical": "0.05, 0.1, 10.0, 0.02",
    "Diffuser_Curved": "0.05, 0.1, 0.3",
    "Diffuser_Pipe_Reducer": "0.05, 0.1, 0.3, 0.02, 0.02",
    "Contraction_Beveled": "0.1, 0.05, 0.03, 30.0",
    "Bend_Rounded": "0.1, 0.2, 90.0, 0.02",
    "Bend_Miter": "45.0",
    "Entrance_Rounded": "0.1, 0.02",
    "Entrance_Beveled": "0.1, 0.03, 30.0",
    "Entrance_Beveled_Orifice": "0.1, 0.05, 0.03, 30.0",
    "Entrance_Angled": "30.0",
    "Change_K_Basis": "0.5, 0.05, 0.1",
    "K_To_Kv": "0.5, 0.1",
    "Kv_To_K": "80.0, 0.1",
    "K_To_Cv": "0.5, 0.1",
    "Cv_To_K": "90.0, 0.1",
    "Orifice_Coefficient_From_Loss": "0.1, 0.05, 5.0",
    "Mass_Flow": "Gauge, 0.1, 0.05, 20_000.0, 998.0, 0.001, 1.0",
    "Differential_Pressure": "Gauge, 0.1, 0.05, 2.0, 998.0, 0.001, 1.0",
}
PARAM = {"epsilon": "Expansibility", "meter": "Instrument"}


def ada_name(snake: str) -> str:
    """Return the Ada name of a snake_case identifier."""
    return "_".join(p.capitalize() for p in snake.split("_"))


def field(body: str, label: str) -> str:
    """Return the text of one labeled field in a function section."""
    m = re.search(rf"\*\*{label}:\*\*[ \t]*(.*?)(?=\n\*\*|\Z)", body, re.DOTALL)
    assert m, (label, body[:80])
    return m.group(1).strip()


def signature(module: str, name: str) -> str:
    """Return the one-line Ada declaration of a function."""
    path = ROOT / f"ada/src/ricemath_fluid_fittings-{module.lower()}.ads"
    m = re.search(rf"^   function {name}\b.*?;", path.read_text(), re.DOTALL | re.MULTILINE)
    assert m, name
    return " ".join(m.group(0).split())


def params(sig: str) -> list[str]:
    """Return the parameter names of an Ada function declaration."""
    m = re.search(r"\((.*)\)\s*return", sig)
    names: list[str] = []
    for part in (m.group(1).split(";") if m else []):
        names += [n.strip() for n in part.split(":")[0].split(",")]
    return names


def example(module: str, snake: str, sig: str) -> str:
    """Return one Ada example statement for a function."""
    name = ada_name(snake)
    pkg = f"{module}_64"
    if "return Real;" in sig:
        return f"Loss : constant Long_Float := {pkg}.{name};"
    args = OVERRIDE.get(name) or ", ".join(ARG[p.lower()] for p in params(sig))
    return f"Result : constant {pkg}.N.Result := {pkg}.{name} ({args});"


def ada_param(p: str) -> str:
    """Return the Ada name of one parameter."""
    return PARAM.get(p) or "_".join(x.capitalize() for x in p.split("_"))


def render(module: str, snake: str, secs: dict[str, str]) -> str:
    """Return the documentation section for one Ada function."""
    body = secs[cp.norm(snake)]
    sig = signature(module, ada_name(snake))
    parts = [f"### {ada_name(snake)}", "", f"**In plain words:** {cp.plain_words(body)}", ""]
    parts += [f"**Package:** `Ricemath_Fluid_Fittings.{module}`", ""]
    parts += ["**Ada call:**", "", "```ada", sig, "```", ""]
    if "**Inputs:**" in body:
        lines = [
            re.sub(r"^- `(\w+)`", lambda m: f"- `{ada_param(m.group(1))}`", ln)
            for ln in field(body, "Inputs").splitlines()
        ]
        parts += ["**Inputs:**", *lines, ""]
    else:
        parts += ["**Inputs:** none.", ""]
    parts += [f"**Result:** {field(body, 'Result')}", ""]
    if "return Real;" in sig:
        parts += ["It returns a `Real`, not a `Result`.", ""]
    if "**It fails when:**" in body:
        parts += [f"**It fails when:** {field(body, 'It fails when')}", ""]
    else:
        parts += ["**It fails when:** it never fails.", ""]
    parts += ["**Example:**", "", "```ada", example(module, snake, sig), "```", ""]
    return "\n".join(parts)


def main() -> None:
    """Write docs/ada.md from the pages and the Ada specifications."""
    secs = cp.sections(FUNCS)
    guide = (ROOT / "ada/examples/guide.adb").read_text().rstrip("\n")
    exp_file = ROOT / ".scratch/ada_expected.txt"
    expected = exp_file.read_text().rstrip("\n") if exp_file.exists() else "TO BE FILLED"
    tpl = (ROOT / ".scratch/ada_head.md").read_text()
    head = tpl.replace("@LANGUAGES@", cp.LANGUAGES).replace("@GUIDE@", guide)
    head = head.replace("@EXPECTED@", expected).replace("@REPO@", REPO)
    body = []
    for title, mods in GROUPS:
        body.append(f"**{title}**\n")
        body += [render(m, s, secs) for m in mods for s in MODULES[m]]
    tail = (ROOT / ".scratch/ada_tail.md").read_text().replace("@FOOTER@", cp.FOOTER)
    (ROOT / "docs/ada.md").write_text(head + "\n".join(body) + "\n" + tail)


main()
