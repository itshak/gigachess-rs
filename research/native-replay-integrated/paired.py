# SPDX-License-Identifier: MIT
import sys,subprocess,pathlib,random,json,statistics,math
probe,db,scid,si5,out,games,moves,digest=sys.argv[1:]
out=pathlib.Path(out);out.mkdir(exist_ok=True)
arms={'A':'borrowed-fused','A2':'borrowed-fused','B':'borrowed-minimal','C':'copied','R':'borrowed-reference','P':'prepared-minimal','SCID':'fast-mainline'}
rng=random.Random(49236855636);procs={};logs=[]
try:
 for a in arms:
  if a=='SCID':continue
  log=(out/f'{a}.setup.txt').open('w');logs.append(log)
  procs[a]=subprocess.Popen([probe,db],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=log,text=True,bufsize=1)
 def sample(a):
  if a=='SCID':r=json.loads(subprocess.check_output([scid,si5,arms[a]],text=True))
  else:
   p=procs[a];p.stdin.write(arms[a]+'\n');p.stdin.flush()
   line=p.stdout.readline();assert line,(a,p.poll());r=json.loads(line);assert r['mode']==arms[a]
  assert (r['records'],r['moves'],r['digest'])==(int(games),int(moves),digest),r
  return r
 for a in arms:sample(a)
 rows=[]
 with (out/'samples.jsonl').open('w') as f:
  for i in range(30):
   order=list(arms);rng.shuffle(order)
   for rank,a in enumerate(order):
    row=dict(block=i,rank=rank,arm=a,**sample(a));rows.append(row);f.write(json.dumps(row)+'\n');f.flush()
 by={a:[r['scan_ns'] for r in rows if r['arm']==a] for a in arms}
 summary={}
 for a in arms:
  paired=[x/y for x,y in zip(by[a],by['A'])];br=random.Random(20261214)
  boot=sorted(statistics.median(br.choices(paired,k=len(paired))) for _ in range(4000))
  summary[a]=dict(mode=arms[a],median_ns=statistics.median(by[a]),p95_ns=sorted(by[a])[math.ceil(.95*len(by[a]))-1],paired_ratio=statistics.median(paired),ci95=[boot[100],boot[3900]])
 for a in arms:
  paired=[x/y for x,y in zip(by[a],by['SCID'])];br=random.Random(20261215)
  boot=sorted(statistics.median(br.choices(paired,k=len(paired))) for _ in range(4000))
  summary[a].update(ratio_to_scid=statistics.median(paired),ci95_to_scid=[boot[100],boot[3900]])
 (out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
finally:
 for p in procs.values():p.stdin.close()
 for p in procs.values():p.wait(timeout=30)
 for log in logs:log.close()
