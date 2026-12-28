#!/usr/bin/env bash
# Builds `h3-server` for one of the release's targets from this checkout (E22 M1 T1; the epic's
# decisions 9, 10 and 12; docs/adr/0033-releases-and-engine-identity.md):
#
#   packaging/build-server.sh <target> [--trial-client] [--out DIR]
#
#   x86_64-unknown-linux-musl    a static program, for any x86_64 Linux
#   aarch64-unknown-linux-musl   a static program, for any aarch64 Linux
#   x86_64-pc-windows-gnu        a console program that needs Windows' own DLLs only
#
# It writes <DIR>/h3-server (h3-server.exe), by default into target/package/<target>/, and prints
# the file's path as its only line on standard output. The name is cargo's; in the archive it is
# `hommage-server` (packaging/archive-server.sh). The build's intermediate files go to target/ (or
# CARGO_TARGET_DIR).
#
# --trial-client builds the archive's trial instead, <DIR>/trial_client (crates/h3-server/examples/),
# for packaging/try-archive.sh --client on a machine of the target's kind that has no toolchain. It
# is never packed.
#
# The host: x86_64 or aarch64 Linux, or Git Bash on Windows, with the toolchain
# rust-toolchain.toml pins, the target's standard library (`rustup target add <target>`) and a C
# linker for the host (the dependencies' build scripts). Linux targets link with the toolchain's own
# rust-lld, so no cross compiler is needed; the Windows one needs mingw-w64's gcc. No dependency
# compiles C.
#
# The commit compiled in (`h3-server --version`) is git's HEAD, with `-dirty` when a tracked file
# differs. A source tree without `.git` says what H3_BUILD_COMMIT holds, or `unknown`.
#
# The caller's RUSTFLAGS are not used: a release is built with the flags below and the workspace's
# release profile, nothing else, so that two builds of one commit are the same file.
set -euo pipefail

fail() {
    echo "build-server: $*" >&2
    exit 1
}

usage="usage: packaging/build-server.sh <target> [--trial-client] [--out DIR]
targets: x86_64-unknown-linux-musl aarch64-unknown-linux-musl x86_64-pc-windows-gnu"

target=
out=
program=h3-server
what=(--bin h3-server)
made=
while [ $# -gt 0 ]; do
    case "$1" in
        --out)
            [ $# -ge 2 ] || fail "--out needs a directory"
            out=$2
            shift
            ;;
        --trial-client)
            program=trial_client
            what=(--example trial_client)
            made=examples/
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
    x86_64-unknown-linux-musl | aarch64-unknown-linux-musl) exe= ;;
    x86_64-pc-windows-gnu) exe=.exe ;;
    '') fail "which target?"$'\n'"$usage" ;;
    *) fail "not a release target: $target"$'\n'"$usage" ;;
esac

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
out=${out:-$root/target/package/$target}
mkdir -p "$out"
out=$(cd "$out" && pwd)
# Here the pinned toolchain is the one `cargo` and `rustc` run.
cd "$root"

# A path as the compiler sees it: on Windows not Git Bash's `/c/…` but `C:/…`.
native() {
    if command -v cygpath > /dev/null; then cygpath -m "$1"; else printf '%s\n' "$1"; fi
}

# The tools, each missing one named with what installs it.
command -v cargo > /dev/null || fail "no cargo: install Rust from https://rustup.rs"
sysroot=$(rustc --print sysroot)
host=$(rustc -vV | sed -n 's/^host: //p')
[ -d "$sysroot/lib/rustlib/$target/lib" ] ||
    fail "the toolchain has no standard library for $target: rustup target add $target"
case "$host" in
    *-linux-*) command -v cc > /dev/null ||
        fail "no C linker for this host (cc), which the build scripts need: install gcc" ;;
esac
case "$target" in
    *-linux-musl)
        linker=rust-lld
        [ -x "$sysroot/lib/rustlib/$host/bin/rust-lld" ] || [ -x "$sysroot/lib/rustlib/$host/bin/rust-lld.exe" ] ||
            fail "the toolchain at $sysroot has no rust-lld: use rustup's"
        ;;
    *)
        linker=x86_64-w64-mingw32-gcc
        command -v "$linker" > /dev/null ||
            fail "no linker for $target ($linker): install mingw-w64 (Debian, Ubuntu: gcc-mingw-w64-x86-64)"
        ;;
esac

# The commit (`h3_server::version`).
if [ -e .git ]; then
    commit=$(git rev-parse --verify HEAD) ||
        fail "git cannot read this checkout's commit (above); a tree without .git takes H3_BUILD_COMMIT"
    changed=$(git status --porcelain --untracked-files=no) || fail "git cannot compare this checkout"
    [ -z "$changed" ] || commit=$commit-dirty
else
    commit=${H3_BUILD_COMMIT:-unknown}
fi

# No path of the machine it was built on in the binary: a dependency's source files are named in its
# panics. The last prefix that matches wins.
root_path=$(native "$root")
cargo_home=${CARGO_HOME:-$HOME/.cargo}
mkdir -p "$cargo_home"
cargo_path=$(native "$(cd "$cargo_home" && pwd)")
flags=(
    "--remap-path-prefix=$root_path=/hommage"
    "--remap-path-prefix=$cargo_path=/cargo"
    -Ctarget-feature=+crt-static
)
# The linker's clock stays out of the file (Windows' executables hold a timestamp).
[ -z "$exe" ] || flags+=("-Clink-arg=-Wl,--no-insert-timestamp")

unset RUSTFLAGS
CARGO_ENCODED_RUSTFLAGS=$(IFS=$'\x1f' && echo "${flags[*]}")
linker_variable=${target//-/_}
export "CARGO_TARGET_${linker_variable^^}_LINKER=$linker"
export CARGO_ENCODED_RUSTFLAGS H3_BUILD_COMMIT="$commit" CARGO_INCREMENTAL=0

target_dir=${CARGO_TARGET_DIR:-$root/target}
echo "build-server: $program for $target, commit $commit" >&2
cargo build --release --locked --package h3-server "${what[@]}" \
    --target "$target" --target-dir "$target_dir" >&2

binary=$target_dir/$target/release/$made$program$exe
for path in "$root_path" "$cargo_path"; do
    if LC_ALL=C grep -aqF -e "$path" -e "${path//\//\\}" "$binary"; then
        fail "the binary names a path of this machine: $path"
    fi
done

# Beside it first, then renamed: a running server's file cannot be written over.
cp "$binary" "$out/$program$exe.new"
chmod 755 "$out/$program$exe.new"
mv -f "$out/$program$exe.new" "$out/$program$exe"
echo "$out/$program$exe"
