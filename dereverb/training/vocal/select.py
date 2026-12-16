"""Rank matched training runs by their common validation loss, before held-out evaluation."""
import argparse
import json
from pathlib import Path


def rank(parent):
    results = []
    protocol = None
    for name in ("mask", "corr", "room"):
        p = parent / name
        metrics = json.loads((p / "metrics.json").read_text())
        candidate = json.loads((p / "candidate.json").read_text())
        config = metrics["config"].copy()
        if config != candidate["config"] or config.pop("variant") != name:
            raise ValueError(f"Incorrect candidate for {name}")
        history = metrics["history"]
        trial = (config, [row["step"] for row in history], metrics["amp"])
        if protocol is not None and trial != protocol:
            raise ValueError("Use the same data, seed, checkpoint schedule and precision for every variant")
        protocol = trial
        best = min(history, key=lambda row: row["score"])
        if best["step"] != candidate["step"] or best["validation"] != candidate["validation"]:
            raise ValueError(f"Candidate is stale for {name}")
        results.append(dict(variant=name, smoke=config["smoke"], **best))
    return sorted(results, key=lambda row: row["score"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("parent", type=Path)
    print(json.dumps(rank(parser.parse_args().parent), indent=2))
