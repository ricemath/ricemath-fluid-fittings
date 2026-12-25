"""Four threads run the replay rows and give the bits of one thread."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import read_rows
from test_threads import outcome


def test_four_threads_equal_one_thread() -> None:
    """Given 4 threads, when each runs all replay rows, then every result has the serial bits."""
    rows, declared = read_rows()
    assert len(rows) == declared > 0
    serial = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=4) as pool:
        parallel = list(pool.map(lambda _: [outcome(row) for row in rows], range(4)))
    assert all(result == serial for result in parallel)


def test_import_keeps_the_gil_state() -> None:
    """Given the GIL is off before the import, when the package loads, then it is still off."""
    code = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "if check is None or check():\n"
        "    raise SystemExit(0)\n"
        "import pyrmathfluidfittings\n"
        "assert not sys._is_gil_enabled()\n"
    )
    done = subprocess.run([sys.executable, "-c", code], check=False)
    assert done.returncode == 0
