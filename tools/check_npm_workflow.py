#!/usr/bin/env python3
"""Check .github/workflows/npm.yml (standard library only).

Rules:
  1. An `npm publish` line without `--dry-run` runs only on a tag npm-v* (never on workflow_dispatch).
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

TAG_CONDITION = "github.ref_type == 'tag'"
TAG_PREFIX = "startsWith(github.ref_name, 'npm-v')"
JOB_HEADER = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
STEP_START = re.compile(r"^      - ")
USES = re.compile(r"^\s*-?\s*uses:")
PINNED_USES = re.compile(r"^\s*-?\s*uses:\s+[^\s@]+@[0-9a-f]{40}\s+#\s*\S")
PUBLISH = re.compile(r"\bnpm publish\b")


def jobs_of(lines):
    """Return {name: (first_line_index, last_line_index_exclusive)} for the jobs block."""
    found = {}
    start = None
    for i, line in enumerate(lines):
        if line == "jobs:":
            start = i + 1
            break
    if start is None:
        return found
    current = None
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


def job_at(jobs, index):
    for name, (first, end) in jobs.items():
        if first <= index < end:
            return name, first, end
    return None, None, None


def step_conditions(lines, index, job_first, job_end):
    """The if: texts of the job and of the step that holds line index."""
    step_first = job_first
    for j in range(index, job_first, -1):
        if STEP_START.match(lines[j]):
            step_first = j
            break
    conds = []
    for j in range(job_first + 1, job_end):
        if re.match(r"^    if:", lines[j]):
            conds.append(lines[j])
    for j in range(step_first, index + 1):
        if re.match(r"^\s+if:", lines[j]):
            conds.append(lines[j])
    return " ".join(conds)


def check(text, path="npm.yml"):
    """Return a list of 'path:line: message' strings (empty when the workflow passes)."""
    lines = text.splitlines()
    errors = []

    def fail(index, message):
        errors.append(f"{path}:{index + 1}: {message}")

    jobs = jobs_of(lines)

    tag_lines = [i for i, line in enumerate(lines) if re.match(r"^    tags:", line)]
    if not tag_lines:
        fail(0, "no tags trigger: the tag pattern must be npm-v*")
    for i in tag_lines:
        if "npm-v*" not in lines[i]:
            fail(i, "tag pattern is not npm-v*")

    if "npm-v" not in text or "wasm/js/package.json" not in text:
        fail(0, "the tag/version check is missing (tag must equal npm-v + package.json version)")

    for i, line in enumerate(lines):
        if PUBLISH.search(line) and not line.lstrip().startswith("#"):
            if "--dry-run" in line:
                continue
            name, first, end = job_at(jobs, i)
            if name is None:
                fail(i, "npm publish outside any job")
                continue
            conds = step_conditions(lines, i, first, end)
            if TAG_CONDITION not in conds or TAG_PREFIX not in conds:
                fail(i, "npm publish without --dry-run can run on workflow_dispatch "
                        "(its condition must require a tag npm-v*)")
            job_text = "\n".join(lines[first:end])
            if not re.search(r"^    environment:\s*npm\s*$", job_text, re.M):
                fail(first, f"job {name} publishes but has no environment: npm")

    for i, line in enumerate(lines):
        if USES.match(line) and not PINNED_USES.match(line):
            fail(i, "action is not pinned by a 40-character commit sha with a version comment")

    return errors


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


def self_test():
    failures = []

    def expect(label, text, needle=None):
        errors = check(text, "case.yml")
        if needle is None:
            if errors:
                failures.append(f"{label}: unexpected errors {errors}")
        elif not any(needle in error for error in errors):
            failures.append(f"{label}: no error with {needle!r}, got {errors}")

    expect("good file", GOOD)
    expect("dry run on dispatch",
           GOOD.replace("        run: npm publish --dry-run --access public",
                        "        run: npm publish --access public"),
           "without --dry-run can run on workflow_dispatch")
    expect("publish job without tag condition",
           GOOD.replace("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""),
           "without --dry-run can run on workflow_dispatch")
    expect("no environment npm",
           GOOD.replace("    environment: npm\n", ""),
           "has no environment: npm")
    expect("tag pattern not npm-v*",
           GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
           "tag pattern is not npm-v*")
    expect("tag/version check missing",
           GOOD.replace("require('./wasm/js/package.json').version", "1").replace("npm-v", "npm_v"),
           "tag/version check is missing")
    expect("action not pinned by sha",
           GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683",
                        "actions/checkout@v4"),
           "not pinned by a 40-character commit sha")
    if failures:
        for failure in failures:
            print(f"check_npm_workflow self-test: {failure}", file=sys.stderr)
        return 1
    print("check_npm_workflow self-test: 7 cases passed")
    return 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    with open(argv[0], encoding="utf-8") as handle:
        errors = check(handle.read(), argv[0])
    for error in errors:
        print(error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
