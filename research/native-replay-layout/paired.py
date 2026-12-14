# SPDX-License-Identifier: MIT
"""Diagnostic full public primitive matrix; not a replacement release gate."""
import sys,pathlib,subprocess,json,random,statistics,math
out=pathlib.Path(sys.argv[1]);out.mkdir(exist_ok=True)
arms=dict(zip(['A','A2','A3','D','F'],map(pathlib.Path,sys.argv[2:])))
assert len(arms)==5
rng=random.Random(4824);report={}
for family,example in [('core','native_board_ab'),('geometry','native_geometry_ab')]:
 records={};expected=None;orders=[]
 for i in range(-1,30):
  order=list(arms);rng.shuffle(order)
  if i>=0:orders.append(order)
  for arm in order:
   exe=(arms[arm]/example).resolve()
   raw=subprocess.check_output([str(exe)],text=True)
   (out/f'{family}-{i}-{arm}.tsv').write_text(raw)
   parsed={}
   for line in raw.splitlines():
    row=line.split('\t')
    if row[0]=='workload' or line.startswith('#'):continue
    if family=='core':name,med,sig,samples=row
    else:name,_,med,sig,samples=row
    assert name not in parsed and math.isfinite(float(med)) and float(med)>0
    parsed[name]=(float(med),sig)
   sig={k:v[1] for k,v in parsed.items()}
   if expected is None:expected=sig
   assert sig==expected,(family,i,arm)
   if i>=0:
    for k,v in parsed.items():records.setdefault(k,{a:[] for a in arms})[arm].append(v[0])
 cells=[]
 for name,by in records.items():
  stats={}
  for a in arms:
   ratios=[x/y for x,y in zip(by[a],by['A'])];br=random.Random(4824)
   boot=sorted(statistics.median(br.choices(ratios,k=len(ratios))) for _ in range(4000))
   stats[a]=dict(ratio=statistics.median(ratios),ci95=[boot[100],boot[3900]])
  cells.append(dict(name=name,signature=expected[name],stats=stats,samples=by))
  print(family,name,stats,flush=True)
 report[family]=dict(cells=cells,orders=orders)
 (out/'diagnostic.json').write_text(json.dumps(report,indent=2)+'\n')
