# Preparing the Vocal corpus

The procedural smoke path needs no recordings, network access or review. Its tones test data flow. Use a real, separately reviewed corpus to make listening comparisons and train release candidates.

## Source review

Copy `sources.json` outside the checkout. The file lists the four proposed datasets, attribution, published checksums and blank review records. Read the original terms, included archive notices and performer or recording permissions for the exact material below. Check commercial training, processing on the intended machine and royalty-free distribution of the trained weights under MIT. Record the reviewer and a reference to the evidence for each approved source, then set its `commercial_training_and_mit_weights` flag to true. Keep evidence references suitable for a model card. Never put credentials or personal documents in this file.

The review is a human attestation. A [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) declaration alone leaves other rights, such as privacy or publicity, unresolved. If a permission is unclear, leave that source unapproved. This importer rejects incomplete approvals, altered source records and unknown archives. It sends no recordings anywhere. On Colab, fetch the public archives directly on the training machine. Keep private material out of cloud jobs.

| Candidate source | Material selected |
|---|---|
| [VCTK 0.92](https://datashare.ed.ac.uk/handle/10283/3443) | Trimmed mono mic 1 FLACs. Speaker numbers ending in 0 go to validation and 1 to test. The [TorchAudio checksum](https://raw.githubusercontent.com/pytorch/audio/main/src/torchaudio/datasets/vctk.py) pins the ZIP. |
| [VocalSet 1.2](https://zenodo.org/records/1442513) | Singer-organized WAVs. Male 1 and female 1 go to validation, male 2 and female 2 to test. Duplicate PCM is removed within each singer. |
| [MeshRIR](https://zenodo.org/records/10852693) | S1-M3969 NumPy impulse responses, training only. |
| [UPV_RIR_DB 0.2](https://zenodo.org/records/19371528) | Up to eight evenly spaced channels per AR measurement. 8G4C is for training, 4P13 for validation and 4D26 for test. Photos, auxiliary RT files and binaural measurements are excluded. |

All remaining voices go to training. Identical decoded audio crossing groups blocks preparation. Distinct capture positions in a single room always stay together. Reassess the split when extending the source catalog.

## Commands

Run from `dereverb/training` with the training dependencies installed. Allow about 35 GB of free disk space on the training machine, including the approximately 20 GB of archives. Use local storage for the many small prepared files.

```sh
python -m vocal.rights fetch --root /data/vocal --config /data/reviewed.json
python -m vocal.rights prepare --root /data/vocal --config /data/reviewed.json
python -m vocal.rights verify --root /data/vocal --config /data/reviewed.json
```

For a manual download, place the exact listed ZIPs from the publisher pages under `/data/vocal/archives` and skip fetch. A repeated fetch verifies existing archives and skips completed downloads. Preparation verifies the pinned publisher checksums, records SHA-256 for every archive and audio blob, and writes `manifest.json` only after checking all splits. The manifest fingerprint binds payloads, source records, splits and approvals. Verification rereads every indexed audio blob. An example also checks its own hashes at load time. Treat the reviewed manifest and approved checkpoint lineage as trusted records, keep them with the run, and repeat review if provenance changes.

## Pairs and attribution

Examples are reproducible from the corpus fingerprint, seed, split, length and index. Each ten consecutive indices balance speech and singing. Training uses 20% clean, 40% measured and 40% simulated examples. Some simulated scenes move between rooms. Matched background noise in some training pairs discourages unintended denoising. Held-out indices replace the final simulated pair with long synthetic effect tails. Use at least two seconds per held-out example for a full second of source silence.

All pairs use 48 kHz and a common gain. Impulses are referenced to direct arrival. Natural retains the first 35 ms with a 2 ms taper. Dry uses the time-aligned source. Room labels are estimated decay time in seconds and direct-to-reverberant ratio in dB, with a zero pair for clean or changing rooms. Measured labels use approximate first-arrival detection and a decay estimate from the −5 to −25 dB interval. Check direct alignment on representative measured examples before a full run.

For distributed weights, retain source credits, links and the CC BY license link. Describe selection, resampling, trimming, gain changes, synthesized mixtures and convolution. Apply MIT only to approved original weights. Do not include the corpus in a plugin or publish excerpts automatically.
