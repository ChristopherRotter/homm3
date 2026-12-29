import sys, os, pickle, bisect, collections, tomllib
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths
import exe_load
img,code,names,ann=exe_load.load()
X=pickle.load(open(paths.w('xmap.pkl'),'rb'))
res=pickle.load(open(paths.w('patches.pkl'),'rb'))
h3=tomllib.load(open(str(paths.ROOT/'docs'/'exe'/'h3api.toml'),'rb'))
h3by={f['h3api_va']:f['name'] for f in h3.get('function',[]) if 'h3api_va' in f}
h3unported={f['h3api_va']:f['name'] for f in h3.get('unported',[]) if 'h3api_va' in f} if 'unported' in h3 else {}
hst=X['hst']
def h2g(a):
    i=bisect.bisect_right(hst,a)-1
    if i<0: return None,'out'
    s=hst[i]; ins=X['hins'][s]
    if not ins or a>ins[-1]+16: return None,'gap'
    k=bisect.bisect_right(ins,a)-1; d=a-ins[k]
    if s in X['match']:
        g=X['match'][s]; return X['gins'][g][k]+d,'exact'
    if s in X['pairs']:
        g,m,r=X['pairs'][s]
        if k in m: return X['gins'][g][m[k]]+d,'aligned'
        kk=max([x for x in m if x<k], default=None)
        if kk is None: return None,'unaligned'
        return X['gins'][g][m[kk]]+(a-ins[kk]),'approx'
    return None,'unpaired'
KIND={'WriteLoHookEx':'lohook','CreateLoHookEx':'lohook','WriteHiHook':'hihook','CreateHiHook':'hihook','WriteDword':'dword','CreateDwordPatch':'dword',
 'WriteByte':'byte','CreateBytePatch':'byte','WriteJmp':'jmp','CreateDataPatchVA':'data','CreateAsmHookVA':'asmhook','CreateAsmPatchVA':'asmpatch'}
KIND['skip']='skip'
skips=pickle.load(open(paths.w('skips.pkl'),'rb'))
sites=[(s,calls) for s,(F,calls,fl) in res.items() if calls]+[(s,[('skip',[a,to],None)]) for s,a,to in skips]
rows=[]
for s,calls in sorted(sites):
    for name,args,extra in calls:
        if name not in KIND: continue
        a=args[0]; kind=KIND[name]; handler=None; detail=''
        if kind=='lohook': handler=args[1]
        elif kind=='hihook': handler=args[4]; detail=f"type={['call','splice','funcptr'][args[1]] if args[1]<3 else args[1]} sub={['direct','extended','safe'][args[2]] if args[2]<3 else args[2]} conv={['stdcall','thiscall','fastcall','cdecl'][args[3]] if args[3]<4 else args[3]}"
        elif kind=='jmp': handler=args[1]
        elif kind=='skip': detail=f'to=0x{args[1]:X}'
        elif kind in('dword','byte'):
            v=args[1]; detail='value=runtime' if 0x0EAD0000<=v<0x0EAD0010 else f'value=0x{v:X}'
        if handler is not None and 0x0EAD0000<=handler<0x0EAD0010: handler=None; detail+=' handler=runtime'
        g,q=h2g(a) if img.section_of(a) or 0x400000<=a<0x700000 else (None,'out')
        if g is not None and not img.is_code(g):
            # data address: same layout shift unknown; keep only exact text mapping
            pass
        fn=gname=None
        if g is not None and img.is_code(g):
            fs=code.function_start(g); fn=fs
            gname=ann.name_of(fs, exact_only=True)
        hs=X['hst'][bisect.bisect_right(X['hst'],a)-1] if a>=X['hst'][0] else None
        rows.append(dict(site=s,h=a,kind=kind,detail=detail.strip(),handler=handler,g=g,q=q,gfn=fn,gname=gname,hfn=hs,h3=h3by.get(hs)))
pickle.dump(rows,open(paths.w('hookrows.pkl'),'wb'))
print(len(rows)); print(collections.Counter(r['q'] for r in rows)); print(collections.Counter(r['kind'] for r in rows))
print('in code', sum(1 for r in rows if r['g'] and img.is_code(r['g'])), 'named fn', sum(1 for r in rows if r['gname']), 'h3 named', sum(1 for r in rows if r['h3']))
fns=collections.Counter(r['gfn'] for r in rows if r['gfn']); print('distinct gog functions', len(fns))
