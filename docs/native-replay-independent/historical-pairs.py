#!/usr/bin/env python3
"""Independent audit of all archived completed JSONL paired timing suites."""
import json, math, statistics as s
from pathlib import Path
from collections import defaultdict
root=Path("docs/native-replay-research/evidence")
out=[]
for p in sorted(root.rglob("samples.jsonl")):
    rows=[json.loads(x) for x in p.read_text().splitlines()]
    if not rows: continue
    summary_path=p.parent/"summary.json"
    if not summary_path.exists():
        out.append(dict(path=str(p.relative_to(root)),partial=True,rows=len(rows)))
        continue
    summary=json.loads(summary_path.read_text())
    native="scan_ns" in rows[0]
    modes=summary.get("modes",{"all":summary})
    cnt=0
    for mode,arms in modes.items():
        rr=[r for r in rows if "modes" not in summary or str(r["mode"])==mode]
        groups=defaultdict(dict)
        ranks=defaultdict(list)
        for r in rr:
            a=r["arm"]; b=r["block"]
            assert b not in groups[a],(p,mode,a,b)
            groups[a][b]=r["scan_ns" if native else "ns"]
            ranks[b].append(r["rank"])
        assert set(groups)==set(arms),(p,mode,set(groups),set(arms))
        assert set(ranks)==set(range(30)),(p,mode)
        assert all(sorted(x)==list(range(len(arms))) for x in ranks.values()),(p,mode)
        if native:assert len({(r["records"],r["moves"],r["digest"]) for r in rr})==1
        for a,stats in arms.items():
            v=[groups[a][b] for b in range(30)]
            assert all(x>0 for x in v)
            ratio=s.median(v[b]/groups["A"][b] for b in range(30))
            for x,y in [(s.median(v),stats["median_ns"]),(sorted(v)[28],stats["p95_ns"]),(ratio,stats["paired_ratio"])]:
                assert math.isclose(x,y,rel_tol=1e-12),(p,mode,a,x,y)
            if "ratio_to_scid" in stats:
                assert math.isclose(s.median(v[b]/groups["SCID"][b] for b in range(30)),stats["ratio_to_scid"],rel_tol=1e-12)
            cnt+=1
    assert len(rows)==cnt*30,(p,cnt,len(rows))
    out.append(dict(path=str(p.relative_to(root)),rows=len(rows),arm_cells=cnt,native=native))
print(json.dumps(out,indent=2))
