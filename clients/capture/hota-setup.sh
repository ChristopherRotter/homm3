#!/usr/bin/env bash
# HotA's instance of the capture harness (E34 M1 T1c; clients/capture/README.md, "HotA"). Plain
# HotA 1.8.1 (h3hota.exe with HotA.dll, without HD) under Wine, in a run directory and a prefix of
# its own beside the GOG instance: original-data/hota/wine/game (gitignored) and $WINEPREFIX
# (default ~/.wine-hota). Linux only (a cloud sandbox); never touches the installation.
#
#   clients/capture/hota-setup.sh
#
# Needs setup.sh's staging set in original-data/install (the GOG game: HotA is the SoD game with
# its own files over it) and HotA's in original-data/hota/install, copied from the installation
# (docs/rules/surveys/E34-installation.md §7, plus binkw32new.dll: without it HotA's start
# stops on a message box). Then runs setup.sh for the instance, copies HotA's files over its run
# directory and, in that copy only, renames h3hota.exe's import DDRAW.dll to xdd.dll, so the
# harness's xdd.dll (the clock, and 11.: Wine 9's VirtualProtect answering as Windows does)
# loads into it. Run the harness with the same three variables:
#
#   H3_RUN=$PWD/original-data/hota/wine WINEPREFIX=~/.wine-hota H3_EXE=h3hota.exe \
#       python3 clients/capture/h3shell.py run --group hota
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
hota="$root/original-data/hota/install"
export H3_RUN="$root/original-data/hota/wine"
export WINEPREFIX="$(realpath -m "${WINEPREFIX:-$HOME/.wine-hota}")"
if [ "$WINEPREFIX" = "$(realpath -m "$HOME/.wine-h3")" ]; then
    echo "hota-setup.sh: WINEPREFIX is the GOG instance's prefix; give HotA its own" >&2
    exit 1
fi

# HotA's files: the game's start loads h3hota.exe's imports, then HotA.dll (its stub),
# patcher_x86.dll, HotA_Data/mss32.dll (its Miles; h3hota.exe imports the stub nullmss),
# binkw32new.dll (its clips), and the archives.
files=(h3hota.exe HotA.dll HotA.dat patcher_x86.dll patcher_x86.ini nullmss.dll binkw32new.dll
    HotA_Setup.ini HotA_Settings.ini HotA_Data/mss32.dll HotA_Data/mp3dec.asi HotA_Data/zlib.dll
    HotA_Data/msvcp120.dll HotA_Data/msvcr120.dll Data/HotA.lod Data/HotA_lng.lod
    Data/HotA_ext.lod Data/HotA_l_ext.lod Data/HotA.snd Data/HotA_lng.snd Data/HotA.vid)
missing=()
for f in "${files[@]}"; do
    [ -f "$hota/$f" ] || missing+=("$f")
done
if [ "${#missing[@]}" -gt 0 ]; then
    echo "hota-setup.sh: not staged in $hota: ${missing[*]}" >&2
    exit 1
fi
# The build the survey read (E34-installation.md §1); HotA's launcher can update HotA.dll.
declare -A sums=(
    [h3hota.exe]=b5f2f793af0986050fb41df7209c25d861ae0f837af52bb3bd6864ba4de84f41
    [HotA.dll]=1fa9ad209e756d55e9578b290c4fe6c9ba030d3b52af2085e530416a61ac10c2
)
for f in "${!sums[@]}"; do
    got="$(sha256sum "$hota/$f" | cut -d' ' -f1)"
    if [ "$got" != "${sums[$f]}" ]; then
        echo "hota-setup.sh: $f is not HotA 1.8.1's as read (SHA-256 $got); see TRAPS.md" >&2
        exit 1
    fi
done

"$root/clients/capture/setup.sh"
game="$H3_RUN/game"
for f in "${files[@]}"; do
    mkdir -p "$(dirname "$game/$f")"
    cp "$hota/$f" "$game/$f"
done
chmod -R u+w "$game"
python3 - "$game/h3hota.exe" <<'PY'
import sys
path = sys.argv[1]
exe = bytearray(open(path, "rb").read())
old, new = b"DDRAW.dll\0", b"xdd.dll\0\0\0"
if exe.count(old) != 1:
    sys.exit(f"hota-setup.sh: {exe.count(old)} imports named DDRAW.dll in the copy, not 1")
at = exe.find(old)
exe[at:at + len(old)] = new
open(path, "wb").write(exe)
print(f"hota setup: the copy's DDRAW.dll import renamed xdd.dll (file offset {at:#x})")
PY
echo "hota setup: $game, prefix $WINEPREFIX; run with H3_RUN=$H3_RUN WINEPREFIX=$WINEPREFIX" \
    "H3_EXE=h3hota.exe"
