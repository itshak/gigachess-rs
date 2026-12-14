#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Reviewer/operator-only. Build a deterministic, history-free source export.
Do not export research branches, audit material, or benchmark artifacts."""
import argparse, gzip, hashlib, io, json, pathlib, re, subprocess, tarfile
p=argparse.ArgumentParser()
p.add_argument('revision')
p.add_argument('destination',type=pathlib.Path)
a=p.parse_args()
BASE='76dab009047e4e852b204f230fa4eb25ac49e82c'
REV='090da6ee8996f46b2850964a47636c47ce636fac'
assert a.revision==REV
def git(*args): return subprocess.check_output(['git',*args])
assert git('rev-parse',REV+'^{commit}').decode().strip()==REV
assert git('rev-parse',BASE+'^{commit}').decode().strip()==BASE
changed=git('diff','--name-only',BASE,REV).decode().splitlines()
assert set(changed)=={'Cargo.toml','src/board.rs','src/replay.rs','tests/replay_foundation.rs'},changed
paths=git('ls-tree','-r','--name-only',REV).decode().splitlines()
# Select the released crate's source/test/build/doc allowlist, not the
# enclosing repository or history. Explicitly exclude benchmark results.
exact={
    'Cargo.toml','Cargo.lock','build.rs','README.md','LICENSE',
    'THIRD_PARTY_NOTICES.md','licenses/UltraChess-MIT.txt',
    'CONTRIBUTING.md','CODE_OF_CONDUCT.md','CHANGELOG.md','MIGRATION.md',
    'assets/logo.png','scripts/own_magics.rs',
    'docs/native-geometry-see.md','docs/cache-contract.md',
    'docs/release-0.5.0.md','docs/release-process.md',
}
# Do not include any benchmark operator or test imported from unresolved
# research. All examples and benches here are from the published baseline.
examples={'board96_codec_ab.rs','board96_oracle.rs','corpus_null.rs','dbg_codec.rs',
          'generate_samplefen.rs','native_board_ab.rs','native_geometry_ab.rs',
          'native_full_witness.rs','prepublication_ab.rs','tc_probe.rs'}
selected=[]
for name in paths:
    if name in exact or (name.startswith('src/') and name.endswith('.rs')) \
       or (name.startswith('tests/') and (name.endswith('.rs') or name.startswith('tests/data/'))) \
       or (name.startswith('benches/') and name.endswith('.rs')) \
       or (name.startswith('examples/') and name.split('/')[-1] in examples):
        selected.append(name)
assert exact<=set(selected),exact-set(selected)
assert all(name.startswith(('src/','tests/','benches/','examples/')) or name in exact for name in selected)
for name in changed: assert name in selected
receipt=[]
a.destination.mkdir(parents=True,exist_ok=False)
archive=a.destination/'gigachess-foundation-source.tar.gz'
with archive.open('wb') as raw,gzip.GzipFile(filename='',mode='wb',fileobj=raw,mtime=0) as gz,tarfile.open(fileobj=gz,mode='w',format=tarfile.PAX_FORMAT) as tf:
    for name in sorted(selected):
        assert not any(x in name.split('/') for x in ['.git','..','.github','research','benchmarks','target'])
        entry=git('ls-tree',REV,'--',name).decode().strip()
        mode,kind,blob=entry.split('\t',1)[0].split()
        assert kind=='blob' and mode in ('100644','100755'),entry
        data=git('cat-file','blob',blob)
        ischanged=name in changed
        baseblob=None
        if not ischanged:
            baseblob=git('rev-parse',BASE+':'+name).decode().strip()
            assert baseblob==blob
        # Every unchanged member is byte-identical to the published source.
        path='gigachess/'+name
        t=tarfile.TarInfo(path);t.size=len(data);t.mtime=0;t.uid=t.gid=0
        t.uname=t.gname='';t.mode=int(mode[-3:],8)
        tf.addfile(t,io.BytesIO(data))
        receipt.append(dict(path=name,size=len(data),mode=mode,sha256=hashlib.sha256(data).hexdigest(),
                            blob=blob,baseline_blob=baseblob,changed=ischanged))
with tarfile.open(archive,'r:gz') as tf:
    assert [m.name for m in tf.getmembers()]==['gigachess/'+r['path'] for r in receipt]
    for m,r in zip(tf.getmembers(),receipt):
        assert m.isfile() and hashlib.sha256(tf.extractfile(m).read()).hexdigest()==r['sha256']
manifest=dict(revision=REV,tree=git('rev-parse',REV+'^{tree}').decode().strip(),baseline=BASE,
              archive_sha256=hashlib.sha256(archive.read_bytes()).hexdigest(),members=receipt)
(a.destination/'source-receipt.json').write_text(json.dumps(manifest,indent=2)+'\n')
print(json.dumps(dict(revision=REV,tree=manifest['tree'],archive_sha256=manifest['archive_sha256'],
                      members=len(receipt),unchanged=sum(not r['changed'] for r in receipt),
                      changed=sum(r['changed'] for r in receipt),archive_bytes=archive.stat().st_size)))
