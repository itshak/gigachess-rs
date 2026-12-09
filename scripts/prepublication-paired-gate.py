#!/usr/bin/env python3
"""Exact-signature, per-workload paired release gate. No tolerance or averaging."""
import argparse
import json
import math
import pathlib
import random
import statistics
import subprocess

p=argparse.ArgumentParser()
p.add_argument("--baseline", type=pathlib.Path, required=True)
p.add_argument("--candidate", type=pathlib.Path, required=True)
p.add_argument("--evidence", type=pathlib.Path, required=True)
p.add_argument("--ext", default="")
a=p.parse_args()
a.evidence.mkdir(parents=True, exist_ok=True)
rng=random.Random(4824)
arms={"A":a.baseline,"A2":a.baseline,"B":a.candidate}
report={"blocks":30,"seed":4824,"cells":[],"flags":[],"inconclusive":[],"aa_drift":[]}

def ci95(values):
    draws=sorted(statistics.median(rng.choices(values,k=len(values))) for _ in range(3000))
    return [draws[75],draws[2925]]

def measure(arm,family,block):
    example={"core":"native_board_ab","geometry":"native_geometry_ab"}[family]
    binary=(arms[arm]/(example+a.ext)).resolve()
    out=subprocess.check_output([str(binary)],text=True)
    (a.evidence/f"{family}-{block}-{arm}.tsv").write_text(out,encoding="utf-8")
    result={}
    for line in out.splitlines():
        row=line.split("\t")
        if row[0]=="workload" or line.startswith("#"):continue
        if family=="core":
            assert len(row)==4,row
            name,median,signature,samples=row
        else:
            assert len(row)==5,row
            name,_,median,signature,samples=row
        assert name not in result
        value=float(median)
        assert math.isfinite(value) and value>0
        result[name]=(value,signature)
    assert result
    return result

try:
    for family in ("core","geometry"):
        expected=None
        records={}
        orders=[]
        for block in range(-1,30):
            order=list(arms)
            rng.shuffle(order)
            if block>=0:orders.append(order)
            for arm in order:
                rows=measure(arm,family,block)
                sig={k:v[1] for k,v in rows.items()}
                if expected is None:expected=sig
                assert sig==expected,(family,block,arm,"checksum parity")
                if block>=0:
                    for name,(value,_) in rows.items():
                        records.setdefault(name,{k:[] for k in arms})[arm].append(value)
        report[family+"_orders"]=orders
        for name,rows in records.items():
            stats={}
            for arm,values in rows.items():
                ratios=[v/b for v,b in zip(values,rows["A"])]
                stats[arm]={"ratio":statistics.median(ratios),"ci95":ci95(ratios)}
            key=[family,name]
            b=stats["B"]["ci95"]
            aa=stats["A2"]["ci95"]
            if b[0]>1:report["flags"].append([key,b])
            elif b[1]>1:report["inconclusive"].append([key,b])
            if not aa[0]<=1<=aa[1]:report["aa_drift"].append([key,aa])
            report["cells"].append({"key":key,"signature":expected[name],"stats":stats,"samples":rows})
            print(key,stats["B"],flush=True)
finally:
    (a.evidence/"paired-gate.json").write_text(json.dumps(report,indent=2)+"\n",encoding="utf-8")
if report["flags"]:
    raise SystemExit("Performance regression flags require remediation: "+str(report["flags"]))
