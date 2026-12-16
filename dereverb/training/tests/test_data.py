"""Exercise the public importer with tiny local, explicitly fake archives."""
from copy import deepcopy
import hashlib
import io
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch
from zipfile import ZipFile

import numpy as np
from scipy.io import savemat
import soundfile as sf

from vocal import data, rights


def fixtures(root):
    archives = root / "archives"
    archives.mkdir()
    config = json.loads(rights.CATALOG.read_text())
    rng = np.random.default_rng(123)
    for key, record in config.items():
        for name in record["files"]:
            path = archives / name
            with ZipFile(path, "w") as z:
                if key in ("vctk", "vocalset"):
                    for i in range(3):
                        buf = io.BytesIO()
                        sf.write(buf, rng.uniform(-1, 1, 12000), 48000,
                                 format="FLAC" if key == "vctk" else "WAV")
                        if key == "vctk":
                            p = f"wav48_silence_trimmed/p22{i}/p22{i}_001"
                            for mic in (1, 2):
                                z.writestr(f"{p}_mic{mic}.flac", buf.getvalue())
                        else:
                            z.writestr(f"FULL/male{i + 1}/scales/a.wav", buf.getvalue())
                            z.writestr("BY_VOWEL/a/m%d.wav" % i, buf.getvalue())
                else:
                    ir = rng.normal(0, 0.01, (2, 16000)) * np.exp(-np.arange(16000) / 5000)
                    ir[:, 500] = 1
                    buf = io.BytesIO()
                    if key == "meshrir":
                        np.save(buf, ir[0])
                        z.writestr("S1-M3969_npy/ir_0.npy", buf.getvalue())
                    else:
                        meta = {"general": {"process_factors": {"fs": 44100}}}
                        prefix = path.stem + "_" if "8G4C" in name else ""
                        z.writestr(f"{path.stem}/{prefix}metadata.json", json.dumps(meta))
                        savemat(buf, {"RIR": ir.T, "fs": 44100})
                        for subdir in ("AR", "AR/RT", "BI", "DH"):
                            z.writestr(f"{path.stem}/RC1/SC1/{subdir}/r.mat", buf.getvalue())
            record["files"][name] = "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()
    (root / "test-catalog.json").write_text(json.dumps(config))
    for record in config.values():
        record["review"] = dict(reviewer="test", evidence="local fixtures only",
                                commercial_training_and_mit_weights=True)
    return config


class DataTest(unittest.TestCase):
    def test_matlab_73_impulses(self):
        import h5py
        buf = io.BytesIO()
        x = np.linspace(-1., 1., 48000)
        with h5py.File(buf, "w") as handle:
            handle.create_dataset("experiment/RIR", data=x)
            handle.create_dataset("experiment/fs", data=48000)
        np.testing.assert_array_equal(rights._mat_rirs(buf.getvalue()), x)

    def test_procedural_smoke(self):
        ds = data.VocalDataset(None, "val", seconds=2, seed=3, smoke=True)
        rows = [ds[i] for i in range(10)]
        self.assertEqual(sum(r["kind"] == "singing" for r in rows), 5)
        self.assertEqual(sum(r["condition"] == "clean" for r in rows), 2)
        for row in rows:
            self.assertTrue(row["id"].startswith("smoke-"))
            self.assertNotEqual(row["condition"], "measured")
            for key in ("dry", "natural", "mixture"):
                self.assertEqual(row[key].dtype, np.float32)
                self.assertEqual(row[key].shape, (96000,))
                self.assertTrue(np.all(np.isfinite(row[key])))
                self.assertLess(np.abs(row[key]).max(), 1)
            self.assertFalse(np.any(row["dry"][-48000:]))
            if row["condition"] == "clean":
                np.testing.assert_array_equal(row["room"], [0, 0])
                np.testing.assert_array_equal(row["mixture"], row["dry"])
                np.testing.assert_array_equal(row["natural"], row["dry"])
            else:
                self.assertGreater(np.max(abs(row["mixture"][-48000:])), 1e-4)
                self.assertLess(np.max(abs(row["natural"][-46000:])), 1e-5)
        np.testing.assert_array_equal(rows[3]["mixture"], ds[3]["mixture"])
        self.assertFalse(np.array_equal(rows[3]["mixture"],
                                        data.VocalDataset(None, "test", 2, 3, True)[3]["mixture"]))

    def test_reviews_and_payloads(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            with self.assertRaises(ValueError):
                rights.verify(root)
            with self.assertRaisesRegex(ValueError, "Missing rights"):
                rights.prepare(root, json.loads(rights.CATALOG.read_text()))
            config = fixtures(root)
            with patch.object(rights, "CATALOG", root / "test-catalog.json"):
                modified = deepcopy(config)
                modified["vocalset"]["license"] = "CC-BY-NC-4.0"
                with self.assertRaisesRegex(ValueError, "Unrecognized"):
                    rights.prepare(root, modified)
                report = rights.prepare(root, config)
                self.assertEqual(report, rights.verify(root))
                self.assertEqual(report, rights.verify(root, config))
                changed = deepcopy(config)
                changed["upv"]["review"]["evidence"] = "updated terms"
                with self.assertRaisesRegex(ValueError, "Current approvals"):
                    rights.verify(root, changed)
                self.assertEqual(report, rights.prepare(root, config))
                for row in rights.load(root)[0]:
                    if row["kind"] == "rir":
                        self.assertNotIn(b"PEAK", rights.read_item(root, row)[:64])
                self.assertEqual(report["counts"]["train/rir"], 3)
                self.assertEqual(report["counts"]["val/singing"], 1)
                self.assertEqual(report["counts"]["val/speech"], 1)
                splits = []
                for split in rights.SPLITS:
                    ds = data.VocalDataset(root, split, 0.2)
                    sample = ds[3]
                    self.assertEqual(sample["condition"], "measured")
                    self.assertGreater(sample["room"][0], 0)
                    self.assertTrue(np.isfinite(sample["mixture"]).all())
                    splits.append({r["group"] for kind in ds.rows.values() for r in kind})
                self.assertEqual(len(set.union(*splits)), sum(map(len, splits)))
                manifest = root / "manifest.json"
                original = manifest.read_text()
                doc = json.loads(original)
                row = doc["corpus"]["items"][0]
                row["split"] = "train" if row["split"] == "test" else "test"
                doc["fingerprint"] = rights._fingerprint(doc["corpus"])
                manifest.write_text(json.dumps(doc))
                with self.assertRaisesRegex(ValueError, "Invalid"):
                    rights.verify(root)
                manifest.write_text(original)
                (root / "corpus" / row["sha256"]).write_bytes(b"tampered")
                with self.assertRaisesRegex(ValueError, "Modified"):
                    rights.verify(root)
                (root / "archives" / "VCTK-Corpus-0.92.zip").write_bytes(b"tampered")
                with self.assertRaisesRegex(ValueError, "Archive checksum"):
                    rights.prepare(root, config)


if __name__ == "__main__":
    unittest.main()
