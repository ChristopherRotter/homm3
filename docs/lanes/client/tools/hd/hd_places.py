#!/usr/bin/env python3
"""Every place HD 5.8 changes in the game (E29 M1 T1; docs/rules/surveys/E29-hd.md, section 0): HD's own
list of its hooks and patches, named by our address map, with the option each belongs to and its handler.
Prints addresses, names and counts only (docs/exe/README.md, "What may be committed").

  hd_places.py modules                    the counts by module and kind
  hd_places.py table > E29-hd-places.tsv  per function of the GOG Heroes3.exe the changes by module
  hd_places.py options HD_SOD 1046620     one installer of a DLL: its options in order, each with the
                                          functions it changes (p patches, H replaced, L hooked inside)
  hd_places.py handlers [<module>]        each hook's handler in HD's DLLs, from the running game

Inputs, all under original-data/ (gitignored):
  hd/patches.txt    HD's list of its places. HD writes it beside the game as "patcher_x86 dump.txt" when it
                    crashes; under Wine that happened with HD+ on after the scenario screen's list, Random Map,
                    Advanced Options and PvP options were opened one after the other and a map was begun.
  hd/install/       HD's files (E29-hd.md, section 0)
  hota/hooks/xmap.pkl   HD's _HD3_Data/Heroes3.exe (SoD 3.2) mapped to the GOG build: copy that file to
                    hota/install/h3hota.exe and run docs/lanes/hota/tools/hooks/xmap.py (7 326 of its 7 743
                    functions are the same code, 378 more are paired)
`handlers` reads the memory of the game clients/capture/hd-setup.sh's instance runs (any screen): HD+
computes its hooks' addresses at load, so its DLL does not show them. E33's hd_read.py
(docs/lanes/adventure/tools/hd/) decompiles a handler.
"""
import bisect, collections, os, pickle, re, struct, sys, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[5]
HD = ROOT / "original-data" / "hd"
CODE = range(0x401000, 0x640000)
PLACE = re.compile(r"\((\w{8}) (\w+) (\w+)\s+(\d+) - ([^)]+)\)")
KIND = {"Patch": "p", "HiHook": "H", "LoHook": "L"}


def places():
    """(HD's number, address, bytes, kind, module), in the order HD made them."""
    found = PLACE.findall((HD / "patches.txt").read_text())
    return sorted((int(n), int(a, 16), int(size), kind, mod) for a, size, kind, n, mod in found)


class Names:
    def __init__(self):
        x = pickle.load(open(ROOT / "original-data/hota/hooks/xmap.pkl", "rb"))
        self.starts, self.match, self.pairs = x["hst"], x["match"], x["pairs"]
        entries = [e for v in tomllib.loads((ROOT / "docs/exe/map.toml").read_text()).values()
                   if isinstance(v, list) for e in v]
        self.ours = {e["va"]: e["name"] for e in entries}
        api = [e for v in tomllib.loads((ROOT / "docs/exe/h3api.toml").read_text()).values()
               if isinstance(v, list) for e in v if isinstance(e, dict) and "va" in e]
        self.api = {e["va"]: "h3api:" + str(e.get("name")) for e in api}

    def function(self, va):
        """The GOG build's function that holds an address of SoD 3.2's code (0: none paired)."""
        start = self.starts[bisect.bisect_right(self.starts, va) - 1]
        return self.match.get(start) or self.pairs.get(start, (0,))[0]

    def name(self, va):
        if va not in CODE:
            return f"data_{va:06X}"
        g = self.function(va)
        return self.ours.get(g) or self.api.get(g) or (f"fn_{g:06X}" if g else "unmatched")


class Dll:
    def __init__(self, name):
        import capstone, pefile
        pe = pefile.PE(str(HD / "install" / f"{name}.dll"), fast_load=True)
        self.base, self.img = pe.OPTIONAL_HEADER.ImageBase, pe.get_memory_mapped_image()
        text = pe.sections[0]
        self.t0, self.t1 = self.base + text.VirtualAddress, self.base + text.VirtualAddress + text.SizeOfRawData
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
        self.md.skipdata = True

    def text(self, va):
        b = self.img[va - self.base:self.img.find(b"\0", va - self.base)]
        return b.decode() if 3 < len(b) < 80 and all(32 < c < 127 for c in b) else None


def options(dll, start):
    """The installer's code from its start to the next function's (int3 padding): option names and places."""
    d, names, kinds = Dll(dll), Names(), collections.defaultdict(set)
    for _, va, _, kind, _ in places():
        kinds[va].add(KIND[kind])
    line, last = [], None

    def flush():
        for (name, kind), n in collections.Counter(line).items():
            print(f"    {name} {kind}{n if n > 1 else ''}")
        line.clear()

    for i in d.md.disasm(d.img[start - d.base:d.t1 - d.base], start):
        if i.mnemonic == "int3":
            break
        m = re.search(r"(?:^|, )(0x[0-9a-f]{6,8})$", i.op_str)
        if not m or i.mnemonic not in ("push", "mov"):
            continue
        v = int(m[1], 16)
        if v in kinds and not d.t0 <= v < d.t1:
            line.append((names.name(v), "".join(sorted(kinds[v]))))
        elif d.t1 <= v < d.base + len(d.img):
            t = d.text(v)
            if t and re.match(r"(HD|UI|Misc|Graphics)[.+]", t) and t != last:
                flush(); print(t); last = t
    flush()


def handlers(module):
    pid = next(p for p in os.listdir("/proc") if p.isdigit() and
               b"_HD3_Data\\Heroes3.exe" in Path(f"/proc/{p}/cmdline").read_bytes() and
               re.search(r"(?m)^0*400000-", Path(f"/proc/{p}/maps").read_text()))
    mem = open(f"/proc/{pid}/mem", "rb", 0)

    def read(va, n):
        try:
            mem.seek(va); return mem.read(n)
        except OSError:
            return b""

    dlls = {n: Dll(n) for n in ("HD_SOD", "HW_SOD", "_HD3_")}
    bases = {}
    for r in Path(f"/proc/{pid}/maps").read_text().splitlines():
        lo, hi = (int(v, 16) for v in r.split()[0].split("-"))
        for at in range(lo & ~0xFFFF, min(hi, 1 << 32), 0x10000):
            head = read(at, 0x400)
            if head[:2] == b"MZ":
                pe = struct.unpack_from("<I", head, 0x3C)[0]
                for n, d in dlls.items():
                    if head[pe + 4:pe + 12] == d.img[struct.unpack_from("<I", d.img, 0x3C)[0] + 4:][:8]:
                        bases[n] = at

    def owner(v):
        for n, at in bases.items():
            if dlls[n].t0 <= v - at + dlls[n].base < dlls[n].t1:
                return f"{n}:{v - at + dlls[n].base:08X}"

    def follow(va, seen, jump=True):
        """HD's code addresses met on a hook's way: its jumps and calls, then its record's words."""
        if va in seen or va < 0x10000 or len(seen) > 40:
            return []
        seen.add(va); out = []
        if not jump:
            words = read(va, 0x60)
            return [o for (w,) in struct.iter_unpack("<I", words[:len(words) & ~3]) if (o := owner(w))]
        for i in dlls["HD_SOD"].md.disasm(read(va, 96), va):
            for t in re.findall(r"0x([0-9a-f]{6,8})", i.op_str):
                v = int(t, 16)
                if o := owner(v):
                    out.append(o)
                elif v not in range(0x400000, 0x6B0000) and i.mnemonic in ("jmp", "call", "push", "mov"):
                    out += follow(v, seen, i.mnemonic in ("jmp", "call"))
            if i.mnemonic in ("jmp", "ret"):
                break
        return out

    names = Names()
    for n, va, _, kind, mod in places():
        if kind != "Patch" and module in (None, mod):
            b = read(va, 5)
            to = va + 5 + struct.unpack_from("<i", b, 1)[0] if b[:1] in (b"\xe8", b"\xe9") else struct.unpack_from("<I", b)[0]
            found = [o for o in dict.fromkeys(follow(to & 0xFFFFFFFF, set())) if not o.startswith("_HD3_")]
            print(n, f"{va:06X}", KIND[kind], mod, names.name(va), *found[:2])


def main(what, *rest):
    if what == "modules":
        for (mod, kind), n in sorted(collections.Counter((p[4], p[3]) for p in places()).items()):
            print(f"{mod:10} {kind:7} {n}")
    elif what == "table":
        names, mods = Names(), ["HD.SoD", "HD.TE", "HD+", "wzx_HW", "HD", "HD.Af", "HD.Suits", "HD.scx2"]
        table = collections.defaultdict(collections.Counter)
        for _, va, _, _, mod in places():
            if va in CODE:
                table[names.function(va)][mod] += 1
        name = lambda g: names.ours.get(g) or names.api.get(g) or f"fn_{g:06X}"
        print("va", "name", *("HW" if m == "wzx_HW" else m for m in mods), sep="\t")
        for g in sorted(table):
            print(f"0x{g:06X}", name(g), *(table[g][m] or "" for m in mods), sep="\t")
    elif what == "options":
        options(rest[0], int(rest[1], 16))
    elif what == "handlers":
        handlers(rest[0] if rest else None)
    else:
        sys.exit(__doc__)


main(*(sys.argv[1:] or ["help"]))
