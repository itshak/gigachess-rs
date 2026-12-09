import hashlib,json,os,pathlib,random,statistics,subprocess
exe=".exe" if os.name=="nt" else ""
bins={key:pathlib.Path(key+exe).resolve() for key in ["rc","exp","old"]}
subprocess.run([bins["rc"],"prepare"],check=True)
ref=subprocess.check_output([bins["rc"],"exact"])
assert all(subprocess.check_output([p,"exact"])==ref for p in bins.values())
bins["control"]=bins["rc"]
rng=random.Random(991002)
raw=[]
for block in range(30):
    order=list(bins);rng.shuffle(order)
    values={}
    for arm in order:
        rows=subprocess.check_output([bins[arm],"time"],text=True).splitlines()
        values[arm]=[int(row.split()[0]) for row in rows]
    raw.append(values)
summary={}
for arm in bins:
    r=[block[arm][1]/block['rc'][1] for block in raw]
    s=sorted(statistics.median(rng.choices(r,k=30)) for _ in range(3000))
    summary[arm]=[statistics.median(r),s[75],s[2925]]
pathlib.Path("corpus.json").write_text(json.dumps({"ordered_rows":len(ref.splitlines()),"sha256":hashlib.sha256(ref).hexdigest(),"plies_per_batch":sum(len(row.split()) for row in pathlib.Path("words.txt").read_text().splitlines())*10,"sizes":{k:p.stat().st_size for k,p in bins.items()},"warm_ratios":summary,"raw_ns":raw},indent=2))
