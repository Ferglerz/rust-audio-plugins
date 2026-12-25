#!/bin/sh
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"

for crate in afterimage tableau cp80 clavinet-d6 hohner-duo electra-piano storytone neo-bechstein vintage-vibe-64 rhodes-mk8 roadmaster baldwin-electropiano pianet-n; do
    cargo check -p "$crate"
    cargo test -p "$crate" --quiet
done

cargo check -p pleasant-dsp
cargo check -p pleasant-curves
cargo check -p pleasant-eq
cargo check -p pleasant-dynamics
cargo check -p pleasant-ui
cargo check -p pleasant-voice
cargo check -p pleasant-rt
cargo check -p pleasant-plugin
cargo check -p pleasant-ort
cargo check -p pleasant-test
cargo check -p damian-channel-strip
cargo check -p flattery
cargo check -p tape_stop
cargo check -p composure
cargo check -p chordboard
cargo check -p stage73
cargo check -p openwurli-ui
cargo check -p automixer
cargo check -p dereverb

cargo test -p pleasant-dsp --quiet
cargo test -p pleasant-curves --quiet
cargo test -p pleasant-eq --quiet
cargo test -p pleasant-dynamics --quiet
cargo test -p pleasant-ui --quiet
cargo test -p pleasant-voice --quiet
cargo test -p pleasant-rt --quiet
cargo test -p pleasant-plugin --quiet
cargo test -p pleasant-ort --quiet
cargo test -p pleasant-test --quiet
cargo test -p damian-channel-strip --quiet
cargo test -p flattery --quiet
cargo test -p tape_stop --quiet
cargo test -p composure --quiet
cargo test -p chordboard --quiet
cargo test -p stage73 --quiet
cargo test -p openwurli-ui --quiet
cargo test -p automixer --quiet
if [ "$(uname -s)" = "Darwin" ] || [ -n "${ORT_DYLIB_PATH:-}" ]; then
    cargo test -p dereverb --quiet
fi

cargo check -p pleasant-dsp-headless
cargo check -p pleasant-curves-headless
cargo check -p pleasant-eq-headless

cargo check --manifest-path scd-rust/Cargo.toml -p scd-plugin --offline
cargo check --manifest-path scd-rust/Cargo.toml -p scd-core --offline
cargo test --manifest-path scd-rust/Cargo.toml -p scd-plugin --quiet
cargo test --manifest-path scd-rust/Cargo.toml -p scd-core --quiet
cargo check --manifest-path scd-rust/Cargo.toml -p scd-packer --offline
cargo test --manifest-path scd-rust/Cargo.toml -p scd-packer --quiet
