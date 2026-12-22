import tomllib, struct, sys
from pathlib import Path
R=Path('/home/claude/homm3')
fs=tomllib.loads((R/'clients/map/town/base.toml').read_text())['faction']+tomllib.loads((R/'clients/map/town/ab.toml').read_text())['faction']
sys.path.insert(0,str(R/'clients/capture'))
import h3lod
sys.path.pop(0)
def pcx(name):
    b=h3lod.entry(name.upper())
    size,w,h=struct.unpack('<III',b[:12])
    return w,h,b[12:12+w*h]
def zmap(fi,standing):
    f=next(f for f in fs if f['index']==fi)
    m=[[0]*800 for _ in range(374)]
    for p in f['pieces']:
        if p['building'] not in standing or not p['outline']: continue
        o=p['outline']; w,h,px=pcx(o[0]+'Z'+o[2:]+'.pcx')
        for y in range(h):
            for x in range(w):
                if px[y*w+x] and 0<=p['y']+y<374 and 0<=p['x']+x<800: m[p['y']+y][p['x']+x]=p['building']+1
    return m
def best(m,b):
    # the most interior point
    pts=[(x,y) for y in range(374) for x in range(800) if m[y][x]==b+1]
    if not pts: return None
    s=set(pts)
    def r(p):
        k=0
        while k<14 and all((p[0]+dx,p[1]+dy) in s for dx in(-k,k) for dy in (-k,0,k)): k+=1
        return k
    q=max(pts,key=r); return q,r(q),len(pts)
for name,fi,st,bs in [('dungeon-all',5,None,(14,17)),('dungeon fort',5,{7,10,14,17},(14,17)),('stronghold-all',6,None,(14,21)),('stronghold fort',6,{7,10,14,21},(14,21)),('conflux-all',8,None,(14,17)),('conflux fort',8,{7,10,14,17},(14,17)),('tower fort',2,{7,10,14,17},(14,17))]:
    if st is None: st={p['building'] for p in next(f for f in fs if f['index']==fi)['pieces']}
    m=zmap(fi,st)
    print(name,{b:best(m,b) for b in bs})
