# SPDX-License-Identifier: MIT
import sys,subprocess,pathlib,random,json,statistics,math
bin,corpus,out=sys.argv[1:]
out=pathlib.Path(out);out.mkdir(exist_ok=True)
arms=['A','A2','B','C']
modes=['uci','full-event']
mode=lambda a,m: {'A':'reference','A2':'reference','B':'fused','C':'minimal'}[a]+('' if m=='uci' else '-full-event')
rng=random.Random(49236855636);procs={};logs=[];digests={'uci':'4ae8c796c4800468'}
try:
 for a in arms:
  log=(out/f'{a}.setup.txt').open('w');logs.append(log)
  procs[a]=subprocess.Popen([bin,corpus],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=log,text=True,bufsize=1)
 def run(a,m):
  p=procs[a];name=mode(a,m);p.stdin.write(name+'\n');p.stdin.flush()
  line=p.stdout.readline();assert line,(a,p.poll())
  actual,ns,h=line.strip().split('\t')
  assert actual==name and h==digests.setdefault(m,h),(a,m,h)
  return int(ns)
 for a in arms:
  for m in modes:run(a,m)
 rows=[]
 with (out/'samples.jsonl').open('w') as f:
  for i in range(30):
   ms=modes.copy();rng.shuffle(ms)
   for m in ms:
    order=arms.copy();rng.shuffle(order)
    for rank,a in enumerate(order):
     row=dict(block=i,rank=rank,arm=a,mode=m,ns=run(a,m));rows.append(row);f.write(json.dumps(row)+'\n');f.flush()
 summary={}
 for m in modes:
  by={a:[r['ns'] for r in rows if r['arm']==a and r['mode']==m] for a in arms}
  summary[m]={}
  for a in arms:
   ratios=[x/y for x,y in zip(by[a],by['A'])];br=random.Random(20261214)
   boot=sorted(statistics.median(br.choices(ratios,k=len(ratios))) for _ in range(4000))
   summary[m][a]=dict(median_ns=statistics.median(by[a]),p95_ns=sorted(by[a])[math.ceil(.95*len(by[a]))-1],paired_ratio=statistics.median(ratios),ci95=[boot[100],boot[3900]])
 (out/'summary.json').write_text(json.dumps(dict(digests=digests,modes=summary),indent=2)+'\n')
finally:
 for p in procs.values():p.stdin.close()
 for p in procs.values():p.wait(timeout=30)
 for log in logs:log.close()
