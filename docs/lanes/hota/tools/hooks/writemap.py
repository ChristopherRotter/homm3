import sys, os, pickle, collections, hashlib
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths
import exe_load
img,code,names,ann=exe_load.load()
out=pickle.load(open(paths.w('byfn.pkl'),'rb')); rows=pickle.load(open(paths.w('hookrows.pkl'),'rb'))
X=pickle.load(open(paths.w('xmap.pkl'),'rb'))
P=str(paths.INSTALL)+'/'
sha=lambda f: hashlib.sha256(open(P+f,'rb').read()).hexdigest()
L=[]
L.append('# HotA 1.8.1: what `HotA.dll` patches in the game\'s code (E34 M1 T1a, 2026-11-30).')
L.append('#')
L.append('# HotA runs on `h3hota.exe`, which has SoD 3.2\'s layout (the build H3API\'s addresses are for),')
L.append('# not the GOG Complete `Heroes3.exe` that `map.toml` describes. `HotA.dll` installs its patches')
L.append('# through `patcher_x86.dll` at load; each patch\'s target and handler are encoded at the call')
L.append('# site and decoded only when applied. The local tool `docs/lanes/hota/tools/hota_hooks.py` reads')
L.append('# them from the user\'s `HotA.dll` (`docs/rules/surveys/E34-installation.md`, "HotA.dll").')
L.append('#')
L.append('# One line per function of the GOG build that HotA patches, sorted by `va` (the GOG address;')
L.append('# `h3hota` the same function\'s start in `h3hota.exe`). `name`: ours from `map.toml`, else H3API\'s')
L.append('# guess (`h3api:`), else `sub_<va>`. `area`: battle, adventure, towns, generator, ai, screens,')
L.append('# resources, network, other, inferred from the function\'s name or its nearest named neighbour')
L.append('# (`area_from` = "name" or "near"), a first sort, not a reading. `patches`: how many patches fall')
L.append('# inside it, `kinds` how many of each: `lohook` (a low hook: HotA code runs before the')
L.append('# instruction), `hihook` (a whole call or function replaced), `dword`/`byte` (a value written),')
L.append('# `jmp`, `data` (bytes written from a format), `asmhook`/`asmpatch` (assembled code), `skip` (the')
L.append('# code up to a later instruction left out). `handlers`:')
L.append('# the DLL\'s handler addresses (`HotA.dll` loads at its preferred base, 0x10000000), at most eight.')
L.append('# `[[data]]`: patches outside the code (tables and strings), at their `h3hota.exe` address only.')
L.append('# Addresses only: no code of HotA\'s is copied here (decision 1 of E34).')
L.append('')
L.append(f'dll = "HotA.dll"\ndll_sha256 = "{sha("HotA.dll")}"')
L.append(f'exe = "h3hota.exe"\nexe_sha256 = "{sha("h3hota.exe")}"')
L.append(f'map_sha256 = "aac39e8cf7ff46fb009057bd53716f4be46a88a49b857165b8d19e04df9d3d7d"')
L.append(f'patches = {len(rows)}\nfunctions = {len(out)}')
L.append('')
inv={}
for h,g in X['match'].items(): inv[g]=h
for h,(g,m,r) in X['pairs'].items(): inv.setdefault(g,h)
for f,a,how,rs in sorted(out):
    n=ann.name_of(f, exact_only=True) or f'sub_{f:06X}'
    n=n.replace('?','').replace(' (inferred)','').replace(' (guess)','')
    kinds=collections.Counter(r['kind'] for r in rs)
    ks=', '.join(f'{k} = {v}' for k,v in sorted(kinds.items()))
    hs=sorted({r['handler'] for r in rs if r['handler']})
    hstr=', '.join(f'0x{x:08X}' for x in hs[:8])
    h3=inv.get(f)
    L.append(f'{{ va = 0x{f:06X}, h3hota = {"0x%06X"%h3 if h3 else "0"}, name = "{n}", area = "{a}", area_from = "{how}", patches = {len(rs)}, kinds = {{ {ks} }}, handlers = [{hstr}]{", handlers_more = %d"%(len(hs)-8) if len(hs)>8 else ""} }}')
body=L[:]
data=[r for r in rows if not r['gfn']]
for r in sorted(data,key=lambda r:r['h']):
    body.append(f'[[data]]\nh3hota = 0x{r["h"]:06X}\nkind = "{r["kind"]}"' + (f'\nhandler = 0x{r["handler"]:08X}' if r['handler'] else '') + (f'\nnote = "{r["detail"]}"' if r['detail'] else ''))
# function lines must be under a table array: wrap
txt='\n'.join(body)
txt=txt.replace(f'functions = {len(out)}\n\n', f'functions = {len(out)}\n\nfunction = [\n',1)
lines=txt.split('\n'); out_lines=[]; infn=False
for l in lines:
    if l.startswith('function = ['): infn=True; out_lines.append(l); continue
    if infn and l.startswith('{ va ='): out_lines.append('  '+l+','); continue
    if infn and not l.startswith('{ va ='): out_lines.append(']'); infn=False
    out_lines.append(l)
if infn: out_lines.append(']')
open(str(paths.ROOT/'docs'/'exe'/'hota-map.toml'),'w').write('\n'.join(out_lines)+'\n')
