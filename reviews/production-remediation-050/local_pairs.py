"""Compare identically built native examples; keep every block and exact signature."""
import argparse
import hashlib
import json
import os
import pathlib
import random
import statistics
import subprocess

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("family", choices=["board", "geometry"])
    parser.add_argument("output", type=pathlib.Path)
    parser.add_argument("arms", nargs="+", help="label=directory containing release examples; first is the reference")
    parser.add_argument("--blocks", type=int, default=30)
    args = parser.parse_args()
    dirs = dict(arm.split("=", 1) for arm in args.arms)
    first = next(iter(dirs))
    dirs["aa"] = dirs[first]
    binary = "native_" + args.family + "_ab"
    rng = random.Random(7903)
    blocks = []
    signatures = None
    witness = None
    for label, directory in dirs.items():
        if label == "aa":
            continue
        b = subprocess.check_output([str(pathlib.Path(directory, "native_full_witness").resolve())])
        if witness is None:
            witness = b
        assert b == witness and len(b.splitlines()) == 35445, label
    for i in range(-1, args.blocks):
        order = list(dirs)
        rng.shuffle(order)
        values = {}
        for label in order:
            path = pathlib.Path(dirs[label], binary).resolve()
            lines = subprocess.check_output([str(path)], text=True).splitlines()
            rows = [s.split("\t") for s in lines if s and not s.startswith(("workload", "#"))]
            check = {r[0]: r[-2] for r in rows}
            if signatures is None:
                signatures = check
            assert check == signatures, (label, i)
            values[label] = {r[0]: float(r[-3]) for r in rows}
        if i >= 0:
            blocks.append({"order": order, "values": values})
    results = {}
    for label in dirs:
        if label == first:
            continue
        for name in signatures:
            ratios = [b["values"][label][name]/b["values"][first][name] for b in blocks]
            draws = sorted(statistics.median(rng.choices(ratios,k=len(ratios))) for _ in range(4000))
            results.setdefault(label,{})[name] = [statistics.median(ratios),draws[100],draws[3899]]
    args.output.write_text(json.dumps({"reference":first,"seed":7903,"blocks":blocks,"results":results,"signatures":signatures,"witness_sha256":hashlib.sha256(witness).hexdigest(),"binary_bytes":{k:pathlib.Path(v,binary).stat().st_size for k,v in dirs.items()}},indent=2)+"\n")

if __name__ == "__main__":
    main()
