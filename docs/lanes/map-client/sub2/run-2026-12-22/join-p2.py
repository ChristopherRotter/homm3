import sys,os
from pathlib import Path
os.environ["H3PLAY_DISPLAY"]=":79"
sys.path.insert(0,"/home/claude/homm3/clients/capture")
import h3play
h3play.STATE=Path("/tmp/h3play79.state")
h3play.main()
