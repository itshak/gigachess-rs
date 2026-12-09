"""Matched historical stage comparisons. No changed release-gate criteria."""
import json, pathlib, random, statistics, subprocess, sys
root=pathlib.Path(sys.argv[1])
evidence=pathlib.Path(sys.argv[2]); evidence.mkdir(parents=True,exist_ok=True)
stages=["A","D","S","E","Q","I","B"]
arms={k:root/k/"target/release/examples" for k in stages}
arms["A2"]=arms["A"]
rng=random.Random(19471)
report={"blocks":30,"stages":stages,"cells":[],"orders":{}}
def ci(samples):
    boot=sorted(statistics.median(rng.choices(samples,k=len(samples))) for _ in range(3000))
    return [boot[75],boot[2925]]
try:
    for family,exe in [("core","native_board_ab"),("geometry","native_geometry_ab")]:
        rows={}
        expected=None
        report["orders"][family]=[]
        for block in range(-1,30):
            order=list(arms);rng.shuffle(order)
            if block>=0:report["orders"][family].append(order)
            for arm in order:
                raw=subprocess.check_output([str(arms[arm]/exe)],text=True)
                (evidence/f"{family}-{block}-{arm}.tsv").write_text(raw)
                cells={}
                for line in raw.splitlines():
                    if line.startswith("#") or line.startswith("workload"):continue
                    cols=line.split("\t")
                    assert len(cols)==(4 if family=="core" else 5),cols
                    name=cols[0]; index=1 if family=="core" else 2
                    assert name not in cells
                    cells[name]=(float(cols[index]),cols[index+1])
                sig={k:v[1] for k,v in cells.items()}
                if expected is None:expected=sig
                assert sig==expected,(family,block,arm)
                if block>=0:
                    for name,(v,_) in cells.items():
                        rows.setdefault(name,{k:[] for k in arms})[arm].append(v)
        for name,values in rows.items():
            comparisons={}
            for arm,ref in [("A2","A")]+[(stages[i],stages[i-1]) for i in range(1,len(stages))]+[("B","A")]:
                samples=[x/y for x,y in zip(values[arm],values[ref])]
                comparisons[arm+"/"+ref]={"ratio":statistics.median(samples),"ci95":ci(samples)}
            print(family,name,json.dumps(comparisons),flush=True)
            report["cells"].append({"key":[family,name],"signature":expected[name],"comparisons":comparisons,"samples":values})
finally:
    (evidence/"stage-comparison.json").write_text(json.dumps(report,indent=2)+"\n")
assert len(report["cells"])==23
