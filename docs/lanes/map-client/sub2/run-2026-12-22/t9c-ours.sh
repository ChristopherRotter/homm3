# ours of the sequences named, against their recordings; none: every town sequence
. /home/claude/briefs/t9c-env.sh; cd clients/capture
/home/claude/bin/bld python3 - "$@" <<'P'
import sys,h3map
out=h3map.CLIENTS/'out/drawn/town-frames'
for i in (sys.argv[1:] or [None]):
    try: h3map.drawn_town_sequences(out,i,False)
    except Exception as e: print(i,'FAILED',type(e).__name__,str(e)[:600])
P
