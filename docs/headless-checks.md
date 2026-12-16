# Headless plugin verification

Run from the repository root. The Python hosts use the macOS CLAP executables in
the current user's Audio Plug-Ins folder. They do not launch an audio application.
Rebuild changed products with their installers before measuring.

## Regression scenarios

```sh
plugins="$HOME/Library/Audio/Plug-Ins/CLAP"
python3 -B "Tape Stop/scripts/verify-clap.py" "$plugins/Tape Stop.clap"
python3 -B chordboard/scripts/verify-clap.py "$plugins/Chordboard.clap"
python3 -B chordboard/scripts/verify-clap.py "$plugins/Chordboard.clap" \
    --arpeggiator --midi-delay --play-contract --glissando --extensions \
    --held-chord --strum-controls --split-controls
python3 -B scripts/verify-delayed.py
python3 -B dereverb/scripts/check-installed.py
```

The Tape Stop test exercises power and bypass separately with an expression pedal
and a ramp. The Chordboard tests cover the tracker-v2 state, clock deadlines,
sample offsets, routed MIDI and ownership of releases. The delayed-output check
compares impulse peaks against host latency for Composure and Automixer, sends
nonfinite samples, checks a delayed sub-kick and compares Flattery against an
uninterrupted render. The sub-kick is independent of the optional sample pack.
Dereverb explicitly requests offline rendering through the CLAP render extension.

The Rust contract runs each advertised layout at several sample rates, compares
reset renders at 48 kHz across different partitions, and continues for at least
the reported latency plus 8192 frames. It counts allocations and frees on the
calling Rust thread. This excludes worker activity and native library allocators.
Run the relevant crate's `realtime_contract` integration test. Afterimage uses
the library filter `realtime_audio_contract`. Run SoundChef commands from
`scd-rust`.

## Callback measurements

```sh
python3 -B scripts/benchmark-clap.py --rates 48000 --frames 128 --cases live hq duo road mix
python3 -B scripts/benchmark-clap.py --automation > /tmp/pleasant-automation.jsonl
```

The default matrix runs at 44.1, 48 and 96 kHz with 64, 128 and 512 frames.
Pianos use 8 and 32 notes. Automixer uses 1, 4 and 8 instances in series.
Automated runs send one change every eight samples. Each row excludes a
48-block warm-up. Thread CPU covers the processing thread, while wall time
includes scheduling delays and CLAP callbacks into the host. The host sums
callback durations for each set of instances. It excludes signal construction
and sleep. A miss means the summed wall time exceeded frames divided by rate.

Use a quiet machine and compare multiple runs with the same settings. The
benchmark paces callbacks to give asynchronous processors time to work.
`aligned_dry_blocks` counts whole Live blocks matching the delayed input within
1e-7. It can flag fallback even when all callbacks finish on time. It cannot
distinguish deliberate dry output from fallback, or detect every partial block.
Compare with the synchronized Rust worker test before drawing conclusions.

## Packaging

Stage 73 and CP80 remain library adapters with standalone features enabled by
default. Electric Pianos disables those adapters and retains the drawing modules
for the instrument panels. Both legacy installation scripts delegate to Electric
Pianos. Their independent bundler entries are retired. Keep all installed names,
automation IDs and state keys stable when adding instruments.


## Local measurements on December 15, 2026

Two paced 48 kHz runs used 128 frames per callback and a 2.67 ms deadline.
Each pair lists the first and second run. The [measurement log](callback-results.jsonl)
also includes automated 44.1 and 96 kHz runs. The measurements describe synthetic
signals on this Mac. Plugin instances were processed serially.

| Scenario | CPU p99 (ms) | Wall p99 (ms) | Deadlines missed in 768 callbacks |
|---|---:|---:|---:|
| Dereverb Live | 0.056 / 0.021 | 0.075 / 0.024 | 0 |
| Dereverb HQ | 5.724 / 4.562 | 5.742 / 4.780 | 206 |
| Hohner Duo, 8 notes | 1.279 / 1.537 | 1.294 / 1.634 | 0 |
| Hohner Duo, 32 notes | 2.875 / 1.864 | 3.019 / 1.873 | 9 |
| Roadmaster, 8 notes | 1.648 / 1.725 | 1.658 / 1.737 | 0 |
| Roadmaster, 32 notes | 2.738 / 2.123 | 3.157 / 2.324 | 19 |
| Automixer × 1 | 0.158 / 0.149 | 0.182 / 0.161 | 0 |
| Automixer × 4 | 0.514 / 0.473 | 0.535 / 0.488 | 0 |
| Automixer × 8 | 0.841 / 0.595 | 0.868 / 0.602 | 0 |

Neither clean Live run had a whole block matching delayed dry input. An earlier
stress run during compilation had 98 such blocks out of 384 despite zero callback
deadline misses. Worker availability matters even with substantial callback headroom.
HQ runs synchronous inference because it has no spare alignment padding.
