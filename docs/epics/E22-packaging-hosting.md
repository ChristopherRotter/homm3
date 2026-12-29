# E22 — Packaging and hosting

Status: **in progress** (refined 2026-12-21 with the user, SRV-Q42; built 2026-12-21/22 in one night,
in parallel; the user's answers to its questions 2026-12-22, SRV-Q43 to SRV-Q47, CLT-Q190). **M2 is
closed.** M1 waits for one start of the server on the user's Windows machine, M4 for the client's trial
there, M3 for the release. Every package was built and tried on GitHub (`package.yml`), and the release's
own workflow ran dry on `master` (2026-12-22, all 18 jobs); the user's answers are merged (#1787,
793741c8f). **Nothing is published, and the first release waits**: for the packaged client to join a
server (decision 13: built, `master` has it since 53e2e8ebc; tried from the packages without a window,
the user's hand test open). The project is called **HoMMage** (Q2, the user, 2026-12-28; decision 4), and
what a release holds is renamed. Full record, measurements and reasons: `E22-log.md`; closed milestones:
`E22-archive.md`.
Lanes: **server** (M1 to M3), **client** (M4). Builds on E16 (done). Neighbours: E21 (the web portal),
E28 (ranked play in the native client).

| Milestone | Built | Open |
|---|---|---|
| M1 — a server from an archive | T1 to T5, T6 but for the user's part; the checkpoint passed (SRV-Q45) | T6: the user's Windows start |
| M2 — backup, restore, upgrade | **closed** 2026-12-22 (SRV-Q46) | |
| M3 — the image and the first release | T1 to T3, T4's dry run | T4's refused run, T5 the user's release, T6 the closure |
| M4 — the clients | T1 to T5, T7, T8 | T6 the user's Windows machine, with the checkpoint; `open`'s work (E21 M2, E28 M3) |

## What the user does, in order

The release waits for the client's hand test on a server (2 and 3).

1. **Try the server's Windows archive once**, no game files needed (M1 T6): unpack the `.zip`, in its folder
   `hommage-server.exe example.toml`, wait for "listening on", Ctrl-C; once more, and close the window. It closes M1.
2. **Try the client's Windows package** on the machine with the game (M4 T6's five steps). Begun: it
   started on 2026-12-28, and a single game was played; what that found is M4 T8. The next package asks first.
3. **Play a game on a server with the packages**, two clients and the server's archive (M4 T6, step 6); then say whether
   decision 13 is met. E24's own hand test (the kits `m8a` and `m8-net`, its queue) looks at the same screens closer.
4. **The project's name**: chosen 2026-12-28, HoMMage (Q2), and in the code. What is left of it is yours whenever you
   like, before the release or after it: **the GitHub repository's name** (Settings → General → Repository name; GitHub
   forwards the old address). Tell an agent the same day: the addresses in the packages' texts, in the downloads' check
   and in `packaging/` follow it in one pull request. *Recommended* before the first release, or not until 1.0: a
   published release's texts and attestations name the repository as it was called then.
5. **GitHub's settings**, before the first release (M3, "The user's steps", 1 to 5); step 5 decides how the agents' pull
   requests to the release's files are approved, and can come earlier.
6. **The release itself**, after 2 to 5 (the same steps, 6 to 11).

The two Windows files: GitHub → Actions → the newest run of "Package" → Artifacts, `archive-x86_64-pc-windows-gnu` and
`client-x86_64-pc-windows-gnu` (kept 7 days). Both are also in the artifact `release` of the dry run, 51030264395 (kept
30 days), there under the old names (`homm3-…`, `h3-client.exe`, `h3-server.exe`).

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

4. **The project gets a name of its own before the first release** (the user, 2026-12-22), and it is
   **HoMMage**, "an unofficial rules engine for Heroes III" (the user, 2026-12-28, Q2: the criterion, the
   refused names, what is renamed and what stays). The line always stands with the name; `HoMMage` in texts,
   `hommage` in every identifier. The links' scheme, letters only, and the player's folder follow it (CLT-Q190).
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
   the `hommage://` link for the user, without administrator rights. Windows warns of an unknown
   publisher. Not chosen: an installer; a bought certificate.

Defaults of an agent's, 9 and 10 accepted by the user on 2026-12-22 (SRV-Q45, ADR-0033):

9. **A release is one commit for everything**: server, portal, clients. Before 1.0 a server greets
   only its own protocol version (v107 on 2026-12-04, v150 on 2026-12-21), so parts of two releases
   do not play together. Below 1.0 versions are `0.x.y`, `x` raised whenever protocol, journals or rules
   changed; from 1.0 on they follow SemVer (the user's addition).
10. **Linux binaries are static (musl)**, so one file runs on any distribution and in a small
    image (the server's; the client needs glibc, M4), at about 1.3 times glibc's processor time per
    command over a socket. The fallback stays glibc of an old distribution.
11. **On Windows the server is a console program.** No Windows service: that needs code for the
    service manager and a tester. Who needs one runs the image.
12. **`packaging/`** at the root holds the units, the container file, the examples and the scripts;
    the server lane's, but for `packaging/client/`.

The user, 2026-12-22 (`docs/lanes/server/QUESTIONS-ANSWERED.md`):

13. **The first release waits until the packaged client can join a server** (SRV-Q47): E24 M8 T7c to T7e or E28,
    whichever comes first. Not chosen: both now with the limit stated; a server alone. **Since 53e2e8ebc**
    (2026-12-22, E24 M8 T7c to T7e, T8b) `master` has it for whole games by TCP/IP, without an account. Whether that
    meets the condition is the user's to say, after the hand test (M4 T6, step 6).
14. **The programs are passed on under GPL version 3, the source stays GPL-2.0-or-later** (SRV-Q43, ADR-0009),
    for one Apache-2.0-only file in graviola. Not chosen: leaving the post-quantum key exchange out.
15. **Only the newest release gets fixes; published releases are immutable; what changes `.github/workflows/` or
    `packaging/` needs the user's approval** (SRV-Q44).

An agent's, 2026-12-28, with the name:

16. **The programs are called `hommage` and `hommage-server` in the packages and the image alone**
    (*provisional*): cargo's names stay `h3-client` and `h3-server`; `archive-client.sh` and
    `archive-server.sh` name the file as they pack it, and the image takes the archive's. What a program
    prints of itself (usage, `--version`, errors, the command of a registered link) is **its own
    file's name** (`program()` in both `version.rs`), so a text fits the file it came from, in a package as in
    a checkout, and stands once. Not chosen: renaming cargo's `[[bin]]`: about fifteen scripts of the map
    client's kits, the capture harness and every lane's docs call `target/release/h3-client` and `h3-server`,
    and a player or host sees none of it; two texts by a build flag: a second thing that can be wrong.

## What is known (2026-12-22, protocol v158)

**There is** (each with its docs; the older parts were read in the code at the refinement):

- `hommage-server <config.toml>` (in a checkout `h3-server`, decision 16), `check`, `backup`, `restore`,
  `rebind`, `card`, `list-key`, `sign-list`, `record`, `--version` (`main.rs`). Relative paths count from the configuration's directory, so a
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

- **The rest of a server in the client**: `hommage` opens, joins and plays whole games on the players' maps by
  Multiplayer, TCP/IP (`[network] server` in `settings.toml`, or Search). Not Online, accounts, ladders (`CLT-STUB-6`,
  E28), battles by themselves, a server's own maps, TCP/IP from Load Game, a random map (`MCL-STUB-50`). A server with
  `anonymous = false` is closed to it. The release's page, the changelog, the package's `README.txt` and the server's
  README say so. A Host the server refuses only leads back to the menu, the reason on the console (the map-client
  lane's inbox).
- **A release**: no tag, no published file, no image; `release.yml` ran dry only (M3 T4).
- **A person's look on Windows**, at the server (M1 T6) and at the client (M4 T6), and on a Linux desktop:
  so far GitHub's Windows started both, without a window.
- **For an operator**: no command to list, ban, delete or rename an account, no invitation or approval, no
  metrics, no connection or login in the log (the README says so; the server lane's inbox).
- **The operator's listener** for a container (E21 M3; "Dependencies" below) and the portal's files.
- **What a `hommage://` link does** (E21 M2, E28 M3).

## M1 — A server from an archive (built, the checkpoint passed; one start on Windows open)

Scope: the Linux and Windows archives, built by a script and tried in CI, not yet published. All of it
runs on synthetic packs in the sandbox, but for T6's Windows look.

- **T1 — The build**: done 2026-12-22 (`packaging/build-server.sh` for three targets, `h3-server
  --version`; static musl measured and kept; ADR-0033).
- **T2 — The operator's commands**: done 2026-12-22 (`engine.rs`: the identity compared, ADR-0018 point
  12; `h3-server check`, exit 0, 1 or 3; SIGTERM prompt, SIGINT drains).
- **T3 — The archive's content**: done 2026-12-22 (`packaging/archive-server.sh`, a real host's
  `server.toml`, the allow-list `test-archive.py`; BAT-GEO-004 fixed on the way).
- **T4 — The licence duties**: done 2026-12-22 (`packaging/notices.py`, `source.py`); decision 14 since.
- **T5 — The service unit and the trial**: done 2026-12-22 (`hommage-server.service`, `try-archive.sh`,
  `.github/workflows/package.yml`, `check-packaging`; tried on GitHub's x86_64 and aarch64 Linux and Windows, by
  a temporary `push` trigger removed before the merge). After the merge it runs weekly and by hand.
- **T6 — The closure** (open). Done: the server review's eleven findings fixed; two fresh agents, one after the
  other, ran a server from the archive and the README alone, their 11 and 12 findings fixed (exit code 78, the
  unit's limits, the addresses checked, the page in an operator's order); the page's service commands run on
  GitHub's systemd (`try-service.sh`); the checkpoint passed (2026-12-22, SRV-Q45). Open: the user starts the
  Windows archive once (above).

Exit: from a clean checkout one command makes each archive (done); unpacked in an empty directory with no
toolchain it serves a battle (done on all three: GitHub's x86_64, aarch64 and Windows machines);
`check` names a game a changed build would void, by a test (done); every linked dependency has its notice
(done).

**Review list of the checkpoint**, passed 2026-12-22 as built (the choices with options: SRV-Q45):

1. What the stop's signals mean, and `check`'s exit code 3; `check` always re-runs the journals, no quick
   mode; a pre-release has its release's identity.
2. The shipped `server.toml`: `[[host_rules]]` on, three offers, the ladder `arena` on `strict-fixed` with a
   bot; the four invented scenarios.
3. The service: a static user, `/opt/hommage-server`, `/var/lib/hommage-server`, no `check` before a start; a refused
   configuration (exit code 78) stays down until it is repaired, a crash loop ends after ten starts.
4. The static build's cost, nothing added; symbol names kept in the program (8 MB on disk, 1 MB of the
   download).
5. The ADR draft: ADR-0033 now.
6. A paused game past a lowered `commands_per_game` is void at the start, no longer at its resume.
7. The weekly trial (18 minutes, well over an hour of runners), nobody waiting for it.
8. A `public_url` nobody could dial stops the start; one spelled unusually, or that `bind` does not answer, is only
   noted.
9. `hommage-server card` prints lines for a person; the signed card is `card --signed`.

## M2 — Backup, restore, upgrade (closed 2026-12-22)

Closed with its checkpoint (SRV-Q46: as built); scope, tasks, exit and review list: `E22-archive.md`; the
record: `E22-log.md`. What stays to do with each release: a data directory of its own becomes the upgrade
test's next fixture (`docs/08-work-process.md`, "Releases", step 6).

## M3 — The image and the first release (built; nothing published)

Scope: the static binary as an image for both Linux architectures, a compose example with Caddy, and the
release by a workflow the user approves (decision 7). No agent publishes.

- **T1 — Networks in `trusted_proxies`**: done 2026-12-22 (private ranges only).
- **T2 — The image and the compose example**: done 2026-12-22 (`packaging/image/`; stop, backup, restore and
  upgrade tried in docker; both architectures' image run on GitHub).
- **T3 — The release workflow, the version guard, the source archive, the changelog**: done 2026-12-22 as far
  as it can be before the merge, and reviewed twice (`release.yml`, `packaging/release/`).
- **T4 — The dry run on GitHub** (half done): `release.yml` with `publish` off ran on `master` on 2026-12-22
  (51030264395, be586d2), all 18 jobs green at the first try, nothing published (the log, "M3 T4"). **Open:** once
  with `publish` on while the environment `release` does not exist: `plan` must stop it. A run with `publish` on is
  the user's to start or to ask for.
- **T5 — The first release** (open; the user's steps, below).
- **T6 — The closure** (open): a fresh reviewer with a clean machine follows the README from the published page
  (`gh attestation verify` for an archive and the image, a battle from each); M2's next fixture; the checkpoint.

Open, small: IPv6 behind compose was never tried on a machine with IPv6.

Exit: a stranger's machine runs the published archive and image, its origin verified by a command in the
README; an upgrade from it to the next release passes M2's test.

### The user's steps (T5; why each: the log, "M3 — The user's steps, and what each protects")

1. **Settings → Environments → New environment `release`**: "Required reviewers": you; "Prevent self-review" off;
   "Deployment branches and tags": selected, `master` only. No secrets. (T4's refused run comes before this step.)
2. **Settings → Rules → Rulesets → New tag ruleset**, `v*`: restrict creations, updates and deletions; bypass:
   repository admin.
3. **Settings → General → Releases → "Enable release immutability"** (SRV-Q44).
4. **Who can push**: Settings → Collaborators, and the apps and tokens with write access: only those you trust with a
   release.
5. **Your approval for the release's files** (SRV-Q44): Settings → Rules → Rulesets → the ruleset of `master` → "Require
   a pull request before merging" → **"Require review from Code Owners"**. "Required approvals" stays 0: a higher number
   asks for every pull request. First read the next paragraph and choose.
6. **The release's pull request** (an agent prepares it: `docs/08-work-process.md`, "Releases"): the day in
   `CHANGELOG.md`, the pins, `SECURITY.md`'s words (below; `plan` stops at "no releases yet"). It needs what the release
   waits for: the client joins a server (decision 13), the client tried on your
   Windows machine (M4 T6; GitHub's trial opens no window).
7. **A dry run** of its merge, once CI is green on `master`: Actions → Release → Run workflow, `master`, the version,
   `publish` off. Look at the summary and the artifact `release`. (Once done, 2026-12-22, for the workflow's own sake.)
   Then the same with `publish` on.
8. **Approve `publish`** (the run waits at it, "Review deployments"): before it, all is built and tried. Look at the
   **draft** (Releases; 9 files, the client's two first). To drop it: delete the draft, reject `image-version`, delete the
   version without a name in the package's settings.
9. The first time: your profile → Packages → `hommage-server` → Package settings: **Change visibility → Public**; "Manage
   Actions access": this repository's role from Admin to **Write**.
10. **Publish the draft** (it creates the tag), then **approve `image-version`** (it gives the image its version).
11. Verify a download with the README's commands ("Verifying a download"), the client's archive with the page's first.

**What step 5 does.** `.github/CODEOWNERS` names you for `.github/workflows/`, `packaging/` and itself. With the switch
on, a pull request that changes one of them merges only with your approval; every other merges as before. Until it is on,
the file only makes GitHub ask you for a review, and what keeps the agents from merging is their own rule
(`docs/08-work-process.md`, "Releases"). **But GitHub lets nobody approve a pull request of their own, and the agents
open theirs through your account**: with the switch alone, no such pull request could merge, theirs or yours. One of two
goes with it:

- **An account of its own for the agents** (*recommended*), with the role Write: their pull requests then come from it,
  you approve them, and only you can. How the agents' sessions are given such an account was not looked into.
- **A bypass for you**: the ruleset's "Bypass list", "Repository admin", "For pull requests only". You then merge past
  the rule with one more click. So can whoever acts through your account, the agents' sessions included: it reminds,
  it does not lock.

Written from memory, since GitHub's documentation cannot be opened from the sandbox. **Not sure**: that the switch counts while
"Required approvals" is 0 (I believe it does; the first pull request that touches `packaging/` must say "Code owner
review required", else tell an agent), and that nobody is asked for a review when the author is the only owner.

`SECURITY.md`, the last sentence ("There are no releases yet …") becomes, with the first release (SRV-Q44: the newest only):

> Fixes go to `master` and into a new release; only the newest release gets them, and until 1.0 a fix may come in a
> release that ends the games in progress (`CHANGELOG.md` says which do). A release's files and image can be verified
> (`crates/h3-server/README.md`, "Verifying a download"); one that fails the check is a security issue: report it.

**Review list for the checkpoint:**

1. `trusted_proxies` takes a network only when it is wholly private; another stops the start.
2. The image: `FROM scratch`, user 65532, no shell, the health check by `hommage-server card`, no `latest`.
3. The compose example with Caddy; players over IPv6 count as one address unless the operator switches IPv6 on.
4. The release in two approvals (the draft, then the image's version), a draft and not a finished release.
5. The version guard: what a new `y` may not move; what it cannot see, a person reads in the changelog.
6. The pins renewed by hand with each release; the Windows archive cross-built on Linux.

## M4 — The clients (built; the user's machine open; the client lane's)

Scope: the package of decision 8 with the player's program, its asset tables, layouts, texts and packs; the
installation found, asked for, copied and remembered; the player's files in the install, the secret ones in the
user's own folder; the `hommage://` link registered on request. How it works today: `clients/README.md`, "The player's
program, its folders and its package".

- **T1 — The player's folder** (E28 M1 T1, built here): done 2026-12-22; since T8 an install's own folder comes first.
- **T2 — The program's own files**, found beside it or in the checkout, no build path in the binary: done 2026-12-22.
- **T3 — The installation**, found, asked once, remembered, only read: done 2026-12-22.
- **T4 — The `hommage://` links**, registered for the user and taken back: done 2026-12-22; `open` answers "not yet" until
  E21 M2 and E28 M3.
- **T5 — The package** for Windows and Linux, its allow-list and its notices: done 2026-12-22.
- **T6 — The user's Windows machine** (open; the exit), with the game installed:
  1. Unpack the `.zip`, start `hommage.exe` by a double click: the warning's words as in `README.txt`, the console, the
     game's window.
     (Started on 2026-12-28, before T8.)
  2. The three questions (T8): "New install", the installation found (GOG's key or folder) or chosen, "Copy"; at the next
     start none of them. Then the same package's next version, unpacked beside it: "Update".
     **Is GOG's registry number right?** The client looks under 1207658787, a number from GOG's shop never seen on a
     machine (CLT-Q190, point 3). In a terminal `reg query HKLM\SOFTWARE\WOW6432Node\GOG.com\Games /s /f Heroes`: the
     key's last part is the number. If it is another, tell an agent: one line of `install.rs`. The default folders
     and the first start's question work without it.
  3. A hot-seat battle played to its end, a save, a new start: the save in `saves` in the program's folder, no file
     changed in the installation.
  4. `hommage register-link`, a link clicked in a browser ("not yet" in a console), `unregister-link`.
  5. On a Linux desktop, if there is one: the window, the sound, a link from a browser (GNOME, KDE).
  6. **A game on a server** (decision 13): the server's archive on one machine, its `server.toml` as the README's "At
     home" says; on two machines (or twice on one, with `H3_PLAYER_DIR` naming another folder for the second) the
     client with `[network] server` in `settings.toml`: Host with a map of the installation, Join, Begin, a few days with
     a battle; one client closed and brought back by `README.txt`'s line; Save, and the return to that game.
- **T7 — The release's client jobs**: done 2026-12-22, `release.yml`'s own first run (M3 T4) with them: `package.yml` builds
  both packages and starts them on Windows and Linux without a window (green on GitHub), the page has them, the source
  archive holds their crates and SDL; `names.sh` stops a release while the names a client leaves are open (Q2, CLT-Q190:
  both answered).
- **T8 — The first start asks; the copy; the update; settings and saves in the install**: done 2026-12-28, after the
  user's first start of the Windows package (the log, "M4 T8"). The user's words, and what they decided:
  - "it did not ask me for my installation path, nor did it offer to copy the assets into the local directory
    (preventing accidental manipulation or deletion in the future)": the questions, before the game's window.
  - "Take the copy to the local folder, so players see where their stuff is. It should also ask, as the first question,
    whether to patch an existing, older version or if it should make a new install instead": the copy is `game` in the
    program's own folder; the older version is one of this program, never of the original (*provisional reading*).
  - "Settings and saves should also live in the install dir": this **replaces T1's rule** (E28 M1 T1: all of the player's
    files in the user's own folder) for an install. What is secret stays there: the accounts' keys, the pinned
    servers' keys, the seats' tokens, and the saves of servers' games, each of which holds its key. Two users of one
    computer who share an install share its saves.
- **The reviews**, two rounds, their ten and seven findings fixed: no write into an installation, whatever names the
  place (`writes.rs`; clippy bans a write around it). What that guard cannot know (a bind mount or a network share of a
  folder below an installation, folders that cannot be listed) is said at its head.

Exit: on the user's Windows machine, with their installation, the unpacked client starts, plays a hot-seat battle and
opens a portal's link (the last with E21 M2).

**Review list for the checkpoint** (the names: decision 4):

1. A file in the working directory wins, for reading *and* writing, each name by itself; `games` only with a save of the
   client's in it; never in an installation.
2. The first start's questions (T8), in the system's dialogs, else in the console: their words (English), their order,
   and that a start without a terminal asks nothing (so none from a Linux desktop's icon).
3. `hommage` (`h3-client`) alone in the package, the viewers left out; Linux from glibc 2.31 on, Wayland through Xwayland.
4. Windows warns of an unknown publisher (decision 8).
5. A user's own folder that cannot be made stops the program, with the way out; what is secret is never written beside it
   instead.
6. `register-link` leaves another program's `hommage://` links alone.
7. The names in an install (T8): `game`, `saves`, `FILES.txt`, `install.txt`; `installs.txt` in the user's own folder.
8. "Older version" is an older install of this program; the original's folder is refused as one. The packages before
   `FILES.txt` cannot be updated: a new install.
9. The saves of servers' games stay in the user's own folder (`games`), apart from the others in `saves`: each holds a key.
10. The update asks before an equal or a newer version is replaced, and refuses another system's.
11. A copy is made anew, not completed, when a later version reads more files; its files are read-only.
12. Free space is tested before a copy on Windows; elsewhere a full disk ends it with nothing left.
13. Settings, keys, scores and this machine's saves in the user's own folder are copied into an install when it is set
    up, once, and stay there too; the former folder name `homm3` is not looked for.
14. A copy that lost a file is not mended: the player is told to move maps of their own out and delete it.
15. A program's own folder that is not whole stops the start; "Go on" with one that cannot be written is asked once.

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
- **Joining a server from the packaged client**: the TCP/IP path is E24 M8's, built (53e2e8ebc); Online and accounts are E28's.
  Whoever builds one of the two is told by `packaging/tests/test_release.py` which of the release's texts still say it is
  missing: it reads `CLT-STUB-6`'s reason in `docs/stubs.toml` and the client's commands. By hand: the server README's
  "What your players need" (its list), "Accounts" and "The test programs", and `anonymous` in `packaging/server/server.toml`.
- **ADRs**: ADR-0033 (releases, their numbers, the engine's identity), ADR-0009 (decision 14); ADR-0018 point 12 is what
  the code does since M1 T2.

## Risks

- **Every release before 1.0 ends the whole games in progress** when rules moved: decision 6.
- **A leaked key cannot be revoked** (`docs/06-security.md`): a backup is as secret as the server.
- **A release workflow is a target**: actions pinned by commit, the least rights, no long-lived secret, a person's
  approval; what these cannot guard: `docs/06-security.md`, "What is published".
- **aarch64**: the golden replays, the archive's and the image's trials pass there (2026-12-22); no speed was measured.
- **The harvested packs** hold facts and names of a trademarked game (ADR-0009, amendment 2).
- **The name stands close to the original's trademark** (Q2: told to the user, no legal assurance). A name that had to go
  after a release would strand its players' folders and links and rename every host's service; so the line "an unofficial
  rules engine for Heroes III" stands with it everywhere, and nothing says or looks as if the owner endorsed it.

## Later (other epics)

**Of the name** (Q2; none stops the release): the GitHub repository (the user's own step, above); the crates' prefix
`h3-`, cargo's package and program names; the environment variables (`H3_INSTALL` and `H3_PLAYER_DIR` stand in the
player's `README.txt`); what is on the wire or in a file (the greeting's and the card's `h3-server <version>`, the hello's
`h3-client`, the heads of logs, backups and saves: the log, "The name").

Native TLS and signed game results (E16 "Later"); a Windows service; distribution packages; macOS. Before 1.0: a greeting
under which a protocol that only added goes on with the last one's clients (ADR-0033, "Consequences").
