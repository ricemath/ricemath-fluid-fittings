I will read the repository plan and the workflow setup before changing code.
I will compare every gate prerequisite with the setup and add missing locked fetches.
I will strengthen the prerequisite test and run focused checks, then the full offline gate.
Only workflow files will change unless the gate itself has a fault.
I found the missing pyo3 fetch, maturin, and venv support. I will add setup coverage tests before fixing them.
I added tests for setup coverage, removed installs, all tracked lockfiles, and a new independent package. The tests run before the setup fix.
The first coverage run found the expected setup omissions. I added maturin 1.16.0, venv support, tracked-lockfile fetching, and exact Node and Rust selection in both gate workflows.
The focused tests pass after isolating the setup stubs from command wrappers. Ubuntu 24.04 package version metadata is absent here; I will request it instead of inventing version pins.
