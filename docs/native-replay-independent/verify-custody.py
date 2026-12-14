#!/usr/bin/env python3
"""Verify both committed evidence and intentionally externalized assembly custody."""
import argparse, collections, hashlib
from pathlib import Path
ap=argparse.ArgumentParser()
ap.add_argument("--external",type=Path,required=True)
args=ap.parse_args()
root=Path("docs/native-replay-research/evidence")
index=collections.defaultdict(list)
for f in args.external.rglob("*.asm.gz"): index[f.name].append(f)
def sha(f):
    h=hashlib.sha256()
    with f.open("rb") as s:
        for b in iter(lambda:s.read(1048576),b""): h.update(b)
    return h.hexdigest()
cache={}
counts=collections.Counter()
extra=collections.Counter()
for manifest in sorted(root.rglob("SHA256SUMS*")):
    original=manifest.name=="SHA256SUMS-original-artifact"
    if not original and manifest.name!="SHA256SUMS":continue
    tally=counts if original else extra
    for row in manifest.read_text().splitlines():
        h,name=row.split("  ",1);f=manifest.parent/name
        if f.is_file():
            assert sha(f)==h, str(f)
            tally["verified"]+=1
            continue
        assert name.endswith(".asm.gz"),str(f)
        matches=[]
        for q in index[f.name]:
            if q not in cache:cache[q]=sha(q)
            if cache[q]==h:matches.append(q)
        assert matches,str(f)
        tally["external-verified"]+=1
print("original artifact manifests",dict(counts))
print("additional SHA256SUMS",dict(extra))
