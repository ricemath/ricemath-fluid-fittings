"""Calls from eight threads give the serial bits."""

from concurrent.futures import ThreadPoolExecutor

import ricemath_fluid_fittings as ff
from test_replay import FUNCTIONS, ReplayRow, read_rows

# The C library has no state, each call makes its own detail struct, and ctypes
# releases the interpreter lock during the native call, so the threads really overlap.

REPEATS = 4


def outcome(row: ReplayRow) -> tuple:
    """Call one function; return the value bits or the error class, status and name."""
    function, integer_positions = FUNCTIONS[row.name]
    if row.precision == "f32":
        function = getattr(ff, row.name + "_f32")
    arguments = [
        int(value) if position in integer_positions else value
        for position, value in enumerate(row.arguments)
    ]
    try:
        return ("value", repr(function(*arguments)).encode())
    except ff.FluidFittingsError as error:
        return ("error", type(error), error.status, error.name)


def test_threads_equal_serial() -> None:
    """Given 8 threads, when every function runs 4 times, then each result equals the serial one."""
    rows, _ = read_rows()
    serial = [outcome(row) for row in rows]
    assert any(item[0] == "error" for item in serial)
    assert any(item[0] == "value" for item in serial)
    jobs = [row for _ in range(REPEATS) for row in rows]
    with ThreadPoolExecutor(max_workers=8) as pool:
        parallel = list(pool.map(outcome, jobs))
    assert parallel == serial * REPEATS
