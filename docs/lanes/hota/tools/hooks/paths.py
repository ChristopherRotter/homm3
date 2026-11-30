"""Where the hook reader finds its inputs and keeps its outputs (all under the gitignored original-data/)."""
import sys
from pathlib import Path
ROOT = Path(__file__).resolve().parents[5]
INSTALL = ROOT / "original-data" / "hota" / "install"   # HotA.dll, h3hota.exe, staged from the installation
GOG_EXE = ROOT / "original-data" / "install" / "Heroes3.exe"  # the build map.toml describes
WORK = ROOT / "original-data" / "hota" / "hooks"
WORK.mkdir(parents=True, exist_ok=True)
sys.path.insert(0, str(Path(__file__).resolve().parent))
def w(name): return str(WORK / name)
