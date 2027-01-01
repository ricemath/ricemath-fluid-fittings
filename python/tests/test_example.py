"""The Python example prints the documented block, and that block is the C example block."""

import asyncio
import csv
import re
import sys
from pathlib import Path

import pyrmathfluidfittings as ff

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

    async def run_example() -> bytes:
        process = await asyncio.create_subprocess_exec(
            sys.executable,
            str(ROOT / "python/examples/example.py"),
            stdout=asyncio.subprocess.PIPE,
            stderr=asyncio.subprocess.PIPE,
            cwd=ROOT,
        )
        try:
            stdout, stderr = await asyncio.wait_for(process.communicate(), timeout=10.0)
        finally:
            if process.returncode is None:
                process.kill()
                await process.wait()
        assert process.returncode == 0, stderr.decode("utf-8")
        assert not stderr
        return stdout

    assert asyncio.run(run_example()).decode("utf-8") == expected


def test_document_block_equals_c_block() -> None:
    """Given both documents, when compared, then the example blocks are equal."""
    python_block = block(
        ROOT / "docs/python.md", "<!-- expected output of python/examples/example.py -->"
    )
    c_block = block(ROOT / "docs/c-api.md", "<!-- expected output of capi/examples/example.c -->")
    assert python_block == c_block


def test_api_table_names_every_public_name() -> None:
    """Given __all__, when the API table is read, then each name or declared form is there."""
    text = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    table = text.split("## API", 1)[1].split("\n## ", 1)[0]
    documented = set(re.findall(r"`(\w+)`", table))
    lines = (ROOT / "docs/number-forms.tsv").read_text(encoding="utf-8").splitlines()
    for row in csv.DictReader(lines, delimiter="\t"):
        for column, suffix in (("ratio", "_ratio"), ("integer", "_i64")):
            if (
                row[column] != "-"
                and row["function"] in documented
                and f"name{suffix}" in documented
            ):
                documented.add(row["function"] + suffix)
    missing = sorted(set(ff.__all__) - documented)
    assert not missing, f"Names missing from the API table: {missing}"
