"""The PyPI readme: every example runs, and its text is for package users."""

import asyncio
import os
import re
import sys
import textwrap
import tomllib
from pathlib import Path

PYTHON = Path(__file__).resolve().parents[1]
README = PYTHON / "README.md"
PAIR = re.compile(
    r"^[ ]*```python\n(.*?)^[ ]*```\n\n[ ]*Output:\n\n[ ]*```text\n(.*?)^[ ]*```",
    re.MULTILINE | re.DOTALL,
)
LABELS = ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method")
ORDER = (
    "## Install",
    "## Quick start",
    "## Functions",
    "## Errors",
    "## Number types",
    "## Accuracy",
    "## Release notes",
    "## Help",
)


def readme_text() -> str:
    """Return the text of python/README.md."""
    return README.read_text(encoding="utf-8")


def example_pairs() -> list[tuple[str, str]]:
    """Return each python block with the text block after it, without the list indent."""
    return [
        (textwrap.dedent(found[1]), textwrap.dedent(found[2]))
        for found in PAIR.finditer(readme_text())
    ]


def run_code(code: str) -> str:
    """Run a Python program in a new process and return what it prints."""

    async def run_example() -> bytes:
        process = await asyncio.create_subprocess_exec(
            sys.executable,
            "-c",
            code,
            stdout=asyncio.subprocess.PIPE,
            stderr=asyncio.subprocess.PIPE,
            cwd=PYTHON.parent,
            env={**os.environ, "PYTHONPATH": str(PYTHON)},
        )
        try:
            stdout, stderr = await asyncio.wait_for(process.communicate(), timeout=20.0)
        finally:
            if process.returncode is None:
                process.kill()
                await process.wait()
        assert process.returncode == 0, stderr.decode("utf-8")
        assert not stderr
        return stdout

    return asyncio.run(run_example()).decode("utf-8")


def test_every_example_output_matches_readme() -> None:
    """Given each python block, when it runs, then it prints the text block after it."""
    pairs = example_pairs()
    assert len(pairs) >= 30, "Too few examples in python/README.md"
    for code, expected in pairs:
        assert run_code(code) == expected, code


def test_every_function_has_a_section() -> None:
    """Given the package, when its functions are listed, then each has a full section."""
    text = readme_text()
    stub = (PYTHON / "pyrmathfluidfittings" / "__init__.pyi").read_text(encoding="utf-8")
    names = re.findall(r"^def (\w+)\(", stub, re.MULTILINE)
    names = list(dict.fromkeys(n for n in names if not n.endswith("_f32")))
    assert len(names) == 38
    for name in names:
        head = f"\n### `{name}`\n"
        assert head in text, f"No section for {name}"
        body = text.split(head, 1)[1].split("\n### ", 1)[0].split("\n## ", 1)[0]
        for label in LABELS:
            assert f"**{label}:**" in body, f"{name} has no {label}"
        assert f"`{name}_f32`" in body
        assert f"](#{name})" in text


def test_readme_sections() -> None:
    """Given the readme, when read, then it has the title and the sections in order."""
    text = readme_text()
    assert text.splitlines()[0] == "# pyrmathfluidfittings"
    assert "\n**Languages:**" in text
    places = [text.index(f"\n{header}\n") for header in ORDER]
    assert places == sorted(places)
    assert text.rstrip().endswith("<!-- user-page -->")
    install = text.split("## Install", 1)[1].split("\n## ", 1)[0]
    assert "pip install pyrmathfluidfittings" in install


def test_pyproject_uses_readme_file() -> None:
    """Given pyproject.toml, when read, then the readme, the keywords and the URLs are set."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    assert 'readme = "README.md"' in text.splitlines()
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert project["keywords"]
    assert not any(c.startswith("License ::") for c in project["classifiers"])
    for key in ("Homepage", "Documentation", "Repository", "Issues", "Changelog"):
        assert project["urls"][key].startswith("https://github.com/ricemath/"), key


def test_every_link_is_absolute() -> None:
    """Given the readme, when its links are read, then each is absolute or an in-page link."""
    text = readme_text()
    links = re.findall(r"\]\(([^)]*)\)", text) + re.findall(r"<([a-z]+:[^>]*)>", text)
    assert links, "The readme has no link"
    relative = [link for link in links if not link.startswith(("https://", "#"))]
    assert not relative, f"Links that are not absolute: {relative}"
    assert "http://" not in text


def test_no_repository_work_text() -> None:
    """Given the readme, when searched, then no text about the work on the repository occurs."""
    text = readme_text()
    for word in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3"):
        assert word not in text, f"Forbidden text {word!r} in python/README.md"


def test_python_guide_has_install_section() -> None:
    """Given docs/python.md, when read, then Install has the pip command and a source build."""
    text = (PYTHON.parent / "docs" / "python.md").read_text(encoding="utf-8")
    assert "\n## Install\n" in text, "Missing section ## Install"
    install = text.split("\n## Install\n", 1)[1].split("\n## ", 1)[0]
    assert "pip install pyrmathfluidfittings" in install
    assert "maturin build --release --locked" in install
    stale = r"not (yet )?(been )?published|does not\s+upload|\bowner\b"
    assert not re.search(stale, text, re.IGNORECASE)
