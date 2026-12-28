# Rust verify ladder

## Backward compatibility

Target the current design only. When a change breaks saved sounds, host automation or file formats, update the schema, tests and documentation together. Remove obsolete controls and storage. Do not add compatibility shims, migrations, aliases or reserved parameter slots. Reject incompatible data and tell the user what will break.

## Pull requests

Do not create or submit a pull request, including a draft or an upstream PR, without the user's explicit approval. Prepare the changes and checks first, then show the target repository, branch, proposed summary, and verification before asking to open it. Discussing a possible PR or authorizing implementation does not count as approval. A direct instruction to create or submit that PR does.

## REAPER interaction

Do not use computer-use or UI automation to inspect or control REAPER for this project. Verify plugins through source inspection, focused checks, builds, and installed bundle inspection instead.

## Plugin UI copy

Put usage instructions and explanations in the existing bottom tooltip area. Keep controls and containers free of inline helper text. Keep functional labels, current values, and actionable status visible in the UI.

## Triangle pads

Any 3-way triangle blend pad or triangular UI control must always be strictly equilateral (`height = width * sqrt(3) / 2`), fitted and centered inside its padded container bounds rather than stretched to a non-equilateral rectangle.

## Plugin installation

After changing a plugin, run that plugin's `scripts/install.sh`. The installation wrappers use `scripts/install-plugin.sh`, which clears the plugin's release artifact, builds from the current checkout, verifies the bundled executable, installs it, and verifies the installed bundle. `cargo xtask bundle` alone does not update the DAW installation.

Do not run `cargo test` after every edit. Tests stay in the repo. Default verify is a compile-check of the crate you touched.

## Default

`cargo check -p <crate>`

Plugin crate names: `afterimage`, `stage73`, `cp80`, `composure`, `damian-channel-strip`, `flattery`, `tape_stop`, `openwurli-ui`, `chordboard`, `automixer`, `dereverb`. Shared crates: `pleasant-dsp`, `pleasant-curves`, `pleasant-eq`, `pleasant-dynamics`, `pleasant-ui`, `pleasant-voice`. Piano engine crates are listed in the root workspace under `electric-pianos/`. Check `scd-packer`, `scd-plugin`, and `scd-core` from `scd-rust/`, their separate Cargo workspace.

- No `--workspace`
- No `--all-targets` unless tests or examples themselves changed
- Never check or test vendored crates: `nih_plug`, `nih_plug_vizia`, `baseview`, `vizia_baseview`

## Run tests when

- DSP, engine, params, math, or processing changed
- `cargo check` is clean but runtime behavior is in doubt
- The user asks, or a failure needs a targeted re-run

Then: `cargo test -p <crate> <optional_filter> --quiet`

Quote failing test names and the decisive assertion only. Do not paste passing test lists.

## Full suite

CI or an explicit user request. Not every agent turn.
