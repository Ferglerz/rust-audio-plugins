"""Stage approved weights and their notices for review. Never publish or install."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil

from . import rights
from .evaluate import ballot
from .pilot import timing_pass
from .train import recipe_hash, write_json


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def listening_results(key, votes):
    # The key uses the same stem as the anonymized A/B clips, minus the letter.
    totals = {}
    for stem, pair in key.items():
        _, kind, condition, target, guard = stem.rsplit("-", 4)
        if condition not in ("simulated", "measured") or target == "mid" or guard != "100":
            continue
        choice = votes.get(stem)
        if choice not in ("A", "B", "tie") or target not in pair.values():
            raise ValueError(f"Missing or invalid blind response for {stem}")
        score = totals.setdefault(kind, {"wins": 0, "pairs": 0})
        score["pairs"] += 1
        score["wins"] += int(pair.get(choice) == target)
    for kind in ("speech", "singing"):
        score = totals.get(kind)
        if not score or score["pairs"] < 6 or 2 * score["wins"] <= score["pairs"]:
            raise ValueError(f"No blind majority for {kind}")
    return totals


def stage(run, comparison, root, votes, output):
    metadata = read(run / "candidate.json")
    cfg = metadata["config"]
    if cfg["smoke"] is not False or metadata["status"] != "experimental":
        raise ValueError("Procedural smoke weights are never a release candidate")
    sources = rights.verify(root)
    if (cfg["recipe"] != recipe_hash() or cfg["fingerprint"] != sources["fingerprint"]
            or metadata["sources"] != sources):
        raise ValueError("Changed training recipe or corpus provenance")
    model = (run / "candidate.onnx").read_bytes()
    digest = hashlib.sha256(model).hexdigest()
    evaluation = read(comparison / "report.json")
    timing = read(run / "candidate.timing.json")
    if (metadata["export"]["sha256"] != digest or evaluation["model_sha256"] != digest
            or timing["model_sha256"] != digest):
        raise ValueError("Evidence belongs to another model")
    if not timing_pass(timing):
        raise ValueError("Incomplete or failed playback measurement")
    groups = [f"{kind}/{target}/{guard}" for kind in ("speech", "singing")
              for target in ("natural", "dry") for guard in (0, 100)]
    if (evaluation["smoke"] is not False or evaluation["fingerprint"] != cfg["fingerprint"]
            or evaluation["objective_pass"] is not True or evaluation["count"] < 30
            or evaluation["seconds"] < 2
            or not all(evaluation["comparisons"][g]["pass"] is True for g in groups)):
        raise ValueError("Incomplete or failed objective evaluation")
    key = read(comparison / "key.json")
    responses = read(votes)
    template = ballot(evaluation, key)
    if (evaluation.get("ballot_id") != template["id"] or responses.get("id") != template["id"]
            or responses["votes"].keys() != template["votes"].keys()):
        raise ValueError("Listening ballot belongs to another comparison")
    results = listening_results(key, responses["votes"])
    credits = ["Vocal training data. CC BY 4.0 https://creativecommons.org/licenses/by/4.0/",
               "Selected, resampled, trimmed, level-scaled, convolved and mixed with simulated rooms and noise."]
    for record in sources["approvals"]:
        credits.extend(("", record["credit"], record["url"]))

    output.mkdir(parents=True, exist_ok=False)
    (output / "vocal.onnx").write_bytes(model)
    shutil.copyfile(Path(__file__).resolve().parents[1] / "WEIGHTS-MIT.txt", output / "LICENSE.txt")
    (output / "ATTRIBUTION.txt").write_text("\n".join(credits) + "\n")
    write_json(output / "model-card.json", dict(
        purpose="48 kHz single-channel speech and singing dereverberation in recorded rooms",
        limitations="Independent channels. Printed effects and non-vocal mixtures are outside the primary target.",
        weights_license="MIT", training=cfg, export=metadata["export"], step=metadata["step"],
        archive_sha256=sources["archive_sha256"], timing=timing, listening=results,
        evaluation={k: v for k, v in evaluation.items() if k != "rows"}))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for field in ("run", "comparison", "root", "votes", "output"):
        parser.add_argument("--" + field, required=True, type=Path)
    stage(**vars(parser.parse_args()))
