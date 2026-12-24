"""Rewrite the package stub: plain overload first, uncertain overload second.

The stub is python/pyrmathfluidfittings/__init__.pyi.

Run once from the repository root: python3 -I tools/python_stub/overloads.py
The script is idempotent: a stub that already has overloads is left unchanged.
"""

import re
import sys
from pathlib import Path

PATH = Path("python/pyrmathfluidfittings/__init__.pyi")
PLAIN_ONLY = {"entrance_sharp", "entrance_sharp_f32", "exit_normal", "exit_normal_f32"}
HEADER = '''from typing import Protocol, TypeVar, overload

class _Uncertain(Protocol):
    """Any object with a numeric nominal and std_dev, such as a pyrmathuncertain number."""

    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

_U = TypeVar("_U", bound=_Uncertain)

class NearLimitWarning(UserWarning): ...
'''


def widen(params: str) -> str:
    """Make each real parameter accept an uncertain value; keep selectors (meter, taps) plain."""
    out = []
    for part in re.split(r",\s*", params.strip().rstrip(",")):
        name, _, kind = part.partition(":")
        keep = name.strip() in {"meter", "taps"}
        out.append(part if keep or not kind else f"{name}: float | _U")
    return ", ".join(out)


def main() -> int:
    """Rewrite the stub once and return the exit status."""
    text = PATH.read_text()
    if "@overload" in text:
        return 0
    pattern = re.compile(r"^def (\w+)\(([^)]*)\) -> float: \.\.\.$", re.MULTILINE)

    def rewrite(match: re.Match[str]) -> str:
        name, params = match.group(1), match.group(2)
        if name in PLAIN_ONLY or not params.strip():
            return match.group(0)
        plain = f"@overload\ndef {name}({params}) -> float: ...\n"
        return plain + f"@overload\ndef {name}({widen(params)}) -> float | _U: ..."

    text = pattern.sub(rewrite, text)
    anchor = "from ._native import Detail\n"
    text = text.replace(anchor, anchor + HEADER, 1)
    text = text.replace("__all__ = [\n", '__all__ = [\n    "NearLimitWarning",\n', 1)
    PATH.write_text(text)
    return 0


sys.exit(main())
