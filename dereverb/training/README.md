# Vocal preview

Vocal is a streaming Dereverb engine for speech and singing in recorded rooms. It is available behind the `vocal-preview` feature. The normal plugin installer leaves it out.

![Vocal preview with the Natural to Dry control](../docs/ui-vocal-preview-dark.png)

[Light theme](../docs/ui-vocal-preview-light.png) · [Local pilot measurements](micro-results.json) · [Corpus review](DATA.md) · [Optional notebook](Vocal.ipynb)

## What the pilot established

Each variant trained from scratch on the local CPU for eight updates of two 400 ms synthetic clips. A repeat produced byte-identical ONNX files. No recordings, public datasets, pretrained weights, external training services or paid compute were used. The three sets of original pilot weights carry the [MIT notice](WEIGHTS-MIT.txt). The plugin and its existing models retain their respective licenses.

The mask baseline scored best on the tiny validation set. All three models fit the playback budget in short stereo trials. All three missed the room-removal thresholds. At Natural with full Transient Guard, the room-conditioned model left 7.53 dB more normalized tail energy than DTLN on the speech-like probes and 4.78 dB more than WPE 10 ms on singing-like probes. **These measurements test the pipeline. Performance on human voices remains unknown.** Procedural runs cannot pass release staging.

## Engine and training targets

The model uses 48 kHz audio, a 960-sample Fourier transform and a 480-sample hop. Each inference uses five frames with one future hop. A full-band recurrent network guides a shared recurrent filter across 48 bands. The three variants use the same targets and validation score.

| Variant | Inputs and filtering |
| --- | --- |
| `mask` | Five log magnitudes per bin and two real masks |
| `corr` | Adds complex inter-frame correlations with partial phase normalization and estimates two five-tap complex filters |
| `room` | Adds 16 slowly varying features with a half-second time constant, trained with decay time and direct-to-reverberant ratio labels |

The [inter-frame correlation study](https://arxiv.org/abs/2603.14986), [room embedding research](https://arxiv.org/abs/2609.31041) and [work on enhancement targets](https://arxiv.org/abs/2603.02641) motivated these experiments. This implementation has its own model, training objectives and streaming constraints.

The heads estimate the late and early reflections of the previous frame. At full Strength before guard processing the result is `input − late − dryness × early`, with all three spectra at the same original gain. Natural aims to retain the first 35 ms of the impulse response, tapering the last 2 ms. Dry aims at the time-aligned source. Dryness is continuous, independently automatable and smoothed over 20 ms. Strength still controls how much processing is applied.

Training scores both endpoints and an interpolated target, combining waveform, multi-resolution complex and magnitude spectra, harmonic motion, clean identity and tail errors. Room prediction contributes only during training. Validation averages the two voice categories equally.

## Reproduce a local micro-run

Run from `dereverb/training` using Python 3.12. The commands use a fresh output folder. Training itself needs no network access.

```sh
python3.12 -m venv .venv
source .venv/bin/activate
python -m pip install -r requirements.txt
python -m unittest discover -s tests -q

for variant in mask corr room; do
  python -m vocal.train --smoke --device cpu --variant "$variant" \
    --seed 73 --steps 8 --batch 2 --seconds 0.4 --save-every 4 \
    --output "runs/local/$variant"
done
python -m vocal.select runs/local
```

Smoke mode caps training at 32 updates, four examples per update and one second per example. To resume, add `--resume` to the same command. The requested steps include completed updates. The recipe and corpus fingerprint must match. Keep each run's files together under the ignored `runs/` directory.

* `latest.pt` contains the optimizer and progress. `best.pt` is selected by validation loss in `metrics.json`.
* `speech.wav` and `singing.wav` contain five synchronized channels from the selected checkpoint. They carry the input, predicted Natural, predicted Dry, Natural target and Dry target in that order.
* `candidate.onnx` is a fixed-shape CPU graph. `candidate.json` carries its source, training and checksum information. The `.parity.f32` and `.wave.f32` files supply reference spectra and waveforms to the Rust tests.

## Test on the target Mac

Use the full workspace for these commands. The optional untrained check can establish runtime costs before training. Use a new output directory for each comparison.

```sh
python -m vocal.pilot --untrained runs/random-room --variant room
run=runs/local/room
python -m vocal.pilot --model "$run/candidate.onnx"
python -m vocal.evaluate --smoke --model "$run/candidate.onnx" \
  --output "$run/comparison" --count 10 --seconds 2
```

The pilot compares Python, ONNX and Rust output, checks sample-rate conversion and compares the real-time worker to synchronous processing. It records two paced runs of 384 measured stereo callbacks each, 128 frames at 48 kHz, after warmup. Reported latency must remain 2,880 samples (60 ms) with no misses or dry fallbacks. Other host rates include resampling delay. Callback time excludes work performed asynchronously. These short tests do not establish sustained performance across hosts or channel counts.

To build a local preview from the workspace root, point `VOCAL_MODEL` at the absolute path to the selected graph. Only embed weights whose provenance you have verified.

```sh
VOCAL_MODEL="$PWD/dereverb/training/runs/local/room/candidate.onnx" \
  cargo xtask bundle dereverb --release --features vocal-preview
python3 -B dereverb/scripts/check-installed.py --vocal-preview target/bundled/Dereverb.clap
```

The preview build embeds the graph at compile time. With no graph the Vocal path falls back to latency-aligned dry audio. This command builds into `target/bundled`. The normal installation command remains `./dereverb/scripts/install.sh`.

## Optional reviewed training and release checks

The notebook and CLI use the same modules. The notebook defaults to a four-step procedural CPU test. Its larger CUDA run is disabled. For a future Colab session, place a copy of this training directory under `/content/training`, omitting runs, environments, data and approvals. Set a persistent output folder. The notebook does not provision compute or start a service. The CUDA and real-archive paths have only been exercised with local substitutes or reviewed in source.

Before any real run follow [DATA.md](DATA.md). The four source records ship unapproved. The importer requires evidence of commercial training rights and royalty-free MIT weight distribution for each source. Keep separate data attribution and preserve the approval record. Recheck approvals if terms change. Use a new manifest and training run when provenance changes. No third-party model is used as a teacher or initialization.

For an approved training environment, use `--root /data/vocal` in place of `--smoke`. Set `--device cuda`, an explicit training budget, batch size, clip length and checkpoint interval. Keep those settings and seed identical for the three variants. Training uses automatic mixed precision on CUDA with smaller accumulated batches on memory pressure. Use `--fp32` for a full-precision run. Select one candidate with `python -m vocal.select runs/reviewed` before testing on the held-out split.

On a Mac with the reviewed corpus and identical recipe, verify the selected graph and its evidence. Set `run` to the chosen variant's folder.

```sh
python -m vocal.rights verify --root /data/vocal --config /data/reviewed.json
python -m vocal.pilot --model "$run/candidate.onnx"
python -m vocal.evaluate --root /data/vocal --model "$run/candidate.onnx" \
  --count 30 --seconds 4 --output "$run/comparison"
```

The Rust renderer compares DPDFNet Live and HQ, WPE 10 and 20 ms, DTLN and the candidate at Natural, midpoint and Dry with Transient Guard at 0 and 100%. For each condition the strongest existing mode is selected by validation SI-SDR with tail power as a tiebreaker. Only held-out test clips contribute to the final comparison. Printed effects and midpoint behavior appear in the report as diagnostics.

Staging requires at least 30 clips per split of at least two seconds each. Both endpoints at each guard setting must pass separately for speech and singing.

| Median test measure | Requirement |
| --- | --- |
| Room SI-SDR improvement | At least 1 dB |
| Level-normalized tail reduction | At least 3 dB |
| Absolute clean gain change | Below 0.5 dB |
| Clean high-band error | At most 1 dB |
| Clean singing pitch and harmonic errors | At most 25 cents and 1 dB respectively |

Use the level-matched A/B files in `comparison/listening/`. Give a listener a copy of `ballot.json` and keep `key.json` hidden. Replace each null with `"A"`, `"B"` or `"tie"` and save the copy as `votes.json`. The ballot covers the first six room comparisons per voice category at default guard, including both endpoints. Ties count toward the denominator. Each category requires a strict majority for Vocal.

```sh
python -m vocal.stage --run "$run" --comparison "$run/comparison" \
  --root /data/vocal --votes "$run/comparison/votes.json" --output runs/staged
```

Staging checks the corpus, recipe, graph digest, timing, objective results and matching blind ballot. It writes a local directory with the graph, MIT notice, data attribution and model card for review. It never publishes, installs or enables the model.
