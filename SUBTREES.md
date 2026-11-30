# Subtree development

All plugins and the shared UI are Git subtrees with their full histories:

- `Damian Channel Strip/`: https://github.com/Ferglerz/Damian-Channel-Strip.git
- `Flattery/`: https://github.com/Ferglerz/Flattery.git
- `Tape Stop/`: https://github.com/Ferglerz/Tape-Stop.git
- `pleasant-ui/`: https://github.com/Ferglerz/pleasant-ui.git
- `scd-rust/`: https://github.com/Ferglerz/scd-rust.git
- `Composure_Rust/`: https://github.com/Ferglerz/Composure_Rust.git
- `electric-pianos/openwurli-ui/`: https://github.com/Ferglerz/openwurli-ui.git
- `chordboard/`: https://github.com/Ferglerz/Chordboard.git
- `Fundament/`: https://github.com/Ferglerz/Fundament.git

A normal clone includes their tracked files; no submodule initialization is
needed. Commit edits normally in audio-plugins, including coordinated changes
across plugins and shared code.

## Remote setup

Remotes are local Git configuration. On a new clone, register them once:

```sh
git remote add damian https://github.com/Ferglerz/Damian-Channel-Strip.git
git remote add flattery https://github.com/Ferglerz/Flattery.git
git remote add tape-stop https://github.com/Ferglerz/Tape-Stop.git
git remote add pleasant-ui https://github.com/Ferglerz/pleasant-ui.git
git remote add scd-rust https://github.com/Ferglerz/scd-rust.git
git remote add composure https://github.com/Ferglerz/Composure_Rust.git
git remote add openwurli-ui https://github.com/Ferglerz/openwurli-ui.git
git remote add chordboard https://github.com/Ferglerz/Chordboard.git
git remote add fundament https://github.com/Ferglerz/Fundament.git
```

## Two-way sync

Run from the audio-plugins root with a clean working tree. Import upstream
changes using the matching folder and remote:

```sh
git subtree pull --prefix="Damian Channel Strip" damian main
git subtree pull --prefix=Flattery flattery main
git subtree pull --prefix="Tape Stop" tape-stop main
git subtree pull --prefix=pleasant-ui pleasant-ui main
git subtree pull --prefix=scd-rust scd-rust main
git subtree pull --prefix=Composure_Rust composure main
git subtree pull --prefix=electric-pianos/openwurli-ui openwurli-ui main
git subtree pull --prefix=chordboard chordboard main
git subtree pull --prefix=Fundament fundament main
```

Export committed changes to an individual repository:

```sh
git subtree push --prefix="Damian Channel Strip" damian main
git subtree push --prefix=Flattery flattery main
git subtree push --prefix="Tape Stop" tape-stop main
git subtree push --prefix=pleasant-ui pleasant-ui main
git subtree push --prefix=scd-rust scd-rust main
git subtree push --prefix=Composure_Rust composure main
git subtree push --prefix=electric-pianos/openwurli-ui openwurli-ui main
git subtree push --prefix=chordboard chordboard main
git subtree push --prefix=Fundament fundament main
```

Run only the commands for repositories you intend to sync. Replace the final
`main` on a push with a feature branch name to publish for review. Pull and
resolve upstream changes before exporting if the remote has advanced; do not
force-push to bypass divergence. Keep these full-history imports consistent by
omitting `--squash`.

A normal `git push origin main` publishes audio-plugins only. Subtree pushes
export only the selected folder and do not include changes to sibling folders.
Publishing coordinated changes to separate repositories takes separate pushes.

`electric-pianos/` groups the Electric Pianos wrapper and its instrument
crates. The wrapper subtree includes the vendored OpenWurli DSP and its
upstream SIMD updates.

### Electric Pianos subtree relocation

Before the first wrapper export from the new prefix, register the move so
future exports continue the old wrapper history. Run this once from a clean
checkout at the commit that moves `openwurli-ui/` into `electric-pianos/`.
The registration merge keeps the workspace tree and adds the relocated
wrapper's export history as a parent.

```sh
relocation=$(git rev-parse HEAD)
prefix=electric-pianos/openwurli-ui
previous_checkout=$(mktemp -d)
git worktree add --detach "$previous_checkout" "$relocation^1"
previous=$(git -C "$previous_checkout" subtree split --prefix=openwurli-ui)
git worktree remove "$previous_checkout"
wrapper_tree=$(git rev-parse "$relocation:$prefix")
relocated=$(git commit-tree "$wrapper_tree" -p "$previous" -m 'Relocate the Electric Pianos wrapper')
git merge --no-ff -s ours "$relocated" \
  -m 'Register the relocated Electric Pianos subtree' \
  -m "$(printf 'git-subtree-dir: %s\ngit-subtree-mainline: %s\ngit-subtree-split: %s' "$prefix" "$relocation" "$relocated")"
```

## Cargo workspaces and shared code

The original plugins and `pleasant-ui` use the root Cargo workspace.
`scd-rust` retains its separate Cargo workspace; run its Cargo commands from
`scd-rust/`.

All plugins use the shared `pleasant-ui/` directory. The Electric Pianos
instrument crates also use the root `pleasant-dsp/` crate for instrument DSP.
Root Cargo dependency patches remain part of the integrated build configuration.

The patched NIH-plug, baseview, and Vizia runtime sources currently live under
`Damian Channel Strip/vendor/`. Keeping those sources inside Damian's subtree
lets its standalone export include the exact host patches it uses. The root
workspace and `scd-rust/Cargo.toml` point to that copy, so a standalone SCD
checkout also needs a sibling Damian checkout for those path patches. Moving
the forks to a neutral root directory requires a replacement dependency source
for standalone exports and verification of both Cargo workspaces and lockfiles.

## Supported build and installation checkout

Release builds and installation scripts are supported from the complete
`audio-plugins` checkout. Subtree exports preserve component history and source,
but are not standalone build distributions: they omit root `scripts/`, the
workspace configuration, and sibling shared libraries. In particular, the
Automixer, Damian, and Dereverb xtasks include the root post-bundle helper, and
all plugin installation wrappers call the root installer.

For a reproducible release, clone `audio-plugins`, enter the desired plugin
directory, and run `scripts/install.sh`. Do not copy the installer or patched
host dependencies into individual subtrees. Supporting independent releases
would require distributing versioned shared libraries and build tooling together.

The post-bundle helper takes its workspace path explicitly from each xtask; it
does not infer workspace ownership from the location where its source is included.
