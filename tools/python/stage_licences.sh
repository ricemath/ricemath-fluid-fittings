#!/usr/bin/env bash
# Copies the licence files of the repository root into python/ before maturin builds a wheel, so the
# wheel carries them (pyproject.toml license-files). Run from the repository root. A missing root file
# stops the script: maturin itself gives no error for a missing licence file.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  [ -f "$name" ] || { echo "stage_licences: $name is missing in the repository root" >&2; exit 1; }
done
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
