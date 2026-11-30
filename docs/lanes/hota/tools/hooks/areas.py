import sys, os, pickle, bisect, collections, re, tomllib
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths
import exe_load
img,code,names,ann=exe_load.load()
rows=pickle.load(open(paths.w('hookrows.pkl'),'rb'))
RULES=[('battle',r'combat|battle|stack|spell_effect|siege|catapult|turret|obstacle|hex|tactics|army_attack|morale|luck|shoot|strike|damage|resurrect|cast'),
 ('towns',r'town|castle|building|dwelling|mage_guild|tavern|market'),
 ('generator',r'rmg|random_map|template|zone'),
 ('ai',r'^ai_|h3ai|\bai\b|ai::|computer'),
 ('adventure',r'adventure|hero|map_item|mapitem|object|visit|artifact|creature_bank|mine|movement|path|week|day|turn|player|game|quest|seer|boat|garrison|spell|skill'),
 ('screens',r'dlg|dialog|screen|window|button|mouse|cursor|draw|render|popup|message|text_|font|scroll|caption|widget|menu'),
 ('resources',r'lod|resource|pcx|def\b|_def|palette|sound|video|smack|bink|music|load_|file|txt|text'),
 ('network',r'network|net_|multiplayer|packet|lobby'),]
def area_of(n):
    n=n.lower()
    for a,rx in RULES:
        if re.search(rx,n): return a
    return None
# names for every function start: ours, then H3API
fn_area={}
starts=code.starts
for s in starts:
    n=ann.name_of(s, exact_only=True)
    if n: 
        a=area_of(n.replace('h3api:',''))
        if a: fn_area[s]=a
named=sorted(fn_area)
def guess(s):
    if s in fn_area: return fn_area[s],'name'
    i=bisect.bisect_left(named,s)
    cands=[named[j] for j in (i-1,i) if 0<=j<len(named)]
    best=min(cands,key=lambda x:abs(x-s)) if cands else None
    if best is not None and abs(best-s)<0x3000: return fn_area[best],'near'
    return 'other','none'
byfn=collections.defaultdict(list)
for r in rows:
    if r['gfn']: byfn[r['gfn']].append(r)
out=[]
for f,rs in byfn.items():
    a,how=guess(f); out.append((f,a,how,rs))
pickle.dump(out,open(paths.w('byfn.pkl'),'wb'))
c=collections.Counter(); cp=collections.Counter(); ch=collections.defaultdict(set); how=collections.Counter()
for f,a,h,rs in out:
    c[a]+=1; cp[a]+=len(rs); how[h]+=1
    for r in rs:
        if r['handler']: ch[a].add(r['handler'])
for a in sorted(c, key=lambda x:-cp[x]): print(f"{a}\tfunctions {c[a]}\tpatches {cp[a]}\thandlers {len(ch[a])}")
print(how)
