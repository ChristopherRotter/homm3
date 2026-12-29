#!/usr/bin/env python3
"""The cells the scenery's pictures draw, from the original's archives (E24 L8; it lifted
`TWN-STUB-26`): the table `crates/h3-map/src/pictures/cells.rs`, for a map's file holds no `.msk`
and a game's session tells a viewer the scenery whose cells lie on the tiles it sees.

  h3cells.py [--write]   the table compared with the archives (exit 1 where it differs), or
                         with --write written from them

Each picture `Objects.txt` lists for a class without an object type (`h3_map`'s import: the
scenery) by its name, lower case without its extension, and the union of its `.msk`'s colour and
shadow masks (bytes 2 to 7 and 8 to 13, from the first archive holding it, as `msk_load` 0x514610
finds it): bit 8 x row + column for the cell so many columns left of and rows above the anchor."""
import struct
import sys
import zlib
from pathlib import Path

import h3lod

TABLE = Path(__file__).resolve().parents[2] / "crates/h3-map/src/pictures/cells.rs"
# The classes `h3_map`'s import gives no object type.
SCENERY = {0, *range(114, 162), 177, 199, *range(206, 212)} - {124}
SPRITES = ("H3sprite.lod", "H3ab_spr.lod")
HEAD = """//! The cells the scenery's pictures draw (E24 L8), written from the original's archives by
//! `clients/capture/h3cells.py`: not edited by hand.

/// Each picture `Objects.txt` lists for a class without an object type (lower case, without
/// `.def`), sorted by name, and the cells its `.msk` draws a body or a shadow in: bit
/// 8 × row + column for the cell so many columns left of and rows above the anchor.
#[rustfmt::skip]
pub(crate) const CELLS: [(&str, u64); %d] = [
"""


def held(archive, name):
    """An archive's file of that name, or None."""
    found = h3lod.directory(archive).get(name)
    if found is None:
        return None
    offset, size, packed = found
    with open(h3lod.DATA / archive, "rb") as f:
        f.seek(offset)
        raw = f.read(packed or size)
    return zlib.decompress(raw) if packed else raw


def cells(msk):
    """The cells of a `.msk`'s two masks: bit k the game's bit 47 - k of either."""
    either = int.from_bytes(msk[2:8], "little") | int.from_bytes(msk[8:14], "little")
    return sum(1 << k for k in range(48) if either >> (47 - k) & 1)


def scenery(objects):
    """The pictures an `Objects.txt` lists for the scenery, lower case without the extension."""
    lines = [line.split() for line in objects.splitlines()[1:]]
    return {f[0].lower().rsplit(".", 1)[0] for f in lines if len(f) > 5 and int(f[5]) in SCENERY}


def table(masks):
    """The Rust table of `{picture: its .msk's bytes}`."""
    def bits(msk):
        digits = f"{cells(msk):012x}"
        return "0x" + "_".join(digits[i:i + 4] for i in (0, 4, 8))
    rows = [f'    ("{name}", {bits(msk)}),\n' for name, msk in sorted(masks.items())]
    return HEAD % len(rows) + "".join(rows) + "];\n"


def main(argv):
    names = set()
    for archive in h3lod.ARCHIVES:
        names |= scenery((held(archive, "objects.txt") or b"").decode("latin-1"))
    masks = {}
    for name in names:
        for archive in SPRITES:
            msk = held(archive, name + ".msk")
            if msk is not None:
                if len(msk) < 14:
                    raise struct.error(f"{name}.msk: {len(msk)} bytes")
                masks[name] = msk
                break
    text = table(masks)
    if "--write" in argv:
        TABLE.write_text(text)
    same = TABLE.exists() and TABLE.read_text() == text
    print(f"{TABLE.name}: {len(masks)} of the scenery's {len(names)} pictures with a .msk, "
          + ("as the archives have them" if same else "NOT the archives' (h3cells.py --write)"))
    return 0 if same else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
