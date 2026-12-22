# h3-server

A server for games of homm3 between players over the internet or a home network. This page is for
whoever runs one, and comes with every download. Files named `docs/…`, `src/…` and `packaging/…` are
in the source (`SOURCE.txt` says where); nobody needs them to run a server.

In the order you need it: [start it](#from-a-download), [what your players
need](#what-your-players-need), [at home](#at-home), [as a service](#as-a-service-linux-systemd),
[on the internet](#on-the-internet-behind-a-reverse-proxy), [day to day](#running),
[accounts](#accounts), [backup, restore, upgrade](#backup-restore-upgrade), or all of it as
[a container](#the-image). What few servers need is under [Advanced](#advanced), at the end.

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
| `packs/` | the creatures, spells, heroes and rules as data |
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
editor and fill in the lines marked `TO DO`: the address your players dial, where the data goes, and
the server's name.

## What your players need

- **The client of the same release**, from the same page as the server: `homm3-client-<version>-…`,
  a `.zip` for Windows, a `.tar.gz` for Linux on a PC. Before 1.0 a client and a server only talk to
  each other when they come from the same release. They unpack it and start `h3-client`; its
  `README.txt` has the first steps.
- **Their own Heroes of Might and Magic III Complete**, as GOG.com sells it (not the "HD Edition" on
  Steam). The client looks for it, and asks if it finds none. To name it: `.\h3-client install
  "<folder>"` on Windows, `./h3-client install "<folder>"` on Linux.
- **Your address**, letter by letter as `public_url` in your `server.toml` has it:
  `wss://h3.example.org`, at home `ws://192.168.1.5:7878`. Their program refuses a server that calls
  itself anything else.

**But this version's client cannot join a server yet**: its menu's TCP/IP and Online say that playing
over a network is not available. Until a later release can, only the two test programs in the
source can, typed at a command line. With the source of your release (`SOURCE.txt`), Rust, CMake and
a C compiler, in its folder `clients`:

```sh
export H3_INSTALL="<the folder of Heroes III>"
# An account: asks for the password, keeps its key on this computer, prints the public key.
cargo run --release -p h3-battle-client -- account ann
# A battle of your `[[offer]]` field, against whoever takes the other side. --register makes the
# account at your server, the first time only; without --login one plays without an account.
cargo run --release -p h3-battle-client -- window --server wss://h3.example.org \
    --create field --seat attacker --login ann --register Ann
cargo run --release -p h3-battle-client -- window --server wss://h3.example.org \
    --game 1 --seat defender --name Bob
# A whole game on a map of one's own, by your `[[host_rules]]` sod, without an account; the others
# join it with --game <number> --player <their seat> --window.
cargo run --release -p h3-map-client -- connect wss://h3.example.org \
    --upload my-map.h3m --rules sod --player 0 --window
```

## At home

For players in one house or on one VPN, nothing else is needed. In `server.toml`:

```toml
bind = "0.0.0.0:7878"
public_url = "ws://192.168.1.5:7878"     # this machine's address there: `ip address`, `ipconfig`
```

Let TCP port 7878 through this machine's firewall, and have the router always give it that address.
Nothing is encrypted: never forward the port from the internet.

## As a service (Linux, systemd)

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
sleep 3; systemctl status h3-server    # does it run?
sudo journalctl -u h3-server           # what it logged, and why it does not
```

After a change of `server.toml`, ask first whether it is right, then restart. A restart prints
nothing, not even when the server then refuses to start: look at its status, a few seconds later (at
once it says `active (running)` in any case).

```sh
sudo -u h3-server /opt/h3-server/h3-server check /opt/h3-server/server.toml
sudo systemctl restart h3-server
sleep 3; systemctl status h3-server
```

- **Every command on this page runs as the server's user**, `sudo -u h3-server` as above, or the
  server cannot read what the command wrote. If you ran one as root and the service now says
  `Permission denied`: `sudo chown -R h3-server:h3-server /var/lib/h3-server`.
- **A configuration it refuses** keeps it down (`status=78`) until you repair it and restart. After a
  crash it starts again within seconds; if it crashes at every start it gives up after about a
  minute ("Start request repeated too quickly"). You can start it again a minute or so later, or at
  once after `sudo systemctl reset-failed h3-server`.
- The program and its packs stay in a folder of their version, the data outside of it; the link
  `/opt/h3-server` says which version runs ("An upgrade", below).

## On the internet: behind a reverse proxy

The server speaks plain WebSocket (`ws://`), without encryption. On the internet a reverse proxy in
front of it holds the certificate and speaks `wss://` with the players.

1. **A name**: at your domain's provider, a DNS record of type A from the name (`h3.example.org`) to
   your public address (AAAA for IPv6).
2. **The ports**: open TCP 443 for the players, and 80, over which the certificate is usually
   fetched, in the machine's firewall and your provider's; at home, forward both in the router. The
   server's own 7878 stays closed.
3. **The server**, in `server.toml`:

   ```toml
   bind = "127.0.0.1:7878"                  # this machine alone: the proxy
   public_url = "wss://h3.example.org"      # what your players type
   trusted_proxies = ["127.0.0.1"]          # the proxy, which names each player's own address
   ```

4. **The proxy.** Caddy gets the certificate by itself; its whole `Caddyfile`:

   ```caddyfile
   h3.example.org {
       reverse_proxy 127.0.0.1:7878
   }
   ```

   nginx, with a certificate you have (from `certbot`, for example):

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

**Does it work?** Ask from another network, a phone's for example. In a browser
`https://h3.example.org` shows an error (502) or an empty page: that is right, for the server speaks
to players' programs alone. No warning about the certificate means that name, ports and proxy are in
order. What a player's program does first, by hand:

```sh
curl --http1.1 -i --max-time 3 -H 'Connection: Upgrade' -H 'Upgrade: websocket' \
    -H 'Sec-WebSocket-Version: 13' -H 'Sec-WebSocket-Key: aGVsbG8gaGVsbG8gaGVsbA==' \
    https://h3.example.org/
```

`HTTP/1.1 101 Switching Protocols` is the server's own answer: players get in. (curl then waits for
more and gives up.) `502` is the proxy's, with no server behind it.

- **The address is compared letter by letter.** A player's program goes on only if the server calls
  itself exactly what the player typed. So write `public_url` as people type it: small letters, no
  `/` at the end. `check` tells you of any other spelling. If players also come by another address (a
  second name, one at home), list it: `addresses = ["ws://192.168.1.5:7878"]`.
- **`trusted_proxies`** are the addresses whose `X-Forwarded-For` header the server believes: a
  connection from there counts, in every limit per address, as the client the header's last entry
  names (an IPv6 client by its /64). Without it all players share one address's limits, 8
  connections in all. List only proxies that set the header themselves. A private network may stand
  for a proxy in a container (`"172.18.0.0/16"`), if nothing but the proxy is in it: whoever is in it
  escapes the limits. A public network stops the start.
- **Another proxy** must pass the WebSocket upgrade and set that header, keep a quiet connection for
  at least `idle_timeout_ms` (300 s), and pass the server's pings on rather than answer them: by a
  missing answer the server knows a player whose network is gone (`ping_timeout_ms`, 30 s).

## Running

In the server's folder (Windows: `h3-server.exe` for `./h3-server`; of a service:
`sudo -u h3-server /opt/h3-server/h3-server … /opt/h3-server/server.toml`):

```sh
./h3-server server.toml                       # serves until it is stopped
./h3-server check server.toml                 # any time: would it start, which open games go on
./h3-server card server.toml                  # while it runs: does it answer, and as what
./h3-server backup server.toml <directory>    # while it runs or not: a copy of its data
./h3-server restore server.toml <directory>   # while stopped: an empty data directory filled from one
./h3-server rebind server.toml <login> <key>  # while stopped: an account's new key ("Accounts")
./h3-server --help                            # the same list, and which build this is
```

Every setting, with its meaning and default, is in `example.toml`.

**Is it well?** `card` asks the running server for its public description and exits with 0 if it
answers as it should, else with 1: the one health check there is. It counts the open connections
(`players_online`) and games (`games_open`). There are no other metrics and no web page. The log
names starts and stops, games that pause, end, are restored or void, and faults; not who connects or
logs in.

**Stopping.** `systemctl stop`, `docker stop` or any SIGTERM stops the server at once: every player
hears a goodbye, the games stay in their journals, and the next start restores them. It takes a few
seconds at most; the service gives it 30 (`TimeoutStopSec`), docker 10. Ctrl-C (SIGINT) drains it
first: no new game, the waiting ones end, the running battles play on, and once none runs it stops;
a second Ctrl-C stops it at once. A drain does not wait for running whole games, which may last days:
the next start restores them. To drain a service: `sudo systemctl kill -s INT h3-server`. On Windows
Ctrl-Break and closing the window stop at once; stop the server before you shut Windows down. No game
is lost in any case: every command is in its journal, on the disk, before anyone is told of it.

**`check`** says whether this program starts on the configuration and the data directory, naming
every fault, and what becomes of each open game: a line with its id, offer, seats (an account's login
name, `anonymous`, `bot`, `computer` or `free`), state and commands, then `kept` or `void:` and why. It
re-runs each game as the start does (well under a second a game, as a rule), changes nothing and may
run beside a running server. It cannot see whether the address is free or the directory writable.

| exit code | of `check` | of the server |
|---|---|---|
| 0 | it starts, and every game that started goes on | it was stopped |
| 1 | it would not start | it failed; another start may help (the address in use) |
| 2 | a wrong command line | the same |
| 3 | it starts, but at least one open game would be void | |
| 78 | | it does not start until you repair the configuration, or a file it names |

## Accounts

An account is a login name and a password. The player's own program makes it, at the first login; the
password never leaves the player's computer, and the server keeps a public key. Without an account
one plays under any name, but not on a ladder.

- **Keeping strangers out**: there is no invitation, no approval and no ban. Whoever reaches the
  server may play, and make an account; `anonymous = false` only asks everybody to make one. For
  friends alone, let only them reach it: a VPN such as WireGuard or Tailscale, used as "At home", or
  a list of addresses in the proxy or the firewall.
- **A forgotten password**: the player chooses a new one with `account <login>` ("What your players
  need") and sends you the public key it prints. The key is no secret, but whoever's key you enter
  has the account: be sure who asks. Then, for a service:

  ```sh
  sudo systemctl stop h3-server
  sudo -u h3-server /opt/h3-server/h3-server rebind /opt/h3-server/server.toml <login> <key>
  sudo systemctl start h3-server
  ```

- **Listing, renaming, deleting** an account: there is no command. Their names are in `players.log`
  in the data directory, which you may read (`"Registered"`) but must not change.

## Backup, restore, upgrade

In the folder of the download, `./h3-server backup server.toml <directory>`; of a service, its folder
for backups made once:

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

### An upgrade

New releases are at <https://github.com/ChristopherRotter/homm3/releases> ("Watch", "Custom",
"Releases" there sends you a mail); their notes say what changes. **A game goes on only under the
version it was played with**, up to the last number: 0.1.1 plays on what 0.1.0 began, 0.2.0 ends it
(from 1.0 on only the first number counts). Your players need the new release's client too. Of a
service, from 0.1.0 to 0.2.0, in the folder of the new download:

```sh
old=/opt/homm3-server-0.1.0-x86_64-unknown-linux-musl
new=/opt/homm3-server-0.2.0-x86_64-unknown-linux-musl
sudo tar -xzf homm3-server-0.2.0-x86_64-unknown-linux-musl.tar.gz -C /opt
sudo mv $new/server.toml $new/server.toml.new        # to see what is new in it
sudo cp -a $old/server.toml $old/scenarios $new/
sudo cp -a $old/maps $new/                           # if your server.toml names maps there
sudo -u h3-server $new/h3-server check $new/server.toml        # beside the running server
```

`check` names the games that would end (exit code 3), or why the new version would not start (1).
Then pick the moment, tell your players, and if battles would end, drain the server ("Stopping",
above) in place of the stop. In the same terminal, which knows `old` and `new`:

```sh
sudo systemctl stop h3-server
sudo -u h3-server $old/h3-server backup $old/server.toml /srv/h3-backup/before-0.2.0
sudo ln -sfn $new /opt/h3-server
sudo cp $new/h3-server.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl start h3-server
sleep 3; systemctl status h3-server
```

The new version reads every older log and carries the accounts, the ratings, the replays and the key
on; a game it cannot play on moves to `void/` in the data directory, with the reason in the log. If
it finds a fault and does not start, it has changed neither the games nor the logs: the old one
still starts. Without a service it is the same with the two folders side by side: if `data` in your
`server.toml` is a relative path (`data = "data"`), write the full path of the old folder's there.

**Back again only by the backup**: once the new version ran, its logs may hold lines the old one does
not know. What happened under the new one is gone then. With `old` and `new` set as above:

```sh
sudo systemctl stop h3-server
sudo mv /var/lib/h3-server /var/lib/h3-server.new
sudo install -d -o h3-server -g h3-server -m 700 /var/lib/h3-server
sudo -u h3-server $old/h3-server restore $old/server.toml /srv/h3-backup/before-0.2.0
sudo ln -sfn $old /opt/h3-server
sudo cp $old/h3-server.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl start h3-server
```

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

## Advanced

### The data directory and the server's key

The data directory holds the games' journals, the finished games' replays, the player log, each
ladder's results log (`ladders/<id>.log`: its seasons and the ratings after each rated game), the
server's key and a lock that keeps one server (or one command that writes) on it at a time. Keep it
readable by the server's user only.

`server.key`, written at the first start, is the server's identity: every welcome carries the public
key and a signature by it, and clients pin the key on first contact, as SSH does. Whoever holds it
can speak as the server (not as a player). It is not the directory's only secret: the journals of
open and void games hold their games' seeds and seats' tokens (whoever reads one can take an
anonymous seat and foresee the game's chances), and a replay its game's seed. A lost key is a new
identity, whose welcome every client that pinned the old one refuses. A start never writes a new key
over a file it cannot read; if there is no key though the directory was in use, it warns and writes a
new one: stop, and put the old key back from a backup.

### Ladders, and which bugs a game keeps

A ladder's scenarios are offers of their own, `<ladder>.<n>` in their order: its matches' journals
and replays name them, and an `[[offer]]` may not be named so. A ladder whose content changed starts
its next season at the next start, every rating carried and its deviation reset. Its bots
(`[[ladder.bot]]`) are accounts without a key: no one logs in as them, `rebind` refuses them, and a
start renames one whose display name the configuration changed.

The `profile` of an `[[offer]]` or a `[[ladder]]` (else the scenario's) says which of the original's
known bugs its games keep. `faithful` keeps those that do no harm; one of them tells a player
something hidden: Quicksand's and Land Mine's random hexes avoid the other side's hidden pits and
mines, so their caster learns where none lies. `strict-fixed` fixes every such bug, and so plays less
like the original elsewhere too (luck without a hero, among others). So `server.toml` has its ladder,
where results count, on `strict-fixed`, and whole games on `faithful`.

### The server's card and its peers

**The card** describes the server to players who browse: its name, description and operator contact
(`[server] name`, `description`, `operator`), its addresses, protocol and version, the rulesets of
its offers and ladders, whether anonymous play is allowed, and the number of open connections, games
and each ladder's players (`[discovery] counts = false` leaves those out). It is signed by the
server's key and holds for a day (`card_ms`). Any client gets it without a login; `h3-server card`
prints it, for a web page: refresh the page's copy before it expires. A card that would break its
bounds (8 KiB, 16 rulesets, 16 ladders, names of 64 bytes, 64 peers) stops the start.

**Peers** are the servers you vouch for, each a `[[peer]]` with its key (its card's `key`, which its
operator reads off `h3-server card`) and its address, letter by letter its `public_url` or one of its
`addresses`. The server fetches their cards at start and every `[discovery] refresh_ms` (an hour),
each within `timeout_ms` (10 s), and passes them on to any client that asks. A peer that fails is
logged, and its last good card is passed on until it expires. A peer runs the same protocol version.

With each peer's card come those the peer passes on, with the chain of keys that vouches for each,
which a client checks. `depth` says how far: 1, the peers' own cards only; 2 (the default), also
their peers'; up to 4. `cards` (200, at most 1000) bounds how many, the nearer first; the server
holds up to that many of each peer, each at most 8 KiB. A card that is forged, expired or not vouched
for is dropped and logged. The server dials only the addresses in your configuration and in the
lists below, never one it read in a card.

**A list of servers** names servers by key and address and is signed by the list's own key; anyone
may make one (a community, a tournament), and players choose which lists they trust. Make a key with
`./h3-server list-key community.key` (it prints the public key; an existing key file is read, never
replaced; keep it secret), write the servers into a TOML file:

```toml
name = "Community"          # one line, at most 64 bytes
valid_days = 30             # the signed list holds this long (1 to 366 days)

[[server]]
key = "3b6a27bcceb6a42d62a3a8d02a6f0d73653215771de243a63ac048a18b59da29"
address = "wss://h3.example.net"   # an address the server answers at, as its id
```

and sign it with `./h3-server sign-list --key community.key community.toml > community.json` (at most
128 servers). A server serves the lists in `<data>/lists/` (files ending in `.json`, at most 16, read
at start and at each refresh in their names' order), fetches the cards of the servers they name as
it fetches its peers', and passes them on marked with the list's key. It skips and logs a file that
does not read, a list that is forged or expired, and a second list of the same key. Sign a list again
before it expires; removing its file drops its servers at the next refresh.

**Root certificates**: a card at `wss://` is fetched only from a server whose certificate the
system's root certificates vouch for: on Linux those in `/etc/ssl/certs` and the like (the package
`ca-certificates`), on Windows the system's store, or those that the environment's `SSL_CERT_FILE` or
`SSL_CERT_DIR` names. Without any, or on a processor from before about 2013 (it needs AES-NI,
PCLMULQDQ, BMI1, ADX, AVX and AVX2, on aarch64 NEON and the AES, PMULL and SHA-2 extensions), those
fetches fail and are logged; nothing else needs them.

### Which build this is

`h3-server --version` prints one line, and the start's log line names the same:

```text
h3-server 0.1.0 (commit <40 hex digits>, protocol 151, battle journal 8, game journal 2)
```

- **The commit** is the source the program was built from, with `-dirty` behind it when that source
  was changed; `unknown` for a plain `cargo build`. Name the line in a report of a bug.
- **The protocol**: before 1.0 a server greets only clients and peers of its own.
- **The journals' formats**, a battle's and a whole game's: a game whose journal is of another format
  ends, as under another `0.x`.

A program for another machine is built from a checkout with `packaging/build-server.sh <target>`:
`x86_64-unknown-linux-musl` or `aarch64-unknown-linux-musl`, one static file for any Linux of that
processor, or `x86_64-pc-windows-gnu`, which needs nothing beside Windows. The script's head says what
the host needs.
