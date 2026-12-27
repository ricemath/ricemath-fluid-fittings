"""One-time helper of the task: add the Withdrawn marker to rows and sections of the language pages."""
import os
import re
import sys

ROOT = sys.argv[1]
PAGES = sys.argv[2:]
METERS = ["Isa1932Nozzle", "LongRadiusNozzle", "VenturiNozzle"]


def names():
    out = []
    for line in open(os.path.join(ROOT, "docs/withdrawn.txt"), encoding="utf-8"):
        n = line.split("\t")[0]
        if n and not n.startswith("#") and "[" not in n and not n.endswith(("_u", "_propagate")):
            out.append(n)
    spelled = []
    for n in out:
        camel = "".join(p[:1].upper() + p[1:] for p in n.split("_"))
        spelled += [camel, camel[:1].lower() + camel[1:], n.upper()]
    return out + spelled + METERS


def has_word(text, name):
    return re.search(r"(?<![A-Za-z0-9_])" + re.escape(name) + r"(?![A-Za-z0-9_])", text) is not None


def link_for(page):
    depth = page.count("/")
    base = "docs/WITHDRAWN.md"
    if page.startswith("docs/"):
        base = "WITHDRAWN.md"
        depth -= 1
    return "../" * depth + base


NAMES = names()
for page in PAGES:
    path = os.path.join(ROOT, page)
    lines = open(path, encoding="utf-8").read().split("\n")
    link = link_for(page)
    out = []
    fenced = False
    sections = []  # indexes of headings in out
    for line in lines:
        if line.startswith("```"):
            fenced = not fenced
        if not fenced and line.startswith("|") and "Withdrawn" not in line:
            hit = [n for n in NAMES if has_word(line, n)]
            if hit and not re.match(r"\|[-| :]+\|?$", line):
                uniq = sorted(set(hit))
                extra = "" if len(uniq) == 1 and len(set(re.findall(r"`[^`]*`", line))) <= 2 else " for " + ", ".join(f"`{n}`" for n in uniq)
                mark = f" Withdrawn: see [WITHDRAWN.md]({link}){extra}."
                body = line.rstrip()
                if body.endswith("|"):
                    line = body[:-1].rstrip() + mark + " |"
                else:
                    line = body + mark
        out.append(line)
        if not fenced and line.startswith("#"):
            sections.append(len(out) - 1)
    # section heading pass
    text = "\n".join(out).split("\n")
    result = []
    i = 0
    fenced = False
    while i < len(text):
        line = text[i]
        if line.startswith("```"):
            fenced = not fenced
        result.append(line)
        if not fenced and line.startswith("#") and not line.startswith("#!"):
            flat = re.sub(r"[^A-Za-z0-9]", "", line).lower()
            j = i + 1
            fence2 = False
            body = []
            while j < len(text):
                if text[j].startswith("```"):
                    fence2 = not fence2
                if not fence2 and text[j].startswith("#"):
                    break
                body.append(text[j])
                j += 1
            joined = "\n".join(b for b in body if not b.startswith("|"))
            mentioned = sorted({n for n in NAMES if has_word(joined, n)})
            if mentioned and "Withdrawn" not in joined and not any(has_word(line, n) for n in NAMES):
                funcs = [f"`{n}`" for n in mentioned if n not in METERS]
                parts = []
                if funcs:
                    parts.append("These functions give no value: " + ", ".join(funcs) + ".")
                if any(n in METERS for n in mentioned):
                    parts.append("The meters Isa1932Nozzle, LongRadiusNozzle and VenturiNozzle give no value.")
                result += ["", f"Withdrawn: see [WITHDRAWN.md]({link}). " + " ".join(parts)]
                if not body or body[0].strip():
                    result.append("")
                i += 1
                continue
            head_named = any(has_word(line, n) for n in NAMES if n not in METERS)
            is_meter = flat.endswith("massflow") or flat.endswith("differentialpressure")
            if (head_named or is_meter) and "Withdrawn" not in joined:
                if is_meter:
                    msg = (f"Withdrawn: see [WITHDRAWN.md]({link}). The meters Isa1932Nozzle, "
                           "LongRadiusNozzle and VenturiNozzle give no value.")
                else:
                    msg = f"Withdrawn: see [WITHDRAWN.md]({link}). This function gives no value."
                result += ["", msg]
                if not body or body[0].strip():
                    result.append("")
        i += 1
    open(path, "w", encoding="utf-8").write("\n".join(result))
    print("done", page)
