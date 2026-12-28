#!/usr/bin/env bash
# Tries the archive's systemd service as its README.md tells an operator to (E22 M1 T6), on this
# machine's own systemd:
#
#   packaging/try-service.sh <archive> --client FILE [--on-this-machine]
#   packaging/try-service.sh --show <README.md>
#
#   --client FILE      the headless client, as packaging/try-archive.sh takes it
#   --on-this-machine  run outside CI too
#   --show             print the page's commands as they would be run, and run nothing
#
# The commands are the page's own, taken from the README.md in the archive, so that it cannot say
# what does not work: a server run by hand first and brought along, the service installed, a battle,
# a typo in server.toml and its repair, eight restarts in a row, backup and restore, the upgrade to
# a "next version" (this one under another name) and the way back. Changed in them are only the line
# with the editor and the archive's processor. A page whose commands moved stops the trial.
#
# It writes to /opt, /etc/systemd, /var/lib and /srv, makes a user, and takes all of that away again
# at its end. So it runs in CI alone unless told otherwise, and never where one of its files is there
# already: that is somebody's server. It needs sudo without a password and port 7878.
set -euo pipefail

fail() {
    echo "try-service: $*" >&2
    exit 1
}
note() {
    echo "try-service: $*"
}

archive=
client=
here=
page=
while [ $# -gt 0 ]; do
    case "$1" in
        --client | --show)
            [ $# -ge 2 ] || fail "$1 needs a value"
            if [ "$1" = --client ]; then client=$2; else page=$2; fi
            shift
            ;;
        --on-this-machine) here=1 ;;
        -*) fail "unknown option $1" ;;
        *)
            [ -z "$archive" ] || fail "one archive at a time"
            archive=$1
            ;;
    esac
    shift
done

# What the editor would do: the lines of server.toml marked TO DO, for a server on this machine.
edit="sudo sed -i -e 's|^data = .*|data = \"/var/lib/hommage-server\"|'"
edit+=" -e 's|^# public_url = .*|public_url = \"ws://127.0.0.1:7878\"|'"
edit+=" -e 's|^name = .*|name = \"try-service\"|' /opt/hommage-server/server.toml"

# The `$3`th block of commands under the heading `$2` of the page `$1`, in which a line begins with
# `$4`: that it is the block meant.
block() {
    local text line
    text=$(awk -v heading="$2" -v nth="$3" '
        /^##+ / && !inside { under = ($0 == heading) }
        /^```/ { if (inside) inside = 0; else { inside = 1; if (under && $0 == "```sh") n++; next } }
        inside && under && n == nth
    ' "$1")
    grep -q -- "^$4" <<< "$text" || fail "the page has no \`$4\` in block $3 of \"$2\""
    text=${text//x86_64-unknown-linux-musl/$target}
    while IFS= read -r line; do
        case "$line" in
            "sudo nano /opt/hommage-server/server.toml "*) echo "$edit" ;;
            *) printf '%s\n' "$line" ;;
        esac
    done <<< "$text"
}

# The page's commands, a file for each step in the folder `$2`.
steps() {
    local service="## As a service (Linux, systemd)" data="## Backup, restore, upgrade" up="### An upgrade"
    block "$1" "$service" 1 'sudo systemctl enable --now' > "$2/install"
    block "$1" "$service" 2 'sudo cp -a data /var/lib/hommage-server' > "$2/bring"
    block "$1" "$service" 3 'sudo systemctl restart' > "$2/restart"
    block "$1" "$data" 1 'sudo -u hommage-server .*/hommage-server backup' > "$2/backup"
    block "$1" "$data" 2 'sudo -u hommage-server .*/hommage-server restore' > "$2/restore"
    block "$1" "$up" 1 'new=/opt/' > "$2/prepare"
    # The page's own variables.
    # shellcheck disable=SC2016
    block "$1" "$up" 2 'sudo ln -sfn \$new ' > "$2/upgrade"
    # shellcheck disable=SC2016
    block "$1" "$up" 3 'sudo ln -sfn \$old ' > "$2/back"
    grep -qF "$edit" "$2/install" || fail "the page has no line with the editor"
}

work=$(mktemp -d)
installed=
# Everything the page makes; none of it was there before.
made=(/opt/hommage-server /etc/systemd/system/hommage-server.service /srv/hommage-backup
    /var/lib/hommage-server /var/lib/hommage-server.before /var/lib/hommage-server.new)
uninstall() {
    sudo systemctl disable --now hommage-server > /dev/null 2>&1 || true
    sudo rm -rf -- "${made[@]}"
    sudo systemctl daemon-reload
    sudo systemctl reset-failed hommage-server > /dev/null 2>&1 || true
    ! id hommage-server > /dev/null 2>&1 || sudo userdel hommage-server
    installed=
}
finish() {
    local code=$?
    if [ -n "$installed" ]; then
        if [ "$code" -ne 0 ]; then
            systemctl status --no-pager hommage-server >&2 || true
            sudo journalctl --no-pager -o cat -n 40 -u hommage-server >&2 || true
        fi
        uninstall
    fi
    rm -rf "$work"
}
trap finish EXIT
mkdir "$work/steps" "$work/download" "$work/unpacked"

if [ -n "$page" ]; then
    target=x86_64-unknown-linux-musl
    steps "$page" "$work/steps"
    for step in install bring restart backup restore prepare upgrade back; do
        printf '# %s\n' "$step"
        cat "$work/steps/$step"
    done
    exit
fi

if [ -z "$archive" ] || [ -z "$client" ]; then
    fail "usage: packaging/try-service.sh <archive> --client FILE [--on-this-machine]"
fi
[ "${CI:-}" = true ] || [ -n "$here" ] ||
    fail "it installs a service on this machine: run it in CI, or say --on-this-machine"
[ -f "$archive" ] || fail "no archive $archive"
[ -x "$client" ] || fail "no client $client"
[ -d /run/systemd/system ] || fail "this machine does not run systemd"
sudo -n true || fail "it needs sudo without a password"
client=$(cd "$(dirname "$client")" && pwd)/$(basename "$client")

name=$(basename "$archive" .tar.gz)
target=${name#hommage-server-*-}
cp "$archive" "$work/download/"
tar -xzf "$archive" -C "$work/unpacked"
hand=$work/unpacked/$name
[ -d "$hand" ] || fail "$name.tar.gz does not unpack into one folder of its name"
steps "$hand/README.md" "$work/steps"
grep -q " $name\.tar\.gz " "$work/steps/install" || fail "the page's service is of another archive than $name"
grep -qx "old=/opt/$name" "$work/steps/prepare" || fail "the page's upgrade is not from $name"
next=$(sed -n 's#^new=/opt/##p' "$work/steps/prepare")
[ "${next:-$name}" != "$name" ] || fail "the page's upgrade is to no other version"
made+=("/opt/$name" "/opt/$next")
there() {
    for path in "${made[@]}"; do
        ! sudo test -e "$path" -o -L "$path" || fail "$path is $1"
    done
    ! systemctl cat hommage-server > /dev/null 2>&1 || fail "a service hommage-server is $1"
    ! id hommage-server > /dev/null 2>&1 || fail "a user hommage-server is $1"
}
there "there already: somebody's server? Nothing was changed"

# The next version: this one, but for its name and a line in its unit and its configuration.
cp -a "$hand" "$work/$next"
echo '# the next version' | tee -a "$work/$next/hommage-server.service" >> "$work/$next/server.toml"
tar -czf "$work/download/$next.tar.gz" -C "$work" "$next"

# Runs the steps named, in the folder `$1`, as they would be pasted, each command having to succeed.
run() {
    local folder=$1
    shift
    note "$*"
    (for step in "$@"; do cat "$work/steps/$step"; done) > "$work/run"
    (cd "$folder" && SYSTEMD_PAGER='' bash -eux "$work/run") > "$work/said" 2>&1 || {
        cat "$work/said" >&2
        fail "the page's commands failed: $*"
    }
}
server() {
    sudo -u hommage-server /opt/hommage-server/hommage-server "$@"
}
# Checks that the service is the version `$1`'s and answers, with the key it had by hand.
serves() {
    local i
    for ((i = 0; i < 100; i++)); do
        ! server card /opt/hommage-server/server.toml > "$work/card" 2>&1 || break
        sleep 0.1
    done
    [ "$(systemctl is-active hommage-server)" = active ] || fail "the service is not active"
    grep -qx "key  *$key" "$work/card" || fail "it does not answer as the server it was: $(cat "$work/card")"
    [ "$(readlink -f /opt/hommage-server)" = "/opt/$1" ] || fail "/opt/hommage-server is not /opt/$1"
    sudo cmp -s "/opt/$1/hommage-server.service" /etc/systemd/system/hommage-server.service || fail "the unit is not $1's"
}
# systemd counts starts within two minutes, and `reset-failed` starts the count again: the trial has
# more of them than an operator. What must work without it is tried in between.
count_anew() {
    sudo systemctl reset-failed hommage-server
}

# By hand first, as "From a download" has it.
(cd "$hand" && exec ./hommage-server server.toml) > "$work/hand" 2>&1 &
pid=$!
for ((i = 0; i < 100; i++)); do
    ! "$hand/hommage-server" card "$hand/server.toml" > "$work/card" 2> /dev/null || break
    kill -0 "$pid" 2> /dev/null || break
    sleep 0.1
done
kill -TERM "$pid" 2> /dev/null || fail "by hand: $(cat "$work/hand")"
wait "$pid" || fail "by hand: $(cat "$work/hand")"
key=$(sed -n 's/^key  *//p' "$work/card")
[ -n "$key" ] || fail "by hand it does not answer: $(cat "$work/hand" "$work/card")"

# The page brings the old folder's files along before the line with the editor.
awk -v edit="$edit" -v bring="cd '$hand'" -v file="$work/steps/bring" -v back="cd '$work/download'" '
    $0 == edit { print bring; while ((getline line < file) > 0) print line; print back }
    { print }
' "$work/steps/install" > "$work/steps/install-and-bring"
installed=1
run "$work/download" install-and-bring
serves "$name"
"$client" 127.0.0.1:7878 field | sed 's/^/try-service:   /'

note "a typo in server.toml"
sudo sed -i 's/^public_url /publik_url /' /opt/hommage-server/server.toml
sudo systemctl restart hommage-server
sleep 8 # longer than the unit waits before it starts a crashed server again
state=$(systemctl show hommage-server -p ActiveState -p ExecMainStatus -p NRestarts | sort | tr '\n' ' ')
[ "$state" = "ActiveState=failed ExecMainStatus=78 NRestarts=0 " ] || fail "after a typo: $state"
sudo sed -i 's/^publik_url /public_url /' /opt/hommage-server/server.toml
run "$work" restart
serves "$name"

count_anew
note "eight restarts in a row"
for _ in 1 2 3 4 5 6 7 8; do
    sudo systemctl restart hommage-server
    serves "$name"
done

count_anew
run "$work" backup restore
serves "$name"
sudo mkdir /opt/hommage-server/maps
echo "a map" | sudo tee /opt/hommage-server/maps/mine.h3m > /dev/null
run "$work/download" prepare
serves "$name"
# In the same terminal, as the page says.
grep -E '^(old|new)=' "$work/steps/prepare" > "$work/steps/names"
run "$work/download" names upgrade
serves "$next"
for file in server.toml maps/mine.h3m; do
    sudo cmp -s "/opt/$name/$file" "/opt/$next/$file" || fail "the upgrade lost $file"
done
grep -q '^# the next version$' "/opt/$next/server.toml.new" || fail "the new server.toml is not kept"
"$client" 127.0.0.1:7878 field | sed 's/^/try-service:   /'
run "$work/download" names back
serves "$name"

uninstall
there "still there"
note "$name: the page's service works"
