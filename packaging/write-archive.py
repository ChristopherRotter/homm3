#!/usr/bin/env python3
"""Writes a folder as an archive whose bytes depend on its content alone (E22 M1 T3):

    write-archive.py <folder> <archive.tar.gz | archive.zip> --mtime <seconds> [--program <path>]...

The folder becomes the archive's one top folder. Its entries come in the order of their names, all
of one time (the commit's), owned by nobody in particular (0), readable by all; directories and the
programs named (relative to the folder) are executable, whatever the file system says (Windows
keeps no such thing). Beside the archive goes `<archive>.sha256`, as `sha256sum -c` reads it.
"""

import argparse
import gzip
import hashlib
import io
import tarfile
import time
import zipfile
from pathlib import Path


def entries(folder):
    """Every file and directory under `folder` with its name in the archive, by name."""
    found = [folder, *folder.rglob("*")]
    named = [(path.relative_to(folder.parent).as_posix(), path) for path in found]
    for name, path in named:
        if path.is_symlink() or not (path.is_file() or path.is_dir()):
            raise SystemExit(f"write-archive: {name}: neither a file nor a directory")
    return sorted(named)


def write_tar(archive, items, mtime):
    # The ustar format holds nothing but the fields set here; gzip's own header no name, no time.
    with open(archive, "wb") as raw, gzip.GzipFile("", "wb", 9, raw, mtime=0) as packed:
        with tarfile.open(fileobj=packed, mode="w", format=tarfile.USTAR_FORMAT) as tar:
            for name, path, mode in items:
                info = tarfile.TarInfo(name)
                info.mode, info.mtime = mode, mtime
                if path.is_dir():
                    info.type = tarfile.DIRTYPE
                    tar.addfile(info)
                else:
                    data = path.read_bytes()
                    info.size = len(data)
                    tar.addfile(info, io.BytesIO(data))


def write_zip(archive, items, mtime):
    # A zip's times are local without a zone, in steps of two seconds: the commit's in UTC.
    when = time.gmtime(mtime)[:6]
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as pack:
        for name, path, mode in items:
            folder = path.is_dir()
            info = zipfile.ZipInfo(name + "/" * folder, when)
            info.create_system = 3  # Unix, on every host: the modes below mean something
            info.external_attr = ((0o040000 if folder else 0o100000) | mode) << 16 | folder * 0x10
            info.compress_type = zipfile.ZIP_STORED if folder else zipfile.ZIP_DEFLATED
            pack.writestr(info, b"" if folder else path.read_bytes())


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    parser.add_argument("folder", type=Path)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--mtime", type=int, required=True)
    parser.add_argument("--program", action="append", default=[])
    args = parser.parse_args()
    folder = args.folder.resolve()
    programs = {folder / program for program in args.program}
    if missing := [str(p) for p in programs if not p.is_file()]:
        raise SystemExit(f"write-archive: no program {', '.join(missing)}")
    items = [(name, path, 0o755 if path.is_dir() or path in programs else 0o644) for name, path in entries(folder)]
    # Beside its place first, then renamed: an archive is whole or not there.
    draft = args.archive.with_name(args.archive.name + ".new")
    if args.archive.name.endswith(".tar.gz"):
        write_tar(draft, items, args.mtime)
    elif args.archive.name.endswith(".zip"):
        write_zip(draft, items, args.mtime)
    else:
        raise SystemExit("write-archive: the archive is a .tar.gz or a .zip")
    digest = hashlib.sha256(draft.read_bytes()).hexdigest()
    draft.replace(args.archive)
    sums = args.archive.with_name(args.archive.name + ".sha256")
    sums.write_bytes(f"{digest}  {args.archive.name}\n".encode())


if __name__ == "__main__":
    main()
