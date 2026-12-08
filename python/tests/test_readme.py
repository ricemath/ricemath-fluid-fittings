"""The PyPI readme: its example runs, and its text is for package users."""

import asyncio
import re
import sys
import tomllib
from pathlib import Path

PYTHON = Path(__file__).resolve().parents[1]
README = PYTHON / "README.md"


def readme_text() -> str:
    """Return the text of python/README.md."""
    return README.read_text(encoding="utf-8")


def test_example_output_matches_readme() -> None:
    """Given the first python block, when it runs, then it prints the text block after it."""
    found = re.search(r"```python\n(.*?)```(.*?)```text\n(.*?)```", readme_text(), re.DOTALL)
    assert found is not None, "No python block followed by a text block in python/README.md"
    code, expected = found[1], found[3]

    async def run_example() -> bytes:
        process = await asyncio.create_subprocess_exec(
            sys.executable,
            "-c",
            code,
            stdout=asyncio.subprocess.PIPE,
            stderr=asyncio.subprocess.PIPE,
            cwd=PYTHON.parent,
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


def test_readme_sections() -> None:
    """Given the readme, when read, then it has the title and the required sections."""
    text = readme_text()
    assert text.splitlines()[0] == "# pyrmathfluidfittings"
    for header in ("## Install", "## Example", "## Rust core", "## Licence"):
        assert f"\n{header}\n" in text, f"Missing section {header}"
    install = text.split("## Install", 1)[1].split("\n## ", 1)[0]
    assert "pip install pyrmathfluidfittings" in install


def test_pyproject_uses_readme_file() -> None:
    """Given pyproject.toml, when read, then the readme is the file and the URLs are set."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    assert 'readme = "README.md"' in text.splitlines()
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        assert project["urls"][key].startswith("https://"), key


def test_every_link_is_absolute() -> None:
    """Given the readme, when its links are read, then each starts with https://."""
    text = readme_text()
    links = re.findall(r"\]\(([^)]*)\)", text) + re.findall(r"<([a-z]+:[^>]*)>", text)
    assert links, "The readme has no link"
    relative = [link for link in links if not link.startswith("https://")]
    assert not relative, f"Links that are not absolute: {relative}"
    assert "http://" not in text


def test_no_repository_work_text() -> None:
    """Given the readme, when searched, then no text about the work on the repository occurs."""
    text = readme_text()
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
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
