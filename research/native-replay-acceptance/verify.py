#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Recompute completed paired results without rerunning benchmarks.
Run from the research repository. No thresholds are modified.
This is an engineering evidence check, not independent acceptance.
"""
import hashlib, json, math, random, statistics, sys
from pathlib import Path

root=Path(sys.argv[1])
def digest(p):
    h=hashlib.sha256()
    with p.open('rb') as f:
        for b in iter(lambda:f.read(1024*1024),b''):h.update(b)
    return h.hexdigest()

def ci(ratios,seed):
    rng=random.Random(seed)
    boot=sorted(statistics.median(rng.choices(ratios,k=len(ratios))) for _ in range(4000))
    return [boot[100],boot[3900]]

def check(a,b):
    assert math.isclose(a,b,rel_tol=1e-12,abs_tol=1e-12),(a,b)

def check_ci(a,b):
    assert len(a)==len(b)==2
    for x,y in zip(a,b):check(x,y)

def verify_samples(path,native=False):
    s=json.loads((path/'summary.json').read_text())
    rows=[json.loads(x) for x in (path/'samples.jsonl').read_text().splitlines()]
    modes={'native':s} if native else s['modes']
    count=0
    for mode,arms in modes.items():
        groups={a:{} for a in arms}
        ranks={i:[] for i in range(30)}
        for r in rows:
            if not native and r['mode']!=mode:continue
            a=r['arm']; i=r['block']; assert i not in groups[a]
            assert 0<=i<30
            groups[a][i]=r['scan_ns'] if native else r['ns']
            ranks[i].append(r['rank'])
            assert groups[a][i]>0
        for i in ranks:assert sorted(ranks[i])==list(range(len(arms)))
        if native:
            assert len({(r['records'],r['moves'],r['digest']) for r in rows})==1
        by={a:[g[i] for i in range(30)] for a,g in groups.items()}
        for a,v in arms.items():
            check(v['median_ns'],statistics.median(by[a]))
            check(v['p95_ns'],sorted(by[a])[math.ceil(.95*30)-1])
            ratios=[x/y for x,y in zip(by[a],by['A'])]
            check(v['paired_ratio'],statistics.median(ratios))
            check_ci(v['ci95'],ci(ratios,20261214))
            if native:
                ratios=[x/y for x,y in zip(by[a],by['SCID'])]
                check(v['ratio_to_scid'],statistics.median(ratios))
                check_ci(v['ci95_to_scid'],ci(ratios,20261215))
            count+=1
    assert len(rows)==30*count
    return dict(rows=len(rows),arm_cells=count,sha256=digest(path/'samples.jsonl'),
                oracle=(dict(records=rows[0]['records'],moves=rows[0]['moves'],digest=rows[0]['digest']) if native else s['oracle']))

out={'paired':{},'layout':{},'strict_gate':{},'manifests':{}}
for run in ['49324756391','49324756406','49318755421','49363950730']:
    for p in sorted((root/run).rglob('summary.json')):
        key=str(p.parent.relative_to(root))
        out['paired'][key]=verify_samples(p.parent,native=(run=='49318755421'))

# Exact layout diagnostic: recompute paired CIs, compare per-block raw TSVs
# with published summary and witness; verify source arms outside this parser.
for p in sorted((root/'49361634912').rglob('diagnostic.json')):
    d=json.loads(p.read_text());count=0;flags=[]
    for family,f in d.items():
        for i,order in enumerate(f['orders']):
            assert sorted(order)==['A','A2','A3','D','F']
        for cell in f['cells']:
            for arm,stats in cell['stats'].items():
                by=[]
                for i in range(30):
                    lines=(p.parent/f'{family}-{i}-{arm}.tsv').read_text().splitlines()
                    line=[l.split('\t') for l in lines if l.split('\t')[0]==cell['name']]
                    assert len(line)==1
                    row=line[0];m,sig=(row[1],row[2]) if family=='core' else (row[2],row[3])
                    assert sig==cell['signature']
                    by.append(float(m))
                assert by==cell['samples'][arm]
                ratios=[x/y for x,y in zip(by,cell['samples']['A'])]
                check(stats['ratio'],statistics.median(ratios))
                check_ci(stats['ci95'],ci(ratios,4824))
                if arm=='F' and stats['ci95'][0]>1:
                    flags.append(dict(family=family,name=cell['name'],**stats))
                count+=1
    assert len({digest(p.parent/f'{a}-witness.txt') for a in ['A','A3','D','F']})==1
    out['layout'][str(p.parent.relative_to(root))]=dict(arm_cells=count,adverse=flags)
for p in sorted((root/'49324756414').rglob('paired-gate.json')):
    d=json.loads(p.read_text())
    out['strict_gate'][str(p.parent.relative_to(root))]=dict(blocks=d['blocks'],cells=len(d['cells']),flags=d['flags'],inconclusive=d['inconclusive'],aa_drift=d['aa_drift'])
# Validate all present archived files for the relevant completed runs.
# Original compressed assembly is deliberately not committed; report omissions.
for run in ['49324756391','49324756406','49318755421','49361634912','49361991369','49361419806','49361634881','49363950730']:
    for p in sorted((root/run).rglob('SHA256SUMS-original-artifact')):
        checked=0;omitted=[]
        for row in p.read_text().splitlines():
            h,name=row.split('  ',1);f=p.parent/name
            if f.is_file():assert digest(f)==h,(f,h);checked+=1
            else:
                assert name.endswith('.asm.gz'),name
                omitted.append(name)
        out['manifests'][str(p.parent.relative_to(root))]=dict(checked=checked,omitted_assembly=omitted)
print(json.dumps(out,indent=2,sort_keys=True))
