#!/usr/bin/env bash
# Tries the compose example with its TLS proxy on this machine (E22 M3): unpacks the bundle
# build-image.sh wrote, starts it with the image from the OCI archive, its name `localhost` (whose
# certificate Caddy signs with an authority of its own) and one port of this machine's loopback,
# and plays a battle through its TLS:
#
#   packaging/image/try-compose.sh <image.tar> <homm3-server-…-compose.tar.gz> [--client FILE]
#
#   --client FILE     as try-image.sh's
#
# What differs from an operator's use is written into an override file and said there; the bundle's
# files are used as they are but for the name an operator changes too. It needs docker with
# Compose 2.24 or later, skopeo and the network (Caddy's image), and removes what it made.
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
compose() {
    docker compose --project-name "$project" --project-directory "$work" \
        --file "$work/compose.yaml" --file "$work/override.yaml" "$@"
}
finish() {
    [ -z "$relay" ] || kill "$relay" 2> /dev/null || true
    compose down --volumes --timeout 10 > /dev/null 2>&1 || true
    docker image rm --force "$image" > /dev/null 2>&1 || true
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
  h3-server:
    image: $image # from the file, not from the registry
    pull_policy: never
  caddy:
    ports: !override ["127.0.0.1:$port:443"]
OVERRIDE

compose run --rm --no-deps h3-server check server.toml > "$work/check" 2>&1 || {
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
published=$(compose ps --format '{{.Service}} {{.Ports}}' | grep '^h3-server ' | grep -c -- '->' || true)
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
SECONDS=0
compose stop h3-server > /dev/null 2>&1
note "stopped in $SECONDS s"
note "works"
