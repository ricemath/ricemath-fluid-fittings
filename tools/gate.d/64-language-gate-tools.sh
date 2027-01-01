#!/usr/bin/env bash
set -euo pipefail

bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done
path="$bin"

has_missing_line() {
  local expected="$1" file="$2" line
  while IFS= read -r line; do
    [[ "$line" == "$expected" ]] && return 0
  done <"$file"
  return 1
}

red=0
for pair in 'kotlin kotlinc' 'php php' 'swift swift' 'vb dotnet'; do
  read -r folder tool <<<"$pair"
  output="$PWD/target/language-gate-tools/$folder.out"
  status=0
  PATH="$path" bash "$folder/gate.sh" >"$output" 2>&1 || status=$?
  if [[ "$status" -ne 1 ]] || ! has_missing_line "MISSING TOOL: $tool" "$output"; then
    echo "language gate check failed: $folder did not report missing $tool with status 1" >&2
    red=1
  fi
done

for script in kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; do
  while IFS= read -r line; do
    if [[ "$line" =~ S[K]IPPED ]]; then
      echo "language gate check failed: $script has a skipped-tool line" >&2
      red=1
    fi
  done <"$script"
done

if [[ "$red" -ne 0 ]]; then
  exit 1
fi
echo "Language gate missing-tool checks: ok"
