#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Conservative normalized objdump comparison. Diagnostic, not proof of equivalence."""
import collections,gzip,json,pathlib,re,sys
ROOT=pathlib.Path(sys.argv[1])
header=re.compile(r'^([0-9a-f]+) <(.*)>:$')
instr=re.compile(r'^\s*([0-9a-f]+):\s*((?:[0-9a-f]{2}\s+)+)(\S.*)?$')
direct=re.compile(r'^([a-z][a-z0-9.]*)\s+([0-9a-f]+) <(.*)>$')
rip=re.compile(r'(-?0x[0-9a-f]+)\(%rip\)')
comment=re.compile(r'\s+#\s*([0-9a-f]+)(?: <(.*)>)?\s*$')
def read(p):
    funcs={};name=None;base=0;rows=[]
    def flush():
        if name is not None and rows:
            # Duplicate names are ambiguous; preserve separate ordinal identities.
            key=name
            i=1
            while key in funcs:
                i+=1;key=f'{name} [duplicate {i}]'
            funcs[key]=list(rows)
    with gzip.open(p,'rt',errors='replace') as src:
        for line in src:
            line=line.rstrip()
            h=header.match(line)
            if h:
                flush();base=int(h[1],16);name=h[2];rows=[];continue
            m=instr.match(line)
            if not m or name is None:continue
            offset=int(m[1],16)-base
            # Continuation bytes from a long instruction have no mnemonic.
            if not m[3]:continue
            asm=m[3].strip()
            d=direct.match(asm)
            if d and (d[1].startswith(('j','call','loop'))):
                target=int(d[2],16);sym=d[3]
                if sym==name or sym.startswith(name+'+0x'):
                    asm=f'{d[1]} LOCAL{target-base:+x}'
                else:asm=f'{d[1]} SYMBOL<{sym}>'
            else:
                c=comment.search(asm)
                if c and c[2] and '(%rip)' in asm:
                    # Retain symbolic target and all other operands.
                    asm=rip.sub('SYMBOL(%rip)',asm[:c.start()])+f' TARGET<{c[2]}>'
            rows.append((offset,asm))
    flush();return funcs
out={}
for example in ['native_board_ab','native_geometry_ab','native_full_witness']:
    a=read(ROOT/f'A-{example}.asm.gz')
    out[example]={}
    for arm in ['A3','D','F']:
        b=read(ROOT/f'{arm}-{example}.asm.gz');same=[];changed=[]
        for k in sorted(a.keys()&b.keys()):
            if a[k]==b[k]:same.append(k)
            else:changed.append(k)
        focus={}
        for k in sorted(a.keys()&b.keys()):
            if 'Board>::to_fen' in k or 'native_board_ab::main' in k or 'native_geometry_ab::main' in k or '::see_' in k:
                focus[k]={'identical_normalized':a[k]==b[k],'instructions_A':len(a[k]),'instructions_candidate':len(b[k])}
        out[example][arm]={'common':len(same)+len(changed),'identical_normalized':len(same),'changed':len(changed),'only_A':sorted(a.keys()-b.keys()),'only_candidate':sorted(b.keys()-a.keys()),'changed_names':changed,'focus':focus}
print(json.dumps(out,indent=2))
