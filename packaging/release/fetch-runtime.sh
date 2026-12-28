#!/usr/bin/env bash
# Fetches the source of the runtime libraries the toolchain links in, for source-archive.sh:
#
#   packaging/release/fetch-runtime.sh DIR [--have DIR]
#
#   DIR          where the files go; it must exist
#   --have DIR   where to look for a file before the network
#
# packaging/notices.toml names them: `archive` is the makers' own address, `mirror`, where it has
# one, a second that is tried when the first fails, so that one small server cannot stop a release.
# Beside them goes the script Rust builds its musl with. A file is taken only with the sum
# source-archives.sha256 pins for it, whichever address it came from, and is kept under the name it
# has at the first.
set -euo pipefail

fail() {
    echo "fetch-runtime: $*" >&2
    exit 1
}

usage="usage: packaging/release/fetch-runtime.sh DIR [--have DIR]"
[ $# -ge 1 ] || fail "$usage"
folder=$1
have=
case "$#:${2-}" in
    1:) ;;
    3:--have) have=$3 ;;
    *) fail "$usage" ;;
esac
[ -d "$folder" ] || fail "$folder: no such directory"

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)

# agrees FILE NAME: whether FILE has the sum pinned for NAME
agrees() {
    [ "$(sha256sum < "$1")" = "$(sed -n "s/  $2\$/  -/p" "$here/source-archives.sha256")" ]
}

# One line for each file: its addresses, in the order they are tried.
list=$(
    python3 - "$here/../notices.toml" <<'PYTHON'
import sys, tomllib
data = tomllib.load(open(sys.argv[1], "rb"))
channel = data["rust"]["channel"]
print(data["rust"]["archive"])
print(f"https://raw.githubusercontent.com/rust-lang/rust/{channel}/src/ci/docker/scripts/musl.sh")
for component in data["component"]:
    if "archive" in component:
        print(component["archive"], *([component["mirror"]] if "mirror" in component else []))
PYTHON
)
while read -r -a addresses; do
    name=${addresses[0]##*/}
    file=$folder/$name
    grep -q "  $name\$" "$here/source-archives.sha256" ||
        fail "${addresses[0]}: packaging/release/source-archives.sha256 has no sum for it"
    if [ -n "$have" ] && [ -f "$have/$name" ]; then
        agrees "$have/$name" "$name" || fail "$have/$name: not the file source-archives.sha256 pins"
        cp "$have/$name" "$file"
        continue
    fi
    got=
    left=${#addresses[@]}
    for url in "${addresses[@]}"; do
        left=$((left - 1))
        # Patience is for the last address; before it a silent or a slow server is given up soon.
        patience=(--retry 5 --max-time 300)
        [ "$left" -eq 0 ] || patience=(--retry 1 --max-time 60)
        if ! curl --fail --silent --show-error --location --proto '=https' --connect-timeout 20 \
            "${patience[@]}" --output "$file" "$url"; then
            echo "fetch-runtime: $url: not to be had" >&2
        elif ! agrees "$file" "$name"; then
            echo "fetch-runtime: $url: not the file source-archives.sha256 pins" >&2
        else
            got=$url
            break
        fi
        rm -f "$file"
    done
    [ -n "$got" ] || fail "$name: no address has it: ${addresses[*]}"
    echo "fetch-runtime: $name from $got" >&2
done <<< "$list"
