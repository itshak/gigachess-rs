# SPDX-License-Identifier: MIT
import sys,subprocess,pathlib,random,json,statistics,math
bin,corpus,out=sys.argv[1:];out=pathlib.Path(out);out.mkdir(exist_ok=True)
families={
 'events':{'A':'event-chain','A2':'event-chain','B':'event-planes'},
 'positions':{'A':'position-reference','A2':'position-reference','B':'position-chain','C':'position-planes'},
 'early':{'A':'early-reference','A2':'early-reference','B':'early-chain','C':'early-planes'},
 'admission':{'A':'admission-repeat','A2':'admission-repeat','B':'admission-once'}
}
rng=random.Random(49236855636);procs={};logs=[];oracle={}
try:
 for a in ['A','A2','B','C']:
  log=(out/f'{a}.setup.txt').open('w');logs.append(log)
  procs[a]=subprocess.Popen([bin,corpus],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=log,text=True,bufsize=1)
 def run(f,a):
  p=procs[a];key=families[f][a];p.stdin.write(key+'\n');p.stdin.flush()
  line=p.stdout.readline();assert line,(f,a,p.poll());k,ns,h,n=line.strip().split('\t')
  assert k==key and (h,n)==oracle.setdefault(f,(h,n)),(f,a,h,n,oracle)
  return int(ns)
 for f,arms in families.items():
  for a in arms:run(f,a)
 rows=[]
 with (out/'samples.jsonl').open('w') as f:
  for i in range(30):
   ms=list(families);rng.shuffle(ms)
   for m in ms:
    order=list(families[m]);rng.shuffle(order)
    for rank,a in enumerate(order):
     r=dict(block=i,rank=rank,arm=a,mode=m,ns=run(m,a));rows.append(r);f.write(json.dumps(r)+'\n');f.flush()
 summary={}
 for m,arms in families.items():
  by={a:[r['ns'] for r in rows if r['arm']==a and r['mode']==m] for a in arms};summary[m]={}
  for a in arms:
   ratios=[x/y for x,y in zip(by[a],by['A'])];br=random.Random(20261214)
   boot=sorted(statistics.median(br.choices(ratios,k=len(ratios))) for _ in range(4000))
   summary[m][a]=dict(median_ns=statistics.median(by[a]),p95_ns=sorted(by[a])[math.ceil(.95*len(by[a]))-1],paired_ratio=statistics.median(ratios),ci95=[boot[100],boot[3900]])
 (out/'summary.json').write_text(json.dumps(dict(oracle=oracle,modes=summary),indent=2)+'\n')
finally:
 for p in procs.values():p.stdin.close()
 for p in procs.values():p.wait(timeout=30)
 for log in logs:log.close()
