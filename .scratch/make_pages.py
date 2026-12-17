"""One-time edit of the user pages for the Fortran page."""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BASE = "https://github.com/ricemath/ricemath-fluid-fittings/blob/main/"
OLD = f"[Fortran (under construction)]({BASE}docs/pages/under-construction.md#fortran)"
NEW = f"[Fortran]({BASE}fortran/README.md)"

pages = [
    "README.md", "go/README.md", "python/README.md", "wasm/js/README.md", "r/README.md",
    "docs/c-api.md", "docs/excel.md", "docs/ada.md", "docs/perl.md", "docs/matlab.md",
    "docs/pages/under-construction.md", "docs/pages/functions.md",
]
for rel in pages:
    path = ROOT / rel
    path.write_text(path.read_text().replace(OLD, NEW))

path = ROOT / "tools/check_pages.py"
text = path.read_text()
text = text.replace(
    '("Fortran (under construction)", f"{UC}#fortran")', '("Fortran", "fortran/README.md")'
)
text = text.replace('"r/README.md")\n', '"r/README.md", "fortran/README.md")\n')
if len(max(text.splitlines(), key=len)) > 100:
    text = text.replace(
        'PAGES = ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md", '
        '"r/README.md", "fortran/README.md")',
        'PAGES = (\n    "README.md",\n    "python/README.md",\n    "wasm/js/README.md",\n'
        '    "go/README.md",\n    "r/README.md",\n    "fortran/README.md",\n)',
    )
path.write_text(text)

path = ROOT / "docs/pages/under-construction.md"
text = path.read_text()
text = re.sub(r'<a id="fortran"></a>\n\n## Fortran\n\n.*?\n\n', "", text, flags=re.DOTALL)
path.write_text(text)

r_page = (ROOT / "r/README.md").read_text()
languages = next(x for x in r_page.splitlines() if x.startswith("**Languages:**"))
functions = r_page[r_page.index("### cv_to_kv"):r_page.index("## Release notes")]
footer = r_page[r_page.index("---\n**[justanyone.com]"):]
head = (ROOT / ".scratch/fortran_head.md").read_text()
page = (
    f"# ricemath-fluid-fittings\n\n{languages}\n\n{head}\n{functions}"
    f"## Release notes\n\n- 0.1.1: first Fortran package.\n\n{footer}"
)
(ROOT / "fortran/README.md").write_text(page)
