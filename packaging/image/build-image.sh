#!/usr/bin/env bash
# Builds the server's image from the Linux archives of a release (E22 M3), so that both hold the
# same files:
#
#   packaging/image/build-image.sh [--out FILE] <hommage-server-…-linux-musl.tar.gz>...
#
# One archive for each architecture the image is to have (packaging/archive-server.sh makes them;
# each with its .sha256 beside it). It writes the image of all of them as one OCI archive, by
# default target/package/hommage-server-<version>-image.tar, puts nothing into docker's own store
# and pushes nothing, and prints the file's path and the image's digest, one line each, on standard
# output. Beside it goes what an operator needs to run it, hommage-server-<version>-compose.tar.gz:
# compose.yaml with this version and digest, Caddyfile, server.toml, the licences' texts, and the
# server's README.md, which compose.yaml refers to.
#
# It needs docker with buildx and a builder that writes OCI archives: docker's own where it keeps
# its images in containerd (Docker 29's default), else one of the `docker-container` driver. No
# emulator: nothing runs in the build. The same archives and pinned base give the same digest.
set -euo pipefail

fail() {
    echo "build-image: $*" >&2
    exit 1
}

usage="usage: packaging/image/build-image.sh [--out FILE] <hommage-server-...-linux-musl.tar.gz>..."
out=
archives=()
while [ $# -gt 0 ]; do
    case "$1" in
        --out)
            [ $# -ge 2 ] || fail "--out needs a file"
            out=$2
            shift
            ;;
        -h | --help)
            echo "$usage"
            exit 0
            ;;
        -*) fail "unknown option $1"$'\n'"$usage" ;;
        *) archives+=("$1") ;;
    esac
    shift
done
[ ${#archives[@]} -gt 0 ] || fail "$usage"

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
context=$work/context
mkdir -p "$context/data"

# Lays out one directory per architecture, each the archive's folder with the image's server.toml.
version=
commit=
platforms=
for archive in "${archives[@]}"; do
    file=$(basename "$archive")
    [ -f "$archive" ] || fail "no file $archive"
    [[ $file =~ ^hommage-server-([0-9][0-9A-Za-z.+-]*)-(x86_64|aarch64)-unknown-linux-musl\.tar\.gz$ ]] ||
        fail "$file: not a Linux archive of packaging/archive-server.sh"
    of=${BASH_REMATCH[1]}
    case "${BASH_REMATCH[2]}" in x86_64) arch=amd64 ;; aarch64) arch=arm64 ;; esac
    [ ! -e "$context/$arch" ] || fail "two archives for $arch"
    (cd "$(dirname "$archive")" && sha256sum --check --status "$file.sha256") ||
        fail "$file: not what its .sha256 says"
    mkdir "$work/$arch"
    tar -xpzf "$archive" -C "$work/$arch"
    folder=$work/$arch/${file%.tar.gz}
    [ -d "$folder" ] || fail "$file: does not unpack into one folder of its name"
    from=$(grep -E -m 1 -o '[0-9a-f]{40}' "$folder/SOURCE.txt") || fail "$file: SOURCE.txt names no commit"
    [ "${version:-$of} ${commit:-$from}" = "$of $from" ] || fail "$file: of another version or commit than the first"
    version=$of
    commit=$from
    # The commit's time, which the archive's entries have: the image's too.
    time=$(stat -c %Y "$folder/SOURCE.txt")
    python3 "$here/image_config.py" "$folder/server.toml" > "$work/server.toml"
    cp "$work/server.toml" "$folder/server.toml"
    touch -d "@$time" "$folder/server.toml" "$folder"
    mv "$folder" "$context/$arch"
done
# In one order, whatever the arguments': the image's index lists them.
for arch in amd64 arm64; do
    [ ! -d "$context/$arch" ] || platforms+=${platforms:+,}linux/$arch
done
touch -d "@$time" "$context/data"

out=${out:-$root/target/package/hommage-server-$version-image.tar}
mkdir -p "$(dirname "$out")"
out=$(cd "$(dirname "$out")" && pwd)/$(basename "$out")

# Where its source is, beside the image as the registry shows it (GPL version 3, section 6, d): the
# release's page or, of a trial's archives, the commit.
source=$(grep -E -m 1 -o 'https://[^ ]+/releases/tag/[^ ]+' "$context"/*/SOURCE.txt -h | head -n 1) ||
    source=https://github.com/ChristopherRotter/homm3/tree/$commit
about=(
    "org.opencontainers.image.title=hommage-server"
    "org.opencontainers.image.description=An unofficial game server for the rules of Heroes of Might and Magic III. Not made, endorsed or supported by the game's publisher; it holds no file of the game. Its source: $source"
    "org.opencontainers.image.source=https://github.com/ChristopherRotter/homm3"
    "org.opencontainers.image.documentation=https://github.com/ChristopherRotter/homm3/blob/$commit/crates/h3-server/README.md"
    "org.opencontainers.image.version=$version"
    "org.opencontainers.image.revision=$commit"
    # The program's (packaging/notices.toml), and Mozilla's for the root certificates.
    "org.opencontainers.image.licenses=GPL-3.0-only AND MPL-2.0"
)
options=()
for line in "${about[@]}"; do
    options+=(--label "$line")
    # The registry's page reads the index of both architectures; one alone has none.
    case "$platforms" in *,*) options+=(--annotation "index:$line") ;; esac
done
# Its origin is attested by the release workflow; buildx's own provenance names this machine and
# would change the digest at each build.
SOURCE_DATE_EPOCH=$time docker buildx build --file "$here/Containerfile" --platform "$platforms" \
    --provenance=false --sbom=false "${options[@]}" \
    --metadata-file "$work/metadata.json" \
    --output "type=oci,dest=$work/image.tar,rewrite-timestamp=true" "$context" >&2
digest=$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["containerimage.digest"])' "$work/metadata.json")
[[ $digest =~ ^sha256:[0-9a-f]{64}$ ]] || fail "buildx names no digest: $digest"

# What goes beside the image: the compose example, its image pinned.
bundle=hommage-server-$version-compose
mkdir "$work/$bundle"
cp "$here/Caddyfile" "$work/server.toml" "$work/$bundle/"
# The archives' own page, the same in each.
page=("$context"/*/README.md)
cp "${page[0]}" "$work/$bundle/README.md"
cp "$(dirname "${page[0]}")"/LICENSE-GPL-[23].txt "$work/$bundle/"
sed -E "s#^( *image: ghcr\.io/[^/]+/hommage-server):[^ ]+\$#\1:$version@$digest#" \
    "$here/compose.yaml" > "$work/$bundle/compose.yaml"
grep -q "hommage-server:$version@$digest\$" "$work/$bundle/compose.yaml" ||
    fail "compose.yaml: no image of ours to pin"
tar --sort=name --mtime="@$time" --owner=0 --group=0 --numeric-owner --mode=u=rwX,go=rX \
    -C "$work" -cf - "$bundle" | gzip -n -9 > "$work/$bundle.tar.gz"

mv "$work/$bundle.tar.gz" "$(dirname "$out")/$bundle.tar.gz"
mv "$work/image.tar" "$out"
echo "build-image: $version of $commit for $platforms, $(wc -c < "$out") bytes" >&2
echo "$out"
echo "$digest"
