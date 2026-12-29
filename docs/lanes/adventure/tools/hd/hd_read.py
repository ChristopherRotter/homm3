#!/usr/bin/env python3
"""Reads HD's DLLs (E33 M1; docs/rules/surveys/E33-hd-multiplayer.md §0). Needs capstone and pefile, the
DLLs and h3hota.exe staged into original-data/hd/, and for `annotate` the hota lane's address map
(docs/lanes/hota/tools/hooks/xmap.py, which writes original-data/hota/hooks/xmap.pkl). Prints only; nothing
it prints is committed (docs/exe/README.md, "What may be committed").

  hd_read.py HD_HOTA str EndSimTurn          strings holding a text, and where the code uses them
  hd_read.py HD_HOTA refs 01212066 [end]     places that use an address (or a range), by the relocations
  hd_read.py HD_HOTA calls 0117D910          calls of a function
  hd_read.py HD_HOTA dis 0117D910 0117DBE0   code, with imports and strings named
  hd_read.py HD_HOTA starts 01170000 011BA000 > set.txt      function starts, DumpSet.java's list
  hd_read.py HD_HOTA keys 01196000 011A0000  the encoded text keys: decoder and text
  hd_read.py HD_HOTA annotate in.c out.c     DumpSet.java's output with the game's functions, the strings
                                             and the text keys named

The pseudocode: Ghidra's analyzeHeadless with -processor x86:LE:32:default -cspec windows -noanalysis
-scriptPath <here> -postScript DumpSet.java set.txt out.c <first> <last>. The full analysis of HD_HOTA.dll does
not finish in a quarter of an hour (an interpreter of about 450 KB); 800 functions this way take two minutes.
Register arguments are lost at calls: read those in `dis`.
"""
import bisect, pickle, re, struct, sys, tomllib
from pathlib import Path
import capstone, pefile

ROOT = Path(__file__).resolve().parents[5]
DATA = ROOT / "original-data" / "hd"


class Dll:
    def __init__(self, name):
        pe = pefile.PE(str(DATA / f"{name}.dll"), fast_load=True)
        pe.parse_data_directories([1, 5])
        self.base, self.img = pe.OPTIONAL_HEADER.ImageBase, pe.get_memory_mapped_image()
        self.sec = [(self.base + s.VirtualAddress, s.Misc_VirtualSize, s.SizeOfRawData) for s in pe.sections]
        self.t0, self.t1 = self.sec[0][0], self.sec[0][0] + self.sec[0][1]
        self.rel = sorted(self.base + e.rva for b in getattr(pe, "DIRECTORY_ENTRY_BASERELOC", [])
                          for e in b.entries if e.type == 3)
        self.imp = {i.address: (i.name or b"#%d" % i.ordinal).decode()
                    for d in getattr(pe, "DIRECTORY_ENTRY_IMPORT", []) for i in d.imports}
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

    def u32(self, va): return struct.unpack_from("<I", self.img, va - self.base)[0]
    def refs(self, lo, hi=None): return [r for r in self.rel if lo <= self.u32(r) < (hi or lo + 1)]

    def text(self, va):
        o = va - self.base
        if not 0 <= o < len(self.img): return None
        b = self.img[o:self.img.find(b"\0", o)]
        return b.decode() if 3 < len(b) < 300 and all(32 <= c < 127 or c in (9, 10, 13) for c in b) else None

    def code(self, lo, hi): return self.md.disasm(self.img[lo - self.base:hi - self.base], lo)

    def targets(self):
        """Every (site, target) of a call inside .text."""
        for m in re.finditer(rb"\xe8", self.img[self.t0 - self.base:self.t1 - self.base - 4]):
            a = self.t0 + m.start()
            t = a + 5 + struct.unpack_from("<i", self.img, a - self.base + 1)[0]
            if self.t0 <= t < self.t1: yield a, t

    def starts(self, lo, hi):
        s = {t for _, t in self.targets() if t % 16 == 0}
        s |= {self.t0 + m.end() for m in re.finditer(rb"\xcc+", self.img[self.t0 - self.base:self.t1 - self.base])
              if (self.t0 + m.end()) % 16 == 0}
        return sorted(x for x in s if lo <= x < hi and self.img[x - self.base] != 0xCC)

    def keys(self, lo, hi):
        """The functions that build a text from a table of 16-bit words: (word - a) / b, b as a magic factor."""
        d0, d1 = self.sec[2][0], self.sec[2][0] + self.sec[2][2]
        for f in self.starts(lo, hi):
            tab = count = sub = magic = None; shift = 0
            for i in self.code(f, f + 0x140):
                m = re.fullmatch(r"e[a-z]{2}, (0x[0-9a-f]+|\d+)", i.op_str)
                v = int(m[1], 0) if m else None
                if i.mnemonic == "mov" and m:
                    if d0 <= v < d1: tab = v
                    elif tab and count is None and 0 < v < 200: count = v
                    elif tab and v > 0x1000000: magic = v
                elif tab and magic and sub is None and i.mnemonic in ("sub", "add") and m:
                    sub = v if i.mnemonic == "sub" else -v
                elif tab and i.mnemonic == "sar" and i.op_str.startswith("edx"):
                    shift = int(i.op_str.split(", ")[1], 0); break
                elif i.mnemonic == "ret": break
            if None in (tab, count, sub, magic): continue
            mg, out = magic - (1 << 32) if magic >> 31 else magic, ""
            for n in range(count):
                w = struct.unpack_from("<h", self.img, tab - self.base + 2 * n)[0] - sub
                q = ((w * mg >> 32) + (w if mg < 0 else 0)) >> shift
                out += chr((q + (q < 0)) & 255)
            yield f, out


def names():
    """h3hota.exe's addresses -> our map's names, else H3API's guesses."""
    x = pickle.load(open(ROOT / "original-data/hota/hooks/xmap.pkl", "rb"))
    ours = {e["va"]: e["name"] for v in tomllib.loads((ROOT / "docs/exe/map.toml").read_text()).values()
            if isinstance(v, list) for e in v}
    api = {e["h3api_va"]: e for v in tomllib.loads((ROOT / "docs/exe/h3api.toml").read_text()).values()
           if isinstance(v, list) for e in v if isinstance(e, dict) and "h3api_va" in e}
    n = {}
    for h in x["hst"]:
        g = x["match"].get(h) or x["pairs"].get(h, (None,))[0]
        if g: n[h] = ours.get(g, f"fn_{g:06X}")
    for h, e in api.items():
        if e.get("va") in ours: n[h] = ours[e["va"]]
        elif n.get(h, "fn_").startswith("fn_"): n[h] = "api:" + e["name"]
    return n, x["hst"]


def annotate(d, src, dst):
    n, starts = names()
    keys = dict(d.keys(d.t0, d.t1))

    def name(m):
        v = int(m[1], 16)
        if 0x401000 <= v < 0x6B0000:
            at = n.get(v)
            if not at and v < 0x640000:
                h = starts[bisect.bisect_right(starts, v) - 1]; at = f"{n.get(h, f'H{h:06X}')}+0x{v - h:x}"
            return m[0] + (f"/*{at}*/" if at else "")
        t = keys.get(v) or (d.text(v) if v >= d.sec[1][0] else None)
        return m[0] + ("/*" + repr(t[:90]).replace("*/", "") + "*/" if t else "")

    pat = re.compile(r"(?:0x|FUN_|_?DAT_|UNK_|s_\w*?_)0*([0-9a-f]{6,8})\b")
    Path(dst).write_text("".join(pat.sub(name, l) for l in open(src)))


def main():
    d, what, a = Dll(sys.argv[1]), sys.argv[2], sys.argv[3:]
    if what == "str":
        for m in re.finditer(re.escape(a[0].encode()), d.img):
            o = d.img.rfind(b"\0", 0, m.start()) + 1
            if d.text(d.base + o): print(f"{d.base + o:08X} {d.text(d.base + o)!r}", *(f"{r:08X}" for r in d.refs(d.base + o)))
        return
    if what == "annotate": return annotate(d, *a)
    n = [int(v, 16) for v in a]
    if what == "refs": print(*(f"{r:08X}" for r in d.refs(*n)))
    elif what == "calls": print(*(f"{s:08X}" for s, t in d.targets() if t == n[0]))
    elif what == "starts": print(*(f"{s:08x}" for s in d.starts(*n)), sep="\n")
    elif what == "keys":
        for f, t in d.keys(*n): print(f"{f:08X} {t}")
    elif what == "dis":
        for i in d.code(*n):
            v = [int(x, 16) for x in re.findall(r"0x[0-9a-f]{7,8}", i.op_str)]
            note = [d.imp.get(x) or repr((d.text(x) if x >= d.sec[1][0] else None) or "")[:80] for x in v]
            print(f"{i.address:08X} {i.mnemonic:7} {i.op_str}", *(f"; {t}" for t in note if t != "''"))
    else: sys.exit(__doc__)


main()
