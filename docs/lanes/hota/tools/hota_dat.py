#!/usr/bin/env python3
"""HotA's `HotA.dat` (`HDAT` container): list its entries and unpack them (E34 M1 T1b).

Our reading of HotA 1.8.1 (`docs/rules/surveys/E34-installation.md` §2). Little-endian:

    "HDAT"  u32 version (2)  u32 count
    entry:  str key  str path  u32 n  n x str  u8 has_record  [str record]  u32 m  m x i32
    str:    u32 length, then the bytes

Nothing this tool writes may be committed (decision 1 of E34): it reads the user's copy and
writes only into `original-data/hota/` (gitignored). `HotA.dat` holds flavour text.

    hota_dat.py list   HotA.dat                 # one line per entry: index, key, path, sizes
    hota_dat.py unpack HotA.dat OUT_DIR         # entries.json, records/<key>.bin, texts/<key>.<i>.txt
"""
import argparse
import json
import struct
import sys
from pathlib import Path


def read(data: bytes):
    if data[:4] != b"HDAT":
        sys.exit("not an HDAT container")
    version, count = struct.unpack_from("<II", data, 4)
    if version != 2:
        sys.exit(f"HDAT version {version}: only 2 is read")
    at = 12

    def s():
        nonlocal at
        (n,) = struct.unpack_from("<I", data, at)
        at += 4
        b = data[at:at + n]
        at += n
        return b

    entries = []
    for i in range(count):
        key, path = s(), s()
        (n,) = struct.unpack_from("<I", data, at)
        at += 4
        strings = [s() for _ in range(n)]
        has = data[at]
        at += 1
        record = s() if has else None
        (m,) = struct.unpack_from("<I", data, at)
        at += 4
        ints = list(struct.unpack_from(f"<{m}i", data, at))
        at += 4 * m
        entries.append(dict(index=i, key=key.decode("latin-1"), path=path.decode("latin-1"),
                            strings=strings, record=record, ints=ints))
    if at != len(data):
        sys.exit(f"{len(data) - at} bytes left after {count} entries")
    return entries


def main():
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    a = sub.add_parser("list")
    a.add_argument("dat")
    b = sub.add_parser("unpack")
    b.add_argument("dat")
    b.add_argument("out")
    args = ap.parse_args()
    entries = read(Path(args.dat).read_bytes())
    if args.cmd == "list":
        for e in entries:
            rec = len(e["record"]) if e["record"] is not None else "-"
            sizes = ",".join(str(len(x)) for x in e["strings"])
            print(f"{e['index']}\t{e['key']}\t{e['path']}\t{rec}\t{sizes}\t{e['ints']}")
        return
    out = Path(args.out)
    (out / "records").mkdir(parents=True, exist_ok=True)
    (out / "texts").mkdir(exist_ok=True)
    meta = []
    for e in entries:
        if e["record"] is not None:
            (out / "records" / f"{e['key']}.bin").write_bytes(e["record"])
        for j, t in enumerate(e["strings"]):
            if t:
                (out / "texts" / f"{e['key']}.{j}.txt").write_bytes(t)
        meta.append(dict(index=e["index"], key=e["key"], path=e["path"], ints=e["ints"],
                         record=len(e["record"]) if e["record"] is not None else None,
                         strings=[len(t) for t in e["strings"]]))
    (out / "entries.json").write_text(json.dumps(meta, indent=1))
    print(f"{args.dat}: {len(entries)} entries unpacked into {out}")


if __name__ == "__main__":
    main()
