#!/usr/bin/env bash
# Packs the server for one of the release's targets as an archive someone who never saw this
# repository can start (E22 M1 T3; the epic's decisions 1 to 5, 9 and 12):
#
#   packaging/archive-server.sh <target> [--out DIR] [--release TAG]
#                                        [--binary FILE] [--notices FILE] [--source FILE]
#
# It writes <DIR>/homm3-server-<version>-<target>.tar.gz (.zip for Windows), by default into
# target/package/, and beside it the .sha256; it prints the archive's path as its only line on
# standard output. The targets are build-server.sh's.
#
# In the archive's one folder, of the archive's name:
#   h3-server[.exe]    packaging/build-server.sh's, or --binary's
#   server.toml        packaging/server/: a real host's configuration, its battles in scenarios/
#   example.toml       crates/h3-server/server.example.toml with this folder's paths
#   packs/             the content packs, as committed (decision 5: the harvested ones too)
#   README.md          crates/h3-server/README.md, the operator's page
#   LICENSE-GPL-3.txt, LICENSE-GPL-2.txt: the program's licence, and its source's
#   NOTICES.txt (packaging/notices.py's, or --notices'), Cargo.lock
#   SOURCE.txt         where this very commit's source is (packaging/source.py's, or --source's)
#   h3-server.service  on Linux: the systemd unit, packaging/server/
#   web/               web/dist/, the portal and the operator's page, once E21 has built it here
#
# The same commit, binary and web/dist/ give the same bytes: the content is what git tracks, the
# times are the commit's, the order is the names'. (The compressor is Python's zlib: another zlib
# may pack the same content into other bytes.) A tree with local changes is packed too, and says so
# in SOURCE.txt; packaging/test-archive.py refuses it.
#
# --release TAG: the archive belongs to that release: no local changes, no open licence question,
# and SOURCE.txt names the release's source. Without it the archive is a trial's and says so.
# --binary, --notices and --source are for trials: what they name is not checked to be this
# commit's.
set -euo pipefail

fail() {
    echo "archive-server: $*" >&2
    exit 1
}
note() {
    echo "archive-server: $*" >&2
}

usage="usage: packaging/archive-server.sh <target> [--out DIR] [--release TAG]
                                    [--binary FILE] [--notices FILE] [--source FILE]
targets: x86_64-unknown-linux-musl aarch64-unknown-linux-musl x86_64-pc-windows-gnu"

target=
out=
binary=
notices=
source=
release=
while [ $# -gt 0 ]; do
    case "$1" in
        --out | --release | --binary | --notices | --source)
            [ $# -ge 2 ] || fail "$1 needs a value"
            declare "${1#--}=$2"
            shift
            ;;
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
    x86_64-unknown-linux-musl | aarch64-unknown-linux-musl)
        exe=
        kind=tar.gz
        ;;
    x86_64-pc-windows-gnu)
        exe=.exe
        kind=zip
        ;;
    '') fail "which target?"$'\n'"$usage" ;;
    *) fail "not a release target: $target"$'\n'"$usage" ;;
esac

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
out=${out:-$root/target/package}
mkdir -p "$out"
out=$(cd "$out" && pwd)
[ -z "$release" ] || [ -z "$binary$notices$source" ] || fail "a release is built whole: no --binary, --notices or --source"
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
version=$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version = "\(.*\)"$/\1/p' Cargo.toml)
[ -n "$version" ] || fail "no version in Cargo.toml"
time=$(git log -1 --format=%ct HEAD) || fail "an archive is made from a git checkout: it names its commit"
changed=$(git status --porcelain --untracked-files=no)
if [ -n "$changed" ]; then
    [ -z "$release" ] || fail "a release is not made from a checkout with local changes"
    note "this checkout has local changes: the archive is for trials only"
fi

name=homm3-server-$version-$target
work=$(mktemp -d "$out/.archive.XXXXXX")
trap 'rm -rf "$work"' EXIT
folder=$work/$name
mkdir "$folder"

# The program and its notices first: they take the longest and fail the most.
if [ -z "$binary" ]; then
    [ -x packaging/build-server.sh ] || fail "no packaging/build-server.sh; --binary FILE names a program built otherwise"
    binary=$(packaging/build-server.sh "$target")
fi
cp "$binary" "$folder/h3-server$exe"
# text <file given, or none> <script> <file in the archive> [option...]: one of the texts the GPL asks for.
text() {
    if [ -n "$1" ]; then
        cp "$1" "$folder/$3"
    else
        [ -f "packaging/$2" ] ||
            fail "no packaging/$2, which writes $3: without it nothing may be passed on (E22 M1 T4)"
        "$python" "packaging/$2" --bin server --target "$target" --out "$folder/$3" "${@:4}" >&2
    fi
}
text "$notices" notices.py NOTICES.txt ${release:+--release}
text "$source" source.py SOURCE.txt ${release:+--release "$release"}

# What the program is passed on under, and what its source is (notices.toml's [licence]).
cp packaging/licences/gpl-3.0.txt "$folder/LICENSE-GPL-3.txt"
cp LICENSE "$folder/LICENSE-GPL-2.txt"
cp Cargo.lock "$folder/"
cp crates/h3-server/README.md "$folder/README.md"
# What git tracks and nothing else: a pack folder may hold somebody's own files.
git ls-files -z -- packs packaging/server | while IFS= read -r -d '' file; do
    case "$file" in
        packs/*) place=$file ;;
        packaging/server/h3-server.service)
            [ -z "$exe" ] || continue
            place=h3-server.service
            ;;
        packaging/server/server.toml | packaging/server/scenarios/*) place=${file#packaging/server/} ;;
        *) fail "$file: not known to this script; does it belong into the archive?" ;;
    esac
    mkdir -p "$folder/$(dirname "$place")"
    cp "$file" "$folder/$place"
done

# The example is the checkout's, its two paths into the repository the folder's.
sed -e 's#"\.\./\.\./packs#"packs#g' -e 's#"\.\./\.\./target/h3-server"#"example-data"#' \
    crates/h3-server/server.example.toml > "$folder/example.toml"
if grep -n '\.\./' "$folder/example.toml" >&2; then
    fail "crates/h3-server/server.example.toml: a path (above) this script does not know"
fi

if [ -d web/dist ]; then
    cp -R web/dist "$folder/web"
else
    note "no web/dist: packed without the portal and the operator's page"
fi

"$python" packaging/write-archive.py "$folder" "$out/$name.$kind" --mtime "$time" --program "h3-server$exe"
note "$(wc -c < "$out/$name.$kind") bytes, sha256 $(cut -d' ' -f1 "$out/$name.$kind.sha256")"
echo "$out/$name.$kind"
