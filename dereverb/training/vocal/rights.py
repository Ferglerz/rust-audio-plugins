"""Reviewed, content-addressed imports. Run with python -m vocal.rights --help."""
from __future__ import annotations

import argparse
from collections import Counter
import hashlib
import io
import json
from pathlib import Path, PurePosixPath
import re
import shutil
import urllib.request
from zipfile import ZipFile

import numpy as np
from scipy.io import loadmat, wavfile
import soundfile as sf


CATALOG = Path(__file__).resolve().parents[1] / "sources.json"
SPLITS = ("train", "val", "test")
ROOM_SPLITS = {
    "S1-M3969_npy": "train",
    "Room_iTEAM_8G4C_mat": "train",
    "Room_Teleco_4P13_mat": "val",
    "Room_Teleco_4D26_mat": "test",
}
KINDS = {"vctk": "speech", "vocalset": "singing", "upv": "rir", "meshrir": "rir"}
SHA256 = re.compile("[a-f0-9]{64}")


def _json(path):
    try:
        return json.loads(Path(path).read_text(encoding="utf-8"))
    except (OSError, UnicodeError, ValueError) as exc:
        raise ValueError(f"Missing or unreadable corpus document {path}") from exc


def _review(config):
    # The public source records are pinned. A copy can add approvals only.
    catalog = _json(CATALOG)
    if not isinstance(config, dict) or set(config) != set(catalog):
        raise ValueError("Expected exactly the source IDs in sources.json")
    for key, record in config.items():
        pinned = catalog[key]
        if (not isinstance(record, dict) or record.get("license") != "CC-BY-4.0"
                or dict(record, review=pinned["review"]) != pinned):
            raise ValueError(f"Unrecognized source or changed terms for {key}")
        review = record.get("review")
        if (not isinstance(review, dict) or review.get("commercial_training_and_mit_weights") is not True
                or any(not isinstance(review.get(k), str) or not review[k].strip()
                       for k in ("reviewer", "evidence"))):
            raise ValueError(f"Missing rights review for {key}. See DATA.md")


def _archive_hash(path, expected):
    algorithm, checksum = expected.split(":")
    publisher = hashlib.new(algorithm)
    sha = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            publisher.update(block)
            sha.update(block)
    if publisher.hexdigest() != checksum:
        raise ValueError(f"Archive checksum mismatch for {path.name}")
    return sha.hexdigest()


def _archives(root, config, fetch):
    _review(config)
    folder = root / "archives"
    folder.mkdir(parents=True, exist_ok=True)
    for key, record in sorted(config.items()):
        for filename, checksum in sorted(record["files"].items()):
            path = folder / filename
            if fetch and not path.exists():
                url = record.get("download", f"{record['url']}/files/{filename}?download=1")
                part = path.with_suffix(".part")
                print(f"Fetching {url}", flush=True)
                with urllib.request.urlopen(url, timeout=120) as response, part.open("wb") as out:
                    shutil.copyfileobj(response, out, 1024 * 1024)
                digest = _archive_hash(part, checksum)
                part.replace(path)
            else:
                digest = _archive_hash(path, checksum)
            yield key, path, digest


def _split(source, group):
    if source == "vctk" and re.fullmatch(r"[ps][0-9]+", group):
        return {0: "val", 1: "test"}.get(int(group[1:]) % 10, "train")
    if source == "vocalset" and re.fullmatch(r"(fe)?male[0-9]+", group):
        return {"female1": "val", "male1": "val", "female2": "test", "male2": "test"}.get(group, "train")
    if source in ("upv", "meshrir") and group in ROOM_SPLITS:
        return ROOM_SPLITS[group]
    raise ValueError(f"Invalid group {group} for {source}")


def _voice_group(source, path):
    if source == "vctk":
        if ("wav48_silence_trimmed" in path.parts and path.name.endswith("_mic1.flac")
                and path.name.startswith(path.parent.name + "_")):
            return path.parent.name
    elif path.suffix.lower() == ".wav":
        # Only the singer hierarchy, regardless of the outer ZIP directory.
        for folder in path.parts[:-1]:
            if re.fullmatch(r"(fe)?male[0-9]+", folder.lower()):
                return folder.lower()
    return None


def _mat_rirs(buf):
    """Select the unique long numeric RIR tensor, including MATLAB v7.3."""
    def arrays(obj):
        if isinstance(obj, dict):
            for value in obj.values():
                yield from arrays(value)
        elif isinstance(obj, (list, tuple)):
            for value in obj:
                yield from arrays(value)
        elif isinstance(obj, np.ndarray) and obj.dtype.kind in "fi" and max(obj.shape, default=0) >= 4096:
            yield obj

    if buf.startswith(b"MATLAB 7.3") or buf.startswith(b"\x89HDF"):
        import h5py
        with h5py.File(io.BytesIO(buf)) as f:
            candidates = []

            def visit(name, dataset):
                if (not name.startswith("#") and isinstance(dataset, h5py.Dataset)
                        and dataset.dtype.kind in "fi" and max(dataset.shape, default=0) >= 4096):
                    candidates.append(dataset[()])

            f.visititems(visit)
    else:
        candidates = list(arrays(loadmat(io.BytesIO(buf), simplify_cells=True)))
    if len(candidates) != 1:
        raise ValueError(f"Expected one UPV impulse tensor, found {len(candidates)}")
    return candidates[0]


def _ir_files(source, archive, path, fs):
    if source == "meshrir":
        if path.suffix != ".npy" or not path.name.startswith("ir_"):
            return
        data = np.load(io.BytesIO(archive.read(str(path))), allow_pickle=False)
    elif path.parent.name == "AR" and path.suffix.lower() == ".mat":
        data = _mat_rirs(archive.read(str(path)))
    else:
        return
    axis = int(np.argmax(data.shape))
    length = data.shape[axis]
    if not 0.08 * fs <= length <= 8 * fs:
        raise ValueError(f"Unexpected impulse length in {path}")
    responses = np.moveaxis(data, axis, -1).reshape(-1, length)
    # Avoid overweighting near-identical array elements at one location.
    for i in np.linspace(0, len(responses) - 1, min(8, len(responses)), dtype=int):
        wav = io.BytesIO()
        # libsndfile adds the creation time to the FLOAT WAV PEAK chunk.
        # Identical source archives must yield identical manifest hashes.
        wavfile.write(wav, fs, np.asarray(responses[i], dtype=np.float32))
        yield f"{path}#{i}", wav.getvalue()


def _records(source, path):
    with ZipFile(path) as archive:
        members = [PurePosixPath(name) for name in sorted(archive.namelist())
                   if not any(s.startswith((".", "__")) for s in name.split("/"))]
        fs = 48000
        if source == "upv":
            names = {"metadata.json", f"{path.stem}_metadata.json"}
            files = [p for p in members if p.name in names and p.parent.name == path.stem]
            if len(files) != 1:
                raise ValueError(f"Expected a single room metadata file in {path.name}")
            metadata = files[0]
            fs = int(json.loads(archive.read(str(metadata)))["general"]["process_factors"]["fs"])
        for member in members:
            if KINDS[source] == "rir":
                for origin, blob in _ir_files(source, archive, member, fs):
                    yield path.stem, origin, blob
            else:
                group = _voice_group(source, member)
                if group:
                    yield group, str(member), archive.read(str(member))


def _fingerprint(document):
    wire = json.dumps(document, sort_keys=True, separators=(",", ":"), allow_nan=False)
    return hashlib.sha256(wire.encode()).hexdigest()


def read_item(root, row):
    digest = row["sha256"]
    if not isinstance(digest, str) or not SHA256.fullmatch(digest):
        raise ValueError("Invalid audio checksum")
    try:
        blob = (Path(root) / "corpus" / digest).read_bytes()
    except OSError as exc:
        raise ValueError(f"Missing prepared audio {digest}") from exc
    if hashlib.sha256(blob).hexdigest() != digest:
        raise ValueError(f"Modified prepared audio {digest}")
    return blob


def _check(root, doc, full):
    config = doc["sources"]
    _review(config)
    expected = {name: checksum for record in config.values() for name, checksum in record["files"].items()}
    if set(doc["archives"]) != set(expected):
        raise ValueError("Missing archive provenance")
    for name, sha in doc["archives"].items():
        if not SHA256.fullmatch(sha) or (expected[name].startswith("sha256:") and expected[name] != "sha256:" + sha):
            raise ValueError(f"Invalid archive checksum for {name}")
    seen, archives = set(), set()
    counts = Counter()
    for row in doc["items"]:
        key, group = row["source"], row["group"]
        name, digest = row["archive"], row["sha256"]
        if (row["split"] != _split(key, group) or row["kind"] != KINDS[key]
                or name not in config[key]["files"] or not row["origin"]
                or (row["kind"] == "rir" and group != Path(name).stem)
                or not SHA256.fullmatch(digest) or digest in seen):
            raise ValueError(f"Invalid or duplicate corpus item {digest}")
        seen.add(digest)
        archives.add(name)
        counts[f"{row['split']}/{row['kind']}"] += 1
        if full:
            read_item(root, row)
    if archives != set(expected) or any(not counts[f"{s}/{k}"] for s in SPLITS for k in KINDS.values()):
        raise ValueError("Need speech, singing and measured rooms in every split and audio from each listed archive")
    return {
        "fingerprint": _fingerprint(doc),
        "counts": dict(counts),
        "approvals": [dict(id=key, **record) for key, record in sorted(config.items())],
        "archive_sha256": doc["archives"],
    }


def prepare(root, config):
    root = Path(root)
    folder = root / "corpus"
    folder.mkdir(parents=True, exist_ok=True)
    doc = {"sources": config, "archives": {}, "items": []}
    seen = {}
    for key, archive, sha in _archives(root, config, False):
        print(f"Indexing {archive.name}", flush=True)
        doc["archives"][archive.name] = sha
        for group, origin, blob in _records(key, archive):
            signal, fs = sf.read(io.BytesIO(blob), dtype="float32")
            if (signal.ndim != 1 or fs < 44100 or not np.isfinite(signal).all()):
                raise ValueError(f"Expected finite full-band mono audio in {origin}")
            if len(signal) < fs * 0.08 or not np.any(signal):
                continue
            pcm_hash = hashlib.sha256(signal.tobytes()).digest()
            if pcm_hash in seen:
                if seen[pcm_hash] != (key, group):
                    raise ValueError(f"Duplicate audio across groups at {origin}")
                continue
            seen[pcm_hash] = (key, group)
            digest = hashlib.sha256(blob).hexdigest()
            path = folder / digest
            if not path.exists():
                path.write_bytes(blob)
            doc["items"].append(dict(source=key, group=group, kind=KINDS[key], split=_split(key, group),
                                     archive=archive.name, origin=origin, sha256=digest))
    report = _check(root, doc, True)
    temp = root / "manifest.tmp"
    temp.write_text(json.dumps({"fingerprint": report["fingerprint"], "corpus": doc}, sort_keys=True))
    temp.replace(root / "manifest.json")
    return report


def load(root, *, full=False):
    manifest = _json(Path(root) / "manifest.json")
    try:
        doc = manifest["corpus"]
        report = _check(root, doc, full)
        if manifest["fingerprint"] != report["fingerprint"]:
            raise ValueError("Changed corpus fingerprint. Prepare a new manifest.")
        return doc["items"], report
    except (KeyError, TypeError, AttributeError) as exc:
        raise ValueError("Malformed corpus manifest") from exc


def verify(root, config=None):
    report = load(root, full=True)[1]
    if config is not None:
        _review(config)
        if report["approvals"] != [dict(id=key, **record) for key, record in sorted(config.items())]:
            raise ValueError("Current approvals differ from the prepared corpus")
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("fetch", "prepare", "verify"))
    parser.add_argument("--root", type=Path, required=True)
    parser.add_argument("--config", type=Path)
    args = parser.parse_args()
    if args.action == "verify":
        report = verify(args.root, _json(args.config) if args.config else None)
    elif args.config is None:
        parser.error("Specify --config with your reviewed copy of sources.json")
    elif args.action == "prepare":
        report = prepare(args.root, _json(args.config))
    else:
        report = {path.name: sha for _, path, sha in _archives(args.root, _json(args.config), True)}
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
