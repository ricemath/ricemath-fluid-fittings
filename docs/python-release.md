# Releasing pyrmathfluidfittings to PyPI

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them on a `py-v*` tag.
It uses PyPI trusted publishing: there is no token and no secret.

The Python version follows the crate version: `version` in `python/pyproject.toml` is the same as
`version` in the root `Cargo.toml`. The first PyPI release is 0.1.1, the same as the crate, and its
tag is `py-v0.1.1`. The gate fails when the two versions differ (`tools/check_versions.py`).

## One-time setup: the trusted publisher

Create the trusted publisher on PyPI before the first tag. Use these fields:

- PyPI project: `pyrmathfluidfittings`
- Owner: `ricemath`
- Repository: `ricemath-fluid-fittings`
- Workflow: `wheels.yml`
- Environment: `pypi`

## Release steps

1. Bump `version` in `python/pyproject.toml`.
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1` for version `0.1.1`.

The `publish` job runs only for a `py-v*` tag. It fails if the `version` in `python/pyproject.toml`
is not the tag without `py-v`, and it fails if a file in `dist` does not start with `pyrmathfluidfittings-`.

The Rust tag `v*` does not start this workflow.
