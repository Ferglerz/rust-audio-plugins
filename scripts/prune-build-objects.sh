#!/usr/bin/env bash
# Use Cargo fingerprints and incremental work products to identify stale builds.
set -eu
workspace=${1:?workspace required}
options=(--grace 604800)
case "${2:-}" in
  --dry-run) options+=(--dry-run) ;;
  '') ;;
  *) exit 2 ;;
esac

repo="$(cd "$(dirname "$0")/.." && pwd)"
tool="$repo/target/cleanup-tools/bin/cargo-autoprune"
target="$workspace/target"
[[ -f "$target/CACHEDIR.TAG" && ! -L "$target" ]] || exit 0
profiles=()
for profile in debug release; do
  if [[ -d "$target/$profile/.fingerprint" && ! -L "$target/$profile" ]]; then
    profiles+=("$target/$profile")
  fi
done
(( ${#profiles[@]} )) || exit 0
if [[ ! -x "$tool" ]]; then
  echo "To enable cache pruning, run from the repo root: cargo install cargo-autoprune --version 0.1.2 --locked --root target/cleanup-tools" >&2
  exit 0
fi
exec "$tool" autoprune "${options[@]}" "${profiles[@]}"
