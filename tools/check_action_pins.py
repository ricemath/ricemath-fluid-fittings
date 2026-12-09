"""Check the action pins of the GitHub workflow files.

Two rules, standard library only, no network:
- no workflow may pin pypa/gh-action-pypi-publish to the retired commit (it is not upstream);
- every `uses: owner/repo@<sha>` line must carry a 40 lowercase hex character commit sha.
Run with --self-test to check the three cases: the bad pin, a short sha and a correct file.
Usage: check_action_pins.py DIRECTORY | --self-test
"""

import pathlib
import re
import sys

BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@" + "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^[\s-]*uses:\s+([A-Za-z0-9_.-]+/[A-Za-z0-9_./-]+)@(\S+)")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")


def check_text(name: str, text: str) -> list[str]:
    """Return one error per bad line of a workflow text, naming the file and line number."""
    errors = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PYPI_PIN in line:
            errors.append(f"{name}:{number}: retired pin {BAD_PYPI_PIN}")
            continue
        found = USES.match(line)
        if found and not FULL_SHA.match(found.group(2).split("#")[0].strip()):
            errors.append(f"{name}:{number}: action is not pinned by a 40 hex sha: {line.strip()}")
    return errors


def check_directory(directory: pathlib.Path) -> list[str]:
    """Check every .yml and .yaml file of the directory and return the errors."""
    errors = []
    for path in sorted(directory.iterdir()):
        if path.suffix in (".yml", ".yaml") and path.is_file():
            errors += check_text(str(path), path.read_text(encoding="utf-8"))
    return errors


def self_test() -> list[str]:
    """Return the failures of the built-in cases; an empty list means all pass."""
    failures = []
    bad = f"    steps:\n      - uses: {BAD_PYPI_PIN} # v1.14.3\n"
    short = "      - uses: actions/checkout@34e1148 # v4\n"
    good = (
        "      - uses: actions/checkout@34e114876b0b11c390a56381ad16ebd13914f8d5 # v4\n"
        "      - uses: pypa/gh-action-pypi-publish@"
        "7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
    )
    if not check_text("bad.yml", bad):
        failures.append("the retired pin was not rejected")
    if not check_text("short.yml", short):
        failures.append("a short sha was not rejected")
    if check_text("good.yml", good):
        failures.append("a correct file was rejected")
    return failures


def main(argv: list[str]) -> int:
    """Run the self-test or check the directory given in argv; return the exit status."""
    if argv == ["--self-test"]:
        failures = self_test()
        for failure in failures:
            print(f"check_action_pins self-test: {failure}", file=sys.stderr)
        return 1 if failures else 0
    if len(argv) != 1:
        print("usage: check_action_pins.py DIRECTORY | --self-test", file=sys.stderr)
        return 2
    errors = check_directory(pathlib.Path(argv[0]))
    for error in errors:
        print(error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
