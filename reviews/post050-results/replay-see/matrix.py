"""Summarize per-cell gate evidence from the exact-source release matrix."""
import json
import sys
from pathlib import Path

root = Path(sys.argv[1])
rows = []
witnesses = []
for path in sorted(root.glob("*/paired-gate.json")):
    report = json.loads(path.read_text())
    w = json.loads((path.parent / "full-witness.json").read_text())
    witnesses.append((w["lines"], w["sha256"]))
    flagged = {tuple(key) for key, _ in report["flags"]}
    inconclusive = {tuple(key) for key, _ in report["inconclusive"]}
    for c in report["cells"]:
        key = tuple(c["key"])
        s = c["stats"]["B"]
        rows.append([path.parent.name.removeprefix("prepublication-"), key[1],
                     s["ratio"], *s["ci95"], c["stats"]["A2"]["ratio"],
                     *c["stats"]["A2"]["ci95"],
                     "adverse" if key in flagged else "inconclusive" if key in inconclusive else "clear"])
assert len(rows) == 276 and len(set(witnesses)) == 1 and witnesses[0][0] == 35445
print("platform_backend\tworkload\tratio\tlow\thigh\tAA\tAA_low\tAA_high\tgate")
for row in rows:
    print(*row, sep="\t")
