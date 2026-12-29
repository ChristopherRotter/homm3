import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths
from dll import *
import collections, pickle, bisect
b=Bin('HotA.dll')
sites,info=pickle.load(open(paths.w('census.pkl'),'rb'))
INST=0x102623b4
t=b.img[b.tstart-b.base:b.tend-b.base]
# function starts: E8 targets inside .text
starts=set()
for m in re.finditer(rb'\xe8(....)', t, re.S):
    va=b.tstart+m.start(); tg=(va+5+struct.unpack('<i',m.group(1))[0])&0xffffffff
    if b.tstart<=tg<b.tend: starts.add(tg)
starts=sorted(starts)
site_set={s for ss in sites.values() for s in ss}
inst_fns=set(sites)
retn_cache={}
def retn(f):
    if f not in retn_cache:
        r=0
        for i in b.dis(f, 400, stop_ret=True):
            if i.mnemonic=='ret': r=int(i.op_str,16) if i.op_str else 0; break
        retn_cache[f]=r
    return retn_cache[f]
# group sites by containing function
byfn=collections.defaultdict(list)
for s in site_set:
    k=bisect.bisect_right(starts,s)-1; byfn[starts[k]].append(s)
REGS=['eax','ecx','edx','ebx','esi','edi','ebp']
results={}
unres=0
for fs,ss in byfn.items():
    end=max(ss)+12
    regs={r:None for r in REGS}; stack=[]; since=0
    va=fs
    while va<end:
        ins=next(b.md.disasm(b.rd(va,16),va),None)
        if ins is None: va+=1; continue
        mn,op=ins.mnemonic,ins.op_str; nxt=va+ins.size
        ops=[o.strip() for o in op.split(',')] if op else []
        def val(o):
            if re.fullmatch(r'0x[0-9a-f]+|\d+',o): return int(o,0)
            if o in regs: return regs[o]
            m=re.fullmatch(r'dword ptr \[(0x[0-9a-f]+)\]',o)
            if m: return ('mem',int(m.group(1),16))
            return None
        if mn=='push': stack.append(val(ops[0])); since+=1
        elif mn=='pop':
            v=stack.pop() if stack else None
            if ops[0] in regs: regs[ops[0]]=v
        elif mn=='mov' and ops[0] in regs: regs[ops[0]]=val(ops[1]) if not isinstance(val(ops[1]),tuple) else None
        elif mn in('xor','add','sub','and','or') and ops[0] in regs:
            a=regs[ops[0]]; c=val(ops[1])
            if ops[0]==ops[1] and mn=='xor': regs[ops[0]]=0
            elif isinstance(a,int) and isinstance(c,int):
                regs[ops[0]]={'xor':a^c,'add':(a+c)&0xffffffff,'sub':(a-c)&0xffffffff,'and':a&c,'or':a|c}[mn]
            else: regs[ops[0]]=None
        elif mn=='lea' and ops[0] in regs:
            m=re.fullmatch(r'\[(e[a-z]{2}) ([+-]) (0x[0-9a-f]+|\d+)\]',ops[1].replace('dword ptr ',''))
            if m and isinstance(regs.get(m.group(1)),int):
                d=int(m.group(3),0); regs[ops[0]]=(regs[m.group(1)]+(d if m.group(2)=='+' else -d))&0xffffffff
            else: regs[ops[0]]=None
        elif mn=='add' and ops[0]=='esp':
            n=val(ops[1]) or 0
            for _ in range(n//4):
                if stack: stack.pop()
        elif mn=='call':
            tg=val(ops[0]) if re.fullmatch(r'0x[0-9a-f]+',ops[0]) else None
            if tg==0x101b0910:
                X=stack.pop() if stack else None; K=stack.pop() if stack else None
                regs['eax']=('stub',X,K)
            elif tg in inst_fns:
                n=info[tg]['ret']//4
                if n==0:
                    nx=next(b.md.disasm(b.rd(nxt,8),nxt),None)
                    if nx and nx.mnemonic=='add' and nx.op_str.startswith('esp, '): n=int(nx.op_str[5:],0)//4
                    if n==0 or n>since: n=since
                args=[stack.pop() if stack else None for _ in range(n)]
                if va in site_set: results[va]=(tg,args)
                regs['eax']=None
            else:
                n=retn(tg)//4 if isinstance(tg,int) and b.tstart<=tg<b.tend else 0
                for _ in range(n):
                    if stack: stack.pop()
                regs['eax']=None
            regs['ecx']=regs['edx']=None; since=0
        elif mn in ('ret',): stack=[]
        else:
            if ops and ops[0] in regs and mn not in ('cmp','test','push'): regs[ops[0]]=None
        va=nxt
print('sites',len(site_set),'resolved',len(results))
bad=0
for s,(F,args) in results.items():
    if any(a is None or (isinstance(a,tuple) and a[0]=='stub' and (a[1] is None or a[2] is None)) for a in args): bad+=1
print('with unknown args', bad)
pickle.dump(results, open(paths.w('siteargs.pkl'),'wb'))

# The installer of a skip (0x10049850: from, to) is called without the patcher object, so the census
# does not see its call sites: read here, its two arguments are plain pushes (E34 M2 T2e).
SKIP=0x10049850
skips=[]; calls=0
for m in re.finditer(rb'\xe8(....)', t, re.S):
    va=b.tstart+m.start()
    if (va+5+struct.unpack('<i',m.group(1))[0])&0xffffffff!=SKIP: continue
    calls+=1; p=re.fullmatch(rb'\x68(....)\x68(....)', t[m.start()-10:m.start()], re.S)
    if p: skips.append((va,struct.unpack('<I',p.group(2))[0],struct.unpack('<I',p.group(1))[0]))
print('skips', len(skips), 'of', calls)
pickle.dump(skips, open(paths.w('skips.pkl'),'wb'))
