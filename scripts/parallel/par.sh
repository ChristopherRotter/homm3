# shellcheck shell=bash
# Paths, settings and helpers of scripts/parallel (README.md); every bash script here sources it.
#
# All state lies under one root. `setup` copies the scripts to <root>/bin and keeps the settings in
# <root>/config; the copies find their root from where they lie, so nothing needs an environment.
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [ -f "$here/../config" ]; then PAR_ROOT="$(dirname "$here")"; fi
: "${PAR_ROOT:=/home/claude/par}"
# shellcheck disable=SC1091
if [ -f "$PAR_ROOT/config" ]; then . "$PAR_ROOT/config"; fi
: "${PAR_REPO:=$(git -C "$here" rev-parse --show-toplevel)}" # the main clone: nobody builds or edits in it
: "${PAR_SEEN:=/w/h}"              # where every worktree is seen (cargo's artifacts hold absolute paths)
: "${PAR_WORKSPACES:=. clients}"   # the cargo workspaces, each with its target/
: "${PAR_FIRST:=int}"              # the integrator's worktree: first in every queue
: "${PAR_BASE_BUILDS:=layer0-builds}" # what layer 0 holds: a script in bin/ or an absolute path
: "${PAR_SWAP:=3G}"                # the swap file's size, 0 for none
: "${PAR_WINE_SIZE:=2900M}"        # one Wine instance's volume
bin="$PAR_ROOT/bin" layers="$PAR_ROOT/layers"
export PAR_FIRST

die() { echo "$(basename "$0"): $*" >&2; exit 2; }

# lock <name>: held until the script ends, on descriptor 9 (what may outlive the script gets 9>&-).
lock() { exec 9> "$PAR_ROOT/locks/$1"; flock 9; }

# The newest finished layer's number, nothing if there is none.
newest() { find "$layers" -mindepth 1 -maxdepth 1 -regex '.*/[0-9]+' -printf '%f\n' | sort -n | tail -n 1; }

trash() { # out of the way at once, deleted in the background
    [ -e "$1" ] || return 0
    mv "$1" "$PAR_ROOT/trash/$(basename "$1").$(date +%s%N)"
    setsid nice -n 19 find "$PAR_ROOT/trash" -mindepth 1 -delete > /dev/null 2>&1 8>&- 9>&- < /dev/null &
}

# The processes that see the build directories of worktree $1, from whichever namespace.
live() { { grep -ls "upperdir=$PAR_ROOT/ov/$1/" /proc/[0-9]*/mountinfo || true; } | cut -d/ -f3; }

# Ends the namespace of worktree $1, so that its build directories can change; refuses while a job lives in it.
drop_ns() {
    local pids s ns="$PAR_ROOT/ns/$1"
    pids="$(live "$1")"
    if [ -n "$pids" ]; then
        echo "$(basename "$0"): these processes of $1 still run; wait for them, or end them by pid:" >&2
        # shellcheck disable=SC2086
        ps -o pid,etime,args -p $pids | cut -c1-150 >&2
        exit 4
    fi
    mountpoint -q "$ns" || return 0
    for s in $PAR_WORKSPACES; do nsenter --mount="$ns" umount "$PAR_SEEN/$s/target" || die "$1 is busy"; done
    umount "$ns"
}

# Lays worktree $1 over the layers 0 to $2 with nothing of its own. `top` is written last: without it `w` lays anew,
# so an interrupted run never leaves file times that make cargo take an old artifact for a fresh one.
lay() {
    local ov="$PAR_ROOT/ov/$1"
    rm -f "$ov/top"
    trash "$ov/up"
    python3 "$bin/times.py" apply "$PAR_ROOT/wt/$1" "$layers/$2"
    mkdir -p "$ov"
    echo "$2" > "$ov/top"
}
