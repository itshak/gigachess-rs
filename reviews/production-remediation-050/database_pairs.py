"""Matched prior/current database throughput with exact untimed witnesses."""
import hashlib,json,pathlib,random,statistics,subprocess,sys
root=pathlib.Path(sys.argv[1]).resolve()
out=pathlib.Path(sys.argv[2])
bins={k:root/k/"database_workload" for k in ("control","candidate")}
a=subprocess.check_output([bins["control"],"exact"])
b=subprocess.check_output([bins["candidate"],"exact"])
assert a==b
(root/"database-exact.txt").write_bytes(a)
bins["aa"]=bins["control"]
rng=random.Random(8129)
raw=[]
sig=None
for block in range(-1,16):
    order=list(bins);rng.shuffle(order)
    values={}
    for arm in order:
        rows=[line.split("\t") for line in subprocess.check_output([bins[arm]],text=True).splitlines()]
        check={r[0]:r[2] for r in rows}
        if sig is None:sig=check
        assert check==sig
        values[arm]={r[0]:int(r[1]) for r in rows}
    if block>=0:raw.append({"order":order,"values":values})
results={}
for arm in ("aa","candidate"):
    results[arm]={}
    for key in sig:
        ratios=[r["values"][arm][key]/r["values"]["control"][key] for r in raw]
        dist=sorted(statistics.median(rng.choices(ratios,k=len(ratios))) for _ in range(4000))
        results[arm][key]=[statistics.median(ratios),dist[100],dist[3899]]
out.write_text(json.dumps({"exact_lines":len(a.splitlines()),"sha256":hashlib.sha256(a).hexdigest(),"signatures":sig,"results":results,"blocks":raw},indent=2)+"\n")
print(json.dumps(results,indent=2))
