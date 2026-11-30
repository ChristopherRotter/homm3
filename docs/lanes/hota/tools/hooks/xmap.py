"""Map h3hota.exe (SoD 3.2's layout, H3API's) addresses onto the GOG Complete Heroes3.exe the repo's map is for."""
import sys, os, re, bisect, pickle, hashlib
from pathlib import Path
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import paths
import exe_load
exe=exe_load.exe
def build(path, sha):
    exe.SHA256=sha
    img=exe.Image(Path(path)); code=exe.Code(img); return img, code
NUM=re.compile(r'0x[0-9a-f]{6,}')
def norm(i):
    return i[2]+' '+NUM.sub('A', i[3])
def funcs(code):
    out={}
    for k,s in enumerate(code.starts):
        try: e=code.function_end(s)
        except IndexError: e=code.img.text_start+len(code.img.code)
        ins=list(code.instructions(s,e))
        out[s]=ins
    return out
G_img,G=build(str(paths.GOG_EXE),'aac39e8cf7ff46fb009057bd53716f4be46a88a49b857165b8d19e04df9d3d7d')
H_img,Hc=build(str(paths.INSTALL/'h3hota.exe'), hashlib.sha256(open(str(paths.INSTALL/'h3hota.exe'),'rb').read()).hexdigest())
gf=funcs(G); hf=funcs(Hc)
def sig(ins): return hashlib.sha1('\n'.join(norm(i) for i in ins).encode()).hexdigest()
gs={}; hs={}
for s,ins in gf.items(): gs.setdefault(sig(ins),[]).append(s)
for s,ins in hf.items(): hs.setdefault(sig(ins),[]).append(s)
match={}
for k,hl in hs.items():
    gl=gs.get(k)
    if gl and len(gl)==len(hl):
        for a,b in zip(sorted(hl),sorted(gl)): match[a]=b
print('h3hota funcs',len(hf),'gog funcs',len(gf),'matched',len(match))
pickle.dump({'match':match,'hstarts':Hc.starts,'gstarts':G.starts,
  'hins':{s:[i[0] for i in v] for s,v in hf.items()}, 'gins':{s:[i[0] for i in v] for s,v in gf.items()}}, open(paths.w('xmap.pkl'),'wb'))
import difflib
hst=sorted(hf); gst=sorted(gf)
inv={v:k for k,v in match.items()}
pairs={}
# walk gaps between consecutive matched functions
mh=sorted(match)
for a,b in zip(mh, mh[1:]):
    hg=[s for s in hst[bisect.bisect_right(hst,a):bisect.bisect_left(hst,b)]]
    gg=[s for s in gst[bisect.bisect_right(gst,match[a]):bisect.bisect_left(gst,match[b])]]
    if hg and len(hg)==len(gg):
        for x,y in zip(hg,gg): pairs[x]=y
    elif hg and gg:
        # pair by size similarity in order
        for x,y in zip(hg,gg): pairs[x]=y
idx={}
for x,y in pairs.items():
    A=[norm(i) for i in hf[x]]; B=[norm(i) for i in gf[y]]
    sm=difflib.SequenceMatcher(None,A,B,autojunk=False)
    m={}
    for blk in sm.get_matching_blocks():
        for k in range(blk.size): m[blk.a+k]=blk.b+k
    idx[x]=(y,m,round(sm.ratio(),3))
print('paired',len(pairs), 'low ratio', sum(1 for v in idx.values() if v[2]<0.5))
pickle.dump({'match':match,'pairs':idx,'hins':{s:[i[0] for i in v] for s,v in hf.items()}, 'gins':{s:[i[0] for i in v] for s,v in gf.items()},'hst':hst,'gst':gst}, open(paths.w('xmap.pkl'),'wb'))
