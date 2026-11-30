#!/usr/bin/env bash
# Remove loose codegen objects left in the linker output directory. Cargo keeps
# reusable incremental objects in a separate incremental/ tree.
set -eu
workspace=${1:?workspace required}
action=-delete
case "${2:-}" in
  --dry-run) action=-print ;;
  '') ;;
  *) exit 2 ;;
esac
for profile in debug release; do
  deps="$workspace/target/$profile/deps"
  if [[ -d "$deps" && ! -L "$workspace/target" && ! -L "$workspace/target/$profile" && ! -L "$deps" ]]; then
    find "$deps" -maxdepth 1 -type f -name '*.rcgu.o' -mtime +7 "$action"
  fi
done
