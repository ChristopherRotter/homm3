# hommage-server

The server of **HoMMage, an unofficial rules engine for Heroes III**: it holds games between players
over the internet or a home network. This page is for whoever runs one, and comes with every
download. Files named `docs/…`, `src/…` and `packaging/…` are in the source (`SOURCE.txt` says
where); nobody needs them to run a server. Your players join it with the client of the same release
("What your players need").

In the order you need it: [start it](#from-a-download), [what your players
need](#what-your-players-need), [at home](#at-home), [as a service](#as-a-service-linux-systemd),
[on the internet](#on-the-internet-behind-a-reverse-proxy), [day to day](#running),
[accounts](#accounts), [backup, restore, upgrade](#backup-restore-upgrade), or all of it as
[a container](#the-image). What few servers need is under [Advanced](#advanced), at the end.

## From a download

A server is one folder and nothing to install: no database, no library, no file of the original
game (its players' programs use the installation each of them owns). HoMMage is made without the
owners of Heroes of Might and Magic, and neither affiliated with nor endorsed or supported by them.

This program is free software under the GNU General Public License, version 3 (`LICENSE-GPL-3.txt`),
without any warranty. Its own source is under version 2 of that licence or, at your option, any later
version (`LICENSE-GPL-2.txt`).

| In the folder | |
|---|---|
| `hommage-server` (`hommage-server.exe`) | the server, for the system in the archive's name |
| `server.toml` | the configuration of a server for real games: the one file to edit |
| `scenarios/` | the armies of its battles, to change or add to |
| `example.toml` | a server on invented creatures to try, and every setting explained |
| `packs/` | the creatures, spells, heroes and rules as data |
| `hommage-server.service` | the service for a Linux with systemd |
| `LICENSE-GPL-3.txt`, `LICENSE-GPL-2.txt`, `NOTICES.txt` | the licences: this program's, its source's, and those of what is built in |
| `SOURCE.txt`, `Cargo.lock` | where the source is |

**On Linux** (`x86_64` for PCs and most rented servers, `aarch64` for ARM machines, a Raspberry Pi
with a 64-bit system among them; any distribution), in the folder of the download, the release's
`SHA256SUMS` beside it:

```sh
sha256sum --check --ignore-missing SHA256SUMS
tar -xzf hommage-server-0.1.0-x86_64-unknown-linux-musl.tar.gz
cd hommage-server-0.1.0-x86_64-unknown-linux-musl
./hommage-server example.toml
```

**On Windows**: right-click the `.zip`, "Extract All…", open the new folder, click into its address
bar, type `cmd` and press Enter; then, in the black window:

```bat
hommage-server.exe example.toml
```

Windows may warn of an unknown publisher the first time ("More info", "Run anyway"): the program is
not signed. `certutil -hashfile <the .zip> SHA256` prints what the release's `SHA256SUMS` says
beside its name. (Whether the file is the project's own: "Verifying a download", below.)

It prints `listening on ws://127.0.0.1:7878` once it serves, and Ctrl-C stops it. A server started so
is open to its own machine alone, and what it writes is in the folder `example-data`: delete it when
you are done trying.

**Your own server** is `server.toml` in place of `example.toml`: it starts as it comes, with battles
of the original's creatures, whole games on maps the players bring, and a ladder. Open it in an
editor and fill in the lines marked `TO DO`.

## What your players need

The client of the same release, `hommage`, and their own copy of the game. In its menu, under New
Game, Multiplayer, TCP/IP, one of them opens a **whole game** on a map from the own computer, and the
others join it. Send them this, with your own address in it:

> 1. You need your own Heroes of Might and Magic III Complete, as GOG.com sells it (not the "HD
>    Edition" on Steam).
> 2. From <https://github.com/ChristopherRotter/homm3/releases> take `hommage-client-0.1.0-…`, the
>    `.zip` for Windows or the `.tar.gz` for Linux on a PC. Its version must begin as the server's
>    does: 0.1.3 plays with 0.1.0, 0.2.0 does not.
> 3. Unpack it and start `hommage`. It looks for your game and asks if it finds none; its
>    `README.txt` has the rest.
> 4. Where the program keeps your settings (its `README.txt` says it) add to the file
>    `settings.toml`, or make it with, these two lines, the address letter by letter:
>
>    ```toml
>    [network]
>    server = "wss://h3.example.org"
>    ```
>
> 5. Start it again: New Game, Multiplayer, your name, TCP/IP. One of you presses Host, chooses a map
>    and waits; the others mark that game in the list and press Join. Then the host presses Begin.

- **What it cannot do yet**: "Online", accounts and ranked play are not there yet, nor are single
  battles. So leave `anonymous = true`: with `false` nobody can play on your server with it. Its menu
  does not show the battles (`[[offer]]`), the maps (`[[map]]`) and the ladders of your
  configuration; [two test programs](#the-test-programs) reach them. A game opened with it is of the
  first `[[host_rules]]`; without any, nobody can open one.
- **The address is the one in `public_url`**, for a player on the server's own machine too: another
  that leads there as well (`127.0.0.1`) is refused, unless `addresses` has it.
- **Saved games** are as in the original: Save in the game's options at any time, and play
  goes on; and the client keeps an `AUTOSAVE` of the end of each of a player's own turns. To go on
  another day, one of them presses Load Game, Multiplayer, TCP/IP, Host and chooses the save; the
  others join as they join a new game (from Load Game or New Game), and the host presses Load. A
  colour nobody took is the computer's then. The save itself is on **your server** and works there
  alone; the player's file holds its key. Whoever gets that file can load the game too.
- **A game nobody is in stops** after two minutes (`whole_empty_ms`; `[limits]` in `example.toml`),
  and after your server was off for longer. Nothing is lost: each player's `AUTOSAVE` then holds the
  game as it was, and it goes on by loading, once they are together again. Until then it counts
  nowhere; only games somebody is in count in `games_per_address` (2 as it comes). At that limit Host
  leads back to the menu.
- **How long saves stay**: half a year since they were made or last loaded (`saved_game_ms`), as many
  as the `saves…` limits allow; a full server refuses a new save and deletes none a player named.
  They load only under the server's version they were made with ("An upgrade", below). With
  `saves = false` in `[[host_rules]]` its games keep none, for duels: one that all have left is over.

## At home

For players in one house or on one VPN, nothing else is needed. In `server.toml`:

```toml
bind = "0.0.0.0:7878"
public_url = "ws://192.168.1.5:7878"     # this machine's address there: `ip address`, `ipconfig`
```

Let TCP port 7878 through this machine's firewall, and have the router always give it that address.
Nothing is encrypted: never forward the port from the internet. To test it, run the `curl` under
"Does it work?" (below) on another machine, with `http://192.168.1.5:7878/`.

## As a service (Linux, systemd)

So the server starts with the machine, comes back after a crash and runs as a user of its own that
can write to its data only. For the archive of version 0.1.0 (`x86_64`), in the folder of the
download:

```sh
sudo useradd --system --user-group --home-dir /var/lib/hommage-server --shell /usr/sbin/nologin hommage-server
sudo tar -xzf hommage-server-0.1.0-x86_64-unknown-linux-musl.tar.gz -C /opt
sudo ln -sfn hommage-server-0.1.0-x86_64-unknown-linux-musl /opt/hommage-server
sudo nano /opt/hommage-server/server.toml   # data = "/var/lib/hommage-server", and the other lines marked TO DO
sudo cp /opt/hommage-server/hommage-server.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now hommage-server
sleep 3; systemctl status hommage-server    # does it run?
sudo journalctl -u hommage-server           # what it logged, and why it does not
```

**If you ran it by hand before**, stop it and bring its configuration and its data along, before the
line with `nano`; else the service is a new server, without your accounts and with another key, which
your players' programs refuse. In the old folder:

```sh
sudo cp -a server.toml scenarios /opt/hommage-server/
sudo cp -a data /var/lib/hommage-server
sudo chown -R hommage-server:hommage-server /var/lib/hommage-server
```

After a change of `server.toml`, ask first whether it is right, then restart. A restart prints
nothing, not even when the server then refuses to start: its status tells, a few seconds later.

```sh
sudo -u hommage-server /opt/hommage-server/hommage-server check /opt/hommage-server/server.toml
sudo systemctl restart hommage-server
sleep 3; systemctl status hommage-server
```

- **Every command on this page runs as the server's user**, `sudo -u hommage-server` as above, or the
  server cannot read what the command wrote. If that happened (`Permission denied`): the `chown`
  above.
- **A configuration it refuses** keeps it down (`status=78`) until you repair it and restart. After a
  crash it starts again within seconds; if it crashes at every start it gives up after about a
  minute, until `sudo systemctl reset-failed hommage-server`.
- The program stays in a folder of its version, the data outside of it; the link
  `/opt/hommage-server` says which version runs ("An upgrade", below).

## On the internet: behind a reverse proxy

The server speaks without encryption (`ws://`). On the internet a reverse proxy in front of it holds
the certificate and speaks `wss://` with the players.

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

4. **The proxy.** [Caddy](https://caddyserver.com/docs/install) gets the certificate by itself. Its
   package for Linux reads `/etc/caddy/Caddyfile`; with this as the whole file, run `sudo systemctl
   reload caddy`:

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

**Does it work?** Ask from another network, on a laptop at a phone's hotspot for example. A browser
shows an error (502) or an empty page at `https://h3.example.org`, for the server speaks to players'
programs alone; if it does not warn of the certificate, name, ports and proxy are in order. Then what
a player's program does first:

```sh
curl --http1.1 -i --max-time 3 -H 'Connection: Upgrade' -H 'Upgrade: websocket' \
    -H 'Sec-WebSocket-Version: 13' -H 'Sec-WebSocket-Key: aGVsbG8gaGVsbG8gaGVsbA==' \
    https://h3.example.org/
```

`HTTP/1.1 101 Switching Protocols` is the server's own answer: the way is open (curl then waits for
more and gives up). `502` is the proxy's, with no server behind it. Now compare the `address` that
`hommage-server card` prints ("Running") with what your players type: their programs do so letter by
letter, and refuse a server that calls itself anything else. A second name goes into `addresses =
["wss://play.example.org"]`.

- **`trusted_proxies`** are the addresses whose `X-Forwarded-For` header the server believes: a
  connection from there counts, in every limit per address, as the client the header's last entry
  names (an IPv6 client by its /64). List only proxies that set the header themselves. A private
  network may stand for a proxy in a container (`"172.18.0.0/16"`), if nothing but the proxy is in
  it: whoever is in it escapes the limits.
- **Another proxy** must pass the WebSocket upgrade and set that header, keep a quiet connection for
  at least `idle_timeout_ms` (300 s), and pass the server's pings on rather than answer them: by a
  missing answer the server knows a player whose network is gone (`ping_timeout_ms`, 30 s).

## Running

In the server's folder (Windows: `hommage-server.exe` for `./hommage-server`; of a service:
`sudo -u hommage-server /opt/hommage-server/hommage-server … /opt/hommage-server/server.toml`):

```sh
./hommage-server server.toml                       # serves until it is stopped
./hommage-server check server.toml                 # any time: would it start, which open games go on
./hommage-server card server.toml                  # while it runs: does it answer, and as what
./hommage-server backup server.toml <directory>    # while it runs or not: a copy of its data
./hommage-server restore server.toml <directory>   # while stopped: an empty data directory filled from one
./hommage-server rebind server.toml <login> <key>  # while stopped: an account's new key ("Accounts")
./hommage-server --help                            # the same list, and which build this is
```

Every setting, with its meaning and default, is in `example.toml`.

**Is it well?** `card` asks the running server and prints its name, its address, its version, and how
many players are connected and games open (counted within the last minute). Its exit code is 0 if the
server answers as it should, else 1: the one health check there is, beside the log, which names
starts and stops, games that pause, stop, end, are restored or void, and faults; not who connects or
logs in.

**Stopping.** `systemctl stop`, `docker stop` or any SIGTERM stops the server at once: every player
hears a goodbye, the games stay in their journals, and the next start restores them. It takes a few
seconds at most; the service gives it 30 (`TimeoutStopSec`), docker 10. Ctrl-C (SIGINT) drains it
first: no new game, the waiting ones end, the running battles play on, and once none runs it stops; a
second Ctrl-C stops it at once. A drain does not wait for running whole games, which may last days.
To drain a service: `sudo systemctl kill -s INT hommage-server`. On Windows Ctrl-Break and closing
the window stop at once; stop the server before you shut Windows down. No game is lost in any case:
every command is in its journal, on the disk, before anyone is told of it.

**`check`** says whether this program starts on the configuration and the data directory, naming
every fault, and what becomes of each open game (`kept`, or `void:` and why), which it re-runs as the
start does, well under a second a game as a rule. It changes nothing and may run beside a running
server. It cannot see whether the address is free or the directory writable.

| exit code | of `check` | of the server |
|---|---|---|
| 0 | it starts, and every game that started goes on | it was stopped |
| 1 | it would not start | it failed; another start may help (the address in use) |
| 2 | a wrong command line | the same |
| 3 | it starts, but at least one open game would be void | |
| 78 | | it does not start until you repair the configuration, or a file it names |

## Accounts

An account is a login name and a password. The player's own program makes it, at the first login (for
now only [the test programs](#the-test-programs) do); the password never leaves the player's
computer, and the server keeps a public key. Without an account one plays under any name, but not on
a ladder.

- **Keeping strangers out**: there is no invitation, no approval and no ban. Whoever reaches the
  server may play, and make an account; `anonymous = false` only asks everybody to make one, which
  the released client cannot do yet. For friends alone, let only them reach it: a VPN such as
  WireGuard or Tailscale, used as "At home", or a list of addresses in the proxy or the firewall.
- **A forgotten password**: the player chooses a new one with a test program's `account <login>` (at
  the end of this page) and sends you the public key it prints. The key is no secret, but whoever's
  key you enter has the account: be sure who asks. Then, for a service:

  ```sh
  sudo systemctl stop hommage-server
  sudo -u hommage-server /opt/hommage-server/hommage-server rebind /opt/hommage-server/server.toml <login> <key>
  sudo systemctl start hommage-server
  ```

- **Listing, renaming, deleting** an account: there is no command. Their names are in `players.log`
  in the data directory, which you may read (`"Registered"`) but must not change.

## Backup, restore, upgrade

Of a service (else `./hommage-server backup server.toml <directory>`), its folder for backups made
once:

```sh
sudo install -d -o hommage-server -g hommage-server -m 700 /srv/hommage-backup
sudo -u hommage-server /opt/hommage-server/hommage-server backup /opt/hommage-server/server.toml /srv/hommage-backup/2026-12-31
```

And back again:

```sh
sudo systemctl stop hommage-server
sudo mv /var/lib/hommage-server /var/lib/hommage-server.before
sudo install -d -o hommage-server -g hommage-server -m 700 /var/lib/hommage-server
sudo -u hommage-server /opt/hommage-server/hommage-server restore /opt/hommage-server/server.toml /srv/hommage-backup/2026-12-31
sudo systemctl start hommage-server
```

Delete `/var/lib/hommage-server.before` once all is well (`sudo rm -r`): the server's secret key is
in it.

**`backup`** copies the data directory into a new or an empty directory, while the server runs or
not; no player notices. The copy is the server at the moment the command began, the games in progress
as far as they were then, the players' saves with them. With it go the configuration and the
scenarios and maps it names outside the packs (`config/`; those from outside the configuration's
directory in `config/elsewhere/`). The packs are not in it: keep the archive you installed, or your
own packs. What in the data directory is not the server's is named and left out.

- Only exit code 0 means that every file is on the disk. A run that was killed leaves a directory
  without a `manifest.toml`, which `restore` refuses: delete it.
- **A backup is as secret as the server**: the key, the seeds and the seats' tokens of the open
  games are in it. On Unix the files are for their owner only (an empty directory you made for it
  yourself keeps the rights you gave it); on Windows they get the rights of the folder you put them
  in, so choose one only you can read. Encrypt a copy you send away. If the configuration names maps
  of your game installation (`[[map]]`), they are in it too: not yours to pass on.
- Never run it as root: no link someone put into the data directory then gets at a file the server's
  user could not read. A link found inside the data directory stops the backup; the data directory
  itself may be one.
- It is a plain directory: pack it, send it away and delete old ones with your own tools. The
  manifest names each file's length, SHA-256 and last write; that finds a damaged copy, not a forged
  one.
- For a backup every night, let `cron` or a timer run a script as that user, with
  `"/srv/hommage-backup/$(date +%F)"` for the directory, and watch its exit code.

**`restore`** fills the data directory that the configuration names, new or empty, from a backup,
every file checked before the first is written. It does not touch the configuration: on a new
machine, unpack the release, copy what is in the backup's `config/` to its place, and restore with
that. A restore that was cut short leaves a data directory no server starts on: empty it and restore
again. It ends with what `check` says of the restored directory.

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
(from 1.0 on only the first number counts); in the second case your players need a new client too. Of
a service, from 0.1.0 to 0.2.0, in the folder of the new download:

```sh
old=/opt/hommage-server-0.1.0-x86_64-unknown-linux-musl
new=/opt/hommage-server-0.2.0-x86_64-unknown-linux-musl
sudo tar -xzf hommage-server-0.2.0-x86_64-unknown-linux-musl.tar.gz -C /opt
sudo mv $new/server.toml $new/server.toml.new                      # to see what is new in it
sudo cp -a $old/server.toml $old/scenarios $new/
sudo cp -a $old/maps $new/                                         # only if you made a folder `maps` there
sudo -u hommage-server $new/hommage-server check $new/server.toml  # beside the running server
```

`check` names the games that would end (exit code 3), or why the new version would not start (1); it
names the saved games too that the new version does not load, which changes nothing in its exit code.
Then pick the moment, tell your players, and if battles would end, drain the server ("Stopping",
above) in place of the stop. In the same terminal, which knows `old` and `new`:

```sh
sudo systemctl stop hommage-server
sudo -u hommage-server $old/hommage-server backup $old/server.toml /srv/hommage-backup/before-0.2.0
sudo ln -sfn $new /opt/hommage-server
sudo cp $new/hommage-server.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl start hommage-server
sleep 3; systemctl status hommage-server
```

The new version reads every older log and carries the accounts, the ratings, the replays and the key
on; a game it cannot play on moves to `void/` in the data directory, with the reason in the log. One
that has saves stays for them instead, but the new version refuses to load them (in words, to the
player who tries): only the old one on that data directory, or a restored backup, does. If
it finds a fault and does not start, it has changed neither the games nor the logs: the old one
still starts. Without a service it is the same with the two folders side by side: if `data` in your
`server.toml` is a relative path (`data = "data"`), write the full path of the old folder's there.

**Back again only by the backup**: once the new version ran, its logs may hold lines the old one does
not know. What happened under the new one is gone then. With `old` and `new` set as above:

```sh
sudo systemctl stop hommage-server
sudo mv /var/lib/hommage-server /var/lib/hommage-server.new    # delete it later: the secret key is in it
sudo install -d -o hommage-server -g hommage-server -m 700 /var/lib/hommage-server
sudo -u hommage-server $old/hommage-server restore $old/server.toml /srv/hommage-backup/before-0.2.0
sudo ln -sfn $old /opt/hommage-server
sudo cp $old/hommage-server.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl start hommage-server
```

## The image

`ghcr.io/christopherrotter/hommage-server:<version>` (from the first release on) is the Linux
archive as a container image, for x86_64 and aarch64: the archive's folder at `/opt/hommage-server`,
root certificates, and nothing else, no shell either. It runs as user 65532 and writes to
`/opt/hommage-server/data` alone, a volume. A trial on this machine, open to nobody else:

```sh
docker run --rm -p 127.0.0.1:7878:7878 -v hommage-data:/opt/hommage-server/data \
    ghcr.io/christopherrotter/hommage-server:0.1.0
```

**On the internet** take the release's compose example, `hommage-server-<version>-compose.tar.gz`
(in the source `packaging/image/`): the server behind Caddy, which gets the TLS certificate by
itself. The server's port is not published, only Caddy's 80 and 443; both containers run with a
read-only file system and without privileges. You change your name in `Caddyfile` and in
`server.toml` (`public_url`), then

```sh
sudo install -d -o 65532 -g 65532 -m 700 backup                     # for the backups: the server's user's
docker compose run --rm hommage-server check server.toml            # reads everything, changes nothing
docker compose up -d
docker compose exec hommage-server hommage-server card server.toml  # any other command: in the container
docker compose logs hommage-server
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
- A map or a scenario of yours is mounted beside `server.toml`, at `/opt/hommage-server/maps/…`, and
  named there as in the archive.
- The key, the accounts, the games and the ratings are in the volume `data`; a directory of the
  host in its place must belong to user 65532 (`chown 65532:65532`). `docker compose down` keeps
  the volume, `--volumes` deletes it.
- The image has a health check, `hommage-server card`: `docker ps` shows it. `docker stop` ends the
  running connections with a goodbye at once; the games are in their journals.
- There is no `latest`: a new `0.x` ends the games in progress, so you raise the version yourself,
  after reading the release's notes.

**A backup** ("Backup, restore, upgrade", above, says what is in it) goes into the folder `backup`
beside `compose.yaml`, while the server runs:

```sh
docker compose exec hommage-server hommage-server backup server.toml /backup/2026-12-31
```

If your `compose.yaml` has no line `- ./backup:/backup` yet, add it and run `docker compose up -d`
**before** you change the version: a container gets a new folder only when it is made anew.

**An upgrade.** Copy the whole `image:` line of `hommage-server` from the `compose.yaml` of the new
release's example into yours, version and digest. The digest behind the `@` decides: with only the
version changed Docker goes on with the old image and says nothing. Then

```sh
docker compose run --rm --no-deps hommage-server --version          # the new version's?
docker compose run --rm --no-deps hommage-server check server.toml  # the new one: which games go on
docker compose exec hommage-server hommage-server backup server.toml /backup/before-0.2.0
docker compose up -d
```

`exec` runs in the container that still serves, so the backup is the old version's. If `check` says
that battles would end, drain the server before the backup
(`docker compose kill -s INT hommage-server`, until `docker compose ps -a` calls it exited);
`docker compose start hommage-server` then brings the same old container back for the backup.

**A restore** is made into a new, empty volume; the old one stays until you delete it. First
`docker compose down`, which keeps the volumes. Then, in `compose.yaml`: another name for `data`, at
the end (`data: {name: hommage-server-data-2}`; not needed on a new machine), and to go back to the
version before, its `image:` line. Then

```sh
docker compose run --rm --no-deps hommage-server restore server.toml /backup/2026-12-31
docker compose up -d
docker volume rm hommage-server_data         # later, once all is well: the data from before
```

## Verifying a download

Every file of a release, and the image, is built by the repository's own workflow
(`.github/workflows/release.yml`) from one commit, and GitHub attests that
([artifact attestations](https://docs.github.com/actions/concepts/security/artifact-attestations)).
With GitHub's command-line tool, `gh`, 2.68 or later, logged in to any account (`gh auth login`):

```sh
gh attestation verify hommage-server-0.1.0-x86_64-unknown-linux-musl.tar.gz \
    --repo ChristopherRotter/homm3 --source-ref refs/heads/master \
    --signer-workflow ChristopherRotter/homm3/.github/workflows/release.yml
gh attestation verify oci://ghcr.io/christopherrotter/hommage-server:0.1.0 \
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

The data directory holds the games' journals, the maps players brought for them (`maps/`, each named
by its SHA-256, gone with the last journal that names it), the finished games' replays (such a map
beside each of its games', the newest `replay_maps_bytes` of them), the player log, each ladder's
results log (`ladders/<id>.log`: its seasons and the ratings after each rated game), the server's key
and a lock that keeps one server (or one command that writes) on it at a time; the lock's time says
when the server last ran. Keep it readable by the server's user only.

`saves/` holds the players' saves of whole games: a small file each, which says how far into its
game's journal it reaches, and in `saves/games/` the journals of the games that ended or stopped and
still have one. A journal goes with its last save. A save's file has no key in it, only the key's
SHA-256: a player who lost his file has lost the save.

`void/` holds the journals of the games that could not go on. Nothing bounds or clears it: it is
yours to look at and to delete, and a map only a deleted one named goes at the next start.

`server.key`, written at the first start, is the server's identity: every welcome carries the public
key and a signature by it, and clients pin the key on first contact, as SSH does. Whoever holds it
can speak as the server (not as a player). It is not the directory's only secret: the journals of
open, stopped and void games hold their games' seeds and seats' tokens (whoever reads one can take an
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
server's key and holds for a day (`card_ms`). Any client gets it without a login; `hommage-server
card --signed server.toml` prints it for a web page: refresh the page's copy before it expires.

**Peers** are the servers you vouch for, each a `[[peer]]` with its key and its address as its
operator reads them off `hommage-server card`, letter by letter. The server fetches their cards at
start and every `[discovery] refresh_ms` (an hour), each within `timeout_ms` (10 s), and passes them
on to any client that asks. A peer that fails is logged, and its last good card is passed on until it
expires. A peer runs the same protocol version.

With each peer's card come those the peer passes on, with the chain of keys that vouches for each,
which a client checks. `depth` says how far: 1, the peers' own cards only; 2 (the default), also
their peers'; up to 4. `cards` (200, at most 1000) bounds how many, the nearer first; the server
holds up to that many of each peer, each at most 8 KiB. A card that is forged, expired or not vouched
for is dropped and logged. The server dials only the addresses in your configuration and in the
lists below, never one it read in a card.

**A list of servers** names servers by key and address and is signed by the list's own key; anyone
may make one (a community, a tournament), and players choose which lists they trust. Make a key with
`./hommage-server list-key community.key` (it prints the public key; an existing key file is read,
never replaced; keep it secret), write the servers into a TOML file:

```toml
name = "Community"          # one line, at most 64 bytes
valid_days = 30             # the signed list holds this long (1 to 366 days)

[[server]]
key = "3b6a27bcceb6a42d62a3a8d02a6f0d73653215771de243a63ac048a18b59da29"
address = "wss://h3.example.net"   # an address the server answers at, as its id
```

and sign it with `./hommage-server sign-list --key community.key community.toml > community.json` (at
most 128 servers). A server serves the lists in `<data>/lists/` (at most 16 files ending in `.json`,
read at start and at each refresh), fetches the cards of the servers they name as it fetches its
peers', and passes them on marked with the list's key. It skips and logs a list it cannot use. Sign a
list again before it expires; removing its file drops its servers at the next refresh.

**Root certificates**: a card at `wss://` is fetched only from a server whose certificate the
system's root certificates vouch for: on Linux those in `/etc/ssl/certs` and the like (the package
`ca-certificates`), on Windows the system's store, or those that the environment's `SSL_CERT_FILE` or
`SSL_CERT_DIR` names. Without any, or on a processor from before about 2013 (it needs AES-NI,
PCLMULQDQ, BMI1, ADX, AVX and AVX2, on aarch64 NEON and the AES, PMULL and SHA-2 extensions), those
fetches fail and are logged; nothing else needs them.

### The test programs

They reach what the released client's menu does not yet: battles, accounts, ladders, a server's own
maps. With the source of your release (`SOURCE.txt`), Rust, CMake and a C compiler, in its folder
`clients`:

```sh
export H3_INSTALL="<the folder of Heroes III>"
# An account: asks for the password, keeps its key on this computer, prints the public key.
cargo run --release -p h3-battle-client -- account ann
# A battle of the `[[offer]]` field, against whoever takes the other side. --register makes the
# account at the server, the first time only; without --login one plays without an account.
cargo run --release -p h3-battle-client -- window --server wss://h3.example.org \
    --create field --seat attacker --login ann --register Ann
cargo run --release -p h3-battle-client -- window --server wss://h3.example.org \
    --game 1 --seat defender --name Bob
# A whole game on a map of one's own, by the `[[host_rules]]` sod, without an account; the others
# join it with --game <number> --player <their seat> --window.
cargo run --release -p h3-map-client -- connect wss://h3.example.org \
    --upload my-map.h3m --rules sod --player 0 --window
```

### Which build this is

`hommage-server --version` prints one line, and the start's log line names the same:

```text
hommage-server 0.1.0 (commit <40 hex digits>, protocol 171, battle journal 8, game journal 3)
```

Name the line in a report of a bug. The commit is the source the program was built from, `-dirty`
if that was changed. Before 1.0 a server greets only clients and peers of its own protocol, and a
game whose journal is of another format ends, as under another `0.x`. `packaging/build-server.sh
<target>` in the source builds the program for another machine.
