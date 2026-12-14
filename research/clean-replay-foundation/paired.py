#!/usr/bin/env python3
# Operator only. No source, logs or artifacts are copied into author snapshot.
import itertools,json,math,pathlib,random,statistics,subprocess,sys
bins,corpus,out=pathlib.Path(sys.argv[1]),sys.argv[2],pathlib.Path(sys.argv[3])
out.mkdir(parents=True,exist_ok=True)
arms=['A','A2','B','C']+(['D'] if (bins/'D').is_file() else [])
modes=['admit-reference','admit-fast','admit-shared','prepare','events','events-early','positions','positions-early','checked-prefix-early','checked-full','checked-full-early','cold-events','cold-events-early','cold-positions','word-decode','word-admit','word-events','word-events-early','cold-word-events','decode-admit-word-events','word-full-cache','byte-full-cache','byte-full-admit','cancel-after-first']
rng=random.Random(2026121407)
procs={};logs={};ready={}
def read(p):
    line=p.stdout.readline()
    if not line:raise RuntimeError(f'exit={p.poll()}')
    return line.rstrip('\n')
try:
    for arm in arms:
        logs[arm]=open(out/f'{arm}.stderr','w')
        procs[arm]=subprocess.Popen([str(bins/arm),corpus],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=logs[arm],text=True,bufsize=1)
    for arm in arms:
        tag,g,n,load,prep,token,word_token,rss,peak=read(procs[arm]).split('\t')
        assert tag=='ready'
        ready[arm]=dict(games=int(g),plies=int(n),load_ns=int(load),prepare_ns=int(prep),token_bytes=int(token),word_token_bytes=int(word_token),resident_kib=int(rss),peak_kib=int(peak))
    assert len({(v['games'],v['plies']) for v in ready.values()})==1
    (out/'ready.json').write_text(json.dumps(ready,indent=2)+'\n')
    expected={};samples={m:{a:[] for a in arms} for m in modes};memory={m:{a:[] for a in arms} for m in modes};orders=[]
    with open(out/'samples.jsonl','w') as raw:
        for block in range(-1,30):
            # Randomize workload order and arm order within every block.
            order=modes.copy();rng.shuffle(order)
            for mode in order:
                permutation=arms.copy();rng.shuffle(permutation)
                for arm in permutation:
                    p=procs[arm];p.stdin.write(mode+'\n');p.stdin.flush()
                    name,ns,h,seen,validated,rss,peak=read(p).split('\t')
                    assert name==mode and int(ns)>0
                    sig=(h,int(seen),int(validated))
                    if mode not in expected:expected[mode]=sig
                    assert sig==expected[mode],(mode,arm,sig,expected[mode])
                    row=dict(block=block,mode=mode,arm=arm,ns=int(ns),digest=h,observed=int(seen),validated=int(validated),resident_kib=int(rss),peak_kib=int(peak))
                    raw.write(json.dumps(row)+'\n');raw.flush()
                    if block>=0:
                        samples[mode][arm].append(int(ns));memory[mode][arm].append([int(rss),int(peak)])
                if block>=0:orders.append(dict(block=block,mode=mode,order=permutation))
            print('completed block',block,flush=True)
    brng=random.Random(4824)
    def ratio(a,b):
        values=[x/y for x,y in zip(a,b)]
        d=sorted(statistics.median(brng.choices(values,k=len(values))) for _ in range(10000))
        return dict(ratio=statistics.median(values),ci95=[d[250],d[9750]])
    summary={}
    for m,v in samples.items():
        assert all(len(x)==30 for x in v.values())
        summary[m]=dict(median_ns={a:statistics.median(x) for a,x in v.items()},p95_ns={a:sorted(x)[math.ceil(.95*len(x))-1] for a,x in v.items()},
            A2_A=ratio(v['A2'],v['A']), B_A=ratio(v['B'],v['A']),C_A=ratio(v['C'],v['A']),C_B=ratio(v['C'],v['B']),signature=expected[m],memory_kib={a:dict(median_resident=statistics.median(x[0] for x in rows),peak_process=max(x[1] for x in rows)) for a,rows in memory[m].items()})
        if 'D' in v:summary[m].update(D_B=ratio(v['D'],v['B']),D_C=ratio(v['D'],v['C']))
    (out/'paired.json').write_text(json.dumps(dict(blocks=30,seed=2026121407,orders=orders,ready=ready,cells=summary),indent=2)+'\n')
finally:
    for arm,p in procs.items():
        if p.stdin:p.stdin.close()
        if p.wait(timeout=60)!=0: print(f'{arm} exit {p.returncode}',file=sys.stderr)
    for f in logs.values():f.close()
