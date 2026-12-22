# h3-server

Hosts the engine's battles for untrusted clients over WebSocket (E16, ADR-0018, ADR-0019, ADR-0021).
This page is for the operator, and comes with every download. Files named `docs/…`, `src/…` and
`packaging/…`, and names like ADR-0021 (`docs/adr/`) and E16 (`docs/epics/`), are in the source
(`SOURCE.txt` says where): nobody needs them to run a server.

## From a download

A server is one folder and nothing to install: no database, no library, no file of the original
game (its players' programs use the installation each of them owns). homm3 is an unofficial engine,
made without the owners of Heroes of Might and Magic and not supported by them.

| In the folder | |
|---|---|
| `h3-server` (`h3-server.exe`) | the server, for the system in the archive's name |
| `server.toml` | the configuration of a server for real games: the one file to edit |
| `scenarios/` | the armies of its battles, to change or add to |
| `example.toml` | a server on invented creatures to try, and every setting explained |
| `packs/` | the creatures, spells, heroes and rules as data (`packs/README.md` has the format) |
| `h3-server.service` | the service for a Linux with systemd |
| `LICENSE`, `NOTICES.txt`, `SOURCE.txt`, `Cargo.lock` | the licences, and where the source is |

**On Linux** (`x86_64` for PCs and most rented servers, `aarch64` for ARM machines, a Raspberry Pi
with a 64-bit system among them; any distribution), in the folder of the download, the release's
`SHA256SUMS` beside it:

```sh
sha256sum --check --ignore-missing SHA256SUMS
tar -xzf homm3-server-0.1.0-x86_64-unknown-linux-musl.tar.gz
cd homm3-server-0.1.0-x86_64-unknown-linux-musl
./h3-server example.toml
```

**On Windows**: right-click the `.zip`, "Extract All…", open the new folder, click into its address
bar, type `cmd` and press Enter; then, in the black window:

```bat
h3-server.exe example.toml
```

Windows may warn of an unknown publisher the first time ("More info", "Run anyway"): the program is
not signed. `certutil -hashfile <the .zip> SHA256` prints what the release's `SHA256SUMS` says
beside its name. (Whether the file is the project's own: "Verifying a download", below.)

It prints `listening on ws://127.0.0.1:7878` once it serves, and Ctrl-C stops it. A server started so
is open to its own machine alone, and what it writes is in the folder `example-data`: delete it when
you are done trying.

**Your own server** is `server.toml` in place of `example.toml`: it starts as it comes, with battles
of the original's creatures, whole games on maps the players bring, and a ladder. Open it in an
editor and fill in the lines marked `TO DO`: the address your players dial and the server's name.
For players outside your home network it needs a reverse proxy with a certificate in front ("On the
internet", below). Everything it writes goes into the folder `data`, made at the first start.

### As a service (Linux, systemd)

So the server starts with the machine, comes back after a crash and runs as a user of its own that
can write to its data only. For the archive of version 0.1.0 (`x86_64`), in the folder of the
download:

```sh
sudo useradd --system --user-group --home-dir /var/lib/h3-server --shell /usr/sbin/nologin h3-server
sudo tar -xzf homm3-server-0.1.0-x86_64-unknown-linux-musl.tar.gz -C /opt
sudo ln -sfn homm3-server-0.1.0-x86_64-unknown-linux-musl /opt/h3-server
sudo nano /opt/h3-server/server.toml   # data = "/var/lib/h3-server", and the lines marked TO DO
sudo cp /opt/h3-server/h3-server.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now h3-server
```

`systemctl status h3-server` says whether it runs, `journalctl -u h3-server` what it logged.
`sudo systemctl restart h3-server` starts it with a changed configuration. The other commands on this
page run as its user, or the server could not read what they write; so whether a changed
configuration is right, before the restart:

```sh
sudo -u h3-server /opt/h3-server/h3-server check /opt/h3-server/server.toml
```

The program and its packs stay in a folder of their version, the data outside of it: the next version
is unpacked beside this one, gets a copy of your `server.toml` and `scenarios/`, and the link
`/opt/h3-server` moves to it.

## Running

```sh
h3-server server.toml                       # serves until SIGTERM, or SIGINT (Ctrl-C) and a drain
h3-server check server.toml                 # any time: would it start, which open games go on
h3-server rebind server.toml <login> <key>  # while stopped: an account's new key (a forgotten password)
h3-server card server.toml                  # while it runs: its signed card, for a web page
h3-server backup server.toml <directory>    # while it runs or not: a copy of its data
h3-server restore server.toml <directory>   # while stopped: an empty data directory filled from one
h3-server --version                         # which build this is
```

Every setting, with its meaning and default, is in `example.toml` (in the source
`server.example.toml`; the format's reference is `src/config.rs`). The data directory holds the games' journals, the finished games'
replays, the player log, each ladder's results log (`ladders/<id>.log`: its seasons and the
ratings after each rated game; a ladder whose content changed starts its next season at the next
start, every rating carried and its deviation reset), the server's key and a lock that keeps one
server (or one `rebind`) on it at a time; keep it readable by the server's user only.

**The server's key** (`server.key`, ADR-0021 point 1) is written at the first start and is the
server's identity: every welcome carries the public key and a signature by it, and clients pin
the key on first contact, as SSH does. It is a secret: whoever holds it can speak as the server
(not as a player). It is not the data directory's only one: the journals of open and void games
hold their games' seeds and seats' tokens (whoever reads one can take an anonymous seat and
foresee the game's chances), and a replay its game's seed. A copy of the directory is as secret
as the directory. Back the key up; a lost key is a new identity, whose welcome
every client that pinned the old one refuses. A start stops at a key file it cannot read or
parse, and never writes a new one over it. A start that finds no key file writes a new one; if the
data directory was in use it warns of that, as `check` does before it: put the old key back then.

**The server's card** (ADR-0021 point 2) describes it to players who browse: its name, description
and operator contact (`[server] name`, `description`, `operator`; the name is the server's id
by default, its first 64 bytes), its addresses (`public_url` or `ws://` and the bound address, then `addresses`), the
protocol and engine versions, each ruleset its offers and ladders are made of, its ladders and
whether anonymous play is allowed, signed by the server's key with its issue time and an expiry a
day later (`[discovery] card_ms`). It counts the open connections, the games waiting or running and
each ladder's players (the accounts on its current season's leaderboard); `[discovery] counts =
false` keeps the counts off it, which are otherwise public to anyone who asks. Any client gets it
with `Describe` after its hello, without a login; the server signs a new one when asked and its
last one is a minute old. `h3-server card server.toml` asks the running server for it (at `bind`,
on loopback for `0.0.0.0`) and prints it, for a web page: refresh the page's copy before it
expires. A card that would break its bounds (`h3_protocol::card`: 8 KiB, 16 rulesets and 16
ladders, names of 64 bytes, 64 peers) stops the start.

**Peers** (ADR-0021 point 3): the servers the operator vouches for, each a `[[peer]]` with its
key (its card's `key`, which its operator can read off `h3-server card`) and the address the
server fetches its card at. The card names them, and the server fetches their cards at start
and every `[discovery] refresh_ms` (an hour), one after the other, each within `timeout_ms`
(10 s), and relays them to any client that asks (`ListPeers`, after the hello, without a
login). A fetch checks that the configured key answers at the configured address (the peer's
welcome names that address as its id: its `public_url`, or one of its `addresses`) and signed
the card; a peer that fails is logged and its last good card is relayed until it expires. The
server dials only the addresses in its configuration, never one it read in a card. A peer runs
the same protocol version (before 1.0 a server greets only its own).

**Beyond the peers** (ADR-0021 point 3): a fetch also reads the cards a peer relays, and the
server relays them on with the chain of keys that vouches for each (`via`: the peer, then the
servers down to the card's voucher), which a client checks against the cards themselves.
`[discovery] depth` (2) says how far: 1 relays the peers' own cards only, 2 also the cards of
their peers, and so on up to 4; `cards` (200, at most 1000) bounds what the server relays, the
nearer first and the peers in the configuration's order, and how many of a peer's cards a fetch
reads. A card a peer relays that is forged or expired, or whose chain does not hold from the
peer's card (the peer relays what it does not vouch for), is dropped and logged; each server
appears once, by its shortest chain, and the server's own card never. A card is relayed until
the first card of its chain expires. The server still dials only its configured peers: it learns
of the servers beyond them from their cards alone. It holds up to `cards` relayed cards of each
peer (each at most 8 KiB), so up to the number of peers times `cards` in memory.

**Lists of servers** (ADR-0021 point 5): a list names servers by key and address and is signed
by the list's key; anyone may make one (a community, a tournament), and players choose which list
keys they trust. Make a key with `h3-server list-key community.key` (it prints the public key;
an existing key file is read, never replaced; keep it secret), write the servers into a TOML
file:

```toml
name = "Community"          # one line, at most 64 bytes
valid_days = 30             # the signed list holds this long (1 to 366 days)

[[server]]
key = "3b6a27bcceb6a42d62a3a8d02a6f0d73653215771de243a63ac048a18b59da29"
address = "wss://h3.example.net"   # an address the server answers at, as its id
```

and sign it with `h3-server sign-list --key community.key community.toml > community.json`
(at most 128 servers, no key twice). A server serves the lists placed in `<data>/lists/` (files
ending in `.json`, at most 16, read at start and at each refresh in their names' order). It skips
and logs a file that does not read, a list that is forged, malformed or expired, and a second
list of the same key. It fetches the listed servers' cards as it fetches its peers' (their own
cards only, at the addresses the list names, after the peers, each server once, never one that is
a peer, within `cards`) and relays them marked with the list's key; any client gets the lists
with `Lists` and checks that a list names each such card. Re-sign a list before it expires;
removing its file drops its servers at the next refresh.

**The TLS client** (ADR-0021 point 4) fetches a `wss://` peer through `rustls` with the
pure-Rust graviola cryptography, checking the peer's certificate against the operating system's
root certificates (or those `SSL_CERT_FILE` or `SSL_CERT_DIR` name); `ws://` is plain, for a
LAN. Graviola runs on x86_64 processors with AES-NI, PCLMULQDQ, BMI1, ADX, AVX and AVX2 (about
2013 on) and on aarch64 with NEON and the AES, PMULL and SHA-2 extensions, and does not build for
other architectures; on an older processor every `wss://` fetch fails and is logged, and the
server serves on.

A ladder's scenarios are
offers of their own, `<ladder>.<n>` in the pool's order: its matches' journals and replays name
them, and an `[[offer]]` may not be named so. A ladder's bots (`[[ladder.bot]]`) are accounts in
the player log without a key: no one logs in as them, `rebind` refuses them, and a start renames
one whose display name the configuration changed.

**The ruleset's profile** (`profile` on an `[[offer]]` or a `[[ladder]]`, else the scenario's)
says which of the original's known bugs its games keep (`docs/rules/quirks-ledger.md`).
`faithful` keeps the fix-optional ones, BAT-QUIRK-4 among them: Quicksand's and Land Mine's
random hexes avoid the other side's hidden pits and mines, so their caster learns where none
lies. The server sends each player only what it may see, but a rule that shows a hidden fact
shows it to the player it shows it to. `strict-fixed` fixes every such bug, that leak with them,
and so plays less like the original elsewhere too (luck without a hero, among others). The
example hosts its ladder, where results count, on `synthetic:strict-fixed`, and its offers on
the scenarios' `faithful` (the user, 2026-10-19).

**Stopping.** SIGTERM, which `systemctl stop` and `docker stop` send once, stops the server at
once: every connection hears `Goodbye { Shutdown }`, the journals stay, and the next start
restores the running and paused games. It takes a few seconds at most (the games' threads and the
connections have 3 s each, side by side), well within docker's 10 s and systemd's 90 s. SIGINT, a
console's Ctrl-C, drains the server first: no new game, the waiting ones end, the running battles
play on, and once none runs it stops; any second signal stops it at once. A drain does not wait
for the running whole games, which may last days: it says how many there are, and the next start
restores them. To drain a service: `systemctl kill -s INT h3-server`, `docker kill -s INT
<container>`. On Windows Ctrl-C drains as SIGINT does; Ctrl-Break and closing the console stop at
once. Stop the server before you shut Windows down, which may end it without a word to it or its
players. No running game is lost then either: every command is in its journal, on the disk, before
anyone is told of it.

**Before a start or an upgrade: `h3-server check server.toml`** says on standard output whether
this build starts on the configuration and the data directory, naming every fault it finds, and
what becomes of each open game: a line with its id, offer, seats (an account's login name,
`anonymous`, `bot`, `computer` or `free`), state and commands, then `kept` or `void:` and why. It
re-runs each game's journal, as the start does, so the answer is the start's own and the check
takes as long as the start's restore will (well under a second a game, as a rule). It changes
nothing and may run beside a running server: run the *new* build's `check` before stopping the
old one. Run it as the server's user, who can read the data directory. It cannot see whether the
address is free or the directory writable, and it dials no peer.

| exit code | meaning |
|---|---|
| 0 | the server starts and every game that started goes on |
| 1 | the server would not start: the faults are listed, no game was looked at |
| 3 | the server starts, but at least one open game would be void |

(2 is a wrong command line.) A service's `ExecStartPre=` must let 3 pass, or a void game keeps the
server down.

**Which games survive an upgrade.** A journal is re-run only by a build of the engine's identity
that wrote it: the version `0.x.y`'s is `0.x` (from 1.0 on the major number alone), so a new `y`
keeps every open game and a new `x` voids them all: drain first, or accept it. A void game's
journal moves to `<data>/void/`.

## Which build this is

`h3-server --version` prints one line, and the start's log line names the same:

```text
h3-server 0.1.0 (commit <40 hex digits>, protocol 151, battle journal 8, game journal 2)
```

- **The commit** is the source the program was built from, with `-dirty` behind it when that source
  was changed; `unknown` for a plain `cargo build`. Name the line in a report of a bug.
- **The protocol**: before 1.0 a server greets only clients and peers of its own.
- **The journals' formats**, a battle's and a whole game's: a journal of another format is void, as
  one of another `0.x` is ("Which games survive an upgrade", above).

A program for another machine is built from a checkout with
`packaging/build-server.sh <target>`: `x86_64-unknown-linux-musl` or `aarch64-unknown-linux-musl`,
one static file for any Linux of that processor, or `x86_64-pc-windows-gnu`, which needs nothing
beside Windows. The script's head says what the host needs.

**Root certificates**: a server that fetches a peer's card at `wss://` checks its certificate
against the system's roots, read when first needed: the static Linux program looks where the
distributions keep them (`/etc/ssl/certs` and the like; the package `ca-certificates`), Windows'
in the system's store. The environment's `SSL_CERT_FILE` or `SSL_CERT_DIR`, when set, name them
instead. Without any, the log says so and those fetches fail; nothing else needs them.

## On the internet: behind a reverse proxy

The server speaks plain WebSocket (`ws://`). On the internet it runs behind a reverse proxy that
terminates TLS (ADR-0019 point 10): logins are safe without TLS, a session is not.

1. **Listen on loopback**: `bind = "127.0.0.1:7878"` (the default).
2. **Name the address clients dial**: `public_url = "wss://h3.example.org"`. A login signs the
   server's id, and a client signs only if the id is the address it dialed: without the public
   URL every login through the proxy is refused. A server reached at other addresses too (a LAN
   address, a second name) lists them: `addresses = ["ws://192.168.1.5:7878"]`; a client that
   dialed one of them gets it as the id.
3. **Trust the proxy's address**: `trusted_proxies = ["127.0.0.1"]`. Then a connection from it
   counts, in every limit per address, as the client whose address the last entry of its
   `X-Forwarded-For` header names (without a header that reads, as the proxy). An IPv6 client
   counts by its /64. A forwarded header from any other peer is ignored, so list only proxies
   that set the header themselves. A proxy in a container beside the server gets its address from
   its network, so a private network may stand for it (`"172.18.0.0/16"`, `"fd00::/8"`: its first
   address and its length). Everyone in that network is then trusted to name its own address, and
   with it escapes the limits: list a network only if nothing but the proxy is in it. A network
   that is not private (10/8, 172.16/12, 192.168/16, 100.64/10, 127/8, 169.254/16; for IPv6 ::1,
   fc00::/7, fe80::/10), `0.0.0.0/0` above all, stops the start; a proxy at a public address is
   listed by that address.
4. **Configure the proxy** to pass the WebSocket upgrade, set `X-Forwarded-For` to the client's
   address, and keep idle connections at least as long as `idle_timeout_ms` (300 s by default).
   The server pings every connection (`ping_every_ms`, 15 s) and closes one that answers
   nothing within `ping_timeout_ms` (30 s): a player whose network is gone leaves a ranked
   game's seat within that. nginx and Caddy pass the pings and pongs through; a proxy that
   answered pings itself would hide a client that is gone.

nginx:

```nginx
server {
    listen 443 ssl;
    server_name h3.example.org;
    ssl_certificate     /etc/letsencrypt/live/h3.example.org/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/h3.example.org/privkey.pem;

    location / {
        proxy_pass http://127.0.0.1:7878;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
        proxy_set_header X-Forwarded-For $remote_addr;
        proxy_read_timeout 600s;
        proxy_send_timeout 600s;
    }
}
```

Caddy (TLS certificates automatic; it sets `X-Forwarded-For` itself):

```caddyfile
h3.example.org {
    reverse_proxy 127.0.0.1:7878
}
```

The matching `server.toml`:

```toml
[server]
bind = "127.0.0.1:7878"
public_url = "wss://h3.example.org"
trusted_proxies = ["127.0.0.1"]
```

## Backup, restore, upgrade

In the folder of the download, `./h3-server backup server.toml <directory>`; of a service ("As a
service", above), its folder for backups made once:

```sh
sudo install -d -o h3-server -g h3-server -m 700 /srv/h3-backup
sudo -u h3-server /opt/h3-server/h3-server backup /opt/h3-server/server.toml /srv/h3-backup/2026-12-31
```

**`backup`** copies the data directory into a new or an empty directory (its parent must be there),
while the server runs or not; no player notices. The copy is the server at the moment the command
began: a battle in progress is in it as far as it was then, and one that ends meanwhile is in it
once, open or over. With it go the configuration and the scenarios and maps it names outside the
packs (`config/`; those from outside the configuration's directory in `config/elsewhere/`). The
packs are not in it: they are the release's, so keep the archive you installed, or your own packs.
Whatever the data directory holds that is not the server's is named and left out. An open game that
a newer version of the server wrote is copied as it is, and named: this version would end it.

- It ends with a line that says so and exit code 0 only once every file is on the disk; the
  `manifest.toml` is written last. A run that fails says why, exits with 1 and takes away what it
  wrote; one that was killed leaves a directory without a manifest, which `restore` refuses:
  delete it.
- **A backup is as secret as the server**: the key, the seeds and the seats' tokens of the open
  games are in it. On Unix the files are for their owner only (0600, the directories 0700; an empty
  directory you made for it yourself keeps the rights you gave it); on Windows they get the rights
  of the folder you put them in, so choose one only you can read.
  Encrypt a copy you send away. If the configuration names maps of your game installation
  (`[[map]]`), they are in it too: not yours to pass on.
- Run it as **the server's own user**, as above, never as root: a restore can then read it, and
  no link someone put into the data directory gets at a file the user could not read. A link found
  inside the data directory stops the backup; the data directory itself may be one.
- It is a plain directory: pack it, encrypt it, send it away and delete old ones with your own
  tools. The manifest names each file's length, SHA-256 (as `sha256sum` prints it) and last write.
  The hashes find a damaged copy, not a forged one.
- For a backup every night, let `cron` or a timer run a script as that user, with
  `"/srv/h3-backup/$(date +%F)"` for the directory, and watch its exit code.

**`restore`** fills the data directory that the configuration names from a backup. The server is
stopped; the data directory is new or empty (move an old one away first, nothing is overwritten),
and not inside the backup: restore with a copy of the configuration, not with the backup's own.
Every file is checked against the manifest before the first is written. It does not touch the
configuration: on a new machine, unpack the release, copy what is in the backup's `config/` to its
place, and restore with that. A restore that was cut short leaves a data directory no server starts
on: empty it and restore again. It ends with what `check` says of the restored directory: whether a
start would work, and which of its open games go on. Of a service:

```sh
sudo systemctl stop h3-server
sudo mv /var/lib/h3-server /var/lib/h3-server.before
sudo install -d -o h3-server -g h3-server -m 700 /var/lib/h3-server
sudo -u h3-server /opt/h3-server/h3-server restore /opt/h3-server/server.toml /srv/h3-backup/2026-12-31
sudo systemctl start h3-server
```

- **What came after the backup is gone**: accounts made since are free names again, a changed key
  or display name is the old one, ratings are what they were, games finished since are in progress
  again. Players keep their identity, the server its own.
- **Never run two servers on one key.** After a restore the server the backup is of must not start
  again, neither on the old disk nor on the old machine: to clients both are the same server, whose
  accounts, ratings and game ids then differ. To try a restore, use a machine no player reaches.

**An upgrade** to a new release (which open games survive it: "Which games survive an upgrade"
above; before 1.0 often none):

1. Unpack the new release beside the old one and copy your `server.toml` and `scenarios/` into its
   folder. If `data` in it is a relative path (`data = "data"`), write the full path of the data
   directory there: the new server goes on with the same one.
2. Run the **new** program's `check` on the **new** folder's `server.toml`, beside the running
   server: exit code 0, every open game goes on; 3, it names those that end; 1, it would not start,
   and why. (Not on the old folder's: its `packs` are the old release's.)
3. Pick the moment, and tell your players. If battles would end, drain the old server first
   ("Stopping", above); then stop it.
4. `backup` with the **old** program, on the stopped server.
5. Start the new program (of a service: move the link `/opt/h3-server`, then start). It reads every
   older log and carries the accounts, the ratings, the replays and the key on; a game it cannot
   play on moves to `void/`, with the reason in its log. If it finds a fault and does not start (it
   says which), it has changed neither the games nor the logs: the old one still starts.

**Back again only by the backup.** Once the new server ran, its logs may hold lines the old one
does not know; the old one then does not start and says which version wrote them. Stop the new one,
move the data directory away, `restore` the backup of step 4 with the old program and its old
`server.toml`, and start it: what happened under the new one is gone.

## The image

`ghcr.io/christopherrotter/homm3-server:<version>` (from the first release on) is the Linux
archive as a container image, for x86_64 and aarch64: the archive's folder at `/opt/h3-server`,
root certificates, and nothing else, no shell either. It runs as user 65532 and writes to
`/opt/h3-server/data` alone, a volume. A trial on this machine, open to nobody else:

```sh
docker run --rm -p 127.0.0.1:7878:7878 -v homm3-data:/opt/h3-server/data \
    ghcr.io/christopherrotter/homm3-server:0.1.0
```

**On the internet** take the release's compose example, `homm3-server-<version>-compose.tar.gz`
(in the source `packaging/image/`): the server behind Caddy, which gets the TLS certificate by
itself. The server's port is not published, only Caddy's 80 and 443; both containers run with a
read-only file system and without privileges. You change your name in `Caddyfile` and in
`server.toml` (`public_url`), then

```sh
sudo install -d -o 65532 -g 65532 -m 700 backup          # for the backups: the server's user's
docker compose run --rm h3-server check server.toml      # reads everything, changes nothing
docker compose up -d
docker compose exec h3-server h3-server card server.toml  # any other command: in the container
docker compose logs h3-server
```

- `server.toml` is the archive's but for two settings: `bind` is every address of the container,
  and `trusted_proxies` the network the compose file gives the two containers, so that the limits
  count each player's own address. Put nothing else into that network, and publish no port of the
  server on it.
- **Players over IPv6** count as one address together, the network's gateway: as `compose.yaml` comes
  its network has IPv4 alone, and Docker then passes only IPv4 addresses on. Give your name no AAAA
  record, so that all come over IPv4, or switch the network's IPv6 on (two lines in `compose.yaml`,
  whose range `server.toml` trusts already; Docker 27 or later, and a machine with IPv6: without it
  Docker does not make the network). This was not tried on a machine with IPv6 yet.
- A map or a scenario of yours is mounted beside `server.toml`, at `/opt/h3-server/maps/…`, and
  named there as in the archive.
- The key, the accounts, the games and the ratings are in the volume `data`; a directory of the
  host in its place must belong to user 65532 (`chown 65532:65532`). `docker compose down` keeps
  the volume, `--volumes` deletes it.
- The image has a health check, `h3-server card`: `docker ps` shows it. `docker stop` ends the
  running connections with a goodbye at once; the games are in their journals.
- There is no `latest`: a new `0.x` ends the games in progress, so you raise the version yourself,
  after reading the release's notes.

**A backup** ("Backup, restore, upgrade", above, says what is in it) goes into the folder `backup`
beside `compose.yaml`, while the server runs:

```sh
docker compose exec h3-server h3-server backup server.toml /backup/2026-12-31
```

If your `compose.yaml` has no line `- ./backup:/backup` yet, add it and run `docker compose up -d`
**before** you change the version: a container gets a new folder only when it is made anew.

**An upgrade.** Copy the whole `image:` line of `h3-server` from the `compose.yaml` of the new
release's example into yours, version and digest. The digest behind the `@` decides: with only the
version changed Docker goes on with the old image and says nothing. Then

```sh
docker compose run --rm --no-deps h3-server --version              # the new version's?
docker compose run --rm --no-deps h3-server check server.toml      # the new one: which games go on
docker compose exec h3-server h3-server backup server.toml /backup/before-0.2.0
docker compose up -d
```

`exec` runs in the container that still serves, so the backup is the old version's. If `check` says
that battles would end, drain the server before the backup (`docker compose kill -s INT h3-server`,
until `docker compose ps -a` calls it exited); `docker compose start h3-server` then brings the same
old container back for the backup.

**A restore** is made into a new, empty volume; the old one stays until you delete it. First
`docker compose down`, which keeps the volumes. Then, in `compose.yaml`: another name for `data`, at
the end (`data: {name: homm3-server-data-2}`; not needed on a new machine), and to go back to the
version before, its `image:` line. Then

```sh
docker compose run --rm --no-deps h3-server restore server.toml /backup/2026-12-31
docker compose up -d
docker volume rm homm3-server_data         # later, once all is well: the data from before
```

## Verifying a download

Every file of a release, and the image, is built by the repository's own workflow
(`.github/workflows/release.yml`) from one commit, and GitHub attests that
([artifact attestations](https://docs.github.com/actions/concepts/security/artifact-attestations)).
With GitHub's command-line tool, `gh`, 2.68 or later, logged in to any account (`gh auth login`):

```sh
gh attestation verify homm3-server-0.1.0-x86_64-unknown-linux-musl.tar.gz \
    --repo ChristopherRotter/homm3 --source-ref refs/heads/master \
    --signer-workflow ChristopherRotter/homm3/.github/workflows/release.yml
gh attestation verify oci://ghcr.io/christopherrotter/homm3-server:0.1.0 \
    --repo ChristopherRotter/homm3 --source-ref refs/heads/master \
    --signer-workflow ChristopherRotter/homm3/.github/workflows/release.yml
```

It prints the commit and the run that made the file, and fails for any other file. Leave none of
the three out: `--source-ref` asks for the project's main branch, `master`, which changes only
through pull requests. Without it a workflow of the same name on any other branch would do.

`SHA256SUMS` beside the downloads tells only that a download is whole: whoever could replace a file
could replace it too. `versions.json` names the release's protocol, journal formats and hash
versions.
