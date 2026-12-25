Plan: edit pyo3 Cargo features, lib.rs cfg_attr, keep.rs+gen_keep.py, ctypes fallback, sdist script, workflow jobs, gate, docs.
- read code; now editing Cargo.toml/lib.rs/keep.rs/gen_keep.py
- 2026-12-25T04:32:57Z launcher: no commit for 78 s; 173 s elapsed. Files changed so far: docs/worker-notes/demand-a5f3d6314bc6461cb18f4ccc6aae1d6d.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/keep.rs, python/pyo3/src/lib.rs, python/pyo3/tests/pyo3_package.rs, python/pyo3/tests/pyo3_wheel.rs, python/pyproject.toml, tools/gen_keep.py.
- sdist builds (license-files removed from pyproject: root crate LICENSE collides); testing install check
- workflow, gate, check_sdist added; running clippy/gate pieces
- 2026-12-25T04:40:33Z launcher: no commit for 62 s; 629 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-a5f3d6314bc6461cb18f4ccc6aae1d6d.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/keep.rs, python/pyo3/src/lib.rs, python/pyo3/tests/pyo3_package.rs, python/pyo3/tests/pyo3_wheel.rs, python/pyproject.toml, python/pyrmathfluidfittings/_native.py, python/tests/test_threads_four.py, tools/gate.sh.
