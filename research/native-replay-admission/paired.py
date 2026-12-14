# SPDX-License-Identifier: MIT
import sys,subprocess,pathlib,random,json,statistics,math
bin,corpus,out,games,plies=sys.argv[1:]
out=pathlib.Path(out);out.mkdir(exist_ok=True)
arms={'A':'full','A2':'full','B':'fast'}
procs={};logs=[];rng=random.Random(49236855636)
try:
 for a in arms:
  log=(out/f'{a}.setup.txt').open('w');logs.append(log)
  procs[a]=subprocess.Popen([bin,corpus],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=log,text=True,bufsize=1)
 def run(a):
  p=procs[a];mode=arms[a];p.stdin.write(mode+'\n');p.stdin.flush()
  line=p.stdout.readline();assert line,(a,p.poll())
  m,ns,g,p=line.strip().split('\t');assert (m,int(g),int(p))==(mode,int(games),int(plies));return int(ns)
 for a in arms:run(a)
 rows=[]
 with (out/'samples.jsonl').open('w') as f:
  for i in range(30):
   order=list(arms);rng.shuffle(order)
   for rank,a in enumerate(order):
    r=dict(block=i,rank=rank,arm=a,ns=run(a));rows.append(r);f.write(json.dumps(r)+'\n');f.flush()
 summary={}
 by={a:[r['ns'] for r in rows if r['arm']==a] for a in arms}
 for a in arms:
  ratios=[x/y for x,y in zip(by[a],by['A'])];br=random.Random(20261214)
  boot=sorted(statistics.median(br.choices(ratios,k=len(ratios))) for _ in range(4000))
  summary[a]=dict(median_ns=statistics.median(by[a]),p95_ns=sorted(by[a])[math.ceil(.95*len(by[a]))-1],paired_ratio=statistics.median(ratios),ci95=[boot[100],boot[3900]])
 (out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
finally:
 for p in procs.values():p.stdin.close()
 for p in procs.values():p.wait(timeout=30)
 for log in logs:log.close()
