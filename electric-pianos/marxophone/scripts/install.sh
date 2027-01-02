#!/usr/bin/env zsh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
exec "$ROOT/../../scripts/install-plugin.sh" "$ROOT/../.." marxophone xtask Marxophone Marxophone Marxophone vst3,clap
