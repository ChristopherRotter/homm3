#!/usr/bin/env bash
# Packs the source that goes beside a release's binaries (E22 M3; GPL version 2, section 3):
#
#   packaging/release/source-archive.sh [--out DIR] [--have DIR]
#
#   --have DIR   where to look for the runtime libraries' archives (below) before the network
#
# It writes <DIR>/homm3-<version>-source.tar.gz, by default into target/source/, and prints its
# path as its only line on standard output. In its one folder:
#
#   homm3/          this commit, every file git tracks
#   crates/         the source of every crate Cargo.lock names, as crates.io has it
#   runtime/        what the toolchain links into the programs beside them: the source of Rust's
#                   standard library, of musl and of MinGW-w64's runtime, each as its makers
#                   publish it (packaging/notices.toml names them, source-archives.sha256 pins them),
#                   and the script Rust builds its musl with, which holds its patches
#   .cargo/         makes cargo take the crates from here, so that homm3/ builds without a network
#   README.txt      what this is and how to build it
#
# The same commit gives the same bytes. It needs git, cargo, python3 and curl.
set -euo pipefail

fail() {
    echo "source-archive: $*" >&2
    exit 1
}

out=
have=
while [ $# -gt 0 ]; do
    case "$1" in
        --out | --have)
            [ $# -ge 2 ] || fail "$1 needs a directory"
            declare "${1#--}=$2"
            shift
            ;;
        *) fail "usage: packaging/release/source-archive.sh [--out DIR] [--have DIR]" ;;
    esac
    shift
done

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../.." && pwd)
out=${out:-$root/target/source}
mkdir -p "$out"
out=$(cd "$out" && pwd)
[ -z "$have" ] || have=$(cd "$have" && pwd)
cd "$root"

version=$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version = "\(.*\)"$/\1/p' Cargo.toml)
[ -n "$version" ] || fail "no version in Cargo.toml"
commit=$(git rev-parse --verify HEAD)
time=$(git log -1 --format=%ct HEAD)
[ -z "$(git status --porcelain --untracked-files=no)" ] ||
    echo "source-archive: this checkout has local changes, which are left out" >&2

name=homm3-$version-source
work=$(mktemp -d "$out/.source.XXXXXX")
trap 'rm -rf "$work"' EXIT
folder=$work/$name
mkdir -p "$folder/homm3" "$folder/runtime" "$folder/.cargo"

git archive HEAD | tar -xf - -C "$folder/homm3"

# From the committed manifests, not the checkout's: what homm3/ names is what lies beside it.
(cd "$folder/homm3" && cargo vendor --locked --versioned-dirs ../crates > /dev/null 2> "$work/vendor.log") || {
    cat "$work/vendor.log" >&2
    fail "cargo vendor"
}
cat > "$folder/.cargo/config.toml" <<'CONFIG'
# cargo looks for this file above the folder it runs in: homm3/ takes its crates from here.
[source.crates-io]
replace-with = "beside"

[source.beside]
directory = "crates"
CONFIG
(cd "$folder/homm3" && cargo metadata --locked --offline --format-version 1 > /dev/null) ||
    fail "homm3/ does not find its crates in crates/"

# The libraries the toolchain brings along, which no lockfile names.
python3 - packaging/notices.toml > "$work/archives" <<'PYTHON'
import sys, tomllib
data = tomllib.load(open(sys.argv[1], "rb"))
print(data["rust"]["archive"])
channel = data["rust"]["channel"]
print(f"https://raw.githubusercontent.com/rust-lang/rust/{channel}/src/ci/docker/scripts/musl.sh")
for component in data["component"]:
    if "archive" in component:
        print(component["archive"])
PYTHON
while read -r url; do
    file=${url##*/}
    grep -q "  $file\$" "$here/source-archives.sha256" ||
        fail "$url: packaging/release/source-archives.sha256 has no sum for it"
    if [ -n "$have" ] && [ -f "$have/$file" ]; then
        cp "$have/$file" "$folder/runtime/$file"
    else
        curl --fail --silent --show-error --location --proto '=https' --connect-timeout 20 \
            --retry 5 --max-time 300 --output "$folder/runtime/$file" "$url" || fail "$url"
    fi
done < "$work/archives"
(cd "$folder/runtime" && sha256sum --check --quiet --ignore-missing "$here/source-archives.sha256" &&
    [ "$(find . -type f | wc -l)" -eq "$(wc -l < "$here/source-archives.sha256")" ]) ||
    fail "runtime/: not the files source-archives.sha256 names"

cat > "$folder/README.txt" <<README
The source of homm3 $version, commit
$commit
of https://github.com/ChristopherRotter/homm3

homm3/      the program, under the GNU General Public License, version 2 or later (homm3/LICENSE)
crates/     the Rust libraries it is built with, each with its own licence
runtime/    Rust's standard library, musl (the Linux programs) and MinGW-w64's runtime (the Windows
            one), which the toolchain links in ready-made. The Windows program also holds parts of
            GCC's runtime library, whose licence's exception asks for no source of it: gcc.gnu.org
            musl.sh is how Rust builds musl, with the patches it applies

Cargo.lock in homm3/ covers more than one program links: NOTICES.txt beside a program lists what is
in it. To build the server, with the Rust toolchain homm3/rust-toolchain.toml names:

    cd homm3
    H3_BUILD_COMMIT=$commit packaging/build-server.sh x86_64-unknown-linux-musl

It takes the libraries from crates/ and needs no network.
README

tar --sort=name --mtime="@$time" --owner=0 --group=0 --numeric-owner --mode=u=rwX,go=rX \
    --format=gnu -C "$work" -cf - "$name" | gzip -n -9 > "$work/$name.tar.gz"
mv "$work/$name.tar.gz" "$out/$name.tar.gz"
echo "source-archive: $(wc -c < "$out/$name.tar.gz") bytes" >&2
echo "$out/$name.tar.gz"
