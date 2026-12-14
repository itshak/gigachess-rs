#!/usr/bin/env python3
"""Independent raw strict-gate replay, no import of engineering verifier."""
import json, random, statistics, math
from pathlib import Path
from collections import defaultdict
root=Path("docs/native-replay-research/evidence/49324756414")
def median(values):
    v=sorted(values); n=len(v); return (v[(n-1)//2]+v[n//2])/2
results=[]
for report in sorted(root.rglob("paired-gate.json")):
    d=json.loads(report.read_text())
    assert d["blocks"]==30 and d["seed"]==4824
    rng=random.Random(4824)
    counts=defaultdict(int)
    flags=[]; drift=[]; inconclusive=[]
    for family in ("core","geometry"):
        arm_data={}
        names=[]
        signatures={}
        for i in range(-1,30):
            order=["A","A2","B"]
            rng.shuffle(order)
            if i>=0: assert order==d[family+"_orders"][i]
            for arm in order:
                file=report.parent/f"{family}-{i}-{arm}.tsv"
                seen=set()
                for line in file.read_text().splitlines():
                    fields=line.split("\t")
                    if fields[0]=="workload" or line.startswith("#"):continue
                    name=fields[0]
                    idx=1 if family=="core" else 2
                    val=float(fields[idx]); sig=fields[idx+1]; raw=json.loads(fields[idx+2])
                    assert name not in seen and len(raw)==7 and raw==sorted(raw) and all(math.isfinite(v) and v>0 for v in raw)
                    seen.add(name)
                    m=median(raw)
                    assert val==(m if family=="core" else float(f"{m:.2f}"))
                    counts["raw_medians"]+=1;counts["inner_samples"]+=len(raw)
                    if name not in signatures:
                        signatures[name]=sig
                        names.append(name)
                    assert sig==signatures[name]
                    if i>=0:arm_data.setdefault(name,{}).setdefault(arm,[]).append(val)
                assert seen==set(names)
        for name in names:
            cell=d["cells"][counts["cells"]];counts["cells"]+=1
            assert cell["key"]==[family,name] and cell["signature"]==signatures[name]
            a=arm_data[name]["A"]
            stats={}
            for arm in ("A","A2","B"):
                v=arm_data[name][arm]
                assert len(v)==30 and cell["samples"][arm]==v
                ratios=[b/a0 for b,a0 in zip(v,a)]
                # random.choices equivalent via random() uniform index, preserving RNG.
                boot=sorted(median([ratios[int(rng.random()*30)] for _ in range(30)]) for _ in range(3000))
                interval=[boot[75],boot[2925]]
                ratio=median(ratios)
                s=cell["stats"][arm]
                assert math.isclose(ratio,s["ratio"],rel_tol=1e-12)
                assert all(math.isclose(x,y,rel_tol=1e-12) for x,y in zip(interval,s["ci95"]))
                stats[arm]=(ratio,interval)
            b=stats["B"][1]; aa=stats["A2"][1]
            if b[0]>1:flags.append([[family,name],b])
            elif b[1]>1:inconclusive.append([[family,name],b])
            if not aa[0]<=1<=aa[1]:drift.append([[family,name],aa])
    assert flags==d["flags"] and drift==d["aa_drift"] and inconclusive==d["inconclusive"]
    results.append(dict(config=report.parent.name,**counts,flags=flags,aa_drift=drift,inconclusive=inconclusive))
print(json.dumps(results,indent=2))
