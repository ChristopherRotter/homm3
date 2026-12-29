#!/usr/bin/env bash
# Builds `h3-client`, the player's program, for one of the release's targets from this checkout
# (E22 M4; the epic's decisions 8, 9 and 12), in the shape of packaging/build-server.sh:
#
#   packaging/client/build-client.sh <target> [--out DIR] [--container]
#
#   x86_64-pc-windows-gnu       for 64-bit Windows 10 or later; needs Windows' own DLLs only
#   x86_64-unknown-linux-gnu    for x86_64 Linux with glibc 2.31 or later (2020: Debian 11, Ubuntu
#                               20.04) when built with --container, else this machine's glibc
#
# It writes <DIR>/h3-client (h3-client.exe), by default into target/package/<target>/, and beside it
# h3-client.map, the linker's list of what is in the program (packaging/notices.py --map compares it
# with the licences' notices). It prints the program's path as its only line on standard output. The
# build's intermediate files go to clients/target/ (or CARGO_TARGET_DIR). A last line on standard
# error says which glibc the program asks for. The program's name is cargo's; in the archive it is
# `hommage` (archive-client.sh).
#
# No static musl program, unlike the server: SDL 3 is linked statically, but it loads the
# system's window, graphics and sound libraries as it runs, which are glibc's.
#
# The host: x86_64 Linux with the toolchain rust-toolchain.toml pins, the target's standard library
# (`rustup target add <target>`), CMake and a C compiler for SDL's sources: for Windows mingw-w64's
# gcc and g++; for Linux gcc and the headers of the Containerfile beside this script. --container
# (Linux target only) builds in that image, whose glibc is old enough: Docker (or Podman, as
# CONTAINER_ENGINE names it) runs it without a network, this host's Rust toolchain in it.
#
# The commit compiled in (`h3-client version`) is git's HEAD, with `-dirty` when a tracked file
# differs. A source tree without `.git` says what H3_BUILD_COMMIT holds, or `unknown`.
#
# The caller's RUSTFLAGS and CFLAGS are not used: two builds of one commit with the same tools are
# the same program.
set -euo pipefail

fail() {
    echo "build-client: $*" >&2
    exit 1
}

usage="usage: packaging/client/build-client.sh <target> [--out DIR] [--container]
targets: x86_64-pc-windows-gnu x86_64-unknown-linux-gnu"

target=
out=
container=false
while [ $# -gt 0 ]; do
    case "$1" in
        --out)
            [ $# -ge 2 ] || fail "--out needs a directory"
            out=$2
            shift
            ;;
        --container) container=true ;;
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
    x86_64-pc-windows-gnu) exe=.exe ;;
    x86_64-unknown-linux-gnu) exe= ;;
    '') fail "which target?"$'\n'"$usage" ;;
    *) fail "not a target of the client: $target"$'\n'"$usage" ;;
esac
[ "$container" = false ] || [ -z "$exe" ] || fail "--container is for the Linux target"

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../.." && pwd)
out=${out:-$root/target/package/$target}
mkdir -p "$out"
out=$(cd "$out" && pwd)
# The pinned toolchain is the one `cargo` and `rustc` run here; `clients/` is the workspace.
cd "$root/clients"

command -v cargo > /dev/null || fail "no cargo: install Rust from https://rustup.rs"
sysroot=$(rustc --print sysroot)
[ -d "$sysroot/lib/rustlib/$target/lib" ] ||
    fail "the toolchain has no standard library for $target: rustup target add $target"

# The commit (`h3_battle_client::version`); in the container the caller's (its git does not read
# another user's checkout).
if [ -z "${H3_IN_CONTAINER:-}" ] && [ -e "$root/.git" ]; then
    commit=$(git rev-parse --verify HEAD) || fail "git cannot read this checkout's commit"
    changed=$(git status --porcelain --untracked-files=no) || fail "git cannot compare this checkout"
    [ -z "$changed" ] || commit=$commit-dirty
else
    commit=${H3_BUILD_COMMIT:-unknown}
fi

cargo_home=${CARGO_HOME:-$HOME/.cargo}
mkdir -p "$cargo_home"
cargo_home=$(cd "$cargo_home" && pwd)
target_dir=${CARGO_TARGET_DIR:-$root/clients/target}

if [ "$container" = true ]; then
    engine=${CONTAINER_ENGINE:-docker}
    command -v "$engine" > /dev/null || fail "no $engine: --container needs Docker or Podman"
    image=hommage-client-build
    "$engine" build --quiet --tag "$image" --file "$here/Containerfile" "$here" >&2 ||
        fail "the build image did not build"
    cargo fetch --locked --target "$target" >&2
    # Every path as on this host, so that the paths left out of the program are the same; a target
    # directory of its own: SDL's build keeps what it found of the system.
    mkdir -p "$target_dir/container"
    # In a release's source archive the crates lie beside the checkout (its README.txt).
    beside=()
    above=$(dirname "$root")
    if [ -d "$above/crates" ] && grep -qsxF 'directory = "crates"' "$above/.cargo/config.toml"; then
        beside=(--volume "$above/crates:$above/crates:ro" --volume "$above/.cargo:$above/.cargo:ro")
    fi
    echo "build-client: in the container $image" >&2
    "$engine" run --rm --network none --user "$(id -u):$(id -g)" \
        --volume "$root:$root" --volume "$out:$out" --volume "$target_dir:$target_dir" \
        --volume "$sysroot:$sysroot:ro" --volume "$cargo_home:$cargo_home" "${beside[@]}" \
        --env HOME=/tmp --env CARGO_HOME="$cargo_home" --env CARGO_TARGET_DIR="$target_dir/container" \
        --env CARGO_NET_OFFLINE=true --env CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-}" \
        --env H3_IN_CONTAINER=1 --env H3_BUILD_COMMIT="$commit" \
        --env PATH="$sysroot/bin:/usr/local/bin:/usr/bin:/bin" \
        "$image" "$here/build-client.sh" "$target" --out "$out"
    exit
fi
[ -n "${CARGO_BUILD_JOBS:-}" ] || unset CARGO_BUILD_JOBS

tools=(cmake)
if [ -n "$exe" ]; then tools+=(x86_64-w64-mingw32-gcc x86_64-w64-mingw32-g++); else tools+=(cc); fi
for tool in "${tools[@]}"; do
    command -v "$tool" > /dev/null ||
        fail "no $tool, which SDL's sources need (Debian, Ubuntu: cmake, gcc, for Windows mingw-w64)"
done
if [ -z "$exe" ] && [ ! -f /usr/include/X11/extensions/Xrandr.h ]; then
    fail "no X11 headers: without them SDL builds no window (the Containerfile lists the packages)"
fi

# No path of the machine it was built on in the program: a panic names its source file, and so do
# SDL's checks (the C compiler's prefix maps). The last prefix that matches wins.
remapped=("$root=/hommage" "$cargo_home=/cargo")
flags=()
cflags=
for map in "${remapped[@]}"; do
    flags+=("--remap-path-prefix=$map")
    cflags+=" -ffile-prefix-map=$map"
done
# The linker's clock stays out of the file (Windows' executables hold a timestamp).
if [ -n "$exe" ]; then
    flags+=("-Clink-arg=-Wl,--no-insert-timestamp")
    export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
fi

unset RUSTFLAGS CFLAGS CXXFLAGS
CARGO_ENCODED_RUSTFLAGS=$(IFS=$'\x1f' && echo "${flags[*]}")
export "CFLAGS_${target//-/_}=$cflags" "CXXFLAGS_${target//-/_}=$cflags"
export CARGO_ENCODED_RUSTFLAGS H3_BUILD_COMMIT="$commit" CARGO_INCREMENTAL=0

echo "build-client: h3-client for $target, commit $commit" >&2
binary=$target_dir/$target/release/h3-client$exe
map=$target_dir/$target/release/h3-client.map
# An up-to-date program is not linked again, and its map stays the last link's.
cargo rustc --release --locked --package h3-client --bin h3-client \
    --target "$target" --target-dir "$target_dir" -- "-Clink-arg=-Wl,-Map=$map" >&2

for path in "$root" "$cargo_home" "$sysroot"; do
    if LC_ALL=C grep -aqF -e "$path" "$binary"; then
        fail "the program names a path of this machine: $(LC_ALL=C grep -aoE -m1 "${path}[[:print:]]{0,80}" "$binary" | head -1)"
    fi
done
if [ -z "$exe" ]; then
    glibc=$(LC_ALL=C grep -aoE 'GLIBC_2\.[0-9]+' "$binary" | sort -u -V | tail -1)
    echo "build-client: it asks for ${glibc/_/ } or later" >&2
fi

# Beside it first, then renamed: a running program's file cannot be written over.
cp "$binary" "$out/h3-client$exe.new"
chmod 755 "$out/h3-client$exe.new"
cp "$map" "$out/h3-client.map"
mv -f "$out/h3-client$exe.new" "$out/h3-client$exe"
echo "$out/h3-client$exe"
