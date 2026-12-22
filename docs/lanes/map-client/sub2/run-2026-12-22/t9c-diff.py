# ours' frames (<dir>/ours/t<ms>.png) against the recorded ones (out/town-frames/<id>/frames/t<ms>.npz): boxes that differ
import sys,re,glob,os
import numpy as np
from PIL import Image
sys.path.insert(0,'/home/claude/wt-comp/clients/capture')
d,i=sys.argv[1:3]; rec='/home/claude/wt-comp/clients/out/town-frames/%s/frames/'%i
ms=lambda p:int(re.search(r't(\d+)\.',os.path.basename(p)).group(1))
R={ms(p):p for p in glob.glob(rec+'*.npz')}; O={ms(p):p for p in glob.glob(d+'/ours/*.png')}
def load(p):
    z=np.load(p); a=z[z.files[0]]; return a
def full(a):
    if a.ndim==2 and a.dtype==np.uint16:
        r=(a>>11)&31; g=(a>>5)&63; b=a&31
        return np.stack([r,g,b],-1).astype(int)
    return a[...,:3].astype(int)
def ours(p):
    a=np.asarray(Image.open(p).convert('RGB')).astype(int); return np.stack([a[...,0]>>3,a[...,1]>>2,a[...,2]>>3],-1)
n=0
for t in sorted(set(R)|set(O)):
    if t<150: continue
    r=[x for x in R if x<=t]; o=[x for x in O if x<=t]
    if not r or not o: continue
    a,b=full(load(R[max(r)])),ours(O[max(o)])
    if a.max()>63 or True:
        pass
    if a.shape!=b.shape: print(t,'shape',a.shape,b.shape); break
    if a[...,0].max()>31: a=np.stack([a[...,0]>>3,a[...,1]>>2,a[...,2]>>3],-1)
    m=(np.abs(a-b)>0).any(-1)
    if m.any():
        y,x=np.where(m); print(t,'rec',max(r),'ours',max(o),'box',x.min(),y.min(),x.max()+1,y.max()+1,int(m.sum()))
    else: n+=1
print(n,'the same')
