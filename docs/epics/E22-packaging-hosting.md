# E22 — Packaging and hosting

Status: **in progress** (refined 2026-12-21 with the user, SRV-Q42; built 2026-12-21/22 in one night,
in parallel). M2 and M3 are built, M1 and M4 wait for the user's Windows machine; every package was
built and tried on GitHub (`package.yml`), the release's own workflow has not run yet. **No milestone
is closed, nothing is published**: the checkpoints and the first release are the user's (Q2, SRV-Q43 to
SRV-Q47, CLT-Q190). **The packaged client cannot join a server yet** (`CLT-STUB-6`; E24 M8, E28): what
that means for the first release is SRV-Q47. Full record, measurements and reasons: `E22-log.md`.
Lanes: **server** (M1 to M3), **client** (M4). Builds on E16 (done). Neighbours: E21 (the web portal),
E28 (ranked play in the native client).

| Milestone | Built | Open |
|---|---|---|
| M1 — a server from an archive | T1 to T5, T6 but for the user's part | T6: the user's Windows start, the checkpoint |
| M2 — backup, restore, upgrade | T1 to T4 | the checkpoint |
| M3 — the image and the first release | T1 to T3 | T4 the dry run, T5 the user's release, T6 the closure |
| M4 — the clients | T1 to T5, T7 | T6 the user's Windows machine, the checkpoint; `open`'s work (E21 M2, E28 M3) |

## What the user does, in order

0. **The merge**: the pull request of `claude/adoring-clarke-bi2fzu` is open since 2026-12-22 (label `cross-lane`) and waits for you. The
   dry run (M3 T4) comes after it.
1. **Answer the questions** (`docs/OPEN-QUESTIONS.md`): SRV-Q47 first (when the first release is), then the three that
   stop it, Q2 and CLT-Q190 (the names) and SRV-Q43 (the licences), SRV-Q44 (the rules around a release), SRV-Q45 and
   SRV-Q46 (the checkpoints of M1 and M2). Each milestone's review list below has everything an agent decided.
2. **Try the server's Windows archive once**, no game files needed (M1 T6): unpack the `.zip`, in its folder
   `h3-server.exe example.toml`, wait for "listening on", Ctrl-C; once more, and close the window.
3. **Try the client's Windows package** on the machine with the game (M4 T6's five steps).
4. **Before a first release, GitHub's settings and the release itself** (M3, "The user's steps": 1 to 4 the settings, 5
   the dry run, 6 to 10 the release).

The two Windows files: GitHub → Actions → the newest run of "Package" → Artifacts, `archive-x86_64-pc-windows-gnu` and
`client-x86_64-pc-windows-gnu` (kept 7 days; a dry run's artifact `release` has both).

## Goal

Someone who has never seen this repository hosts a server from a download: unpacks it or starts an
image, edits one file, keeps it running, backs it up and upgrades it without a surprise. Later a
player installs a client the same way.

## Decisions

Settled before (binding):

1. **One binary, a data directory, no database; TLS by a reverse proxy** (ADR-0018 point 2, ADR-0019
   points 7 and 10).
2. **The portal ships with the server of the same commit**; the operator's page is separate files
   opened locally, talking to a second listener (E21, decisions 5 and 8).
3. **GPL-2.0-or-later; GPLv2-compatible dependencies; nothing of the original in any package**
   (ADR-0009). A client reads the user's own installation at run time.

The user, 2026-12-21 (SRV-Q42):

4. **The names stay `homm3` and `h3` for the 0.x releases**, marked as unofficial. Q2 is decided
   before 1.0 or before clients are published (M4). Not chosen: a new name before any release.
5. **The archives and the image hold all packs**, the harvested `base`, `ab` and `sod` too: a
   download hosts real games at once, and the same files are public in the repository. Not chosen:
   the synthetic packs only.
6. **An upgrade that changes the rules ends the games in progress, with a warning before**: a
   command lists the games the new version would end, and the operator picks the moment. Not chosen:
   the old version running alongside; games carried over in a saved state.
7. **GitHub Releases and GitHub's container registry**, built by a workflow the user approves each
   time, each file's origin attested by GitHub; no secret key to keep. Not chosen: a signing key of
   the user's beside it; build scripts only.
8. **Clients come as portable archives**, a zip for Windows and a tar for Linux; a command registers
   the `h3://` link for the user, without administrator rights. Windows warns of an unknown
   publisher. Not chosen: an installer; a bought certificate.

Defaults (an agent's, open to change):

9. **A release is one commit for everything**: server, portal, clients. Before 1.0 a server greets
   only its own protocol version (v107 on 2026-12-04, v150 on 2026-12-21), so parts of two releases
   do not play together. Versions are `0.x.y`, `x` raised whenever protocol, journals or rules
   changed.
10. **Linux binaries are static (musl)**, so one file runs on any distribution and in a small
    image (the server's; the client needs glibc, M4). M1 T1's trial kept it: about 1.3 times glibc's
    processor time per command over a socket. The fallback stays glibc of an old distribution.
11. **On Windows the server is a console program.** No Windows service: that needs code for the
    service manager and a tester. Who needs one runs the image.
12. **`packaging/`** at the root holds the units, the container file, the examples and the scripts;
    the server lane's, but for `packaging/client/`.

## What is known (2026-12-22, protocol v152)

**There is** (each with its docs; the older parts were read in the code at the refinement):

- `h3-server <config.toml>`, `check`, `backup`, `restore`, `rebind`, `card`, `list-key`, `sign-list`,
  `record`, `--version` (`main.rs`). Relative paths count from the configuration's directory, so a
  package can be moved. The operator's page is `crates/h3-server/README.md`, shipped as it is.
- **At run time** the server reads its configuration, the packs directory, and the scenarios and maps
  the configuration names; the shipped maps' hashes are compiled in. All of `packs/` is about 1.7 MB.
  No original file is needed, unless a `[[map]]` names one.
- **The data directory**: `server.key`, `players.log`, `ladders/<id>.log`, `games/` and `whole/`
  (journals), `maps/` (hosts' maps, by their SHA-256), `replays/`, `void/`, `lists/`, `next-game`, `lock`. Each journal and
  log line is synced before it counts, so a kill loses nothing accepted. All of it is secret, the key
  as well as the open games' seeds and seat tokens.
- **Signals**: SIGTERM stops at once, SIGINT drains (battles, not whole games) and a second one stops;
  on Windows Ctrl-C drains, Ctrl-Break, closing and shutdown stop. **Exit codes**: the README's table
  ("Running"); 78 for a start that fails until somebody repairs something.
- **`packaging/`**: the build, the archive, the notices, the unit, the image, the release, the client;
  `cargo xtask check-packaging` in every verify, `package.yml` weekly, `release.yml` by hand
  (`docs/05-testing.md`, "CI"; `docs/08-work-process.md`, "Releases").

**It lacked** at the refinement, and has since: a version one can tell, a start without a checkout, a
prompt stop and the notices (M1); a backup, a safe upgrade with its warning and a logs' format (M1 T2,
M2); networks in `trusted_proxies` and the root certificates in an image (M3).

**It lacks still:**

- **A client that joins a server**: the packaged `h3-client` says that playing over a network is not
  available; only the viewers built from the source do it (`CLT-STUB-6`; E24 M8 T7c to T7e, E28). The
  release's page, the changelog, the package's `README.txt` and the server's README say so.
- **A release**: no tag, no published file, no image; what `release.yml` does was never run (M3 T4, T5).
- **The user's decisions before one**, at which `release.yml` stops: one licence (SRV-Q43; `--release`
  refuses the x86_64 programs, the client's too), the names a client leaves on a machine (Q2, CLT-Q190).
  And when it is to be (SRV-Q47).
- **A person's look on Windows**, at the server (M1 T6) and at the client (M4 T6), and on a Linux desktop:
  so far GitHub's Windows started both, without a window.
- **For an operator**: no command to list, ban, delete or rename an account, no invitation or approval, no
  metrics, no connection or login in the log (the README says so; the server lane's inbox).
- **The operator's listener** for a container (E21 M3; "Dependencies" below) and the portal's files.
- **What an `h3://` link does** (E21 M2, E28 M3).

## M1 — A server from an archive (built; its checkpoint open)

Scope: the Linux and Windows archives, built by a script and tried in CI, not yet published. All of it
runs on synthetic packs in the sandbox, but for T6's Windows look.

- **T1 — The build**: done 2026-12-22 (`packaging/build-server.sh` for three targets, `h3-server
  --version`; static musl measured and kept; the ADR draft `releases-and-engine-identity.md`).
- **T2 — The operator's commands**: done 2026-12-22 (`engine.rs`: the identity compared, ADR-0018 point
  12; `h3-server check`, exit 0, 1 or 3; SIGTERM prompt, SIGINT drains).
- **T3 — The archive's content**: done 2026-12-22 (`packaging/archive-server.sh`, a real host's
  `server.toml`, the allow-list `test-archive.py`; BAT-GEO-004 fixed on the way).
- **T4 — The licence duties**: done 2026-12-22 (`packaging/notices.py`, `source.py`) but for the user's
  decision (SRV-Q43).
- **T5 — The service unit and the trial**: done 2026-12-22 (`h3-server.service`, `try-archive.sh`,
  `.github/workflows/package.yml`, `check-packaging`; tried on GitHub's x86_64 and aarch64 Linux and Windows, by
  a temporary `push` trigger removed before the merge). After the merge it runs weekly and by hand.
- **T6 — The closure** (open). Done: the server review's eleven findings fixed; two fresh agents, one after the
  other, ran a server from the archive and the README alone, their 11 and 12 findings fixed (exit code 78, the
  unit's limits, the addresses checked, the page in an operator's order); the page's service commands run on
  GitHub's systemd (`try-service.sh`). Open: the user starts the Windows archive once (above); the checkpoint
  (SRV-Q45).

Exit: from a clean checkout one command makes each archive (done); unpacked in an empty directory with no
toolchain it serves a battle (done on all three: GitHub's x86_64, aarch64 and Windows machines);
`check` names a game a changed build would void, by a test (done); every linked dependency has its notice
(done).

**Review list for the checkpoint** (the choices with options: SRV-Q45):

1. What the stop's signals mean, and `check`'s exit code 3; `check` always re-runs the journals, no quick
   mode; a pre-release has its release's identity.
2. The shipped `server.toml`: `[[host_rules]]` on, three offers, the ladder `arena` on `strict-fixed` with a
   bot; the four invented scenarios.
3. The service: a static user, `/opt/h3-server`, `/var/lib/h3-server`, no `check` before a start; a refused
   configuration (exit code 78) stays down until it is repaired, a crash loop ends after ten starts.
4. The static build's cost, nothing added; symbol names kept in the program (8 MB on disk, 1 MB of the
   download).
5. The ADR draft; accepted, it gets its number.
6. A paused game past a lowered `commands_per_game` is void at the start, no longer at its resume.
7. The weekly trial (18 minutes, well over an hour of runners), nobody waiting for it.
8. A `public_url` nobody could dial stops the start; one spelled unusually, or that `bind` does not answer, is only
   noted.
9. `h3-server card` prints lines for a person; the signed card is `card --signed`.

## M2 — Backup, restore, upgrade (built; its checkpoint open)

Scope: one operator's data directory, kept, brought back and carried to the next release (`backup.rs`,
`backup/`, `logs.rs`); no client, no wire change. Everything runs on synthetic packs.

- **T1 — `backup <config> <directory>`**: done 2026-12-22 (a plain directory with a manifest, of a running
  or a stopped server; each game in it once, whenever it ends).
- **T2 — `restore <config> <directory>`**: done 2026-12-22 (every hash first, into an empty data directory,
  the key last; ends with `check`'s look).
- **T3 — The logs' format**: done 2026-12-22 (`PLAYER_LOG_FORMAT_VERSION`, `LADDER_LOG_FORMAT_VERSION`; a
  newer build reads every older form, an older one stops at a newer log).
- **T4 — The upgrade**: done 2026-12-22 (the README's page; the end-to-end tests; the fixture
  `src/tests/release-0.1.0/`).

The fresh review's findings are fixed (M1 T6): a start that fails changes no game and no log, a stop waits for
the game's last frame, a game a newer version wrote is copied and named.

Exit: `cargo test -p h3-server backup` green; CI upgrades the committed data directory of the build before
and restores backups taken while battles run: ratings, accounts, key, archive and open games the same
(done; "the last release's" begins with the first release).

After each release a data directory of its own becomes the next fixture (`docs/08-work-process.md`,
"Releases", step 6).

**Review list for the checkpoint** (SRV-Q46):

1. The backup's form: a plain directory, neither packed nor encrypted; the configuration and what it names
   outside the packs in it, the packs not.
2. `restore` into an empty directory only; one cut short leaves a directory no build starts on.
3. Back to an older version only by the backup: the logs' format line stops an older build.
4. The manifest's SHA-256 is `sha2`'s, a direct dependency since `master`'s E24 M8 T9: settled there.
5. Windows: `backup` and `restore` compiled, linted, never run there; a backup has the rights of the folder it
   is put in.

## M3 — The image and the first release (built; nothing published)

Scope: the static binary as an image for both Linux architectures, a compose example with Caddy, and the
release by a workflow the user approves (decision 7). No agent publishes.

- **T1 — Networks in `trusted_proxies`**: done 2026-12-22 (private ranges only).
- **T2 — The image and the compose example**: done 2026-12-22 (`packaging/image/`; stop, backup, restore and
  upgrade tried in docker; both architectures' image run on GitHub).
- **T3 — The release workflow, the version guard, the source archive, the changelog**: done 2026-12-22 as far
  as it can be before the merge, and reviewed twice (`release.yml`, `packaging/release/`).
- **T4 — The dry run on GitHub** (open; after the merge): `release.yml` with `publish` off, its artifact
  `release` looked at (its builds are `package.yml`'s; `source` failed in the last run, musl.libc.org out of
  GitHub's reach, hence a second address for it: the log, "M1 T5"); whatever fails, fixed. Then once with `publish` on
  while the environment `release` does not exist: `plan` must stop it. What only GitHub can show: the log, "M3 —
  What only a run on GitHub can show".
- **T5 — The first release** (open; the user's steps, below).
- **T6 — The closure** (open): a fresh reviewer with a clean machine follows the README from the published page
  (`gh attestation verify` for an archive and the image, a battle from each); M2's next fixture; the checkpoint.

Open, small: IPv6 behind compose was never tried on a machine with IPv6.

Exit: a stranger's machine runs the published archive and image, its origin verified by a command in the
README; an upgrade from it to the next release passes M2's test.

### The user's steps (T5; why each: the log, "M3 — The user's steps, and what each protects")

1. **Settings → Environments → New environment `release`**: "Required reviewers": you; "Prevent self-review" off;
   "Deployment branches and tags": selected, `master` only. No secrets.
2. **Settings → Rules → Rulesets → New tag ruleset**, `v*`: restrict creations, updates and deletions; bypass:
   repository admin.
3. **Settings → General → Releases → "Enable release immutability"** (SRV-Q44).
4. **Who can push**: Settings → Collaborators, and the apps and tokens with write access: only those you trust with a
   release.
5. **A dry run**: Actions → Release → Run workflow, `master`, version `0.1.0`, `publish` off. Look at the summary and the
   artifact `release`.
   **Before the next step**: decide when (SRV-Q47), the names (Q2, CLT-Q190) and the licence (SRV-Q43): a run with
   `publish` on stops at the last two. And **try the client on your Windows machine** (M4 T6), from the artifact
   `release`: GitHub's trial opens no window.
6. **The release's pull request** (an agent prepares it: `docs/08-work-process.md`, "Releases"): the day in
   `CHANGELOG.md`, the pins, `SECURITY.md`'s words (below; `plan` stops at "no releases yet"). CI green on `master`,
   then run it with `publish` on.
7. **Approve `publish`** (the run waits at it, "Review deployments"): before it, all is built and tried. Look at the
   **draft** (Releases; 9 files, the client's two first). To drop it: delete the draft, reject `image-version`, delete the
   version without a name in the package's settings.
8. The first time: your profile → Packages → `homm3-server` → Package settings: **Change visibility → Public**; "Manage
   Actions access": this repository's role from Admin to **Write**.
9. **Publish the draft** (it creates the tag), then **approve `image-version`** (it gives the image its version).
10. Verify a download with the README's commands ("Verifying a download"), the client's archive with the page's first.

`SECURITY.md`, the last sentence ("There are no releases yet …") becomes, if SRV-Q44's point 1 is (a):

> Fixes go to `master` and into a new release; only the newest release gets them, and until 1.0 a fix may come in a
> release that ends the games in progress (`CHANGELOG.md` says which do). A release's files and image can be verified
> (`crates/h3-server/README.md`, "Verifying a download"); one that fails the check is a security issue: report it.

**Review list for the checkpoint:**

1. `trusted_proxies` takes a network only when it is wholly private; another stops the start.
2. The image: `FROM scratch`, user 65532, no shell, the health check by `h3-server card`, no `latest`.
3. The compose example with Caddy; players over IPv6 count as one address unless the operator switches IPv6 on.
4. The release in two approvals (the draft, then the image's version), a draft and not a finished release.
5. The version guard: what a new `y` may not move; what it cannot see, a person reads in the changelog.
6. The pins renewed by hand with each release; the Windows archive cross-built on Linux.

## M4 — The clients (built; the user's machine open; the client lane's)

Scope: the package of decision 8 with the player's program, its asset tables, layouts, texts and packs; the
installation found and remembered; the player's files in the user's own folder; the `h3://` link registered on
request. How it works today: `clients/README.md`, "The player's program, its folders and its package".

- **T1 — The player's folder** (E28 M1 T1, built here): done 2026-12-22.
- **T2 — The program's own files**, found beside it or in the checkout, no build path in the binary: done 2026-12-22.
- **T3 — The installation**, found, asked once, remembered, only read: done 2026-12-22.
- **T4 — The `h3://` links**, registered for the user and taken back: done 2026-12-22; `open` answers "not yet" until
  E21 M2 and E28 M3.
- **T5 — The package** for Windows and Linux, its allow-list and its notices: done 2026-12-22.
- **T6 — The user's Windows machine** (open; the exit), with the game installed:
  1. Unpack the `.zip`, start `h3-client.exe` by a double click: the warning's words as in `README.txt`, the console, the
     game's window.
  2. The installation found without a word (GOG's key or folder); if not, `h3-client install "<folder>"`, and once more.
  3. A hot-seat battle played to its end, a save, a new start: the save in `%APPDATA%\homm3\games`, no file changed in
     the installation.
  4. `h3-client register-link`, a link clicked in a browser ("not yet" in a console), `unregister-link`.
  5. On a Linux desktop, if there is one: the window, the sound, a link from a browser (GNOME, KDE).
- **T7 — The release's client jobs**: done 2026-12-22 but for `release.yml`'s own first run (M3 T4): `package.yml` builds
  both packages and starts them on Windows and Linux without a window (green on GitHub), the page has them, the source
  archive holds their crates and SDL; `names.sh` stops a release while Q2 or CLT-Q190 is open.
- **The reviews**, two rounds, their ten and seven findings fixed: no write into an installation, whatever names the
  place (`writes.rs`; clippy bans a write around it). What that guard cannot know (a bind mount or a network share of a
  folder below an installation, folders that cannot be listed) is said at its head.

Exit: on the user's Windows machine, with their installation, the unpacked client starts, plays a hot-seat battle and
opens a portal's link (the last with E21 M2).

**Review list for the checkpoint** (the names: CLT-Q190):

1. A file in the working directory wins, for reading *and* writing, each name by itself; `games` only with a save of the
   client's in it; never in an installation.
2. The first start asks for the installation in the console, not in a window of its own.
3. `h3-client` alone in the package, the viewers left out; Linux from glibc 2.31 on, Wayland through Xwayland.
4. Windows warns of an unknown publisher (decision 8).
5. A player's folder that cannot be made stops the program, with the way out; it never writes beside itself instead.
6. `register-link` leaves another program's `h3://` links alone.

## Non-goals

- TLS in the server, certificates, a hosting service, a public server run by the project.
- Distribution packages (deb, rpm, winget), app stores, automatic updates, macOS builds (Q7).
- The proxy examples and the portal (E21), the client's screens and `open <link>` (E28).
- Saving games across engine versions (E16 "Later", with ADR-0004's save format).

## Dependencies: where E22 ends

- **E21** gives `web/dist/`, the operator's page and the proxy examples. `archive-server.sh` packs `web/dist/` as `web/`
  once it is there; the portal's place in the compose example is a comment in `compose.yaml` and `Caddyfile`.
  **Its M3 must let the operator's listener bind elsewhere than loopback by an explicit setting**, since a container's own
  loopback is out of the host's reach: in the container it binds every address, and compose publishes it as
  `127.0.0.1:<port>:<port>`, nothing else. Two things follow: it must not take "comes from loopback" for a proof (through
  docker's port the peer is the network's gateway), its operator keys are the only one; and it should not listen in the
  proxy's network, where Caddy could reach it: a second network for `h3-server` alone, and best a refusal of any peer in
  `trusted_proxies`. Nothing is built for it. Its operator keys' list is in the configuration, which `backup` copies.
- **E28** gives `open <link>` its work and the login; M4 only registers the program. Its M1 T1 is built (M4 T1).
- **Joining a server from `h3-client`** is E24 M8's (T7c to T7e, the TCP/IP path) and E28's (Online). Whoever takes
  `CLT-STUB-6` out of `docs/stubs.toml` is told by `packaging/tests/test_release.py` where the release says "cannot yet";
  the server README's introduction, "What your players need" and "The test programs that can join a server" by hand.
- **ADRs**: the draft `docs/lanes/server/adr-drafts/releases-and-engine-identity.md` (decisions 4 to 10, the engine's
  identity); ADR-0018 point 12 is what the code does since M1 T2.

## Risks

- **Every release before 1.0 ends the whole games in progress** when rules moved: decision 6.
- **A leaked key cannot be revoked** (`docs/06-security.md`): a backup is as secret as the server.
- **A release workflow is a target**: actions pinned by commit, the least rights, no long-lived secret, a person's
  approval; what these cannot guard: `docs/06-security.md`, "What is published".
- **aarch64**: the golden replays, the archive's and the image's trials pass there (2026-12-22); no speed was measured.
- **A first release whose client cannot join its server** disappoints whoever downloads both (SRV-Q47).
- **The harvested packs** hold facts and names of a trademarked game (ADR-0009, amendment 2).
- **A name chosen after the first release** strands the players' folders and registered links (CLT-Q190).

## Later (other epics)

Native TLS and signed game results (E16 "Later"); a Windows service; distribution packages; macOS.
