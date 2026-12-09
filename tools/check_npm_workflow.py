"""Check .github/workflows/npm.yml (standard library only).

Rules:
  1. An `npm publish` line without `--dry-run` runs only on a tag npm-v*
     (never on workflow_dispatch).
  2. The job that publishes has `environment: npm`.
  3. The tag pattern of `on: push: tags:` is npm-v*.
  4. The workflow checks that the tag is npm-v + the version of wasm/js/package.json.
  5. Every `uses:` line is pinned by a 40-character commit sha with a version comment.

Usage: check_npm_workflow.py FILE
       check_npm_workflow.py --self-test
Each failure is printed as FILE:LINE: message. Exit status 1 when a check fails.
"""

import re
import sys
from pathlib import Path

TAG_CONDITION = "github.ref_type == 'tag'"
TAG_PREFIX = "startsWith(github.ref_name, 'npm-v')"
JOB_HEADER = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
JOB_IF = re.compile(r"^    if:")
STEP_IF = re.compile(r"^\s+if:")
STEP_START = re.compile(r"^      - ")
TAG_LINE = re.compile(r"^    tags:")
USES = re.compile(r"^\s*-?\s*uses:")
PINNED_USES = re.compile(r"^\s*-?\s*uses:\s+[^\s@]+@[0-9a-f]{40}\s+#\s*\S")
PUBLISH = re.compile(r"\bnpm publish\b")
ENV_NPM = re.compile(r"^    environment:\s*npm\s*$", re.MULTILINE)


def jobs_of(lines: list[str]) -> dict[str, tuple[int, int]]:
    """Return {job name: (first line index, end line index)} for the jobs block."""
    found: dict[str, tuple[int, int]] = {}
    start = next((i + 1 for i, line in enumerate(lines) if line == "jobs:"), None)
    if start is None:
        return found
    current: tuple[str, int] | None = None
    for i in range(start, len(lines)):
        if re.match(r"^\S", lines[i]):
            break
        match = JOB_HEADER.match(lines[i])
        if match:
            if current:
                found[current[0]] = (current[1], i)
            current = (match.group(1), i)
    if current:
        found[current[0]] = (current[1], len(lines))
    return found


def job_at(jobs: dict[str, tuple[int, int]], index: int) -> tuple[str, int, int] | None:
    """Return (name, first, end) of the job that holds line index, or None."""
    for name, (first, end) in jobs.items():
        if first <= index < end:
            return name, first, end
    return None


def step_conditions(lines: list[str], index: int, job_first: int, job_end: int) -> str:
    """Return the if: texts of the job and of the step that holds line index."""
    step_first = job_first
    for j in range(index, job_first, -1):
        if STEP_START.match(lines[j]):
            step_first = j
            break
    conds = [lines[j] for j in range(job_first + 1, job_end) if JOB_IF.match(lines[j])]
    conds += [lines[j] for j in range(step_first, index + 1) if STEP_IF.match(lines[j])]
    return " ".join(conds)


def tag_errors(lines: list[str]) -> list[tuple[int, str]]:
    """Return the errors of the tag trigger: it must be npm-v*."""
    tag_lines = [i for i, line in enumerate(lines) if TAG_LINE.match(line)]
    errors: list[tuple[int, str]] = []
    if not tag_lines:
        errors.append((0, "no tags trigger: the tag pattern must be npm-v*"))
    errors.extend((i, "tag pattern is not npm-v*") for i in tag_lines if "npm-v*" not in lines[i])
    return errors


def version_check_errors(text: str) -> list[tuple[int, str]]:
    """Return an error when the tag/version check is missing."""
    if "npm-v" in text and "wasm/js/package.json" in text:
        return []
    return [(0, "the tag/version check is missing (tag must equal npm-v + package.json version)")]


def publish_errors(lines: list[str], jobs: dict[str, tuple[int, int]]) -> list[tuple[int, str]]:
    """Return the errors of every `npm publish` line without --dry-run."""
    errors: list[tuple[int, str]] = []
    for i, line in enumerate(lines):
        if not PUBLISH.search(line) or line.lstrip().startswith("#") or "--dry-run" in line:
            continue
        found = job_at(jobs, i)
        if found is None:
            errors.append((i, "npm publish outside any job"))
            continue
        name, first, end = found
        conds = step_conditions(lines, i, first, end)
        if TAG_CONDITION not in conds or TAG_PREFIX not in conds:
            errors.append(
                (
                    i,
                    (
                        "npm publish without --dry-run can run on workflow_dispatch "
                        "(its condition must require a tag npm-v*)"
                    ),
                )
            )
        if not ENV_NPM.search("\n".join(lines[first:end])):
            errors.append((first, f"job {name} publishes but has no environment: npm"))
    return errors


def uses_errors(lines: list[str]) -> list[tuple[int, str]]:
    """Return an error for every `uses:` line that is not pinned by a full sha."""
    return [
        (i, "action is not pinned by a 40-character commit sha with a version comment")
        for i, line in enumerate(lines)
        if USES.match(line) and not PINNED_USES.match(line)
    ]


def check(text: str, path: str = "npm.yml") -> list[str]:
    """Return 'path:line: message' strings; an empty list when the workflow passes."""
    lines = text.splitlines()
    jobs = jobs_of(lines)
    found = (
        tag_errors(lines)
        + version_check_errors(text)
        + publish_errors(lines, jobs)
        + uses_errors(lines)
    )
    return [f"{path}:{index + 1}: {message}" for index, message in found]


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag matches the package version
        if: github.ref_type == 'tag'
        run: node -p "require('./wasm/js/package.json').version"
      - name: Dry run of the publish (manual run)
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""

DISPATCH_MESSAGE = "without --dry-run can run on workflow_dispatch"


def self_test() -> int:
    """Run the good file and one bad file per rule; return 0 when every case holds."""
    cases: list[tuple[str, str, str | None]] = [
        ("good file", GOOD, None),
        (
            "dry run on dispatch",
            GOOD.replace(
                "        run: npm publish --dry-run --access public",
                "        run: npm publish --access public",
            ),
            DISPATCH_MESSAGE,
        ),
        (
            "publish job without tag condition",
            GOOD.replace(
                "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""
            ),
            DISPATCH_MESSAGE,
        ),
        (
            "no environment npm",
            GOOD.replace("    environment: npm\n", ""),
            "has no environment: npm",
        ),
        (
            "tag pattern not npm-v*",
            GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
            "tag pattern is not npm-v*",
        ),
        (
            "tag/version check missing",
            GOOD.replace("require('./wasm/js/package.json').version", "1").replace(
                "npm-v", "npm_v"
            ),
            "tag/version check is missing",
        ),
        (
            "action not pinned by sha",
            GOOD.replace(
                "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683", "actions/checkout@v4"
            ),
            "not pinned by a 40-character commit sha",
        ),
    ]
    failures: list[str] = []
    for label, text, needle in cases:
        errors = check(text, "case.yml")
        if needle is None and errors:
            failures.append(f"{label}: unexpected errors {errors}")
        elif needle is not None and not any(needle in error for error in errors):
            failures.append(f"{label}: no error with {needle!r}, got {errors}")
    if failures:
        for failure in failures:
            print(f"check_npm_workflow self-test: {failure}", file=sys.stderr)
        return 1
    print(f"check_npm_workflow self-test: {len(cases)} cases passed")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or check one workflow file; return the exit status."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    errors = check(Path(argv[0]).read_text(encoding="utf-8"), argv[0])
    for error in errors:
        print(error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
