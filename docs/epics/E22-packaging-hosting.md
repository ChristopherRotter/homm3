# E22 — Packaging and hosting

Status: **refined** (2026-12-21, with the user, SRV-Q42); M1 refined, M2 to M4 sketched; not
started. Lanes: **server** (M1 to M3), **client** (M4), with small `shared/` pull requests for
`.github/` and `lanes.toml`. Builds on E16 (done). Neighbours: E21 (the web portal), E28 (ranked
play in the native client).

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
    image. If T1's trial fails, glibc of an old distribution instead.
11. **On Windows the server is a console program.** No Windows service: that needs code for the
    service manager and a tester. Who needs one runs the image.
12. **`packaging/`** at the root holds the units, the container file, the examples and the scripts;
    the server lane's, but for `packaging/client/`.

## What is known (read in the code, 2026-12-21, protocol v150)

**There is:**

- `h3-server <config.toml>`, and `rebind`, `card`, `list-key`, `sign-list`, `record` (`main.rs`).
  Relative paths count from the configuration's directory (`config.rs`), so a package can be moved.
- **At run time** the server reads its configuration, the packs directory, and the scenarios and
  maps the configuration names. The shipped maps' hashes are compiled in (`shipped.rs`). All of
  `packs/` is about 1.7 MB of TOML. No original file is needed, unless a `[[map]]` names one.
- **The data directory**: `server.key`, `players.log`, `ladders/<id>.log`, `games/` and `whole/`
  (journals), `maps/` (hosts' maps), `replays/`, `void/`, `lists/`, `next-game`, `lock`. Owner-only
  on Unix; on Windows it has the folder's own rights. Each journal and log line is synced before it
  counts, so a kill loses nothing accepted.
- **Signals**: the first SIGINT or SIGTERM drains, the second stops. The drain waits for battles,
  not for whole games (`Running::drained`). Windows knows Ctrl-C only.
- **CI** builds and tests on `ubuntu-24.04` alone; a Windows job passed once (2026-10-06) and is
  off for its time. No tag, no release, no aarch64 build exists. Clients are cross-compiled to
  Windows by hand (`clients/README.md`), SDL 3 linked statically (ADR-0024).

**It lacks:**

- **A version one can tell.** Every build says `0.1.0`; no `--version` (it would be read as a
  configuration's path); no commit anywhere.
- **A start without a checkout.** `server.example.toml` points into the repository; there is no
  configuration for a real host, and no check of one without starting.
- **A prompt stop.** `systemctl stop` and `docker stop` send one SIGTERM, which drains: with a
  battle running they wait (90 s and 10 s by default) and then kill, and no player hears `Goodbye`.
- **A backup.** Nothing copies a running server's data in a safe order. The README calls the key the
  directory's one secret, but the open games' journals hold seeds and seat tokens too.
- **A safe upgrade.** A journal is void when a format, state-hash version or content hash differs;
  the engine's version is written but not compared (`ReplayHeader::check`, "informational"),
  although ADR-0018 point 12 says a changed engine voids. So a build with a changed rule and no
  bump re-runs an old game by new rules; only the state hashes (every 25 commands, 250 in a whole
  game) may notice. Nothing tells the operator beforehand which games a new build would void.
- **A way back.** `players.log` and the ladders' logs carry no format version, and a line an older
  build does not know stops its start.
- **What a container needs**: `trusted_proxies` takes single addresses, no network, while a proxy
  beside the server gets a changing one; the operator's listener on a container's own loopback is
  out of reach from the host; the peers' TLS client needs the system's root certificates.
- **Notices.** Nothing collects the dependencies' licence texts, the Rust library's and musl's.

## M1 — A server from an archive (refined)

Scope: the Linux and Windows archives, built by a script and tried in CI, not yet published. All of
it runs on synthetic packs in the sandbox, but for T5's Windows look.

- **T1 — The build** (first a `shared/` pull request: `packaging/` in `lanes.toml`): one script
  that builds the server for a target from a clean checkout: x86_64 and aarch64 Linux (musl), x86_64
  Windows. Tried and measured: the static build against today's (the bench workload; musl's
  allocator is slow with many threads), a peer's `wss://` fetch in it. `h3-server --version` and the
  start's log line name the version, the commit, the protocol and the journal formats.
- **T2 — The operator's commands** (`h3-server`): `check <config>` reads the configuration, packs,
  offers and data directory without changing anything, and lists each open game as kept or void,
  with the reason; **the engine's identity compared** when a journal is restored, as ADR-0018 point
  12 asks: another `0.x` voids, another `y` does not (decision 9); one signal that stops promptly
  with `Goodbye`, the drain staying for who asks (the signals are provisional: settle them here and
  in the README).
- **T3 — The archive's content**: the binary, the packs (decision 5), a commented `server.toml` for
  a real host on relative paths, the synthetic example, the README's operator part, `LICENSE`, the
  notices, and where the source of this very commit is. `web/dist/` with the operator's page once
  E21's M1 is there; the script skips it until then, saying so. A test lists the archive and fails
  on anything unexpected (no `original-data/`, no `.h3m`).
- **T4 — The licence duties** (GPL version 2, section 3): the notices generated from the
  dependencies a target really links, the source beside each binary, the lockfile with it. The tool
  is one for the build only, reviewed by hand (ADR-0009 point 3).
- **T5 — The service unit and the trial**: a systemd unit (own user, only the data directory
  writable, restart on failure, the stop of T2); a CI job (a `shared/` pull request, on demand and
  weekly, not per push) that builds the three archives on GitHub's x86_64, aarch64 and Windows
  runners, unpacks each elsewhere, starts the server and plays a battle with the headless client;
  the golden replays once on aarch64.
- **T6 — The closure**: a fresh reviewer agent follows the README on a clean machine; the user
  starts the Windows archive once on their computer (no game files needed); the checkpoint, M2
  refined.

Exit: from a clean checkout one command makes each archive; unpacked in an empty directory with no
toolchain it serves a battle; `check` names a game a changed build would void, by a test; every
linked dependency has its notice.

## M2 — Backup, restore, upgrade (sketched)

- `h3-server backup <config> <directory>`, on a running server: files in an order that is safe to
  restore (journals, replays, ladders, accounts, `next-game` last), owner-only, with the key, the
  configuration and a manifest of versions and hashes. `restore` into an empty directory only,
  checked. A directory, not an archive format: packing, encrypting and sending it away are the
  operator's tools'. Written down: two servers must never run on one key, and a restored older copy
  takes back ratings and accounts made since.
- The upgrade as a page and a test: `check` with the new build, drain, stop, backup, start; back
  again only by restoring the backup. A format version for the player and ladder logs, and the rule
  that a newer server always reads an older one's.
- Exit: CI upgrades a data directory written by the last release, and restores a backup taken while
  battles run; the ratings, accounts and key are the same.

## M3 — The image and the first release (sketched)

- **The image**: the static binary, root certificates, no shell, a user of its own, data on a
  volume, for both Linux architectures; a compose example with Caddy, the portal and a fixed proxy
  address (or networks in `trusted_proxies`). The operator's listener binds inside the container by
  an explicit setting and is published on the host's loopback only (`127.0.0.1:…`).
- **The release workflow** (decision 7), `SECURITY.md`'s "no releases yet", the changelog, a dry
  run first.
- **The user's steps**: approve the first release, protect the release environment and the tags,
  make the image public. No agent publishes.
- Exit: a stranger's machine runs the published archive and image, its origin verified by a command
  in the README; an upgrade from it to the next release passes M2's test.

## M4 — The clients (sketched; the client lane's)

- The package of decision 8 with the client, its asset tables, layouts, texts and packs. To build
  before it: a client that finds the installation without `H3_INSTALL` (asked once, remembered);
  saves, scores, keys and accounts in the user's own folder, not the working directory (today
  `scores.toml`, `games/`, `accounts.txt`); no build path in the binary (`assets.rs`).
- **The `h3://` link**: registered for the user on request, and removed again; the name is Q2's.
  It starts the client's `open <link>` (E21 M2, E28), the address passed as one argument.
- Exit: on the user's Windows machine, with their installation, the unpacked client starts, plays a
  hot-seat battle and opens a portal's link.

## Non-goals

- TLS in the server, certificates, a hosting service, a public server run by the project.
- Distribution packages (deb, rpm, winget), app stores, automatic updates, macOS builds (Q7).
- The proxy examples and the portal (E21), the client's screens and `open <link>` (E28).
- Saving games across engine versions (E16 "Later", with ADR-0004's save format).

## Dependencies: where E22 ends

- **E21** gives `web/dist/`, the operator's page and the proxy examples; M1 and M2 do not wait for
  it. Its M3 must let the operator's listener bind elsewhere than loopback by an explicit setting
  (the image); its operator keys' list is in the configuration, which `backup` copies.
- **E28** gives `open <link>` and the login; M4 only registers the program.
- **ADRs**: T2 brings the code to ADR-0018 point 12. A short ADR draft in the server lane, at T1:
  the releases (decisions 4 to 9) and what "engine identity" means (`0.x`).

## Risks

- **Every release before 1.0 ends the whole games in progress** when rules moved: decision 6.
- **A leaked key cannot be revoked** (`docs/06-security.md`): a backup is as secret as the server.
- **A release workflow is a target**: actions pinned by commit, the least rights, no long-lived
  secret, a person's approval.
- **aarch64 is untried**: determinism (golden replays) must pass there before it is offered.
- **The harvested packs** hold facts and names of a trademarked game (ADR-0009, amendment 2).

## Later (other epics)

Native TLS and signed game results (E16 "Later"); a Windows service; distribution packages; macOS.
