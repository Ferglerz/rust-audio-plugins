#!/usr/bin/env bash
# Run between builds. Preview with --dry-run.
set -euo pipefail
cd "$(dirname "$0")/.."
mode=-f
full=false
preview=""
for arg in "$@"; do
  case "$arg" in
    --dry-run) mode=-n; preview=--dry-run ;;
    --full) full=true ;;
    *) echo "Usage: $0 [--dry-run] [--full]" >&2; exit 2 ;;
  esac
done

# Research renders also live under target. Select only standard build outputs.
paths=()
for workspace in target scd-rust/target; do
  if ! "$full"; then
    scripts/prune-build-objects.sh "$(dirname "$workspace")" "$preview"
    continue
  fi
  for name in debug release bundled tmp .rustc_info.json .future-incompat-report.json; do
    [[ ! -e "$workspace/$name" ]] || paths+=("$workspace/$name")
  done
done

# Prune build trees and repositories, including the migration backup.
while IFS= read -r -d '' path; do
  paths+=("${path#./}")
done < <(find . \( -name .git -o -name .composure-git-backup -o -name target \) -prune -o \
  -type d ! -path . -exec test -e '{}/.git' \; -prune -o \
  -type d \( -name __pycache__ -o -name .ruff_cache -o -name .pytest_cache \) -print0 -prune -o \
  -type f -name .DS_Store -print0)

# Literal paths constrain git clean to the selected entries and protect tracked files.
if (( ${#paths[@]} )); then
  git --literal-pathspecs clean "$mode" -dx -- "${paths[@]}"
fi
