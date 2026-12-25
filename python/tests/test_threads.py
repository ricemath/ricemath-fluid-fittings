"""Calls from eight threads give the serial bits."""

import struct
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import pyrmathfluidfittings as ff
from test_replay import FUNCTIONS, ReplayRow, read_rows, withdrawn_names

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
        return ("value", struct.pack(">d", function(*arguments)))
    except ff.FluidFittingsError as error:
        return ("error", type(error), error.status, error.name)


def test_threads_equal_serial() -> None:
    """Given 8 threads, when every function runs 4 times, then each result equals the serial one."""
    started = monotonic()
    rows, declared = read_rows()
    assert len(rows) == declared > 0
    whole, _ = withdrawn_names()
    assert {(row.precision, row.name) for row in rows} == {
        (precision, name) for precision in ("f64", "f32") for name in FUNCTIONS if name not in whole
    }
    serial = [outcome(row) for row in rows]
    assert any(item[0] == "error" for item in serial)
    assert any(item[0] == "value" for item in serial)
    jobs = [row for _ in range(REPEATS) for row in rows]
    with ThreadPoolExecutor(max_workers=8) as pool:
        parallel = list(pool.map(outcome, jobs))
    assert parallel == serial * REPEATS
    assert monotonic() - started < 20.0, "Thread replay must finish within 20 seconds"
