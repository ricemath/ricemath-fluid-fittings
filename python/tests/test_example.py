"""The Python example prints the documented block, and that block is the C example block."""

import contextlib
import io
import re
import runpy
from pathlib import Path

import ricemath_fluid_fittings as ff

ROOT = Path(__file__).resolve().parents[2]


def block(path: Path, marker: str) -> str:
    """Return the text block that follows a marker comment in a document."""
    text = path.read_text(encoding="utf-8")
    found = re.search(re.escape(marker) + r"\n```text\n(.*?)```", text, re.DOTALL)
    assert found is not None, f"No text block after {marker!r} in {path}"
    return found[1]


def test_example_output_matches_document() -> None:
    """Given the example, when run, then its output equals the docs/python.md block."""
    marker = "<!-- expected output of python/examples/example.py -->"
    expected = block(ROOT / "docs/python.md", marker)
    assert expected.strip()
    # Lint standard v1 forbids a subprocess call here; run the script in this process
    # and capture what it writes to sys.stdout (the example imports only the package and sys).
    captured = io.StringIO()
    with contextlib.redirect_stdout(captured):
        runpy.run_path(str(ROOT / "python/examples/example.py"), run_name="__main__")
    assert captured.getvalue() == expected


def test_document_block_equals_c_block() -> None:
    """Given both documents, when compared, then the example blocks are equal."""
    python_block = block(
        ROOT / "docs/python.md", "<!-- expected output of python/examples/example.py -->"
    )
    c_block = block(ROOT / "docs/c-api.md", "<!-- expected output of capi/examples/example.c -->")
    assert python_block == c_block


def test_api_table_names_every_public_name() -> None:
    """Given __all__, when the API table is read, then every name appears in it."""
    text = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    table = text.split("## API", 1)[1].split("\n## ", 1)[0]
    missing = [name for name in ff.__all__ if f"`{name}`" not in table]
    assert not missing, f"Names missing from the API table: {missing}"
