"""Exact 3-arm database comparison with matched A/A control and worker budgets."""
import argparse, hashlib, json, os, pathlib, random, statistics, subprocess
p=argparse.ArgumentParser()
p.add_argument("--published",type=pathlib.Path,required=True)
p.add_argument("--control",type=pathlib.Path,required=True)
p.add_argument("--candidate",type=pathlib.Path,required=True)
p.add_argument("--evidence",type=pathlib.Path,required=True)
p.add_argument("--ext",default="")
a=p.parse_args()
a.evidence.mkdir(parents=True,exist_ok=True)
bins={k:str((getattr(a,k)/("final_database_workload"+a.ext)).resolve()) for k in ("published","control","candidate")}
bins["aa"]=bins["published"]
rng=random.Random(57129)
for workers in (1,4):
    env=dict(os.environ,RAYON_NUM_THREADS=str(workers))
    exact={k:subprocess.check_output([b,"exact"],env=env) for k,b in bins.items() if k!="aa"}
    assert all(x==exact["published"] for x in exact.values()),"exact database output mismatch"
    raw=[]
    sig=None
    for block in range(-1,16):
        order=list(bins);rng.shuffle(order)
        values={}
        for arm in order:
            rows=[line.split("\t") for line in subprocess.check_output([bins[arm]],text=True,env=env).splitlines()]
            check={r[0]:r[2] for r in rows}
            if sig is None:sig=check
            assert check==sig and len(check)==4
            values[arm]={r[0]:int(r[1]) for r in rows}
        if block>=0:raw.append({"order":order,"values":values})
    results={}
    for arm,reference in (("aa","published"),("control","published"),("candidate","published"),("candidate","control")):
        key=arm+"/"+reference
        results[key]={}
        for cell in sig:
            ratios=[r["values"][arm][cell]/r["values"][reference][cell] for r in raw]
            dist=sorted(statistics.median(rng.choices(ratios,k=len(ratios))) for _ in range(4000))
            results[key][cell]=[statistics.median(ratios),dist[100],dist[3899]]
    output={"workers":workers,"feature":"parallel on 0.5; mandatory Rayon on 0.4.1","exact_lines":len(exact["published"].splitlines()),"sha256":hashlib.sha256(exact["published"]).hexdigest(),"results":results,"signatures":sig,"blocks":raw}
    (a.evidence/f"database-{workers}.json").write_text(json.dumps(output,indent=2)+"\n")
    print(json.dumps({"workers":workers,"results":results}),flush=True)
