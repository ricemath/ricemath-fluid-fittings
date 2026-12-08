# Worker notes: FFIT-PYPI-PAGE-FILES

Plan: write docs/python-install.md, docs/python-wheels.md, docs/python-notes.md from facts in
pyproject, wheels.yml, gate.sh, _native.py, _errors.py, _functions.py, pyo3 lib.rs and tests.
Add [project.urls] keys, one README sentence, and python/tests/test_pypi_docs.py.
Facts found: abi3 cp311, wheels.yml builds ubuntu/macos/windows, no sdist, no py-v release workflow.
- read sources; writing docs next.
- wrote three docs, [project.urls] (Install, Wheels, Python notes, Changelog), README sentence, test_pypi_docs.py.
- a direct probe run of the ctypes layer was refused; facts taken from code, docs/python.md and tests; python blocks assert them.
- ruff check and format clean; tools/gate.sh ends with GATE GREEN (pytest step includes test_pypi_docs.py).
- done.
- 2026-12-08T19:18:36Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/python-install.md, docs/python-notes.md, docs/python-wheels.md, docs/worker-notes/demand-d60a2ff39dfc4974b964f0ce16de5f55.md, python/README.md, python/pyproject.toml, python/tests/test_pypi_docs.py.
- 2026-12-08T19:19:36Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: docs/python-install.md, docs/python-notes.md, docs/python-wheels.md, docs/worker-notes/demand-d60a2ff39dfc4974b964f0ce16de5f55.md, python/README.md, python/pyproject.toml, python/tests/test_pypi_docs.py.
- 2026-12-08T19:20:37Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/python-install.md, docs/python-notes.md, docs/python-wheels.md, docs/worker-notes/demand-d60a2ff39dfc4974b964f0ce16de5f55.md, python/README.md, python/pyproject.toml, python/tests/test_pypi_docs.py.
- 2026-12-08T19:21:37Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: docs/python-install.md, docs/python-notes.md, docs/python-wheels.md, docs/worker-notes/demand-d60a2ff39dfc4974b964f0ce16de5f55.md, python/README.md, python/pyproject.toml, python/tests/test_pypi_docs.py.
