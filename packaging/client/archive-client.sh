#!/usr/bin/env bash
# Packs the client for one of the release's targets as an archive a player can start (E22 M4; the
# epic's decisions 1, 4, 8, 9 and 12), in the shape of packaging/archive-server.sh:
#
#   packaging/client/archive-client.sh <target> [--out DIR] [--release TAG] [--container]
#                                      [--binary FILE] [--notices FILE] [--source FILE]
#
# It writes <DIR>/hommage-client-<version>-<target>.zip for x86_64-pc-windows-gnu (.tar.gz for
# x86_64-unknown-linux-gnu), by default into target/package/, and beside it the .sha256; it prints
# the archive's path as its only line on standard output.
#
# In the archive's one folder, of the archive's name:
#   hommage[.exe]      packaging/client/build-client.sh's `h3-client`, or --binary's; --container is
#                      for it
#   README.txt         the player's page, beside this script
#   data/clients/      the asset tables, layouts and texts the program reads
#   data/packs/        the content packs of the original's rules: base, ab, sod
#   LICENSE-GPL-3.txt, LICENSE-GPL-2.txt: the program's licence, and its source's
#   NOTICES.txt (packaging/notices.py's, or --notices'), Cargo.lock (the clients')
#   SOURCE.txt         where this very commit's source is (packaging/source.py's, or --source's)
#   FILES.txt          the package's version, target, program and files: what an update replaces
#
# The program finds data/ beside itself (`h3_battle_client::assets::clients_dir`). The viewers
# (h3-view, h3-map-view) stay out: they are tools for building this program.
#
# The same commit and binary give the same bytes: the content is what git tracks, the times are the
# commit's, the order is the names'. A tree with local changes is packed too, and says so in
# SOURCE.txt; packaging/client/test-archive.py refuses it.
#
# --release TAG: the archive belongs to that release: no local changes, no open licence question,
# and SOURCE.txt names the release's source; Linux's is built with --container. Without it the
# archive is a trial's and says so. --binary, --notices and --source are for trials: what they name
# is not checked to be this commit's. A program built here has the linker's map compared with the
# notices: everything linked in is named there.
set -euo pipefail

fail() {
    echo "archive-client: $*" >&2
    exit 1
}
note() {
    echo "archive-client: $*" >&2
}

usage="usage: packaging/client/archive-client.sh <target> [--out DIR] [--release TAG] [--container]
                                    [--binary FILE] [--notices FILE] [--source FILE]
targets: x86_64-pc-windows-gnu x86_64-unknown-linux-gnu"

target=
out=
binary=
notices=
source=
release=
container=()
while [ $# -gt 0 ]; do
    case "$1" in
        --out | --release | --binary | --notices | --source)
            [ $# -ge 2 ] || fail "$1 needs a value"
            declare "${1#--}=$2"
            shift
            ;;
        --container) container=(--container) ;;
        -h | --help)
            echo "$usage"
            exit 0
            ;;
        -*) fail "unknown option $1"$'\n'"$usage" ;;
        *)
            [ -z "$target" ] || fail "one target at a time"$'\n'"$usage"
            target=$1
            ;;
    esac
    shift
done

case "$target" in
    x86_64-pc-windows-gnu)
        exe=.exe
        kind=zip
        ;;
    x86_64-unknown-linux-gnu)
        exe=
        kind=tar.gz
        ;;
    '') fail "which target?"$'\n'"$usage" ;;
    *) fail "not a target of the client: $target"$'\n'"$usage" ;;
esac

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
out=${out:-$root/target/package}
mkdir -p "$out"
out=$(cd "$out" && pwd)
[ -z "$release" ] || [ -z "$binary$notices$source" ] || fail "a release is built whole: no --binary, --notices or --source"
[ -z "$release" ] || [ -n "$exe" ] || container=(--container)
# The files given, from wherever the caller stands.
for option in binary notices source; do
    file=${!option}
    [ -n "$file" ] || continue
    [ -f "$file" ] || fail "--$option: no file $file"
    declare "$option=$(cd "$(dirname "$file")" && pwd)/$(basename "$file")"
done
cd "$root"

python=${PYTHON:-python3}
command -v "$python" > /dev/null || fail "no $python: Python 3 writes the archive (PYTHON names another)"
version=$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version = "\(.*\)"$/\1/p' clients/Cargo.toml)
[ -n "$version" ] || fail "no version in clients/Cargo.toml"
time=$(git log -1 --format=%ct HEAD) || fail "an archive is made from a git checkout: it names its commit"
changed=$(git status --porcelain --untracked-files=no)
if [ -n "$changed" ]; then
    [ -z "$release" ] || fail "a release is not made from a checkout with local changes"
    note "this checkout has local changes: the archive is for trials only"
fi

name=hommage-client-$version-$target
work=$(mktemp -d "$out/.archive.XXXXXX")
trap 'rm -rf "$work"' EXIT
folder=$work/$name
mkdir "$folder"

# The program and its notices first: they take the longest and fail the most.
if [ -z "$binary" ]; then
    binary=$(packaging/client/build-client.sh "$target" --out "$work/built" "${container[@]}")
    [ -n "$notices" ] ||
        "$python" packaging/notices.py --bin client --target "$target" --map "$work/built/h3-client.map" >&2
fi
cp "$binary" "$folder/hommage$exe"
# text <file given, or none> <script> <file in the archive> [option...]: one of the texts the GPL asks for.
text() {
    if [ -n "$1" ]; then
        cp "$1" "$folder/$3"
    else
        "$python" "packaging/$2" --bin client --target "$target" --out "$folder/$3" "${@:4}" >&2
    fi
}
text "$notices" notices.py NOTICES.txt ${release:+--release}
text "$source" source.py SOURCE.txt ${release:+--release "$release"}

# What the program is passed on under, and what its source is (notices.toml's [licence]).
cp packaging/licences/gpl-3.0.txt "$folder/LICENSE-GPL-3.txt"
cp LICENSE "$folder/LICENSE-GPL-2.txt"
cp clients/Cargo.lock packaging/client/README.txt "$folder/"

# What the program reads, only as git tracks it, each file decided (packaging/archive_files.py):
# `hommage check` says when one is missing.
"$python" packaging/archive_files.py client "$folder"

# What an update of the program replaces and what a package is told by, itself among it
# (`h3_battle_client::package`, which reads it): the last file made, as it names all the others.
: > "$folder/FILES.txt"
files=$(cd "$folder" && find . -type f | sed 's|^\./|file |' | LC_ALL=C sort)
printf '%s\n' "The files of a package of an unofficial rules engine for Heroes III, form 1" \
    "version $version" "target $target" "program hommage$exe" "$files" > "$folder/FILES.txt"

"$python" packaging/write-archive.py "$folder" "$out/$name.$kind" --mtime "$time" --program "hommage$exe"
note "$(wc -c < "$out/$name.$kind") bytes, sha256 $(cut -d' ' -f1 "$out/$name.$kind.sha256")"
echo "$out/$name.$kind"
