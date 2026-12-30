"""Print the state of the interpreter lock before and after the import of the package.

Run in a fresh process: `python3 gil_probe.py`. It prints one JSON line: [before, after].
"""

import importlib
import json
import sys


def gil_enabled() -> bool:
    """Return True when the interpreter lock is on (always True before Python 3.13)."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def compare(*, before: bool, after: bool, free_threaded: bool) -> str | None:
    """Return the fault of a pair of lock states, or None when the pair is good."""
    if free_threaded:
        if before or after:
            return f"free-threaded Python: the lock is {before} before and {after} after"
        return None
    if before != after:
        return f"the lock changed from {before} to {after}"
    return None


def main() -> None:
    """Read the state, import the package, read the state again."""
    before = gil_enabled()
    importlib.import_module("pyrmathfluidfittings")

    print(json.dumps([before, gil_enabled()]))


if __name__ == "__main__":
    main()
