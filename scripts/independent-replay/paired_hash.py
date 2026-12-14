#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Run equivalent separately built arms; exact output equality, balanced order."""
import csv, hashlib, itertools, pathlib, random, subprocess, sys, statistics
root = pathlib.Path(sys.argv[1]).resolve()
rounds = int(sys.argv[2])
sizes = [int(n) for n in sys.argv[3:]]
arms = [a for a in ("A", "A2", "C") if (root/a).is_file()]
assert "A" in arms and "C" in arms
rng = random.Random(0xB71C)
def digest(p):
    with p.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()
with (root/"raw.csv").open("w") as f:
    w = csv.writer(f)
    w.writerow(["games","plies","round","order","arm","ns","corpus_sha256","output_sha256","binary_sha256"])
    for size in sizes:
        corpus = root/f"corpus-{size}.bin"
        subprocess.run([root/"A","generate",corpus,str(size)],check=True)
        corpus_hash = digest(corpus)
        orders = list(itertools.permutations(arms))
        assert rounds % len(orders) == 0
        orders = orders * (rounds // len(orders))
        rng.shuffle(orders)
        samples = {a: [] for a in arms}
        expected = None
        for r, order in enumerate(orders):
            for j, a in enumerate(order):
                out = root/f"out-{a}.bin"
                row = subprocess.check_output([root/a,"bench",corpus,out],text=True).strip().split(",")
                n, plies, ns = map(int,row)
                assert n == size
                data = out.read_bytes()
                if expected is None: expected = data
                assert data == expected, (size,r,a,"output mismatch")
                samples[a].append(ns)
                w.writerow([n,plies,r,j,a,ns,corpus_hash,digest(out),digest(root/a)])
                f.flush()
        # Ratios are paired by round, not ratios of unrelated aggregate runs.
        summary = {a: round(statistics.median(samples[a])/1e6,3) for a in arms}
        ratios = [x/y for x,y in zip(samples["A"],samples["C"])]
        boot = random.Random(0xE010 + size)
        medians = sorted(statistics.median(boot.choices(ratios, k=len(ratios))) for _ in range(10000))
        print(size, summary, "median paired A/C",round(statistics.median(ratios),4),
              "paired bootstrap 95% interval", [round(medians[i],4) for i in (250,9749)],flush=True)
        corpus.unlink()
