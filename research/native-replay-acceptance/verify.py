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
for run in ['49324756391','49324756406','49318755421','49363950730','49364172431']:
    for p in sorted((root/run).rglob('summary.json')):
        key=str(p.parent.relative_to(root))
        out['paired'][key]=verify_samples(p.parent,native=(run in ('49318755421','49364172431')))

# Pin the independent million-source oracle and receipt identities, not
# merely agreement between benchmark arms.
million=root/'49364172431/completed/native-replay-consolidated-native-million'
expected=dict(records=996160,moves=66636922,digest='a41ba9da8fa643a1')
assert out['paired'][str(million.relative_to(root))]['oracle']==expected
o=json.loads((million/'oracle.json').read_text())
assert o==dict(games=expected['records'],plies=expected['moves'],digest=expected['digest'])
assert (million/'revision.txt').read_text().strip()=='471b176b758e68e63864be7d520d960a479e86ea'
assert (million/'references.txt').read_text().strip()=='official SCID 4a0d935680980ef135db089d7292bac18f76b1ca'
word_hash='2a125a23e3d875ec42b183a6d3a4db69016293e5431b938ca52dc421bec50f12'
for f in ['words.sha256','projected-words.sha256']:
    assert (million/f).read_text().split()[0]==word_hash
assert json.loads((million/'scid-import.json').read_text())['games']==expected['records']
assert json.loads((million/'projected-import.json').read_text())['committed']==expected['records']
p=json.loads((million/'projection.json').read_text())
assert (p['source_games'],p['games'],p['plies'],p['excluded_empty'],p['excluded_nonstandard'],p['excluded_null'])==(1000000,996160,66636922,3840,0,0)
p=json.loads((million/'projected-verification.json').read_text())
assert (p['source_games'],p['games'],p['plies'],p['excluded_empty'],p['excluded_nonstandard'],p['excluded_null'])==(996160,996160,66636922,0,0,0)
for arm in ['A','A2','B','C','P']:
    lines=(million/f'{arm}.setup.txt').read_text().splitlines()
    assert lines[0]=='benchmark_read_age_seconds=1800'
    setup=dict(x.split('=') for x in lines[1].split())
    assert (int(setup['games']),int(setup['moves']),int(setup['shared_token_bytes']),int(setup['shared_capacity']))==(996160,66636922,24,996160)
out['million_identity']=dict(revision=(million/'revision.txt').read_text().strip(),word_sha256=word_hash,oracle=expected,imported_records=996160,read_age_seconds=1800)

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
# Reproduce the exact historical strict gate, including the shared RNG
# consumption order (warmup shuffle, block shuffles, then each bootstrap).
# Unlike the other diagnostic CI helpers this gate uses 3000 draws.
# This is offline verification, not a new performance measurement.
for p in sorted((root/'49324756414').rglob('paired-gate.json')):
    d=json.loads(p.read_text())
    assert (d['blocks'],d['seed'])==(30,4824)
    rng=random.Random(d['seed'])
    arms=['A','A2','B']
    flags=[];inconclusive=[];drift=[];cell_count=0;raw_medians=0
    for family in ['core','geometry']:
        records={};signatures=None;orders=[]
        for block in range(-1,30):
            order=list(arms);rng.shuffle(order)
            if block>=0:orders.append(order)
            for arm in order:
                current={}
                for line in (p.parent/f'{family}-{block}-{arm}.tsv').read_text().splitlines():
                    row=line.split('\t')
                    if row[0]=='workload' or line.startswith('#'):continue
                    if family=='core':
                        name,median,sig,samples=row
                    else:
                        name,_,median,sig,samples=row
                    assert name not in current
                    raw=json.loads(samples)
                    value=float(median)
                    assert raw and all(math.isfinite(x) and x>0 for x in raw)
                    assert len(raw)==7 and raw==sorted(raw)
                    # Geometry witness prints its median rounded to 2 decimals.
                    # Historical gate consumes that printed median, not raw[3].
                    if family=='core':check(value,statistics.median(raw))
                    else:check(value,float(format(statistics.median(raw),'.2f')))
                    raw_medians+=1
                    current[name]=(value,sig)
                sigs={k:v[1] for k,v in current.items()}
                if signatures is None:signatures=sigs
                assert sigs==signatures
                if block>=0:
                    for name,(value,_) in current.items():
                        records.setdefault(name,{k:[] for k in arms})[arm].append(value)
        assert orders==d[family+'_orders']
        for name,rows in records.items():
            cell=d['cells'][cell_count];cell_count+=1
            key=[family,name]
            assert cell['key']==key and cell['signature']==signatures[name]
            assert cell['samples']==rows
            stats={}
            for arm,values in rows.items():
                ratios=[v/b for v,b in zip(values,rows['A'])]
                draws=sorted(statistics.median(rng.choices(ratios,k=len(ratios))) for _ in range(3000))
                stats[arm]={'ratio':statistics.median(ratios),'ci95':[draws[75],draws[2925]]}
                check(stats[arm]['ratio'],cell['stats'][arm]['ratio'])
                check_ci(stats[arm]['ci95'],cell['stats'][arm]['ci95'])
            b=stats['B']['ci95'];aa=stats['A2']['ci95']
            if b[0]>1:flags.append([key,b])
            elif b[1]>1:inconclusive.append([key,b])
            if not aa[0]<=1<=aa[1]:drift.append([key,aa])
    assert cell_count==len(d['cells'])
    assert (flags,inconclusive,drift)==(d['flags'],d['inconclusive'],d['aa_drift'])
    assert digest(p.parent/'baseline-witness.txt')==digest(p.parent/'candidate-witness.txt')
    assert (p.parent/'candidate.txt').read_text().strip()=='471b176b758e68e63864be7d520d960a479e86ea'
    assert (p.parent/'baseline.txt').read_text().strip()=='76dab009047e4e852b204f230fa4eb25ac49e82c'
    out['strict_gate'][str(p.parent.relative_to(root))]=dict(blocks=d['blocks'],cells=cell_count,raw_medians=raw_medians,arm_cells=cell_count*3,flags=flags,inconclusive=inconclusive,aa_drift=drift,witness_sha256=digest(p.parent/'baseline-witness.txt'),disposition='FAIL' if flags else 'PASS')
# Validate all present archived files for the relevant completed runs.
# Original compressed assembly is deliberately not committed; report omissions.
for run in ['49324756414','49324756391','49324756406','49318755421','49361634912','49361991369','49361419806','49361634881','49363950730','49364172431']:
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
