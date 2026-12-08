"""The PyPI sidebar documents: they exist, their links resolve and their python blocks run."""

import asyncio
import re
import sys
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
PYTHON = ROOT / "python"
BASE = "https://github.com/ricemath/ricemath-fluid-fittings/blob/main/"
DOCS = {
    "Install": "docs/python-install.md",
    "Wheels": "docs/python-wheels.md",
    "Python notes": "docs/python-notes.md",
}
RUN_DOCS = ["docs/python-install.md", "docs/python-notes.md"]
FORBIDDEN = ["factory-progress", "dev-0", "owner", "path/to/"]
LINK = re.compile(r"\]\(([^)\s]+)\)")
PYTHON_BLOCK = re.compile(r"```python\n(.*?)```", re.DOTALL)


def text(relative: str) -> str:
    """Return the text of a repository file."""
    return (ROOT / relative).read_text(encoding="utf-8")


@pytest.mark.parametrize("relative", DOCS.values())
def test_document_exists_with_title(relative: str) -> None:
    """Given a sidebar document, when it is read, then its first line is a level-1 heading."""
    assert text(relative).startswith("# "), relative


@pytest.mark.parametrize("relative", DOCS.values())
def test_relative_links_resolve(relative: str) -> None:
    """Given a sidebar document, when its relative links are followed, then each file exists."""
    for target in LINK.findall(text(relative)):
        if target.startswith(("http://", "https://", "#", "mailto:")):
            continue
        path = (ROOT / relative).parent / target.split("#", 1)[0]
        assert path.is_file(), f"{relative}: broken link {target}"


@pytest.mark.parametrize("relative", [*DOCS.values(), "python/README.md"])
def test_no_internal_strings(relative: str) -> None:
    """Given a published document, when it is searched, then no internal string occurs."""
    body = text(relative)
    for word in FORBIDDEN:
        assert word not in body, f"{relative} contains {word!r}"


def test_pyproject_urls() -> None:
    """Given pyproject.toml, when [project.urls] is read, then the sidebar keys have https URLs."""
    with (PYTHON / "pyproject.toml").open("rb") as handle:
        urls = tomllib.load(handle)["project"]["urls"]
    expected = {key: BASE + relative for key, relative in DOCS.items()}
    expected["Changelog"] = BASE + "CHANGELOG.md"
    for key, url in expected.items():
        assert urls.get(key) == url, key
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        assert urls[key].startswith("https://"), key
    assert (ROOT / "CHANGELOG.md").is_file()


def test_readme_links_documents() -> None:
    """Given python/README.md, when its Install section is read, then it links the documents."""
    install = text("python/README.md").split("## Install", 1)[1].split("\n## ", 1)[0]
    for relative in DOCS.values():
        assert f"({BASE}{relative})" in install, relative


def python_blocks() -> list[tuple[str, int, str]]:
    """Return each python block to run, with its document and number."""
    blocks = []
    for relative in RUN_DOCS:
        for number, code in enumerate(PYTHON_BLOCK.findall(text(relative))):
            if not code.startswith("# not run"):
                blocks.append((relative, number, code))
    return blocks


def test_documents_have_python_blocks() -> None:
    """Given the install guide and the notes, when they are read, then each has a python block."""
    assert {relative for relative, _, _ in python_blocks()} == set(RUN_DOCS)


@pytest.mark.parametrize(("relative", "number", "code"), python_blocks())
def test_python_block_runs(relative: str, number: int, code: str) -> None:
    """Given a python block, when it runs in the test environment, then it exits with status 0."""

    async def run() -> tuple[int | None, bytes]:
        process = await asyncio.create_subprocess_exec(
            sys.executable,
            "-c",
            code,
            stdout=asyncio.subprocess.PIPE,
            stderr=asyncio.subprocess.PIPE,
            cwd=ROOT,
        )
        try:
            _, stderr = await asyncio.wait_for(process.communicate(), timeout=10.0)
        finally:
            if process.returncode is None:
                process.kill()
                await process.wait()
        return process.returncode, stderr

    returncode, stderr = asyncio.run(run())
    assert returncode == 0, f"{relative} block {number}: {stderr.decode('utf-8')}"
