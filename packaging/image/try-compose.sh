#!/usr/bin/env bash
# Tries the compose example with its TLS proxy on this machine (E22 M3): unpacks the bundle
# build-image.sh wrote, starts it with the image from the OCI archive, its name `localhost` (whose
# certificate Caddy signs with an authority of its own) and one port of this machine's loopback,
# plays a battle through its TLS, and brings the server back from a backup on a volume of its own,
# as README.md ("The image") tells the operator to:
#
#   packaging/image/try-compose.sh <image.tar> <hommage-server-…-compose.tar.gz> [--client FILE]
#
#   --client FILE     as try-image.sh's
#
# What differs from an operator's use is written into an override file and said there; the bundle's
# files are used as they are but for the name an operator changes too. It needs docker with
# Compose 2.24 or later, skopeo, the network (Caddy's image) and root or `sudo` (the backups' folder
# belongs to the image's user), and removes what it made.
set -euo pipefail

fail() {
    echo "try-compose: $*" >&2
    exit 1
}
note() {
    echo "try-compose: $*"
}

files=()
client=
while [ $# -gt 0 ]; do
    case "$1" in
        --client)
            [ $# -ge 2 ] || fail "$1 needs a value"
            client=$2
            shift
            ;;
        -*) fail "unknown option $1" ;;
        *) files+=("$1") ;;
    esac
    shift
done
[ ${#files[@]} -eq 2 ] || fail "usage: packaging/image/try-compose.sh <image.tar> <compose.tar.gz> [--client FILE]"
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../.." && pwd)
if [ -z "$client" ]; then
    (cd "$root" && cargo build --locked --package h3-server --example trial_client)
    client=${CARGO_TARGET_DIR:-$root/target}/debug/examples/trial_client
fi
[ -x "$client" ] || fail "no client $client"

relay=
project=h3-compose-trial-$$
image=$project:image
work=$(mktemp -d)
tar -xzf "${files[1]}" -C "$work" --strip-components=1
[ -f "$work/README.md" ] || fail "the example lacks the README.md its compose.yaml refers to"
compose() {
    docker compose --project-name "$project" --project-directory "$work" \
        --file "$work/compose.yaml" --file "$work/override.yaml" "$@"
}
as_root() {
    if [ "$(id -u)" -eq 0 ]; then "$@"; else sudo -n "$@"; fi
}
finish() {
    [ -z "$relay" ] || kill "$relay" 2> /dev/null || true
    compose down --volumes --timeout 10 > /dev/null 2>&1 || true
    docker volume rm --force "${project}_data" > /dev/null 2>&1 || true
    docker image rm --force "$image" > /dev/null 2>&1 || true
    as_root rm -rf "$work/backup" || true
    rm -rf "$work"
}
: > "$work/override.yaml"
trap finish EXIT

skopeo copy --quiet "oci-archive:${files[0]}" "docker-daemon:$image"

# The operator's two changes: the name in Caddyfile, and the address players dial.
port=$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
public=wss://localhost:$port
# The client reaches Caddy through tls-relay.py and names the relay's address as the host.
sed -i 's/^h3\.example\.org {$/localhost, 127.0.0.1 {/' "$work/Caddyfile"
sed -i "s|^# public_url = .*|public_url = \"$public\"|" "$work/server.toml"
grep -qx 'localhost, 127.0.0.1 {' "$work/Caddyfile" || fail "Caddyfile: no h3.example.org to replace"
grep -qxF "public_url = \"$public\"" "$work/server.toml" || fail "server.toml: no public_url to set"
cat > "$work/override.yaml" <<OVERRIDE
services:
  hommage-server:
    image: $image # from the file, not from the registry
    pull_policy: never
  caddy:
    ports: !override ["127.0.0.1:$port:443"]
OVERRIDE

as_root install -d -o 65532 -g 65532 -m 700 "$work/backup"
compose run --rm --no-deps hommage-server check server.toml > "$work/check" 2>&1 || {
    cat "$work/check" >&2
    fail "the configuration does not check"
}
compose up --detach --quiet-pull > "$work/up" 2>&1 || {
    cat "$work/up" >&2
    fail "it does not start"
}

# Caddy's own authority, which the client trusts for this trial alone.
for ((i = 0; i < 150; i++)); do
    ! compose exec -T caddy cat /data/caddy/pki/authorities/local/root.crt > "$work/root.crt" 2> /dev/null ||
        break
    sleep 0.2
done
[ -s "$work/root.crt" ] || fail "Caddy made no certificate: $(compose logs caddy)"
published=$(compose ps --format '{{.Service}} {{.Ports}}' | grep '^hommage-server ' | grep -c -- '->' || true)
[ "$published" -eq 0 ] || fail "the server's own port is published"

"$here/tls-relay.py" "$work/root.crt" localhost "$port" > "$work/relay" 2> "$work/relay.log" &
relay=$!
for ((i = 0; i < 100; i++)); do
    [ ! -s "$work/relay" ] || break
    sleep 0.1
done
address=127.0.0.1:$(cat "$work/relay")

# The first battle it offers, once the server answers behind Caddy (which says 502 until then).
offer=$(sed -n '/^\[\[offer\]\]/,/^id/s/^id = "\([^"]*\)".*/\1/p' "$work/server.toml" | head -n 1)
for ((i = 0; i < 100; i++)); do
    ! "$client" "$address" "$offer" > "$work/battle" 2>&1 || break
    grep -q 'connect ' "$work/battle" || break
    sleep 0.2
done
grep -q "^$offer: .* the replay" "$work/battle" || {
    cat "$work/battle" "$work/relay.log" >&2
    compose logs >&2
    fail "no battle through $public"
}
note "$public, its certificate checked: $(cat "$work/battle")"

# The key the server signs its card with, once it answers.
key() {
    local i card
    for ((i = 0; i < 150; i++)); do
        ! card=$(compose exec -T hommage-server hommage-server card server.toml 2> /dev/null) || break
        sleep 0.2
    done
    grep -E '^key +[0-9a-f]{64}$' <<< "$card" | tail -c 65 ||
        fail "no card with a key: $(compose logs hommage-server)"
}
must() {
    "$@" > "$work/said" 2>&1 || {
        cat "$work/said" >&2
        fail "failed: $*"
    }
}

# A backup of the running server, and a restore of it into an empty volume; the old one stays.
first=$(key)
must compose exec -T hommage-server hommage-server backup server.toml /backup/one
SECONDS=0
must compose down
note "stopped and gone in $SECONDS s"
printf 'volumes:\n  data:\n    name: %s\n' "$project-restored" >> "$work/override.yaml"
must compose run --rm --no-deps hommage-server restore server.toml /backup/one
must compose up --detach
[ "$(key)" = "$first" ] || fail "restored, it has another key"
docker volume inspect "${project}_data" > /dev/null || fail "the volume from before the restore is gone"
note "backed up while it ran, restored into a new volume: the same server"
note "works"
