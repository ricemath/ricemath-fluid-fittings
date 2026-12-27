"""One-time helper of the task: replace the example of each withdrawn function by one line."""
import re
import sys

base = ["cv_to_kv", "kv_to_cv", "k_to_kv", "kv_to_k", "orifice_quarter_circle_coefficient",
        "isa_1932_nozzle_coefficient", "long_radius_nozzle_coefficient", "venturi_nozzle_coefficient"]
variants = []
for n in base:
    camel = "".join(p[:1].upper() + p[1:] for p in n.split("_"))
    variants += [n, camel, camel[:1].lower() + camel[1:], n.upper()]


def named(text):
    return any(re.search(r"(?<![A-Za-z0-9_])" + v + r"(?![A-Za-z0-9_])", text) for v in variants)


for path in sys.argv[1:]:
    lines = open(path, encoding="utf-8").read().split("\n")
    out = []
    hit = False
    skipping = False
    fenced = False
    for line in lines:
        if line.startswith("```"):
            fenced = not fenced
        if not fenced and re.match(r"#{2,4} ", line):
            hit = named(line)
            skipping = False
        if skipping:
            if re.match(r"(- )?\*\*(Method|Sources)", line) or (not fenced and line.startswith("#")):
                skipping = False
            else:
                continue
        if hit and re.match(r"(- )?\*\*Example", line):
            out.append("- **Example:** None. This function gives no value, so this page shows no printed number.")
            out.append("")
            skipping = True
            continue
        out.append(line)
    open(path, "w", encoding="utf-8").write("\n".join(out))
