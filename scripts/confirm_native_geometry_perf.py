#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Independent per-workload interleaving and same-binary noise controls."""
import argparse
import json
import math
from pathlib import Path
import statistics
import subprocess
import resource

CORE = ["movegen", "make-undo", "trusted-replay", "checked-replay", "parse-fen", "render-fen", "perft"]
THRESHOLD = ["see-replay-exact-ge-zero", "see-replay-threshold-ge-zero"]

def run(executable, name, primitive=False):
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    output = subprocess.check_output([str(Path(executable).resolve()), name], text=True)
    after = resource.getrusage(resource.RUSAGE_CHILDREN)
    cpu_ns = int(((after.ru_utime-before.ru_utime)+(after.ru_stime-before.ru_stime))*1e9)
    rows = [r.split("\t") for r in output.splitlines()]
    row, = [r for r in rows if r[0] == name]
    if primitive:
        return {"ns": float(row[2]), "cpu_ns": cpu_ns, "checksum": row[3], "samples": json.loads(row[4])}
    return {"ns": int(row[1]), "cpu_ns": cpu_ns, "checksum": row[2], "samples": json.loads(row[3])}

def ratio(samples, key="ns", reverse=False):
    result = math.sqrt(samples[1][key] * samples[2][key] / (samples[0][key] * samples[3][key]))
    return 1/result if reverse else result

def main():
    p = argparse.ArgumentParser()
    p.add_argument("baseline")
    p.add_argument("candidate")
    p.add_argument("geometry")
    p.add_argument("output")
    a = p.parse_args()
    records = {k: [] for k in CORE + ["threshold"]}
    for block in range(4):
        order = CORE[block:] + CORE[:block]
        if block % 2: order.reverse()
        for name in order:
            # Equal temporal spacing and alternating control order.
            modes = ["paired", "control"] if block % 2 == 0 else ["control", "paired"]
            record = {}
            for mode in modes:
                reverse = mode == "paired" and block % 2 == 1
                if mode == "paired":
                    executables = [a.baseline, a.candidate, a.candidate, a.baseline]
                    if reverse:
                        executables = [a.candidate, a.baseline, a.baseline, a.candidate]
                else:
                    executables = [a.baseline if block % 2 == 0 else a.candidate]*4
                samples = [run(exe, name) for exe in executables]
                assert len({s["checksum"] for s in samples}) == 1, (name, samples)
                record[mode] = {"ratio": ratio(samples, reverse=reverse), "cpu_ratio": ratio(samples, "cpu_ns", reverse=reverse), "samples": samples, "reverse": reverse}
            records[name].append(record)
        reverse = block % 2 == 1
        names = [THRESHOLD[0], THRESHOLD[1], THRESHOLD[1], THRESHOLD[0]]
        if reverse:
            names = [THRESHOLD[1], THRESHOLD[0], THRESHOLD[0], THRESHOLD[1]]
        samples = [run(a.geometry, name, True) for name in names]
        assert len({s["checksum"] for s in samples}) == 1
        records["threshold"].append({"paired": {"ratio": ratio(samples, reverse=reverse), "cpu_ratio": ratio(samples, "cpu_ns", reverse=reverse), "samples": samples, "reverse": reverse}})
        # Preserve progress even if a later block fails.
        Path(a.output).write_text(json.dumps(records, indent=2))
    for name, blocks in records.items():
        paired = [b["paired"]["ratio"] for b in blocks]
        control = [b["control"]["ratio"] for b in blocks if "control" in b]
        mid = statistics.median(paired)
        noisy = any(abs(x-1)>0.03 for x in control)
        cpu=[b["paired"]["cpu_ratio"] for b in blocks]
        print(f"{name}\t{100*(mid-1):+.2f}%\tcpu_median={100*(statistics.median(cpu)-1):+.2f}%\tpaired={paired}\tcontrol={control}\treview={mid>1.03 or noisy}")

if __name__ == "__main__":
    main()
