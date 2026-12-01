"""Generate independent beveled orifice values; never import the Rust implementation."""

import argparse
import datetime as dt
import itertools
import platform
from importlib import import_module
from pathlib import Path

import numpy as np

VERSION = "1"
ROOT = Path(__file__).resolve().parents[2]
# Oracle-only dependencies are supplied by the generator interpreter.
fluids = import_module("fluids")
mp = import_module("mpmath")


def mirror(args: list[float], dtype: type) -> float:
    """Evaluate the method with numpy arithmetic rounded in the target type."""
    d, do, length, angle = map(dtype, args)
    one, two = dtype(1), dtype(2)
    b, t, g = do / d, length / do, angle / dtype(90)
    cb = (one - g) * np.power(g, one / (one + t))
    expo = (one - np.power(t, dtype(0.25))) / two
    lam = one + dtype(0.622) * (one - cb * np.power(t, expo))
    delta = lam - b * b
    return float(dtype(0.0696) * (one - cb * t) * lam * lam + delta * delta)


def rows(dtype: type) -> list[str]:
    """Make sixty value rows and six named error rows for one floating type."""
    result = []
    eps = mp.mpf(float(np.finfo(dtype).eps))
    for angle, t, b in itertools.product([0, 15, 30, 45, 60, 90], [0, .02, .06, .2, .6], [.5, 1]):
        args = [float(dtype(v)) for v in (1, b, t * b, angle)]
        with mp.workdps(60):
            d, do, length, theta = map(mp.mpf, args)
            one = mp.mpf(1)
            beta, thickness, g = do / d, length / do, theta / 90
            cb = (one - g) * g ** (one / (one + thickness))
            exponent = (one - thickness ** mp.mpf("0.25")) / 2
            lam = one + mp.mpf("0.622") * (one - cb * thickness**exponent)
            o = mp.mpf("0.0696") * (one - cb * thickness) * lam**2 + (lam - beta**2)**2
            x = fluids.entrance_beveled_orifice(*args)
            assert abs(mp.mpf(x) - o) <= mp.mpf("1e-9") * abs(o)
            error = abs(mp.mpf(mirror(args, dtype)) - o) / (eps * abs(o))
            k = 16
            while k < 4 * error:
                k *= 2
            result.append("\t".join(["entrance_beveled_orifice", *map(repr, args), "-",
                                     repr(float(o)), str(k), repr(x)]))
    errors = [([0, .5, 0, 45], "d"), ([1, 0, 0, 45], "d_o"),
              ([1, 2, 0, 45], "d_o"), ([1, .5, -1, 45], "l"),
              ([1, .5, 0, -1], "angle"), ([1, .5, 0, 91], "angle")]
    for args, name in errors:
        result.append("\t".join(["entrance_beveled_orifice", *map(str, args), name, "-", "-", "-"]))
    return result


def main() -> None:
    """Write the two data files with reproducible provenance headers."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    date = parser.parse_args().date
    header = (f"# generator: tools/oracle/gen_entrance_orifice.py version {VERSION}; date {date}\n"
              f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
              f"numpy {np.__version__}; fluids {fluids.__version__}\n"
              "# O: 60 digits on target-rounded inputs; X: fluids public function, float64\n"
              "# bound: |y-o| <= k eps |o|; k = least power of 2 >= 4x mirror error, >= 16\n"
              "# X bound: |x-o| <= 1e-9 |o|; errors name InvalidInput argument\n"
              "# function\ta1\ta2\ta3\ta4\terror\to\tk\tx\n")
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        content = header + "\n".join(rows(dtype)) + "\n"
        path = ROOT / "tests" / "data" / f"entrance_orifice{suffix}.tsv"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")


if __name__ == "__main__":
    main()
