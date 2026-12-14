#!/usr/bin/env python3
"""Audit redownloaded hosted artifacts and native consumer results.
Argument: directory containing original/, million/, consumer/ downloads.
Run at review worktree root.
"""
import collections, hashlib, json, math, pathlib, statistics, sys, tomllib
r=pathlib.Path("docs/native-replay-research/evidence")
d=pathlib.Path(sys.argv[1])
out={}
n=0
for line in (r/"49236855636/SHA256SUMS").read_text().splitlines():
    h,name=line.split("  ",1)
    f=pathlib.Path(name)
    q=d/"original"/("external-realistic-replay-scid-"+f.parts[0])/pathlib.Path(*f.parts[1:])
    assert hashlib.sha256(q.read_bytes()).hexdigest()==h
    n+=1
out["original_hosted_exact_hashes"]=n
base=r/"49364172431/completed/native-replay-consolidated-native-million"
files=list((d/"million/native-replay-consolidated-native-million").iterdir())
for f in files:
    assert f.read_bytes()==(base/f.name).read_bytes()
out["million_hosted_exact_files"]=len(files)
out["consumer"]={}
for q in sorted((d/"consumer").iterdir()):
    rows=[json.loads(x) for x in (q/"raw.jsonl").read_text().splitlines()]
    summary=json.loads((q/"summary.json").read_text())
    assert len(rows)==55
    assert len({x["case"] for x in summary})==len(summary)
    armset={"A","A2","B","U","E"}
    audit=[x for x in rows if x.get("audit_run")]
    assert {x["arm"] for x in audit}==armset and len(audit)==5
    timed=[x for x in rows if not x.get("audit_run")]
    counts=collections.Counter((x["block"],x["arm"]) for x in timed)
    blocks=sorted({x["block"] for x in timed})
    assert len(blocks)==10 and set(counts)=={(b,a) for b in blocks for a in armset} and set(counts.values())=={1}
    bycase={}
    for item in summary:
        case=item["case"]; values=collections.defaultdict(dict)
        for x in rows:
            rr=[z for z in x["rows"] if z["case"]==case]
            assert len(rr)==1 and rr[0]["signature"]==item["signature"]
            if not x.get("audit_run"):
                values[x["arm"]][x["block"]]=rr[0]["elapsed_ns"]/1e6
        for a,v in values.items():
            assert math.isclose(statistics.median(v.values()),item["median_ms"][a],rel_tol=1e-12)
        pairs={}
        for a,b in [("B","A"),("E","U"),("E","B")]:
            pairs[a+"/"+b]=statistics.median(values[a][i]/values[b][i] for i in blocks)
        bycase[case]=dict(paired_median_ratios=pairs,reported_ci={k:v for k,v in item.items() if k.endswith("_ci")},event_records=item["event_records"])
    pins={}
    for arm in ["A","B","U"]:
        lock=tomllib.loads((q/(arm+".lock")).read_text())
        p=next(x for x in lock["package"] if x["name"]=="gigachess")
        pins[arm]=p
        if arm in ("A","B"):
            assert p["checksum"]=="22c969da2e614fc4d78290ac210ccd406aa9c7d739896bdca9e9d16819118c5c"
    env=(q/"environment.txt").read_text().splitlines()
    assert env[0]=="827672554c46df2da1b967b107f2c70c6e13e6f3"
    assert env[2]=="471b176b758e68e63864be7d520d960a479e86ea"
    out["consumer"][q.name]=dict(timed_rows=len(timed),audit_rows=len(audit),cases=bycase,pins=pins,source_revisions=env[:3],raw_sha256=hashlib.sha256((q/"raw.jsonl").read_bytes()).hexdigest())
print(json.dumps(out,indent=2))
