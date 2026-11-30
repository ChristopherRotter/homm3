#!/usr/bin/env python3
"""HotA's hashed LOD archives (`HotA.lod`): list, name and rewrite them as plain LODs.

Our reading of HotA 1.8.1 (E34 M1 T1a; `docs/rules/surveys/E34-installation.md`, "HotA.lod").
A hashed LOD is a plain LOD (`docs/formats/installation.md` §3) whose header's u32 at offset 12
(`k`) is non-zero and not 0x7E0213, and whose 32-byte entries are reordered:

    +0x00 u32  FNV-1a 32 of the entry's name in lower case (no name is stored)
    +0x04 u32  data offset      xor k
    +0x08 u32  uncompressed size xor k
    +0x0C u32  compressed size  xor k  (0: stored)
    +0x10 u8   3 when compressed, 0 when stored; 15 more bytes the game never reads

The data are plain zlib streams, as in a plain LOD: nothing is encrypted with a secret, and the
only key is `k` in the file's own header. Names are found by hashing candidates (`--names`:
text files with one name per line, and any files whose bytes are scanned for names) and, from
the archive itself, the names its decoded text entries mention. A token found without an extension
is tried with each extension; with about a million candidates against 5 232 hashes a false match
is possible but rare (a name that matches is shown as found, not checked against the content).

Nothing this tool writes may be committed (decision 1 of E34): it reads the user's installation
and writes only into `original-data/hota/` (gitignored).

    hota_lod.py list   HotA.lod [--names F ...] [--scan F ...]          # one line per entry
    hota_lod.py decode HotA.lod OUT.lod [--names F ...] [--scan F ...]  # a plain LOD, same data
"""
import argparse
import re
import struct
import sys
import zlib
from pathlib import Path

PLAIN_KEYS = (0, 0x7E0213)
NAME_RE = re.compile(rb"[A-Za-z0-9_#\-]{1,24}\.(?:def|pcx|msk|txt|h3c|fnt|pal|xmi|ifr|msg|p32|wav|bmp)",
                     re.IGNORECASE)
EXTS = ("def", "msk", "pcx", "txt", "h3c", "fnt", "pal", "xmi", "ifr", "p32", "bmp", "msg")
TYPE_TAG = {"txt": 2, "h3c": 1, "pcx": 16, "def": 64, "msk": 79, "fnt": 80, "pal": 96}


def fnv1a(name: bytes) -> int:
    h = 0x811C9DC5
    for c in name.lower():
        h = ((h ^ c) * 0x01000193) & 0xFFFFFFFF
    return h


def read_entries(data: bytes):
    if data[:4] != b"LOD\0":
        sys.exit("not a LOD archive")
    kind, count, k = struct.unpack_from("<3I", data, 4)
    if k in PLAIN_KEYS:
        sys.exit("a plain LOD (header key 0 or 0x7E0213): read it with any LOD reader")
    entries = []
    for i in range(count):
        h, off, size, csize = struct.unpack_from("<4I", data, 92 + 32 * i)
        flag = data[92 + 32 * i + 16]
        entries.append({"index": i, "hash": h, "offset": off ^ k, "size": size ^ k,
                        "csize": csize ^ k, "flag": flag})
    return kind, k, entries


def payload(data: bytes, e) -> bytes:
    raw = data[e["offset"]:e["offset"] + (e["csize"] or e["size"])]
    out = zlib.decompress(raw) if e["csize"] else raw
    if len(out) != e["size"]:
        raise ValueError(f"entry {e['index']}: {len(out)} bytes, the directory says {e['size']}")
    return out


def sniff(b: bytes) -> str:
    """The content's kind, for an entry without a recovered name."""
    if len(b) >= 16:
        t, w, h = struct.unpack_from("<3I", b, 0)
        if 0x40 <= t <= 0x49 and 0 < w <= 4096 and 0 < h <= 4096:
            return "def"
        size, w, h = t, w, h
        if 0 < w <= 4096 and 0 < h <= 4096 and size in (w * h, w * h * 3, w * h * 4):
            return "pcx"
    if b[:2] == b"\x1f\x8b":
        return "h3c"
    if len(b) == 14:
        return "msk"
    if b and all(c in b"\t\r\n" or 32 <= c < 256 for c in b[:4096]):
        return "txt"
    return "bin"


TOKEN_RE = re.compile(rb"[A-Za-z0-9_#]{3,12}")


def candidates(name_files, scan_files):
    names, bare = set(), set()
    for f in name_files or []:
        for line in Path(f).read_text("latin-1").splitlines():
            line = line.strip()
            if line:
                names.add(line.encode("latin-1").lower())
    for f in scan_files or []:
        b = Path(f).read_bytes()
        names |= {m.group(0).lower() for m in NAME_RE.finditer(b)}
        bare |= bare_tokens(b)
    return names, bare


def bare_tokens(b: bytes):
    """Names written without their extension (a town's building stems): each token, each extension."""
    return {t + b"." + ext.encode() for t in {m.group(0).lower() for m in TOKEN_RE.finditer(b)}
            for ext in EXTS}


# The towns' two-letter codes in the stems of SoD's names (`TBCSBACK`, `SGRMBACK`) and HotA's
# three (Cove, Factory, Bulwark, read off `sgcvback`, `sgfaback`, `sgbuback`; T1d).
TOWN_CODES = (b"cs", b"rm", b"tw", b"in", b"nc", b"dn", b"st", b"fr", b"el", b"cv", b"fa", b"bu")


def town_variants(stem: bytes):
    """A stem with a town code after a two-letter prefix (`tbcsback`) under every other code."""
    if len(stem) >= 4 and stem[2:4] in TOWN_CODES:
        return {stem[:2] + c + stem[4:] for c in TOWN_CODES}
    return set()


def expand(names):
    """Each name under every extension, under every town code (`town_variants`), and its stem's
    digit runs varied (same width)."""
    out = set(names)
    stems = set()
    for n in names:
        stem = n.rsplit(b".", 1)[0]
        stems.add(stem)
        stems |= town_variants(stem)
    for stem in stems:
        for ext in EXTS:
            out.add(stem + b"." + ext.encode())
        for m in re.finditer(rb"\d+", stem):
            w = m.end() - m.start()
            if w > 3:
                continue
            for v in range(10 ** w):
                s = stem[:m.start()] + str(v).zfill(w).encode() + stem[m.end():]
                for ext in EXTS:
                    out.add(s + b"." + ext.encode())
    return out


def resolve(data, entries, name_files, scan_files):
    by_hash = {e["hash"]: e for e in entries}
    found = {}

    def offer(cands):
        new = 0
        for n in cands:
            e = by_hash.get(fnv1a(n))
            if e is not None and e["hash"] not in found and len(n) <= 15:
                found[e["hash"]] = n.decode("latin-1")
                new += 1
        return new

    named, bare = candidates(name_files, scan_files)
    offer(named)
    offer(bare)
    # The archive's own text entries name further entries: scan them until nothing new turns up.
    scanned = set()
    while True:
        more = set()
        for e in entries:
            if e["hash"] in scanned:
                continue
            b = payload(data, e)
            if sniff(b) in ("txt", "h3c") or found.get(e["hash"], "").endswith(".txt"):
                scanned.add(e["hash"])
                more |= {m.group(0).lower() for m in NAME_RE.finditer(b)} | bare_tokens(b)
        if not offer(more):
            break
    offer(expand({n.encode("latin-1") for n in found.values()} | named))
    return found


def cmd_list(args):
    data = Path(args.lod).read_bytes()
    kind, k, entries = read_entries(data)
    found = resolve(data, entries, args.names, args.scan)
    print(f"# kind {kind}, {len(entries)} entries, key 0x{k:08X}, {len(found)} named")
    for e in entries:
        b = payload(data, e)
        name = found.get(e["hash"], "?")
        print(f"{e['index']}\t{e['hash']:08x}\t{e['size']}\t{e['csize']}\t{sniff(b)}\t{name}")


def cmd_decode(args):
    data = Path(args.lod).read_bytes()
    kind, k, entries = read_entries(data)
    found = resolve(data, entries, args.names, args.scan)
    items = []
    for e in entries:
        b = payload(data, e)
        name = found.get(e["hash"]) or f"#{e['hash']:08x}.{sniff(b)}"
        items.append((name.encode("latin-1"), b, data[e["offset"]:e["offset"] + e["csize"]] if e["csize"] else None))
    items.sort(key=lambda t: t[0].lower())
    head = struct.pack("<4s3I", b"LOD\0", kind, len(items), 0) + bytes(76)
    table, body = bytearray(), bytearray()
    off = len(head) + 32 * len(items)
    for name, b, z in items:
        stored = z if z is not None else b
        ext = name.rsplit(b".", 1)[-1].decode().lower()
        table += struct.pack("<16s4I", name, off + len(body), len(b), TYPE_TAG.get(ext, 0),
                             len(z) if z is not None else 0)
        body += stored
    Path(args.out).write_bytes(head + table + body)
    print(f"{args.out}: {len(items)} entries, {len(found)} named, {len(items) - len(found)} by hash")


def main():
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = p.add_subparsers(dest="cmd", required=True)
    for name, fn in (("list", cmd_list), ("decode", cmd_decode)):
        s = sub.add_parser(name)
        s.add_argument("lod")
        if name == "decode":
            s.add_argument("out")
        s.add_argument("--names", nargs="*", help="files of names, one per line")
        s.add_argument("--scan", nargs="*", help="files whose bytes are scanned for names")
        s.set_defaults(fn=fn)
    args = p.parse_args()
    args.fn(args)


if __name__ == "__main__":
    main()
