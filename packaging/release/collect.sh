#!/usr/bin/env bash
# Puts a release's files together (E22 M3; `.github/workflows/release.yml`, job `collect`):
#
#   packaging/release/collect.sh <version> --from DIR --plan DIR --image NAME --digest DIGEST [--out DIR]
#
#   --from DIR       the built files, anywhere below it: the server's three archives and the client's
#                    two with their .sha256 (compared here and not published: SHA256SUMS has them
#                    all), the source archive, the compose example. (The image's own file is not a
#                    part of the release's page.)
#   --plan DIR       plan.sh's output
#   --image NAME     where the image goes, ghcr.io/<owner>/hommage-server
#   --digest DIGEST  the image's, as packaging/image/build-image.sh printed it
#
# It writes into DIR (default target/release-files) `files/`, exactly what the release's page offers,
# with SHA256SUMS over all of them, and notes.md, the page's text. A file that is missing or that
# nobody expects is an error.
set -euo pipefail

fail() {
    echo "collect: $*" >&2
    exit 1
}

version=
from=
plan=
image=
digest=
out=
while [ $# -gt 0 ]; do
    case "$1" in
        --from | --plan | --image | --digest | --out)
            [ $# -ge 2 ] || fail "$1 needs a value"
            declare "${1#--}=$2"
            shift
            ;;
        -*) fail "unknown option $1" ;;
        *)
            [ -z "$version" ] || fail "one version at a time"
            version=$1
            ;;
    esac
    shift
done
if [ -z "$version" ] || [ -z "$image" ] || [ ! -d "$from" ] || [ ! -d "$plan" ]; then
    fail "usage: packaging/release/collect.sh <version> --from DIR --plan DIR --image NAME --digest DIGEST [--out DIR]"
fi
[[ $digest =~ ^sha256:[0-9a-f]{64}$ ]] || fail "not an image's digest: $digest"

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../.." && pwd)
out=${out:-$root/target/release-files}
[ ! -e "$out/files" ] || fail "$out/files exists already"
mkdir -p "$out/files"
repository=ChristopherRotter/homm3

client_windows=hommage-client-$version-x86_64-pc-windows-gnu.zip
client_linux=hommage-client-$version-x86_64-unknown-linux-gnu.tar.gz
linux_x86=hommage-server-$version-x86_64-unknown-linux-musl.tar.gz
linux_arm=hommage-server-$version-aarch64-unknown-linux-musl.tar.gz
windows=hommage-server-$version-x86_64-pc-windows-gnu.zip
compose=hommage-server-$version-compose.tar.gz
source=hommage-$version-source.tar.gz

expected=$'\n'
take() {
    local found
    mapfile -t found < <(find "$from" -type f -name "$1")
    [ ${#found[@]} -eq 1 ] || fail "$1: ${#found[@]} files of this name below $from, not one"
    cp "${found[0]}" "$out/files/$1"
    if [ -n "${2:-}" ]; then
        (cd "$(dirname "${found[0]}")" && sha256sum --check --status "$1.sha256") ||
            fail "$1: not what its .sha256 says"
        expected+=$1.sha256$'\n'
    fi
    expected+=$1$'\n'
}
for archive in "$client_windows" "$client_linux" "$linux_x86" "$linux_arm" "$windows"; do
    take "$archive" checked
done
take "$source"
take "$compose"
while IFS= read -r file; do
    name=$(basename "$file")
    case "$expected" in *$'\n'"$name"$'\n'*) ;; *) fail "$file: nobody expects it" ;; esac
done < <(find "$from" -type f)

# The example pins the image of this release and no other.
tar -xzOf "$out/files/$compose" "${compose%.tar.gz}/compose.yaml" | grep -qxF "    image: $image:$version@$digest" ||
    fail "$compose does not pin $image:$version@$digest"
cp "$plan/versions.json" "$out/files/versions.json"
(cd "$out/files" && LC_ALL=C sha256sum -- * > ../SHA256SUMS && mv ../SHA256SUMS SHA256SUMS)

{
    echo "**Unofficial.** Not made, endorsed or supported by the publisher of Heroes of Might and Magic III;"
    echo "no file of the game is in here, and the client needs your own installation of it."
    echo
    echo "The programs are free software under the GNU General Public License, version 3 (\`LICENSE-GPL-3.txt\`),"
    echo "without any warranty. Their own source is under version 2 of that licence or, at your option, any"
    echo "later version (\`LICENSE-GPL-2.txt\`). Both texts are in every archive and in the image."
    echo
    "$here/changelog.py" "$version"
    echo
    echo "### Upgrading"
    echo
    cat "$plan/upgrade.txt"
    echo
    echo "### Files"
    echo
    # What it promises and what it says is missing, test_release.py holds against the client's code.
    echo "**To play together**, one of you runs the server, everyone the client of this release: New Game, Multiplayer, TCP/IP."
    echo "\"Online\", accounts and ranked play are not there yet."
    echo
    echo "| | |"
    echo "|---|---|"
    echo "| \`$client_windows\` | **the client**, to play: for 64-bit Windows 10 or later, which warns of an unknown publisher |"
    echo "| \`$client_linux\` | the client for Linux on x86_64 with glibc 2.31 or later (Debian 11, Ubuntu 20.04) |"
    echo "| \`$linux_x86\` | the server for Linux on x86_64 (Intel, AMD), any distribution |"
    echo "| \`$linux_arm\` | the server for Linux on aarch64 (ARM, 64 bits) |"
    echo "| \`$windows\` | the server for Windows, a console program; Windows warns of an unknown publisher |"
    echo "| \`$compose\` | the server's image behind a TLS proxy: a compose example |"
    echo "| \`$source\` | the source of all of these, the libraries' with it |"
    echo "| \`versions.json\` | the protocol, format and rule versions of this release |"
    echo
    echo "The image, for both Linux architectures: \`$image:$version@$digest\`"
    echo
    echo "Unpack an archive and read its \`README.txt\` (the client) or \`README.md\` (the server)."
    echo
    echo "### Where they come from"
    echo
    echo "Each file and the image were built by this repository's release workflow from its branch"
    echo "\`master\`, which GitHub attests. The check, for any of them, with its name in place of the"
    echo "first (\`gh\` 2.68 or later, after \`gh auth login\`):"
    echo
    # A line each: Windows' consoles do not take a command on several as a shell does.
    echo '```'
    for subject in "$client_windows" "$linux_x86" "oci://$image@$digest"; do
        echo "gh attestation verify $subject --repo $repository --source-ref refs/heads/master" \
            "--signer-workflow $repository/.github/workflows/release.yml"
    done
    echo '```'
    echo
    echo "\`SHA256SUMS\` tells only that a download is whole: \`sha256sum --check --ignore-missing SHA256SUMS\`,"
    echo "in PowerShell \`Get-FileHash <file>\` to compare with its line."
} > "$out/notes.md"
cat "$out/files/SHA256SUMS"
