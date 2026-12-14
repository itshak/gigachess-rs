# SPDX-License-Identifier: MIT
import sys,subprocess,pathlib,random,json,statistics,math
bin,corpus,out=sys.argv[1:];out=pathlib.Path(out);out.mkdir(exist_ok=True)
arms={'A':'reference','A2':'reference','B1':'fused','B2':'projection'}
rng=random.Random(49236855636);procs={};logs=[]
try:
    for a in arms:
        log=(out/f'{a}.setup.txt').open('w');logs.append(log)
        procs[a]=subprocess.Popen([bin,corpus],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=log,text=True,bufsize=1)
    def run(a):
        p=procs[a];mode=arms[a];p.stdin.write(mode+'\n');p.stdin.flush()
        line=p.stdout.readline();assert line,(a,p.poll())
        m,ns,h=line.strip().split('\t')
        assert m==mode and h=='4ae8c796c4800468',(a,m,h)
        return int(ns)
    for a in arms:run(a)
    rows=[]
    with (out/'demand-samples.jsonl').open('w') as f:
        for i in range(30):
            order=list(arms);rng.shuffle(order)
            for rank,a in enumerate(order):
                row=dict(block=i,rank=rank,arm=a,mode=arms[a],ns=run(a));rows.append(row);f.write(json.dumps(row)+'\n');f.flush()
    by={a:[r['ns'] for r in rows if r['arm']==a] for a in arms}
    result={}
    for a in arms:
        paired=[x/y for x,y in zip(by[a],by['A'])]
        br=random.Random(20261214)
        boot=sorted(statistics.median(br.choices(paired,k=len(paired))) for _ in range(4000))
        result[a]=dict(mode=arms[a],median_ns=statistics.median(by[a]),p95_ns=sorted(by[a])[math.ceil(.95*len(by[a]))-1],paired_ratio=statistics.median(paired),ci95=[boot[100],boot[3900]])
    (out/'demand-summary.json').write_text(json.dumps(result,indent=2)+'\n')
finally:
    for p in procs.values():p.stdin.close()
    for p in procs.values():p.wait(timeout=30)
    for log in logs:log.close()
