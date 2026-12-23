#!/usr/bin/env bash
# The reference-capture setup (E17 M1 T8, M2 T1; *provisional*; clients/capture/README.md).
# Runs a copy of the original game under Wine on a virtual X display at 16 bits, so a capture is
# the original's own 5-6-5 screen. Linux only (a cloud sandbox); never touches the installation.
#
#   clients/capture/setup.sh [INSTALL_COPY]
#
# INSTALL_COPY (default original-data/install) must hold Heroes3.exe, its five DLLs (BINKW32.DLL,
# IFC20.dll, MP3DEC.ASI, MSS32.DLL, SMACKW32.DLL, copied from the installation) and Data/ with the
# four LODs, Heroes3.snd, H3ab_ahd.snd and H3ab_ahd.vid. VIDEO.VID (629 MB) is replaced by the
# user's original-data/battle-videos.vid (E17 M5 T4b2b: the result window's ten clips and the
# spell book's two page turns, a VIDEO.VID of its own) and original-data/shell-videos.vid (E27 M1
# T2: the shell's 13 clips, design §1) joined into one archive, the entries of each in their
# order, battle's first; either alone when only it is there; H3_VIDEOS names other archives
# (paths separated by spaces); an empty archive (no clip plays) when none is. It says which. The run directory is
# original-data/wine/game (gitignored), the Wine prefix $WINEPREFIX (default ~/.wine-h3). A
# second instance (E17 M5 T8a: two captures side by side) sets H3_RUN (another run directory's
# parent; refused without WINEPREFIX), WINEPREFIX and, for h3drive.py, H3_DISPLAY; set up one
# instance at a time (wineboot uses display :98).
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
install="${1:-$root/original-data/install}"
# E17 M5 T8b1, R7-3: H3_RUN only with its own prefix (the default one is the other instance's:
# its drive D: would move here), and both absolute (a relative H3_RUN made a broken link D:).
if [ -n "${H3_RUN:-}" ] && [ -z "${WINEPREFIX:-}" ]; then
    echo "setup.sh: H3_RUN is set without WINEPREFIX: the default prefix ~/.wine-h3 is the" \
        "other instance's; set both" >&2
    exit 1
fi
run="$(realpath -m "${H3_RUN:-$root/original-data/wine}")"
WINEPREFIX="$(realpath -m "${WINEPREFIX:-$HOME/.wine-h3}")"
export WINEPREFIX WINEARCH=win32 WINEDEBUG=-all
export WINEDLLOVERRIDES="mscoree,mshtml="
# Wine 9's 32-bit loader crashes at its start where TMPDIR is set (E27 M3 T3b2: the sandbox's
# TMPDIR=/tmp; wineboot's segfault or `free(): invalid pointer`): h3drive.py drops it too.
unset TMPDIR

# 1. Packages: 32-bit Wine, the virtual display and input (xset turns its key repeat off: E24 M2
# T1a2; xdpyinfo is h3play.py's display check, E24 M8 T6c), mingw-w64 for the forwarder.
if ! command -v wine > /dev/null || ! command -v Xvfb > /dev/null || ! command -v xset > /dev/null \
    || ! command -v xdpyinfo > /dev/null; then
    # Another apt first (scripts/sandbox-setup.sh's, in the background): adding i386 between its
    # update and its install failed that install (2026-10-20), so wait for it to end.
    while pgrep -x apt-get > /dev/null || pgrep -x dpkg > /dev/null; do
        sleep 3
    done
    dpkg --add-architecture i386
    apt-get update -qq
    DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends \
        wine wine32:i386 wine64 xvfb xdotool x11-apps x11-utils x11-xserver-utils imagemagick \
        python3-numpy gcc-mingw-w64-i686 binutils-mingw-w64-i686 > /dev/null
fi

# 2. The run directory: a copy, so the game may write its saves and settings there.
game="$run/game"
mkdir -p "$game/Data" "$game/Maps" "$game/Games" "$game/MP3"
cp "$install/Heroes3.exe" "$install/BINKW32.DLL" "$install/IFC20.dll" "$install/MP3DEC.ASI" \
    "$install/MSS32.DLL" "$install/SMACKW32.DLL" "$game/"
for f in H3bitmap.lod H3sprite.lod H3ab_bmp.lod H3ab_spr.lod Heroes3.snd H3ab_ahd.snd \
    H3ab_ahd.vid; do
    cp "$install/Data/$f" "$game/Data/"
done
videos=()
for v in ${H3_VIDEOS:-$root/original-data/battle-videos.vid $root/original-data/shell-videos.vid}; do
    [ -f "$v" ] && videos+=("$v")
done
# Which archives it holds, said (E17 M5 T8b1, R7-2): a capture that reaches the result window
# fails with the empty one (h3drive.check_clips), a shell recipe that plays a clip with one that
# lacks it (h3shell.py's `clips`).
if [ "${#videos[@]}" -gt 0 ]; then
    # The archive's format (E27 design §1): a u32 count, per entry a 40-byte name and a u32
    # offset from the file's start, an entry's size up to the next offset (the last's to the
    # end), so the clips follow the table in its order. A name twice (ignoring case) is refused.
    python3 - "$game/Data/VIDEO.VID" "${videos[@]}" <<'PY'
import struct, sys
out, names, blobs = sys.argv[1], [], []
for path in sys.argv[2:]:
    data = open(path, "rb").read()
    (n,) = struct.unpack_from("<I", data)
    table = [struct.unpack_from("<40sI", data, 4 + 44 * i) for i in range(n)]
    for i, (name, start) in enumerate(table):
        end = table[i + 1][1] if i + 1 < n else len(data)
        names.append(name)
        blobs.append(data[start:end])
seen = [nm.split(b"\0")[0].lower() for nm in names]
if len(set(seen)) != len(seen):
    sys.exit(f"setup.sh: a clip in two archives: {sorted(x for x in set(seen) if seen.count(x) > 1)}")
at = 4 + 44 * len(names)
with open(out, "wb") as f:
    f.write(struct.pack("<I", len(names)))
    for name, blob in zip(names, blobs):
        f.write(struct.pack("<40sI", name, at))
        at += len(blob)
    for blob in blobs:
        f.write(blob)
print(f"capture setup: VIDEO.VID holds {len(names)} clips")
PY
    echo "capture setup: VIDEO.VID is ${videos[*]}"
else
    printf '\0\0\0\0' > "$game/Data/VIDEO.VID"
    echo "capture setup: VIDEO.VID is empty (no clip archive found): no clip plays, and a" \
        "capture that reaches the result window fails"
fi
chmod -R u+w "$game"

# 3. xdd.dll: DirectDrawCreate forwarded to Wine's ddraw, and the virtual clock (xdd.c);
# libgcc linked in (E27 M2 T5b2: vsound.h's 64-bit divisions would import libgcc_s_dw2-1.dll,
# which the run directory lacks, and the game would not start).
i686-w64-mingw32-gcc -O2 -Wall -shared -static-libgcc -o "$game/xdd.dll" \
    "$root/clients/capture/xdd.c" "$root/clients/capture/xdd.def" -Wl,--enable-stdcall-fixup
# binkprobe.exe (E17 M5 T4b2b): BINKW32.DLL run on the clips as a black box (binkprobe.c);
# smackprobe.exe (E27 M2 T1) the same for SMACKW32.DLL (smackprobe.c).
i686-w64-mingw32-gcc -O2 -Wall -o "$game/binkprobe.exe" "$root/clients/capture/binkprobe.c"
i686-w64-mingw32-gcc -O2 -Wall -o "$game/smackprobe.exe" "$root/clients/capture/smackprobe.c"
# The stand-in Miles (E27 M2 T2, mss32.c) for smackprobe's audio, in mss/: the game's own
# MSS32.DLL stays beside Heroes3.exe.
mkdir -p "$game/mss"
i686-w64-mingw32-windres "$root/clients/capture/mss32.rc" -O coff -o "$game/mss/mss32.res.o"
i686-w64-mingw32-gcc -O2 -Wall -shared -o "$game/mss/MSS32.DLL" "$root/clients/capture/mss32.c" \
    "$root/clients/capture/mss32.def" "$game/mss/mss32.res.o"
# mssprobe.exe (E24 M6 T9): the game's own MSS32.DLL run as a black box on devices that play in
# real time (mssprobe.c), in a folder of its own: a DSOUND.DLL or WINMM.DLL beside Heroes3.exe
# would be the game's too.
probe="$run/mssprobe"
mkdir -p "$probe"
cp "$install/MSS32.DLL" "$install/MP3DEC.ASI" "$probe/"
chmod u+w "$probe"/*
i686-w64-mingw32-gcc -O2 -Wall -o "$probe/mssprobe.exe" "$root/clients/capture/mssprobe.c" -lwinmm
i686-w64-mingw32-gcc -O2 -Wall -shared -static-libgcc -o "$probe/DSOUND.DLL" \
    "$root/clients/capture/mssprobe-dsound.c" -lwinmm -Wl,--kill-at
i686-w64-mingw32-gcc -O2 -Wall -shared -static-libgcc -o "$probe/WINMM.DLL" \
    "$root/clients/capture/mssprobe-winmm.c" -Wl,--kill-at

# 4. The prefix, drive D: = the run directory, and the game's settings (the value names are the
#    executable's): no intro, no combat grid, hex shade or movement shade, full screen, no sound.
if [ ! -f "$WINEPREFIX/system.reg" ]; then
    Xvfb :98 -screen 0 800x600x16 -nolisten tcp & xvfb=$!
    # A failing wineboot leaves no display behind (E17 M3 T9b, the reviewer).
    trap 'kill "$xvfb" 2> /dev/null' EXIT
    DISPLAY=:98 wineboot -i > /dev/null 2>&1
    kill "$xvfb"
    trap - EXIT
fi
ln -sfn "$game" "$WINEPREFIX/dosdevices/d:"
# The key's name holds the registered sign in Windows-1252 (0xAE).
key="HKEY_LOCAL_MACHINE\\SOFTWARE\\New World Computing\\Heroes of Might and Magic$(printf '\xae') III\\1.0"
{
    printf 'REGEDIT4\r\n\r\n[%s]\r\n"AppPath"="D:\\\\"\r\n"CDDrive"="D:\\\\"\r\n' "$key"
    for v in "Show Intro" "Show Combat Grid" "Show Combat Mouse Hex" "Combat Shade Level" \
        "Quick Combat" "Move Reminder" "Autosave" "Music Volume" "Sound Volume" \
        "Last Music Volume" "Last Sound Volume" "Video Subtitles"; do
        printf '"%s"=dword:00000000\r\n' "$v"
    done
    # The adventure map shows a hero's path on the first click and walks on the second, as the
    # experiments' procedures say (left at 0, the first click walks at once).
    printf '"Show Route"=dword:00000001\r\n'
    # Auto combat (a batch's `battle = "auto"`, E17 H1) lets the computer play the creatures; left
    # at 0, the button only sets a flag and the stack's turn still waits (war_machine_automatic,
    # 0x474CDF). The capture set never turns auto combat on.
    printf '"Combat Auto Creatures"=dword:00000001\r\n'
    # The spell book turns its pages without the videos (E17 M5 T3a: PgTrnLft and PgTrnRgh, which
    # an empty VIDEO.VID lacks; 0x59D1E0; battle-videos.vid has them, Smacker): the battle's viewer
    # draws none; the map's recordings of the turns set it on (E24 M6 T9, `h3map.py book`).
    printf '"Animate SpellBook"=dword:00000000\r\n'
    printf '"Main Game Full Screen"=dword:00000001\r\n\r\n'
    printf '[HKEY_CURRENT_USER\\Software\\Wine\\Drivers]\r\n"Audio"=""\r\n'
} > "$run/h3.reg"
wine regedit "$run/h3.reg" > /dev/null 2>&1
wineserver -w
echo "capture setup: $game, prefix $WINEPREFIX"
