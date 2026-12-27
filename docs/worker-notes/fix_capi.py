"""One-time helper of the task: remove the printed numbers of withdrawn functions from docs/c-api.md."""
import re
import sys

path = sys.argv[1]
names = ["cv_to_kv", "kv_to_cv", "k_to_kv", "kv_to_k", "orifice_quarter_circle_coefficient",
         "isa_1932_nozzle_coefficient", "long_radius_nozzle_coefficient", "venturi_nozzle_coefficient"]
lines = open(path, encoding="utf-8").read().split("\n")
out = []
section = ""
skipping = False
for line in lines:
    if line.startswith("### "):
        section = line[4:].strip("` ")
    if skipping:
        if line.startswith("- **Method:**"):
            skipping = False
        else:
            continue
    if section in names and line.startswith("- **Example:**"):
        out.append("- **Example:** None. This function gives no value, so this page shows no printed number.")
        out.append("")
        skipping = True
        continue
    out.append(line)
text = "\n".join(out)
if "c-api" not in path:
    open(path, "w", encoding="utf-8").write(text)
    sys.exit(0)
text = text.replace("rm_fluidfittings_mass_flow(5, 0.1,", "rm_fluidfittings_mass_flow(0, 0.1,")
text = text.replace("rm_fluidfittings_mass_flow_f32(5, 0.1f,", "rm_fluidfittings_mass_flow_f32(0, 0.1f,")
text = text.replace("rm_fluidfittings_differential_pressure(5, 0.1,", "rm_fluidfittings_differential_pressure(0, 0.1,")
text = text.replace("rm_fluidfittings_differential_pressure_f32(5, 0.1f,", "rm_fluidfittings_differential_pressure_f32(0, 0.1f,")
for old, new in [
    ("out=0.885279479305701", "out=0.563809855062128"),
    ("f32: code=0 out=0.88528", "f32: code=0 out=0.56381"),
    ("out=103.353270515761", "out=258.977514961174"),
    ("f32: code=0 out=103.353", "f32: code=0 out=258.978"),
]:
    assert old in text, old
    text = text.replace(old, new)
open(path, "w", encoding="utf-8").write(text)
