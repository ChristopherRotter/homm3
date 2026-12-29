#!/usr/bin/env bash
# Tries a server's archive as a stranger would (E22 M1 T5): checks its .sha256, unpacks it into an
# empty folder, starts the server there without anything of this machine's on its PATH, plays whole
# battles against it with a headless client over the network's own protocol, stops it, and checks
# its exit code and that it wrote nothing outside its data folder:
#
#   packaging/try-archive.sh <archive> [--client FILE] [--run-with COMMAND] [--keep]
#
#   --client FILE        the headless client (crates/h3-server/examples/trial_client.rs), built
#                        for this machine (packaging/build-server.sh <target> --trial-client);
#                        without it cargo builds it first
#   --run-with COMMAND   what runs the server, for another machine's archive, e.g.
#                        qemu-aarch64-static
#   --keep               leaves the unpacked folder, and prints where it is
#
# Both configurations are tried as they come, on a free port of this machine alone: example.toml
# and server.toml, every battle each offers. It runs on Linux and in Git Bash on Windows, where it
# needs Python 3 too (PYTHON names another than `python`) and nothing else that Git Bash lacks.
set -euo pipefail

fail() {
    echo "try-archive: $*" >&2
    exit 1
}
note() {
    echo "try-archive: $*"
}

archive=
client=
runner=()
keep=
while [ $# -gt 0 ]; do
    case "$1" in
        --client | --run-with)
            [ $# -ge 2 ] || fail "$1 needs a value"
            if [ "$1" = --client ]; then client=$2; else read -ra runner <<< "$2"; fi
            shift
            ;;
        --keep) keep=1 ;;
        -*) fail "unknown option $1" ;;
        *)
            [ -z "$archive" ] || fail "one archive at a time"
            archive=$1
            ;;
    esac
    shift
done
[ -f "$archive" ] || fail "usage: packaging/try-archive.sh <archive> [--client FILE] [--run-with COMMAND] [--keep]"
archive=$(cd "$(dirname "$archive")" && pwd)/$(basename "$archive")
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
case "$(uname -s)" in
    MINGW* | MSYS* | CYGWIN*) windows=1 ;;
    *) windows= ;;
esac

# The client is the checkout's, not the archive's: it is built before the trial begins.
if [ -z "$client" ]; then
    (cd "$root" && cargo build --locked --package h3-server --example trial_client)
    client=${CARGO_TARGET_DIR:-$root/target}/debug/examples/trial_client${windows:+.exe}
fi
[ -x "$client" ] || fail "no client $client"
client=$(cd "$(dirname "$client")" && pwd)/$(basename "$client")
[ ${#runner[@]} -eq 0 ] || runner[0]=$(command -v "${runner[0]}") || fail "no ${runner[0]}"
python=
if [ -n "$windows" ]; then
    # Not `python3`: that may be Windows' own stub, which only names the Microsoft Store.
    python=$(command -v "${PYTHON:-python}") || fail "no Python 3 (PYTHON names it), which stops the server on Windows"
fi

name=$(basename "$archive")
if command -v sha256sum > /dev/null; then sums=(sha256sum); else sums=(shasum -a 256); fi
(cd "$(dirname "$archive")" && "${sums[@]}" -c "$name.sha256") > /dev/null || fail "$name: not what its .sha256 says"

# An empty place: the archive's folder, and a home, a working directory, a temporary directory and
# a PATH that all stay empty. A Windows path is kept short of the backslashes a sed would take.
work=$(mktemp -d)
stop=$work/trial.stop
# On Windows this stands between: a kill would only reach it and leave the server running.
[ -z "$windows" ] || runner=("$python" "$root/packaging/run-console.py" "$stop")
pid=
finish() {
    if [ -n "$pid" ] && [ -n "$windows" ]; then
        : > "$stop"
        wait "$pid" || true
    elif [ -n "$pid" ]; then
        kill -9 "$pid" 2> /dev/null || true
    fi
    if [ -n "$keep" ]; then note "kept: $work"; else rm -rf "$work"; fi
}
trap finish EXIT
mkdir "$work/unpacked" "$work/empty"
case "$name" in
    *.zip)
        # Python's, for Git Bash has no unzip. It keeps no file's mode, which Windows does not have.
        "${python:-python3}" -I -m zipfile -e "$archive" "$work/unpacked" || fail "$name: does not unpack"
        chmod +x "$work/unpacked"/*/*.exe
        ;;
    *) tar -xzf "$archive" -C "$work/unpacked" ;;
esac
folder=$work/unpacked/${name%.zip}
folder=${folder%.tar.gz}
[ -d "$folder" ] || fail "$name: does not unpack into one folder of its name"
exe=hommage-server
case "$name" in *windows*) exe=hommage-server.exe ;; esac
[ -x "$folder/$exe" ] || fail "$name: $exe is not a program"

# Becomes the server with the arguments given, in the empty working directory, its environment empty
# but for what Windows' own libraries ask for. Only in a shell of its own: `$(…)` or `&`.
server() {
    cd "$work/empty"
    exec env -i PATH="$work/empty" HOME="$work/empty" TMPDIR="$work/empty" \
        ${SYSTEMROOT:+SYSTEMROOT="$SYSTEMROOT"} ${windows:+TEMP="$work/empty" TMP="$work/empty"} \
        "${runner[@]}" "$folder/$exe" "$@"
}

# Every file under the trial's folder with its checksum, but the data folders and the trial's own.
listing() {
    (cd "$work" && find . -type d \( -name data -o -name example-data \) -prune -o ! -name 'trial*' -print | LC_ALL=C sort)
    (cd "$work" && find . -type d \( -name data -o -name example-data \) -prune -o -type f ! -name 'trial*' \
        -exec "${sums[@]}" {} + | LC_ALL=C sort)
}

# Starts the server on `$1` with a free port in place of its own: `pid`, `address`.
begin() {
    # The one line changed: port 0 is any free one, and the server says which.
    sed 's/^bind = "127\.0\.0\.1:[0-9]*"/bind = "127.0.0.1:0"/' "$folder/$1" > "$folder/trial.toml"
    grep -q '^bind = "127\.0\.0\.1:0"' "$folder/trial.toml" || fail "$1: no loopback bind to change"
    log=$work/trial.log
    : > "$log"
    server "$folder/trial.toml" > "$log" 2>&1 &
    pid=$!
    for ((i = 0; i < 600; i++)); do
        address=$(sed -n 's#.*listening on ws://\([0-9.:]*\).*#\1#p' "$log")
        [ -z "$address" ] || return 0
        kill -0 "$pid" 2> /dev/null || break
        sleep 0.1
    done
    cat "$log" >&2
    fail "$1: the server did not start"
}

# Asks the server to stop at once, as systemd and docker do, by SIGTERM, on Windows by Ctrl-Break,
# and checks that it does, with success, within `$1` seconds.
end() {
    if [ -n "$windows" ]; then : > "$stop"; else kill -TERM "$pid"; fi
    for ((i = 0; i < $1 * 10; i++)); do
        kill -0 "$pid" 2> /dev/null || break
        sleep 0.1
    done
    if kill -0 "$pid" 2> /dev/null; then
        cat "$log" >&2
        fail "the server did not stop within $1 seconds"
    fi
    local code=0
    wait "$pid" || code=$?
    pid=
    rm -f "$stop"
    [ "$code" -eq 0 ] || {
        cat "$log" >&2
        fail "the server stopped with exit code $code"
    }
}

# The program is the version of the archive's name and of the commit SOURCE.txt names.
said=$(server --version) || fail "no version"
version=${name#hommage-server-}
commit=$(grep -E -m 1 -o '[0-9a-f]{40}' "$folder/SOURCE.txt")
case "$said" in
    "hommage-server ${version%%-*} "*"$commit"*) note "$said" ;;
    *) fail "the program is '$said', SOURCE.txt says $commit" ;;
esac

listing > "$work/trial.before"
for config in example.toml server.toml; do
    checked=$(server check "$folder/$config") || fail "$config, as it comes: $checked"
    begin "$config"
    note "$config: serves on $address"
    "$client" "$address" > "$work/trial.battles" || {
        cat "$work/trial.battles" "$log" >&2
        fail "$config: a battle failed"
    }
    sed 's/^/try-archive:   /' "$work/trial.battles"
    # A stop while a battle runs ends at once with a goodbye to its players.
    offer=$(sed -n '1s/:.*//p' "$work/trial.battles")
    : > "$work/trial.hold"
    "$client" "$address" --hold "$offer" >> "$work/trial.hold" 2>&1 &
    holder=$!
    for ((i = 0; i < 600; i++)); do
        ! grep -q '^holding$' "$work/trial.hold" || break
        kill -0 "$holder" 2> /dev/null || break
        sleep 0.1
    done
    end 30
    wait "$holder" || fail "$config: a stop while a battle runs: $(cat "$work/trial.hold")"
    data=$(sed -n 's/^data = "\([^"]*\)".*/\1/p' "$folder/$config")
    played=$(wc -l < "$work/trial.battles")
    kept=$(find "$folder/$data/replays" -type f | wc -l)
    [ "$kept" -eq "$played" ] || fail "$config: $((played)) battles, $((kept)) replays in $data/replays"
    [ -s "$folder/$data/server.key" ] || fail "$config: no key in $data"
    note "$config: stopped with success, $((kept)) replays kept"
done
listing > "$work/trial.after"
diff "$work/trial.before" "$work/trial.after" >&2 || fail "files changed outside the data folders (above)"
note "$name: works"
