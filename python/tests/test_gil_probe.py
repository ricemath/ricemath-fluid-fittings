"""The import of the package does not switch the interpreter lock on."""

import asyncio
import json
import os
import sys
import sysconfig
from pathlib import Path

from gil_probe import compare

PROBE = Path(__file__).with_name("gil_probe.py")


def run_probe() -> str:
    """Run the probe in a fresh process and return what it prints."""

    async def run_child() -> bytes:
        process = await asyncio.create_subprocess_exec(
            sys.executable,
            str(PROBE),
            stdout=asyncio.subprocess.PIPE,
            env={**os.environ, "PYTHONPATH": str(PROBE.parent.parent)},
        )
        out, _ = await asyncio.wait_for(process.communicate(), timeout=30.0)
        assert process.returncode == 0
        return out

    return asyncio.run(run_child()).decode()


def test_probe_in_a_fresh_process() -> None:
    """Given a fresh process, when the package loads, then the lock states are good."""
    before, after = json.loads(run_probe())
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert compare(before=before, after=after, free_threaded=free) is None
    if free:
        assert before is False
        assert after is False


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, when compared, then a fault comes back."""
    assert compare(before=True, after=True, free_threaded=False) is None
    assert compare(before=False, after=False, free_threaded=True) is None
    assert compare(before=False, after=True, free_threaded=False) is not None
    assert compare(before=False, after=True, free_threaded=True) is not None
    assert compare(before=True, after=True, free_threaded=True) is not None
