#!/usr/bin/env bash
# Tries the server's image as a host would run it (E22 M3): loads the part for this machine out of
# the OCI archive build-image.sh wrote, checks what is in it, starts it with the restrictions of
# compose.yaml, plays every battle it offers through its published port, stops it while a battle
# runs, and starts it again on the same volume:
#
#   packaging/image/try-image.sh <image.tar> [--client FILE] [--platform linux/arm64]
#
#   --client FILE     the headless client (crates/h3-server/examples/trial_client.rs), built for
#                     this machine; without it cargo builds it first
#   --platform P      another architecture than this machine's, where docker can run it (an
#                     emulator registered with binfmt_misc)
#
# It needs docker and skopeo, uses names of its own and removes the containers, volumes and images
# it made. Exit code 0 only if everything held.
set -euo pipefail

fail() {
    echo "try-image: $*" >&2
    exit 1
}
note() {
    echo "try-image: $*"
}

archive=
client=
platform=
while [ $# -gt 0 ]; do
    case "$1" in
        --client | --platform)
            [ $# -ge 2 ] || fail "$1 needs a value"
            declare "${1#--}=$2"
            shift
            ;;
        -*) fail "unknown option $1" ;;
        *)
            [ -z "$archive" ] || fail "one image at a time"
            archive=$1
            ;;
    esac
    shift
done
[ -f "$archive" ] || fail "usage: packaging/image/try-image.sh <image.tar> [--client FILE] [--platform linux/arm64]"
if [ -z "$platform" ]; then
    case "$(uname -m)" in
        x86_64) platform=linux/amd64 ;;
        aarch64 | arm64) platform=linux/arm64 ;;
        *) fail "no image for $(uname -m)" ;;
    esac
fi
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
if [ -z "$client" ]; then
    (cd "$root" && cargo build --locked --package h3-server --example trial_client)
    client=${CARGO_TARGET_DIR:-$root/target}/debug/examples/trial_client
fi
[ -x "$client" ] || fail "no client $client"

name=h3-trial-$$
image=$name:image
work=$(mktemp -d)
finish() {
    docker rm --force --volumes "$name" > /dev/null 2>&1 || true
    docker volume rm --force "$name" > /dev/null 2>&1 || true
    docker image rm --force "$image" > /dev/null 2>&1 || true
    rm -rf "$work"
}
trap finish EXIT

# One architecture of it into docker's store. (A docker without containerd's store loads no OCI
# archive itself.)
skopeo --override-os linux --override-arch "${platform#linux/}" copy --quiet \
    "oci-archive:$archive" "docker-daemon:$image"
of() {
    docker image inspect --format "$1" "$image"
}
[ "$(of '{{.Os}}/{{.Architecture}}')" = "$platform" ] || fail "an image for $(of '{{.Os}}/{{.Architecture}}')"

# The program is the version and the commit the image says.
version=$(of '{{index .Config.Labels "org.opencontainers.image.version"}}')
commit=$(of '{{index .Config.Labels "org.opencontainers.image.revision"}}')
said=$(docker run --rm --platform "$platform" "$image" --version)
case "$said" in
    "h3-server $version "*"$commit"*) note "$said" ;;
    *) fail "the program is '$said', the image $version of $commit" ;;
esac

# Nothing in it but the archive's folder and the certificates; docker's own mount points aside.
docker create --name "$name" --platform "$platform" "$image" > /dev/null
docker export "$name" | tar -tvf - > "$work/files"
docker rm --volumes "$name" > /dev/null
strange=$(awk '$1 !~ /^d/ { print $6 }' "$work/files" |
    grep -vE '^(opt/h3-server/.*|etc/ssl/certs/ca-certificates\.crt|usr/share/doc/ca-certificates/copyright|\.dockerenv|dev/console|etc/(hostname|hosts|resolv\.conf|mtab))$' || true)
[ -z "$strange" ] || fail "files nobody expects:"$'\n'"$strange"
own=$(awk '$2 !~ /^0\/0$/ && $2 !~ /^root\/root$/ { print $2, $6 }' "$work/files")
[ "$own" = "65532/65532 opt/h3-server/data/" ] || fail "the server's user owns more or less than its data:"$'\n'"$own"
note "$(grep -c . "$work/files") files and folders, only data/ the server's own"

# Starts it as compose.yaml does, but reached from this machine alone, and waits until it serves.
begin() {
    docker run --detach --name "$name" --platform "$platform" --publish 127.0.0.1::7878 \
        --volume "$name:/opt/h3-server/data" --read-only --cap-drop ALL \
        --security-opt no-new-privileges:true "$image" > /dev/null
    address=$(docker port "$name" 7878/tcp)
    # The image's own health check, asked at once.
    for ((i = 0; i < 300; i++)); do
        ! docker exec "$name" h3-server card server.toml > "$work/card" 2> /dev/null || return 0
        [ "$(docker inspect --format '{{.State.Running}}' "$name")" = true ] || break
        sleep 0.2
    done
    docker logs "$name" >&2
    fail "it does not serve"
}
# The key the card is signed with, the card being JSON in a JSON string.
key() {
    grep -E -o '\\"key\\":\\"[0-9a-f]{64}' "$work/card" | head -n 1 | tail -c 65 ||
        fail "its card names no key: $(cat "$work/card")"
}

begin
first=$(key)
note "serves on $address as $(docker inspect --format '{{.Config.User}}' "$name")"
docker exec "$name" h3-server check server.toml > "$work/check" 2>&1 || {
    cat "$work/check" >&2
    fail "its configuration does not check"
}
"$client" "$address" > "$work/battles" || {
    docker logs "$name" >&2
    fail "a battle failed"
}
sed 's/^/try-image:   /' "$work/battles"

# Docker's own view of it, by the image's health check.
for ((i = 0; i < 350; i++)); do
    health=$(docker inspect --format '{{.State.Health.Status}}' "$name") || fail "the image has no health check"
    [ "$health" != healthy ] || break
    sleep 0.2
done
[ "$health" = healthy ] || fail "docker calls it $health: $(docker inspect --format '{{json .State.Health.Log}}' "$name")"

# A stop while a battle runs: the players hear of it, and docker need not kill it (10 s).
: > "$work/hold"
"$client" "$address" --hold "$(sed -n '1s/:.*//p' "$work/battles")" > "$work/hold" 2>&1 &
holder=$!
for ((i = 0; i < 300; i++)); do
    ! grep -q '^holding$' "$work/hold" || break
    sleep 0.1
done
grep -q '^holding$' "$work/hold" || fail "no battle to stop in: $(cat "$work/hold")"
# The server is the container's process 1, which gets no signal's default action from the kernel.
pid=$(docker inspect --format '{{.State.Pid}}' "$name")
inside=$(awk '$1 == "NSpid:" { print $NF }' "/proc/$pid/status") || fail "no process $pid"
[ "$inside" = 1 ] || fail "the server is the container's process $inside, not 1"
since=$(date +%s%3N)
docker stop "$name" > /dev/null
took=$(($(date +%s%3N) - since))
code=$(docker inspect --format '{{.State.ExitCode}}' "$name")
[ "$code" -eq 0 ] || fail "stopped with exit code $code after $took ms"
[ "$took" -lt 8000 ] || fail "docker stop took $took ms"
wait "$holder" || fail "a stop while a battle runs: $(cat "$work/hold")"
note "process 1, a battle running: docker stop took $took ms, exit code 0; the player: $(tail -n 1 "$work/hold")"

# The volume holds all that counts: a new container is the same server.
docker rm "$name" > /dev/null
begin
[ "$(key)" = "$first" ] || fail "another key on the same volume"
note "$platform: works, and is the same server on the same volume"
