#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Independent per-workload interleaving and same-binary noise controls."""
import argparse
import json
import math
from pathlib import Path
import statistics
import subprocess

CORE = ["movegen", "make-undo", "trusted-replay", "checked-replay", "parse-fen", "render-fen", "perft"]
THRESHOLD = ["see-replay-exact-ge-zero", "see-replay-threshold-ge-zero"]

def run(executable, name, primitive=False):
    rows = [r.split("\t") for r in subprocess.check_output([str(Path(executable).resolve()), name], text=True).splitlines()]
    row, = [r for r in rows if r[0] == name]
    if primitive:
        return {"ns": float(row[2]), "checksum": row[3], "samples": json.loads(row[4])}
    return {"ns": int(row[1]), "checksum": row[2], "samples": json.loads(row[3])}

def ratio(samples):
    return math.sqrt(samples[1]["ns"] * samples[2]["ns"] / (samples[0]["ns"] * samples[3]["ns"]))

def main():
    p = argparse.ArgumentParser()
    p.add_argument("baseline")
    p.add_argument("candidate")
    p.add_argument("geometry")
    p.add_argument("output")
    a = p.parse_args()
    records = {k: [] for k in CORE + ["threshold"]}
    for block in range(3):
        order = CORE[block:] + CORE[:block]
        if block % 2: order.reverse()
        for name in order:
            # Equal temporal spacing and alternating control order.
            modes = ["paired", "control"] if block % 2 == 0 else ["control", "paired"]
            record = {}
            for mode in modes:
                executables = [a.baseline, a.candidate, a.candidate, a.baseline] if mode == "paired" else [a.baseline]*4
                samples = [run(exe, name) for exe in executables]
                assert len({s["checksum"] for s in samples}) == 1, (name, samples)
                record[mode] = {"ratio": ratio(samples), "samples": samples}
            records[name].append(record)
        samples = [run(a.geometry, name, True) for name in [THRESHOLD[0], THRESHOLD[1], THRESHOLD[1], THRESHOLD[0]]]
        assert len({s["checksum"] for s in samples}) == 1
        records["threshold"].append({"paired": {"ratio": ratio(samples), "samples": samples}})
        # Preserve progress even if a later block fails.
        Path(a.output).write_text(json.dumps(records, indent=2))
    for name, blocks in records.items():
        paired = [b["paired"]["ratio"] for b in blocks]
        control = [b["control"]["ratio"] for b in blocks if "control" in b]
        mid = statistics.median(paired)
        noisy = any(abs(x-1)>0.03 for x in control)
        print(f"{name}\t{100*(mid-1):+.2f}%\tpaired={paired}\tcontrol={control}\treview={mid>1.03 or noisy}")

if __name__ == "__main__":
    main()
