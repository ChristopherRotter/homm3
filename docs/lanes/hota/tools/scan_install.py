#!/usr/bin/env python3
"""Small facts from a HotA installation, without staging its big archives (E34 M1 T1a).

Run on the machine that holds the installation (the device shell); it only reads it.
    scan_install.py <installation> <out dir>
Writes into <out dir> (put it under the repo's gitignored original-data/hota/scan/):
  sod_names.txt  the entry names of SoD's four LODs and HotA_lng.lod (names for hota_lod.py)
  tables.json    HotA_lng.lod's text tables against H3bitmap.lod's: rows, widest row, header, identical
  map_defs.txt   the .def/.msk/.pcx names the maps mention (names for hota_lod.py)
  maps.json      each map's format and (format 0x20) sub-version; the .h3t templates' sizes and first bytes
"""
import collections, glob, gzip, json, os, re, struct, sys, zlib


def lod_dir(path):
    with open(path, "rb") as f:
        h = f.read(92)
        n = struct.unpack_from("<I", h, 8)[0]
        d = f.read(32 * n)
    return [(d[i * 32:i * 32 + 16].split(b"\0")[0].decode("latin1"),) + struct.unpack_from("<4I", d, i * 32 + 16)
            for i in range(n)]


def lod_read(path, ent):
    _, o, s, _, cs = ent
    with open(path, "rb") as f:
        f.seek(o)
        b = f.read(cs or s)
    return zlib.decompress(b) if cs else b


def main(root, out):
    os.makedirs(out, exist_ok=True)
    names, counts = set(), {}
    for lod in ("H3bitmap.lod", "H3sprite.lod", "H3ab_bmp.lod", "H3ab_spr.lod", "HotA_lng.lod"):
        ents = lod_dir(f"{root}/Data/{lod}")
        counts[lod] = len(ents)
        names |= {e[0] for e in ents}
    open(f"{out}/sod_names.txt", "w").write("\n".join(sorted(names)))
    sod = {e[0].lower(): e for e in lod_dir(f"{root}/Data/H3bitmap.lod")}
    lng = lod_dir(f"{root}/Data/HotA_lng.lod")
    rows = []
    for e in sorted(lng):
        if not e[0].lower().endswith(".txt"):
            continue
        hb = lod_read(f"{root}/Data/HotA_lng.lod", e)
        hr = hb.decode("latin1").split("\r\n")
        hc = max(len(r.split("\t")) for r in hr)
        s = sod.get(e[0].lower())
        if s is None:
            rows.append((e[0], None, None, len(hr), hc, "new", ""))
            continue
        sb = lod_read(f"{root}/Data/H3bitmap.lod", s)
        sr = sb.decode("latin1").split("\r\n")
        sc = max(len(r.split("\t")) for r in sr)
        same = hr[0].split("\t") == sr[0].split("\t")
        rows.append((e[0], len(sr), sc, len(hr), hc, "same-header" if same else "header-differs",
                     "identical" if hb == sb else ""))
    types = collections.Counter(os.path.splitext(e[0])[1].lower() for e in lng)
    json.dump({"counts": counts, "lng_types": types, "tables": rows}, open(f"{out}/tables.json", "w"))
    maps, defs = [], set()
    for p in sorted(glob.glob(f"{root}/Maps/*.h3m")) + sorted(glob.glob(f"{root}/random_maps/*.h3m")):
        try:
            b = gzip.open(p).read()
        except OSError:
            b = open(p, "rb").read()
        if len(b) < 8:
            maps.append((os.path.basename(p), "empty", None, len(b)))
            continue
        fmt = struct.unpack_from("<I", b, 0)[0]
        maps.append((os.path.basename(p), hex(fmt), struct.unpack_from("<I", b, 4)[0] if fmt == 0x20 else None, len(b)))
        defs |= {m.group(1).decode() for m in re.finditer(rb"([A-Za-z0-9_#]{1,12}\.(?:def|msk|pcx))", b, re.I)}
    open(f"{out}/map_defs.txt", "w").write("\n".join(sorted(defs)))
    h3t = [(os.path.basename(p), os.path.getsize(p), open(p, "rb").read(16).hex())
           for p in sorted(glob.glob(f"{root}/HotA_RMGTemplates/*.h3t"))]
    json.dump({"maps": maps, "h3t": h3t}, open(f"{out}/maps.json", "w"))
    print("ok", len(names), len(defs), len(maps), len(h3t))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
