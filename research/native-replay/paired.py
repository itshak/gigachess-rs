# SPDX-License-Identifier: MIT
"""Independent processes for A/A2 and each candidate; shuffled blocks."""
import sys,subprocess,random,json,statistics,pathlib,math
corpus,out,*bins=sys.argv[1:]
out=pathlib.Path(out);out.mkdir(exist_ok=True)
labels=['A','A2']+[f'B{i}' for i in range(1,len(bins))]
paths=[bins[0],*bins]
assert len(labels)==len(paths)
modes=['raw','checked-fast','checked-full','trusted-fast','trusted-full','trusted-hashed','trusted-checkered','validate-fast','checked-fast-event','checked-full-event','trusted-fast-event','trusted-full-event']
procs={}; logs=[]
try:
    for label,path in zip(labels,paths):
        log=(out/f'{label}.setup.txt').open('w');logs.append(log)
        procs[label]=subprocess.Popen([path,corpus],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=log,text=True,bufsize=1)
    rng=random.Random(49236855636)
    expected={}
    def run(label,mode):
        p=procs[label];p.stdin.write(mode+'\n');p.stdin.flush()
        line=p.stdout.readline();assert line,(label,mode,p.poll())
        m,ns,digest=line.strip().split('\t');assert m==mode
        sink='event' if mode.endswith('-event') else 'word'
        assert expected.setdefault(sink,digest)==digest,(label,mode,digest,expected)
        return int(ns)
    for label in labels:
        for mode in modes:run(label,mode)
    rows=[]
    with (out/'samples.jsonl').open('w') as f:
        for block in range(30):
            order=modes.copy();rng.shuffle(order)
            for mode in order:
                arms=labels.copy();rng.shuffle(arms)
                for rank,label in enumerate(arms):
                    r=dict(block=block,mode=mode,arm=label,rank=rank,ns=run(label,mode))
                    rows.append(r);f.write(json.dumps(r)+'\n');f.flush()
    summary={}
    for mode in modes:
        by={a:[r['ns'] for r in rows if r['mode']==mode and r['arm']==a] for a in labels}
        result={}
        for a in labels:
            paired=[x/y for x,y in zip(by[a],by['A'])]
            br=random.Random(20261214)
            boot=sorted(statistics.median(br.choices(paired,k=len(paired))) for _ in range(4000))
            result[a]=dict(median_ns=statistics.median(by[a]),p95_ns=sorted(by[a])[math.ceil(.95*len(by[a]))-1],paired_ratio=statistics.median(paired),ci95=[boot[100],boot[3900]])
        summary[mode]=result
    (out/'summary.json').write_text(json.dumps(dict(digests=expected,modes=summary),indent=2)+'\n')
finally:
    for p in procs.values():
        p.stdin.close()
    for p in procs.values():
        p.wait(timeout=30)
    for log in logs:log.close()
