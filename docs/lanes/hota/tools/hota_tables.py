#!/usr/bin/env python3
"""HotA's text tables against SoD's, field by field (E34 M1 T1b).

Extracts the `.txt` entries of a plain LOD (`HotA_lng.lod`; `docs/formats/installation.md` §3)
into OUT/lng/ and compares each with SoD's table of the same name (case ignored) in SOD_DIR (the
engine's `original-data/extracted/H3bitmap/`). Writes OUT/diff/<table>.tsv (table, row, column,
SoD's value, HotA's value: one line per changed field, rows matched by their position) and prints
one summary line per table: rows (SoD, HotA), rows changed, and the columns changed with their
counts, named by the header row given (`--header N`, default 0 or the table's own guess).

The tables hold flavour text: OUT stays in `original-data/hota/` (gitignored, decision 1 of E34);
the survey commits only names, numbers and counts.

    hota_tables.py HotA_lng.lod SOD_DIR OUT [--only CRTRAITS.TXT,...] [--rows]
"""
import argparse
import struct
import sys
import zlib
from pathlib import Path

# Tables whose header (column names) is not their first row.
HEADER_ROW = {"crtraits.txt": 1, "sptraits.txt": 3, "artraits.txt": 1, "hctraits.txt": 1,
              "hotraits.txt": 1, "sstraits.txt": 1, "crbanks.txt": 1, "heroSpec.txt".lower(): 1}


def lod_tables(path):
    data = Path(path).read_bytes()
    if data[:4] != b"LOD\0":
        sys.exit(f"{path}: not a LOD")
    (n,) = struct.unpack_from("<I", data, 8)
    out = {}
    for i in range(n):
        at = 92 + 32 * i
        name = data[at:at + 16].split(b"\0")[0].decode("latin-1")
        off, size, _kind, csize = struct.unpack_from("<4I", data, at + 16)
        if not name.lower().endswith(".txt"):
            continue
        raw = data[off:off + (csize or size)]
        out[name] = zlib.decompress(raw) if csize else raw
    return out


def rows(blob):
    # Rows end in CR LF; a quoted field (a description) may hold a bare LF.
    return [line.split("\t") for line in blob.decode("cp1252").split("\r\n")]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("lod")
    ap.add_argument("sod_dir")
    ap.add_argument("out")
    ap.add_argument("--only", default="")
    ap.add_argument("--rows", action="store_true", help="print each changed row's first field")
    a = ap.parse_args()
    out = Path(a.out)
    (out / "lng").mkdir(parents=True, exist_ok=True)
    (out / "diff").mkdir(exist_ok=True)
    sod = {p.name.lower(): p for p in Path(a.sod_dir).iterdir()}
    only = {x.lower() for x in a.only.split(",") if x}
    for name, blob in sorted(lod_tables(a.lod).items(), key=lambda kv: kv[0].lower()):
        (out / "lng" / name).write_bytes(blob)
        key = name.lower()
        if only and key not in only:
            continue
        if key not in sod:
            print(f"{name}\tnew\t{len(rows(blob))} rows")
            continue
        old, new = rows(sod[key].read_bytes()), rows(blob)
        head = old[HEADER_ROW.get(key, 0)] if old else []
        changed, cols, lines = set(), {}, []
        for r in range(max(len(old), len(new))):
            o = old[r] if r < len(old) else []
            n = new[r] if r < len(new) else []
            for c in range(max(len(o), len(n))):
                ov = o[c] if c < len(o) else ""
                nv = n[c] if c < len(n) else ""
                if ov.strip() != nv.strip():
                    changed.add(r)
                    col = head[c].strip() if c < len(head) and head[c].strip() else f"#{c}"
                    cols[col] = cols.get(col, 0) + 1
                    lines.append(f"{name}\t{r}\t{col}\t{ov}\t{nv}")
        (out / "diff" / f"{name}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")
        summary = ", ".join(f"{c} {k}" for c, k in sorted(cols.items(), key=lambda x: -x[1])[:12])
        print(f"{name}\t{len(old)}->{len(new)} rows\t{len(changed)} changed\t{summary}")
        if a.rows and changed:
            print("\t" + "; ".join(
                f"{r}:{(new[r][0] if r < len(new) and new[r] else '')[:24]}" for r in sorted(changed)))


if __name__ == "__main__":
    main()
