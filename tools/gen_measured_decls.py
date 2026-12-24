"""Print the C declarations of the measured _u exports from capi/src/measured.rs.

Usage: python3 -I tools/gen_measured_decls.py capi/src/measured.rs
"""

import re
import sys
from pathlib import Path


def main() -> None:
    """Read the export list and print one declaration per export."""
    text = Path(sys.argv[1]).read_text(encoding="utf-8")
    pat = re.compile(
        r"^\s+\w+::\w+, (rm_fluid_fittings_\w+_u), (rm_fluid_fittings_\w+_f32_u), "
        r"\d+, \[([^\]]*)\];$",
        re.MULTILINE,
    )
    for m in pat.finditer(text):
        args = [a.strip() for a in m.group(3).split(",")]
        for name, suffix in ((m.group(1), ""), (m.group(2), "_f32")):
            params = ", ".join(f"rm_measured{suffix} {a}" for a in args)
            print(
                f"int32_t {name}({params}, rm_measured_out{suffix} *out, "
                "rm_fluidfittings_error_detail *detail);"
            )


main()
