import sys,re,os
from PIL import Image,ImageDraw
games=sys.argv[2:]
G="/home/claude/homm3/clients"
W,H=512,384
rows=[]
for g in games:
    names=re.findall(r"^shot (\S+)",open(f"{G}/map/games/{g}.window.txt").read(),re.M)
    rows.append((g,names[-3:],[os.path.exists(f"{G}/out/join-{g}/{n}.png") for n in names]))
o=Image.new("RGB",(3*W,len(rows)*(H+14)))
d=ImageDraw.Draw(o)
for r,(g,ns,ok) in enumerate(rows):
    if not all(ok): print(g,"MISSING shots",ok.count(False))
    for c,n in enumerate(ns):
        p=f"{G}/out/join-{g}/{n}.png"
        if os.path.exists(p):
            im=Image.open(p).convert("RGB"); w,h=im.size
            im=im.crop(((w-800)//2,(h-600)//2,(w+800)//2,(h+600)//2)).resize((W,H))
            o.paste(im,(c*W,r*(H+14)+14))
        d.text((c*W+4,r*(H+14)+1),f"{g}: {n}",fill="yellow")
o.save(sys.argv[1])
