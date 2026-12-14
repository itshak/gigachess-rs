from pathlib import Path
import json,statistics as s,random
r=Path("docs/native-replay-research/evidence")
p=next((r/"49364172431").rglob("samples.jsonl"))
rows=[json.loads(l) for l in p.read_text().splitlines()]
g={}
for x in rows:
    a=g.setdefault(x["arm"],{})
    assert x["block"] not in a
    a[x["block"]]=x["scan_ns"]
assert len(rows)==180 and len(g)==6 and all(set(a)==set(range(30)) for a in g.values())
assert {(x["records"],x["moves"],x["digest"]) for x in rows}=={(996160,66636922,"a41ba9da8fa643a1")}
rat=[g["B"][i]/g["SCID"][i] for i in range(30)]
rng=random.Random(20261215)
ci=sorted(s.median([rat[rng.randrange(30)] for j in range(30)]) for k in range(4000))
print("MILLION",len(rows),s.median(g["B"].values())/1e6,s.median(g["SCID"].values())/1e6,s.median(rat),ci[100],ci[3900])
for p in sorted((r/"49324756414").rglob("paired-gate.json")):
    d=json.loads(p.read_text())
    print(p.parent.name,len(d["cells"]),len(d["flags"]))
    for key,ci in d["flags"]:
        family,name=key
        def load(arm):
            return [float(next(x.split("\t")[1 if family=="core" else 2] for x in (p.parent/f"{family}-{i}-{arm}.tsv").read_text().splitlines() if x.split("\t")[0]==name)) for i in range(30)]
        a,b=load("A"),load("B")
        print(name,round(s.median(y/x for x,y in zip(a,b)),8),ci)
