import re,glob,os
G="/home/claude/homm3/clients"
extra={
"town-afar":["the hall of town 1: buildable []","an ally's town","the fort of town 1","the guild of town 1","Recruit refused","the Shipyard's dialog opened","the Transformer: "],
"town-windows":["the fort of town 0","the guild of town 0"],
"town-list-three":[],
}
for f in sorted(glob.glob(f"{G}/map/games/town-*.window.txt")):
    g=os.path.basename(f)[:-len(".window.txt")]
    s=open(f).read()
    if re.search(r"^expect \(",s,re.M) or g=="town-game": continue
    r=open(f"{G}/out/join-{g}/play.txt").read()
    n=re.search(r"replay: .*\((\d+ commands, day \d+), final hash",r).group(1)
    out=[]
    if g!="town-game" and not re.search(r"^expect ",s,re.M):
        for t in re.findall(r"the town screen opened: (\w+)",r):
            out.append(f"the town screen opened: {t}"); out+=extra.get(g,[]); 
            out.append("the town screen's close:")
    if g=="town-list-three": n="4 commands, day 1"
    out.append(f"({n},")
    head="" if s.endswith("\n") else "\n"
    note="" if re.search(r"^expect ",s,re.M) else "# What play's report says of it: how far the game came (its frames are exact out of step too)\n"
    open(f,"w").write(s+head+note+"".join(f"expect {o}\n" for o in out))
    print(g,out)
