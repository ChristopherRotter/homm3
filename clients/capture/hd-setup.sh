#!/usr/bin/env bash
# Plain HD's instance of the capture harness (E29 M1 T2, *provisional*; clients/capture/README.md,
# "HD"). HoMM3 HD 5.8.0 on the SoD game, without HotA, under Wine, in a run directory and a prefix
# of its own: original-data/hd/wine/game (gitignored) and $WINEPREFIX (default ~/.wine-hd). Linux
# only (a cloud sandbox); never touches the installation.
#
#   clients/capture/hd-setup.sh
#
# Needs setup.sh's staging set in original-data/install and HD's files in original-data/hd/install:
# the archive original-data/hd/hd-5.8.0.tar unpacked there (docs/rules/surveys/E29-hd.md, §0: its
# making), which this script does when the folder is missing. Then runs setup.sh for the instance,
# copies HD's files over its run directory and, in that copy only, renames two imports of HD's
# _HD3_Data/Heroes3.exe to xdd.dll: DDRAW.dll (the harness's clock) and VERSION.dll, its first
# import, so that xdd.c's section 11 (Wine 9's VirtualProtect answering as Windows does) stands
# before HD's core starts. Run the harness with the same variables:
#
#   H3_RUN=$PWD/original-data/hd/wine WINEPREFIX=~/.wine-hd H3_EXE='_HD3_Data\Heroes3.exe' \
#       H3_SIZE=1024x768 python3 clients/capture/h3shell.py run --group hd
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
hd="$root/original-data/hd/install"
export H3_RUN="$root/original-data/hd/wine"
export WINEPREFIX="$(realpath -m "${WINEPREFIX:-$HOME/.wine-hd}")"
for other in .wine-h3 .wine-hota; do
    if [ "$WINEPREFIX" = "$(realpath -m "$HOME/$other")" ]; then
        echo "hd-setup.sh: WINEPREFIX is another instance's prefix; give HD its own" >&2
        exit 1
    fi
done
if [ ! -d "$hd" ]; then
    mkdir -p "$hd"
    tar -xf "$root/original-data/hd/hd-5.8.0.tar" -C "$hd"
fi

# HD's files: its core, plain HD's adapters, the scalers and renderers, the allocator, the patcher.
files=(_HD3_.dll HD_SOD.dll HW_SOD.dll HD_ES.dll HD_MCR.dll HD_SCX2.dll HD_TC2.dll HD_VGL2.dll
    h3alloc.dll patcher_x86.dll Data/hd_crown.p32 Data/hd_wrench.p32)
missing=()
for f in "${files[@]}" _HD3_Data/Heroes3.exe _HD3_Data/Common _HD3_Data/Compability/#com_en \
    _HD3_Data/Lang _HD3_Data/Settings/#default#sod.ini; do
    [ -e "$hd/$f" ] || missing+=("$f")
done
if [ "${#missing[@]}" -gt 0 ]; then
    echo "hd-setup.sh: not staged in $hd: ${missing[*]}" >&2
    exit 1
fi
# The build the survey read (E29-hd.md §0); HD's launcher updates it.
declare -A sums=(
    [_HD3_.dll]=7e957f044f682dbaf99ab2b1540455e1259b9f59c89072a3c9f11850cbe31161
    [HD_SOD.dll]=8b88e3526e1b37c8e2d92c5a549f0a683c8316caad40c270631f93618530d882
    [HW_SOD.dll]=91bafa1754ab053adb8ee4596c5dd4c129f09bccb375f54f45413a79b4243d3e
)
for f in "${!sums[@]}"; do
    got="$(sha256sum "$hd/$f" | cut -d' ' -f1)"
    if [ "$got" != "${sums[$f]}" ]; then
        echo "hd-setup.sh: $f is not HD 5.8.0's as read (SHA-256 $got)" >&2
        exit 1
    fi
done

"$root/clients/capture/setup.sh"
game="$H3_RUN/game"
for f in "${files[@]}"; do
    cp "$hd/$f" "$game/$f"
done
rm -rf "$game/_HD3_Data"
cp -r "$hd/_HD3_Data" "$game/_HD3_Data"
chmod -R u+w "$game"
python3 - "$game/_HD3_Data/Heroes3.exe" <<'PY'
import sys
path = sys.argv[1]
exe = bytearray(open(path, "rb").read())
for old in (b"DDRAW.dll\0", b"VERSION.dll\0"):
    if exe.count(old) != 1:
        sys.exit(f"hd-setup.sh: {exe.count(old)} imports named {old[:-1].decode()} in the copy, not 1")
    at = exe.find(old)
    exe[at:at + len(old)] = b"xdd.dll".ljust(len(old), b"\0")
    print(f"hd setup: the copy's {old[:-1].decode()} import renamed xdd.dll (file offset {at:#x})")
open(path, "wb").write(exe)
PY
echo "hd setup: $game, prefix $WINEPREFIX; run with H3_RUN=$H3_RUN WINEPREFIX=$WINEPREFIX" \
    "H3_EXE='_HD3_Data\\Heroes3.exe' H3_SIZE=1024x768"
