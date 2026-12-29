# E22 — log (packaging and hosting)

What was built, measured and decided, task by task; the epic (`E22-packaging-hosting.md`) has a line
for each. Grep a task (`## M1 T4`); never read it whole.

**How it was built** (2026-12-21 and 22, the user's request: as much of E22 as possible, in parallel).
M1's T1 to T5, M2, M3's T1 to T3 and M4's T1 to T5 in one night, each by a worker of its own in a
worktree, cut from `master`'s b86ddf6 (protocol v151) and merged into `claude/adoring-clarke-bi2fzu`;
then fresh reviewers (the server's commands, the release and the client twice each) and two strangers with
the archive alone, their findings fixed (M1 T6, "The reviews"), and the clients in the release (M4 T7).
No step on the wire, no journal format raised. **Nothing is published.** Every choice called *provisional* below was an agent's; the user
answered E22's questions on 2026-12-22 and passed M1's and M2's checkpoints ("The user's answers", at the
end), so what still is open to change is in M3's and M4's review lists.

## M1 T1 — The build, the version, the static program measured

Commits 8379950, 07a2ee4, 4a5804c, 2c24230, 9bd6c3a.

- **Lanes**: `packaging/` the server lane's, `packaging/client/` the client lane's (`lanes.toml`,
  `08-work-process.md`); `CHANGELOG.md` shared.
- **`packaging/build-server.sh <target> [--out DIR]`**: the workspace's release profile, `--locked`,
  for `x86_64-` and `aarch64-unknown-linux-musl` and `x86_64-pc-windows-gnu`. The Linux targets link
  with the toolchain's own `rust-lld` and Rust's bundled musl, so no cross compiler is needed (no
  dependency compiles C); Windows with mingw-w64's gcc. `--remap-path-prefix` for the checkout and
  `CARGO_HOME` (`/homm3`, `/cargo`); the script greps the binary for both and fails on a hit; the
  caller's `RUSTFLAGS` are dropped; Windows without the linker's time stamp. Each missing tool stops
  it with the command that installs it. The file's path is its only standard output.
- **The version**: `h3_server::version()`, one line for `--version` and for the start's log:
  `h3-server 0.1.0 (commit <40 hex>[-dirty], protocol 151, battle journal 8, game journal 2)`. The
  commit comes in by `H3_BUILD_COMMIT` and `option_env!`: no `build.rs`, a commit rebuilds nothing in
  a plain `cargo build` (which says `unknown`). The script asks git where there is a `.git`, else
  takes the caller's `H3_BUILD_COMMIT`, else `unknown`; a `.git` that git cannot read (a worktree
  copied into a container) stops it. Untracked files do not make it `-dirty`. The wire's
  `server_name()` and the card are unchanged.
- **The three programs** (at 2c24230):

  | Target | Size | gzip -9 | Proof |
  |---|---|---|---|
  | x86_64 Linux | 35.7 MB | 10.8 MB | static-pie, no NEEDED, no INTERP; runs alone in a chroot |
  | aarch64 Linux | 33.8 MB | 10.4 MB | static (not PIE: rustc's target), no NEEDED; under qemu `--version`, `check`, two battles served to a headless client, a `wss://` fetch |
  | x86_64 Windows | 42.9 MB | 11.8 MB | a console program; imports KERNEL32, ntdll, msvcrt, ws2_32, crypt32, bcryptprimitives and api-ms-win-core-synch only; ASLR and NX on |

  Not stripped of symbol names (debug information is): stripping saves 8 MB on disk but 1 MB of the
  download, and a backtrace in a bug report keeps its names. No `/root/` or `/home/` in any of them.
- **One commit, the same file**: 2c24230 built in the worktree and from its `git archive` elsewhere
  without `.git`: bit-identical (sha256 619c1727…). One machine, one toolchain; Windows and aarch64
  were not compared.
- **`wss://` in the static program**: a peer behind a TLS endpoint with a trial root's certificate,
  fetched with `SSL_CERT_FILE` naming the root, and in a bare chroot with the root as
  `/etc/ssl/certs/ca-certificates.crt` and an empty environment; refused (`UnknownIssuer`) with the
  machine's roots; without any root the log says so and the fetch fails. It looks where the
  distributions keep them (openssl-probe's list): an image needs `ca-certificates`' one file.
- **Static against glibc** (Xeon 2.1 GHz, 4 CPUs shared with other builds, so the least of three or
  more runs; processor time is the reliable column; `h3-server-bench --threads` is new):

  | Workload | glibc | musl | |
  |---|---|---|---|
  | session core, instructions in `serve_frame` (20 battles) | 341 M | 348 M | +2 % |
  | session core, 320 battles on 1 thread: CPU | 0.74 s | 1.64 s | 2.2 x |
  | the same on 4 threads: wall / CPU | 1.10 / 0.87 s | 2.25 / 1.74 s | 2.0 x |
  | the same on 16 threads: wall / CPU | 0.99 / 0.88 s | 2.37 / 1.78 s | 2.4 / 2.0 x |
  | a server, 64 battles at once over sockets, CPU per 1000 commands | 293 ms | 380 ms | 1.3 x |
  | its peak memory | 91 MiB | 63 MiB | |
  | a restart: a 112-day whole game of 111 000 commands read and re-run | 0.09 s | 0.13 s | 1.4 x |

  Why, by trial builds outside the repository (320 battles on 1 / 16 threads, CPU): musl's x86_64
  `memcpy` (`rep movsq`, slow to start for the many short copies) is most of it, its allocator the
  rest (it maps and unmaps large buffers, and has one lock for all threads):

  | | 1 thread | 16 threads | Cost |
  |---|---|---|---|
  | musl | 1.64 s | 1.78 s | |
  | musl, a plain SSE2 `memcpy` | 0.96 s | 1.14 s | about 60 lines of unsafe code of our own |
  | musl, mimalloc | 1.34 s | 1.58 s | MIT, about 10 000 lines of C: a C compiler per target |
  | musl, both | 0.79 s | 0.88 s | |
  | glibc | 0.74 s | 0.88 s | |

  **Decided** (*provisional*): static musl stays, nothing added. A command costs 0.4 ms of a
  processor over a socket, a core carries about 2 600 a second, a person sends one every few seconds.
  If it ever matters, in this order: the `memcpy` (with `memmove`, whose code musl's shares; no
  dependency), mimalloc (heavy: the user's), glibc of an old distribution (decision 10's fallback; the
  image then needs a C library). A fully static glibc is no option: peers' names are looked up through
  its loadable modules. aarch64's musl has another `memcpy`, not measured (only qemu here).
- **The ADR draft** (`docs/adr/0033-releases-and-engine-identity.md` since its acceptance): the releases, what
  raises `x`, the identity as `engine.rs` has it, the options left out.
- **Tests**: the musl target 232 + 2 passed (the TLS test among them, at 014c9c2); glibc 232 + 2 at
  2c24230, 262 of 262 after the last merge.
- **Found while measuring, not T1's code** (both fixed after the server's review, "The reviews"): `net.rs`
  never set `TCP_NODELAY` on an accepted connection, so an answer's second frame (`YourTurn` after
  `Events`) waited for the client's delayed acknowledgement (Nagle's algorithm), 38 ms a command over
  loopback; and `tests::clock::two_clients_play_a_timed_game_through_a_duel_held_level_ups_and_restarts`
  failed once ("the attacker was told no clock") in a whole run of the suite under load, 0 of 12 alone: a
  stop cut an answer off.
- **Not run**: the script in Git Bash or on an aarch64 host other than GitHub's; aarch64's speed. One
  run of the scratch load client (20 battles in a row) ended in a panic of the client whose text was
  not kept; about 2 500 further battles, 120 of them the same way, did not repeat it.

## M1 T2 — The operator's commands

Commit 1b84904.

- **The engine's identity** (`engine.rs`): of `0.x.y` it is `0.x`, from 1.0 on the major number; a mark
  after `-` or `+` counts for nothing. Compared in the journals' one reader (`journal::read_as`), so
  the start, a paused game's resume, a result's verification, the journals' measurement and the check
  all have it; `ReplayHeader::check` is unchanged. The version is `[replay] engine` in the journal's
  first line, there since the first format, so both format versions stay. It is compared before the
  format and the rest of the line: another build's journal says so, whatever else of it does not
  read. A journal without a version is void. This brings the code to ADR-0018 point 12.
- **One code for the start and the check**: `open.rs` (what a start opens; an `Opener` stops at the
  first fault and writes, or collects all and writes nothing) and `fate.rs` (`Restorer`: which offer a
  journal names; `Fate`: running, paused, over, unstarted, void with why; the paused deadline).
  `game::resume` and `whole::resume` act on `fate`, `Prepared::fate` tells it.
- **`check`** (`check.rs`): always re-runs the journals (the true answer, at the cost of the start's
  restore) and says so in its first line. Exit codes 0, 1 (does not start) and 3 (starts, at least one
  game void). One line a game; accounts by login name; no seed, token or key (a test holds the report
  against all of them).
- **The stop**: SIGTERM at once; SIGINT (Ctrl-C) drains, any second signal stops. Windows: Ctrl-C
  drains; Ctrl-Break, close and shutdown stop. `Running::until_stopped`, `Asked`. A signal during the
  start ends the start. The drain says how many running whole games it does not wait for.
- **Beside it**: a paused game past a lowered `commands_per_game` is void at the start, no longer at
  its resume (the check could not have promised it otherwise); a void game's log line says why in
  words, not in a debug form; the pinned seeds' warning no longer prints the seeds. The docs: whole
  games end since E16 M7; `server.key` is not the data directory's only secret (the inbox's note of
  2026-12-21).
- **Decided** (*provisional*): the signals' meaning; exit code 3; a re-run always, no quick mode; the
  report's text; a pre-release counted as its release.
- **Tests**: `tests/stop.rs` sends the binary's signals; `docker stop` and `systemctl stop` were run at
  M3 T2 and M1 T5. **Not run**: Windows' console events (clippy for the target only; under Wine at T5);
  no check timed on a data directory of long whole games (its cost is the re-run's,
  `E16-design.md` §15).

## M1 T3 — The archive's content

Commits 1b14a0e, 12f4875.

- **`packaging/archive-server.sh <target>`** (with `write-archive.py`, `test-archive.py` and
  `packaging/server/`) packs `homm3-server-<version>-<target>`: T1's binary, `packs/` (what git tracks
  of it), `server.toml` and `scenarios/` from `packaging/server/`, `example.toml` made from
  `crates/h3-server/server.example.toml` by rewriting its two paths (`../../packs`;
  `../../target/h3-server` to `example-data`; any other `../` stops the script), the crate's
  `README.md`, `LICENSE`, T4's `NOTICES.txt` and `SOURCE.txt`, `Cargo.lock`, on Linux the unit; `web/dist/`
  as `web/` once it exists, until then the script says that it is missing. `--release TAG` for a
  release (a clean checkout, no open licence question, the release's source named), without it a
  trial's archive that says so.
- **Byte for byte the same** from the same inputs (seen twice): Python writes the archives, names in
  order, owner 0, the commit's time, no time or name in gzip's header, the modes from the script, so
  that Windows hosts write the same. Not stripped: x86_64 Linux 11.1 MB (stripped about 1.2 MB less,
  the program 27.4 instead of 35.7 MB), aarch64 10.7 MB, Windows 12.1 MB.
- **The check of the content** is an allow-list over the archive, without unpacking or a network:
  names, one top folder, owners, modes, times, order, the `.sha256`, the program's target and that it
  is static (no PT_INTERP), no path of the build machine, the two configurations' scenarios there and
  on loopback, `SOURCE.txt` naming version, target and commit. Its tests, and the writer's
  repeatability: `packaging/tests/test_archive.py`.
- **Decided** (*provisional*):
  - *Invented battles on the harvested packs*: those packs hold no scenario, so
    `packaging/server/scenarios/` has four of our own (a field, a siege, two mirrors for the ladder;
    creatures, heroes and spells by the packs' keys, the numbers invented).
  - *`server.toml`*: loopback, `public_url` and the name marked TO DO, `trusted_proxies =
    ["127.0.0.1"]`, three offers, a ladder `arena` on `base:strict-fixed` with the bot, and
    `[[host_rules]]` on: whole games on the players' own map files, the only way a download hosts a
    whole game (decision 5, "real games at once").
  - *One source of truth*: the crate's `README.md` is the operator's page and ships as it is; it gained
    "From a download" and "As a service" at its top. `server.example.toml` is the example and names
    every setting now (a test compares it with the configuration's fields), as a download has no
    `config.rs` to read.
  - LF everywhere, also in the zip: Windows' Notepad reads it since 2018, and the packs stay the same
    bytes.
- **A bug the trial found** (fixed, tested): the server drew a scenario's random obstacles from its
  terrain alone, not from its setup (BAT-GEO-004): a siege with `random_obstacles` was refused now and
  then after `GameCreated` (its creator saw `Goodbye { Shutdown }`), and a special battlefield got the
  terrain's obstacles.

## M1 T4 — The licence duties

Commits 6be632c, 07ac634, 851f429.

- **`packaging/notices.py --bin server --target T --out NOTICES.txt`** lists what is linked, each part
  with version, licence, the licence used where it offers a choice (`deny.toml`'s order: MIT first),
  source, copyright lines and whole texts (a text once; 145 to 155 KiB). Three origins:
  - **Crates**: `cargo tree --edges normal,no-proc-macro` for the package and target (73 for each Linux
    target, 72 for Windows). `cargo metadata` unites the workspace's features and names crates no
    build links (`ring`), so it only gives the folders. Texts and copyright lines come from each
    crate's own source. Two crates ship no text, graviola and rustls-graviola: reviewed texts from
    their repository.
  - **Rust's standard library**: the pinned toolchain's own `share/doc/rust/COPYRIGHT.html` (in the
    `rustc` component, so a minimal profile has it). The smaller `COPYRIGHT-library.html` lacks
    addr2line, adler2, memchr, miniz_oxide, object and compiler_builtins. Its list is compared with the
    installed target's libraries.
  - **The platform's runtime**, read from the linkers' maps of the three release builds (T1's flags plus
    a map):

    | Target | Linked beside crates and `std` | Licence | With GPLv2 |
    |---|---|---|---|
    | both Linux | musl 1.2.5 (`libc.a`, start files) | MIT | yes |
    | both Linux | LLVM's libunwind, compiler-rt's `crtbegin`/`crtend` | Apache-2.0 WITH LLVM-exception | yes, the exception says so |
    | all | compiler_builtins' C and assembly (compiler-rt), libm | the same; MIT | yes |
    | Windows | MinGW-w64 11.0.1 (`crt2.o`, `libmingw32`, `libmingwex`, `libmsvcrt`, `libkernel32`) | ZPL-2.1 and public domain, file by file | yes: the files' own headers say the FSF lists it as compatible |
    | Windows | libgcc (`libgcc_eh`, `crtbegin.o`, `crtend.o`) | GPL-3.0-or-later WITH GCC-exception-3.1 | yes by the exception; its source: SRV-Q43 |

    No libgcc on Linux (`rust-lld` links with the toolchain's own files), no winpthreads on Windows; the
    exe imports system DLLs only. `--map FILE --target T` repeats the comparison: it passes for the
    three maps and names any other library.
- **Nothing passes silently**: an error for a licence outside `deny.toml` (in a manifest or in a source
  file's SPDX line), a missing text, C code or a prebuilt library without a `[[native]]` entry, an
  unlisted part of `std`, a changed toolchain, a stale entry, a changed committed text (sha256).
  `--check` does the three targets in 3 to 4 s. `--release` also fails on an open licence question.
  Since 851f429 it fetches the workspace's packages itself where one is missing (a fresh machine's
  build downloads only what it links: GitHub's first run stopped there) and asks no network
  otherwise.
- **Found: Apache-2.0-only code in the x86_64 programs** (SRV-Q43). graviola's
  `src/low/x86_64/sha3_keccak_f1600.rs` (from s2n-bignum, Andy Polyakov's for OpenSSL) is under
  Apache-2.0 alone; the crate's manifest does not say so and `cargo deny` cannot see it. Its bytes are in
  the x86_64 Linux and Windows programs, not in aarch64's (whose files are Apache OR ISC OR MIT). Only
  the ML-KEM-768 half of the post-quantum key exchange uses it. An `open` entry until the user decides;
  everything else in graviola and s2n-bignum is used under **ISC**, the one GPLv2-compatible licence all
  of those files offer. Option (a), tried on x86_64 Linux and not committed: the key exchanges X25519,
  P-256 and P-384 alone build, the file's code is gone (35.69 to 35.44 MB) and the 22 `peers` tests
  pass; Windows and the client were not built with it. The whole change, in `peers.rs`' `builder()` and
  the client's `net.rs`: `CryptoProvider { kx_groups: vec![&X25519, &P256, &P384],
  ..rustls_graviola::default_provider() }` (from `rustls_graviola::kx`); then the file's entry in
  `notices.toml` gets `targets = []` and loses `open`.
- **cargo-about, left**: its licence (MIT OR Apache-2.0) would do, but it knows crates only: no
  file-level licence (the finding above), no `std`, no runtime, no map; it identifies texts by
  similarity, and is one more tool to install, pin and trust in the release's job.
- **The source (GPLv2 §3)**: `source.py --target T [--release TAG] --out SOURCE.txt` names the commit,
  where its source is and every library built in with its source's address; without `--release` "a trial
  build … do not pass it on"; a changed checkout is named, and refused for a release. A link to the
  commit alone is **not** the safe way: §3's last paragraph accepts "equivalent access to copy the source
  code from the same place", and "complete source" is that of all modules contained, so crates, `std`,
  musl and MinGW-w64 too, and crates.io is not the same place. Hence the release carries
  `homm3-<version>-source.tar.gz` beside the binaries for as long as they stay (M3's
  `source-archive.sh`). The image holds `SOURCE.txt`, which names the release page, and the label
  `org.opencontainers.image.source`: the release must stay as long as the image does.
- **The packs' words**: their origin (harvested tables and labelled public sources), no file of the
  original, unofficial, not affiliated, the trademarks their owners', from the README,
  `packs/README.md` and ADR-0009 amendment 2. `NOTICES.txt` also names the code ported into this
  repository (VCMI; for the client FFmpeg and Ooura's FFT).
- **Decided** (*provisional*): ISC for graviola; the open question fails `--release` only, so trial
  builds go on. 28 unit tests, without network or cargo.

## M1 T5 — The service unit, the trial, its workflow

Commits c9a8db7, bfadb89, 7365346, 8007e6d, e527264, b0911a6, 8350094, 20bf196, 195bbd5, 9340fc5. The unit's
limits and its exit code changed at T6.

- **The unit** (`packaging/server/h3-server.service`): a static user `h3-server`, not `DynamicUser` (the
  operator's commands run beside the service and must write as the same user; systemd re-owns a dynamic
  user's state only when the top folder's owner differs), `StateDirectory` as the one writable place,
  the program under `/opt/h3-server`, a link to the version's folder. `systemd-analyze security` 1.1
  (OK), `verify` clean. Tried under a real systemd 255 in a container with the README's own steps (root
  in place of sudo, sed in place of the editor): battles played, no capability, seccomp on, `/etc`,
  `/opt` and `/var/lib` read-only for it, `card` and `check` as its user, back 5 s after a kill -9,
  `systemctl stop` with a battle running 0.1 s (its players hear the goodbye, `check` says kept, the
  next start restores it), `systemctl kill -s INT` drains and stays down; a broken configuration stays
  down after its failed starts. No `ExecStartPre=` with `check`: the start itself refuses what would not
  start, and the check re-runs every journal the start re-runs again.
- **The trial** (`packaging/try-archive.sh`, `examples/trial_client.rs`): checks the `.sha256`, unpacks
  into an empty folder, runs `--version` (the archive's version, `SOURCE.txt`'s commit) and `check` on
  both configurations, starts each on a free port with an empty environment and PATH, plays every battle
  it offers (five; a connection per seat, a command per 60 ms so that the default limits hold), then
  stops the server with one more battle running, whose players must hear `Goodbye { Shutdown }`; exit
  code 0, a replay per battle, nothing changed or added outside `data/` and `example-data/`. The client
  is an example of `h3-server`, never packed.
- **The machines that try build nothing**: `build-server.sh <target> --trial-client` builds the headless
  client beside the archive (74 to 106 s after the server, the same flags and libraries), an artifact of
  its own. So the Windows trial needs no MSVC build, and each try takes a minute.
- **Windows' stop** was `kill -INT` in Git Bash, which would have failed the trial: its exit code covers
  the program's (from memory of its source, not tried), and Ctrl-C drains. Now
  `packaging/run-console.py` starts the server in a process group of its own and sends Ctrl-Break, T2's
  prompt stop, so Windows' trial is Linux's.
- **`.github/workflows/package.yml`**, a reusable workflow: weekly (Mondays 02:47 UTC), by hand, and
  called by `release.yml` between `plan` and `collect`. `archive` ×3 (the Windows one cross-built on
  Linux), `source`, `image`, `try-archive` ×3, `try-image` ×2, `replays` (aarch64, Windows). Not a schedule
  on `release.yml`: a release's own file keeps one trigger (a person), one set of inputs and the jobs that
  write; the weekly run cannot reach it. The attestations still name `release.yml` (the signer is the
  workflow whose *job* signs: `publish` must stay in that file).
- **The guards** (`packaging/tests/test_workflows.py`): a called workflow succeeds when each of its jobs
  did, but a job *skipped* or with `continue-on-error` counts as a success, so the test keeps both out of
  `package.yml`, and holds the event, ref, input, environment, first step, needs, rights (only the
  publishing jobs write), pins and timeouts, and that no archive is kept or published unchecked. Each of
  14 single changes to the files made it fail.
- **`cargo xtask check-packaging`**: `packaging/tests`, `packaging/client/tests` and `notices.py --check`
  for the server and the client, a verify step (28 s here on a full machine, a cold `cargo fetch` 2 s), in
  CI's `gates` and in the light run, because it reads `CHANGELOG.md` and `clients/Cargo.lock`, which the
  code fingerprint leaves out; under `--scope` the server lane's alone; N/A off Linux.
- **Tried here** (e527264, a clean checkout, 2 jobs on a shared machine), by the jobs' own commands:

  | Target | Build and pack | The client | The trial |
  |---|---|---|---|
  | x86_64 Linux | 414 s (658 s from nothing) | 106 s | five battles, both stops: 15 s |
  | aarch64 Linux | 567 s from nothing | 79 s | the same under `qemu-aarch64-static`, the server alone emulated: 21 s |
  | Windows | 562 s from nothing | 74 s | under Wine, below |

  `test-archive.py` passes on all three; the image of both architectures built from the two archives; on
  x86_64 `try-image.sh` (`docker stop` with a battle running 409 ms) and `try-compose.sh` pass with the
  static client. The golden replays in release under qemu: 61 s.
- **The Windows program under Wine 9** (unpacked in the scratchpad, not installed): `h3-server.exe` says
  its version, `check`s both configurations, serves, plays all five battles against `trial_client.exe`,
  drains and exits with 0 on Ctrl-C. `run-console.py` with a Windows Python there: streams and exit code
  pass through, a missing console and a deaf program are reported and the program killed. Wine sends no
  real Ctrl-Break (it aborts one thread instead). The script's Windows branch ran on Linux with stand-ins
  for `uname` and `python`; that found a stop file left over from the first configuration (fixed).
- **On GitHub**, 2026-12-22. The runs came from a temporary `push` trigger for the branch (commit 962a226),
  removed before the merge: GitHub offers a run by hand, and starts the weekly one, only for a workflow
  `master` has. From the merge on it runs weekly and by hand.

  | Run | Commit | Result |
  |---|---|---|
  | 1, 50951820007 | be18bb2 | cancelled by the next push; the `archive` jobs stopped as in run 2 |
  | 2, 50952240106 | 8f65f96 | each `archive` built its server (2:42 to 2:56 min) and stopped at the notices: `cargo metadata --offline` on a fresh machine (fixed: 851f429). `source` and both `replays` pass |
  | 3, 50954480340 | d1617ac | one failure of 12 jobs: `try-archive` on Windows, whose runner has no `unzip` (now `python -I -m zipfile`) |
  | 4, 50957543318 | 37ccf16 | all 12 pass |
  | 5, 50961210486 | 855e48a, the server review's fixes | all 12 pass |
  | 6, 50967590215 | be7acf9, the clients' jobs (M4 T7) | all 16 pass, 18 min in all |
  | 7, 50972166608 | 12fb1d5, the first stranger's findings (T6) | all 16 pass |
  | 8, 50974958766 | 6565d1b | cancelled by the next push |
  | 9, 50977287046 | 15bc5ec, the second stranger's findings (T6) | `source` failed: musl.libc.org timed out six times. `replays` on Windows cancelled by the next push, the other 14 pass, both `try-image` and the service's trial (T6) among them |
  | 10, 50978954973 | e9bdfeb, the second address (M3) and the pause fix | all 16 pass; `source` took musl from Launchpad after musl.libc.org timed out |

  - **The golden replays pass on aarch64 and on Windows** (`cargo xtask determinism`: debug, release,
    `target-cpu=native`; 5 to 8 and 12 minutes), the first time on aarch64 hardware.
  - **The server ran on a real Windows for the first time in run 4** (windows-2025): the zip unpacked,
    `--version`, two battles of `example.toml` and three of `server.toml` (a siege among them), each
    server stopped with success by Ctrl-Break, 2 and 3 replays kept; 18 s. The Linux trials take 22 to 24 s
    on x86_64 and on aarch64 hardware.
  - **The image runs on both architectures**, alone and behind its proxy, a backup and a restore in the
    container with it (`try-image` 28 to 30 s). `archive` 3 to 4 min, `image` 21 s.
  - **`source`**: what upstream serves agrees with the pinned sums. GitHub reaches musl.libc.org badly (two
    timeouts of 135 s in run 2; not at all in run 9, though a silent host is given up after 20 s and tried
    again). One small server must not stop a release: hence a second address (commit 9dff47d,
    `fetch-runtime.sh`; `mirror` in `notices.toml`, Launchpad's copies of musl and MinGW-w64), a file taken
    only with its pinned sum, wherever it came from. Run 10 needed it at once: musl.libc.org was silent
    again. A step of that run alone fetched both mirrors: both have the pinned sums.
  - Read in the runs' logs and results alone: GitHub's artifacts cannot be downloaded from the sandbox.

## M1 T6 — The strangers' trials, and what they changed

Commits 34f80b7, 3e434db, 16fb8f7, df007f7, 88f72dc (branch `e22-stranger`, merged at 12fb1d5).

**The first stranger** (2026-12-22): a fresh agent with the archive of d1617ac and its README alone, in
debian:13 containers (systemd 255 out of the host's `/usr`) and ubuntu:20.04. It got everything running: the
trial, a `server.toml` of its own, the service, backup, restore, upgrade and the way back, a WebSocket
handshake through Caddy. Every mistake with `restore` (server running, folder not empty, a damaged or a
short backup) met a clear refusal. Eleven findings, all fixed:

1. Nothing said what the players need (the blocker): no program, no link, nothing to type.
2. The service refused a **correct** configuration: `StartLimitBurst=5` in five minutes counted restarts by
   hand, and a typo's automatic restarts used the five up, so that the repaired file was refused too until
   `systemctl reset-failed`. `restart` prints nothing when the configuration has a typo.
3. `list-key community.key` with a bare name wrote the key and then failed on the empty folder's name.
4. The commands stood without `./`, and never in the service's form.
5. Accounts were barely explained: `rebind`'s key, how to keep strangers out, what there is no command for.
6. No way to test from outside: a browser shows Caddy's 502 although all works; no word of the DNS record and
   the ports.
7. `journalctl` as an ordinary user shows nothing. 8. The upgrade had no commands and forgot the unit.
9. Unusual addresses (`wss://play.example.org/`, capitals, `:7878`) passed `check` without a word.
10. `data` forgotten for the service: "Read-only file system", the setting not named.
11. Small ones: no `--help`; error texts for `bind` and `trusted_proxies` that do not say what to write; no
    word that there are no metrics; internal numbers (epics, ADRs) in the operator's texts; the rare topics
    before the common ones; the home network only in a comment.

**What was built after it:**

- **The program.** Exit code **78** (`REFUSED`, sysexits' EX_CONFIG) for a start that fails until somebody
  changes something (a refused configuration, a file it names, a data directory it cannot write), 1 for one
  another try may help (the address in use); `start` and `launch` return `Unstarted { why, lasting }`. `check`
  keeps 0, 1 and 3, a wrong command line is 2. `--help`. `parent()` is the one place that finds a file's
  folder (the key, the journals, the replays and the backup had finding 3's fault too).
- **The addresses** (`address.rs`): a `public_url` nobody could dial (no `ws://` or `wss://`, no host, a bad
  port, `0.0.0.0`) is refused by the start and by `check`, with the right spelling; one that can be dialled
  but is spelled unusually (a `/` at the end, capitals, `:443`) is a **note** and no refusal, because the
  client compares letter by letter (`h3_view::remote`, `Fault::NotDialed`): it works for whoever types exactly
  that. A second note: `wss://` without `trusted_proxies`.
- **The unit**: `StartLimitIntervalSec=120`, `StartLimitBurst=10`, `RestartPreventExitStatus=78`. Proven under
  systemd 255: eight restarts by hand in a row; a typo, and a wrong data directory, stay down with 78 and start
  after the repair without `reset-failed`; one crash is back after 5 s; a crash loop ends after ten restarts
  (52 s).
- **The page** (`crates/h3-server/README.md`): an operator's order, the rare topics under "Advanced"; 519 lines
  before, 609 after, a test (`test_archive.py`, `Operator`) keeps internal numbers out of the operator's texts.
  Run literally in a container: its blocks for the service, backup, restore, upgrade and the way back, unit
  and maps included; the handshake test against Caddy (101 with the server, 502 without); against a running
  server `account`, `connect --login --register` and the map client's `connect --upload`. `systemctl start` and
  `restart` return before the server has read its configuration (`Type=simple`), so the blocks wait three
  seconds before they look.
- **Decided** (*provisional*): the exit code, the unit's limits, a note and not a refusal for an unusual address.
- **Not run**: the viewers' `window` (no installation in the sandbox).

**The second stranger** (2026-12-22; the archive of df007f7, the page after the first one's findings; commits
bbe3d09, 7a987be, merged at 15bc5ec) had a server running from archive and page alone, by hand and behind
Caddy, with backup, restore, upgrade and the way back; systemd it could not try. **No blocker**; twelve
findings, all fixed:

1. From "At home" to the service the edits, the data and the server's key were lost, and `check` said nothing of
   a home address in `public_url` while `bind` was still loopback.
2. That nobody can play yet came too late, and the section mixed what the host and what a player does.
3. "101: players get in" is false with a typo in `public_url`.
4. Nothing on where Caddy comes from, where its file goes and how it is loaded.
5. to 12., small: a forgotten `data` passes `check`; a `ws://` address without the port; no test at home; a phone
   has no `curl`; `card` as one line of JSON that counts the asker; a missing backup folder named wrongly; an
   error where there are no maps; when the old data may be deleted. And the length.

- **Hints** (`unreached` in `lib.rs`; the start and `check`): a `ws://` address of another machine while `bind` is
  loopback, and one without a port while the server listens on another than 80. Silent once `trusted_proxies`
  names a proxy at another address; the shipped `127.0.0.1` does not silence them, or the stranger's own case
  would stay silent. `check` says where a service may write; a backup names the folder that is missing.
- **`h3-server card`** prints lines for a person (name, address, version, the players without the asker, games,
  ladders, operator, key); `card --signed` the signed card as JSON.
- **The page**: what is not possible yet first, a text to forward to the players, how a server run by hand becomes
  the service, where Caddy's file goes, the restore's commands first, the test programs' commands under
  "Advanced"; 606 lines.
- **`packaging/try-service.sh`** (`package.yml`, `try-archive`, x86_64 Linux) runs **the page's own blocks** on the
  runner's systemd: a server run by hand and brought along as the service, a battle, a typo and its repair, eight
  restarts, backup, restore, upgrade, a battle, the way back. `--show README.md` prints them, which
  `test_try_service.py` checks on every pull request. 62 s in a container with systemd 255; without
  `RestartPreventExitStatus` in the unit it fails at the typo. **Passed on GitHub** in run 9.

**Open**: the user's Windows start, and the checkpoint.

## M1, beside the tasks — The server's races, and the tests' own

Commits 7dfd24e, b34f34d, 2dcf295, 46ee043. The night's baseline failed one of 217 tests at random
(`tests::host_map_kept::a_custom_maps_replay_keeps_it_beside_and_its_stored_file_goes_with_the_last_journal`).
The server was wrong, not the test: here, in the two places below, and in a stop that cut an answer off ("The
reviews", the server). Then the suite was run under delays to find what else falls over.

- **An unlisted game has no file left** (`game.rs`, `whole.rs`). An abandoned waiting game left the
  registry first and removed its journal, then a host's stored map, after it, so a client that saw it
  gone could find both. Now the files go first (still outside the registry's lock, on the game's own
  thread), then the game leaves: the order `too_long`, `resume`, the sweep and the end had already. The
  same order was wrong in three more places: a battle abandoned before it started; a battle's waiting
  game whose last connection unbound while its thread was busy (`close_if_idle` unlisted it: it now
  leaves at that connection's `Closed`, which always follows); a whole game that never started at a
  drain or a stop (a stopping process could exit before its stored map went). The price: the game counts
  in the limits for the removal's time longer; a joiner in that moment hears `Goodbye { Abandoned }` as
  before (`turn_away`). A crash between the two leaves a stored map no journal names, which the start's
  sweep removes. One test was wrong too: the drain's read the journal after the goodbye, which precedes
  the removal; it waits for the unlisting now.
  *Measured* with a preloaded `unlink` and `rename` that take 50 ms more (a slow disk): before, the test
  failed 20 of 20 and four of the suite's 217; after, 0 of 100 and none of 217. Undelayed: before, 0 of 100
  alone and 1 of 200 beside the suite; after, 0 of both. The busy battle thread's case is by reading: no
  test reproduces it.
- **A player hears why its game ended also when it had just sent something** (`net.rs`). With the game's
  goodbye queued and a message of the client's come, the connection's `select!` takes the message first ten
  times of eleven (it starts at a random arm of eleven and goes on in order, the client's before the
  game's); its game gone, the task closed at once (`Routed::GameGone`) and dropped the queue. Every ending
  was hit: a void battle, a pause by the other player, an abandon, a stop. Now such a message is dropped
  and the loop goes on: the queue's goodbye closes the connection, or the queue's end does (`TooSlow`).
  The bounds stand: the game's thread ends and with it the queue, the message rates count what the client
  goes on sending, the close's `LINGER` is unchanged. The test
  `net::tests::a_message_to_a_game_that_is_gone_leaves_its_goodbye_to_be_sent` forces the order. Two tests
  were wrong beside it: a spectator's join sent but not waited for (refused after the end); they wait for
  `Joined` first now.
  *Measured* (the connection's thread kept 50 ms after it wrote a `YourTurn`): before, 116 failures of 140;
  after, 0 of 300. The spectator's join half a second late: before, 20 of 20 and 10 of 10; after, 0 of 40
  each. Undelayed, after: 0 of 200 alone, 0 of 300 beside the suite.
- **A game is paused in the lobby before its players hear it** (`game.rs`, `whole.rs`), as its end was already. A
  seat that resumed as soon as it was told `Paused` was still bound to the ending thread and got the same goodbye
  again. *Measured* (the game's thread held 100 ms): before, 8 of 8 failed; after, 0 of 28. The test
  `a_game_is_paused_before_its_players_hear_it` passes 200 of 200; the old order fails it 34 of 40 (a battle) and
  36 of 40 (a whole game), by chance not always.
- **"The attacker was told no clock"** (M1 T1) was the stop's fault: with the game's thread held 10 ms after each
  wake 20 of 20 failed before the stop waited, 0 of 60 after; a spectator's timed game the same, 20 of 20 and 0
  of 40.
- **Three tests' own fault**: they read the lobby where it hears of a game after its players
  (`two_games_are_played_at_once`, `the_lobby_refuses_with_its_reason_and_frees_a_waiting_game`,
  `a_begin_ends_with_its_time_a_slot_or_its_host`; the lobby told 300 ms late, or a game leaving 1 s late: 20 of
  20 failed before, 0 of 20 after). They wait now and assert the same exact listing. The second also polled at the
  default message rate, which cut it off after about 20 of its 250 rounds.
- **The whole suite** (272 tests) is green undelayed and with the connection's thread held, the game's thread held
  30 ms, the lobby told 300 ms late, a game leaving 1 s late; on a slow disk (`unlink` and `rename` 50 ms) at
  2dcf295, of 46ee043 only the three changed tests.

## M2 T1 to T4 — Backup, restore, the upgrade

Commits 28da4c2, f753f6a, d156254, a76bbfd, 1135c5d, 9d62646.

- **T1, `backup <config> <directory>`** (`backup.rs`, `backup/take.rs`): a plain directory
  (`manifest.toml` last, `config/`, `data/`), of a running or a stopped server, into a new or an empty
  directory. The order, worked out in `take.rs` ("The order"): the key, the journals with their hosts'
  maps, the archive listed, the ladders' logs, the replays of the games that are over, the accounts
  after the ladders (a line about an unknown account stops a start), the lists, `next-game` last. A game
  is in it once, whenever it ends. The manifest: build, engine identity, protocol, formats, each file's
  length, SHA-256 and last write. Owner-only on Unix; no link followed; synced; a failed run takes away
  what it wrote.
- **T2, `restore <config> <directory>`** (`backup/restore.rs`): every hash first, then an empty data
  directory filled under its lock, the key last; until then the key file says "an unfinished restore",
  at which every build's start stops. It refuses a newer backup, journal or log format, keeps the last
  writes (a paused game's deadline, the archive's order) and ends with `check`'s own look
  (`check::checked`).
- **T3, the logs' format** (`logs.rs`): a line of its own,
  `{"Format":{"version":1,"by":"h3-server 0.1.0"}}`, first in a new log, appended once to an older one;
  a newer build reads every older format, an older one stops at it with both versions and the way back.
- **T4, the upgrade**: the README's page ("Backup, restore, upgrade") and the end-to-end tests: backups
  taken while rated and bot battles run, each restored to a server that serves on; a data directory of
  the build before M2, committed small under `crates/h3-server/src/tests/release-0.1.0/`, upgraded and
  brought back.
- **The order, tried**: `take.rs`' tests let a server's deeds (a match's end, a whole game's with its
  host's map, a game begun and ended, one void, a replay the archive drops, an account) fall in every way
  between the copy's steps; nine broken orders were each caught. That showed the first draft's "which
  journals still exist" step to be needless: a game open at the copy's start stays open in it, unless a
  ladder's line names it.
- **The fixture** was written by the build at b86ddf6, unchanged; the test makes its open game engine
  0.0.9's, so that `check` and the start end it.
- **By hand**, with the debug binary: a backup of a running server, `restore` refused on it, then into an
  empty directory, a start; `sha256sum` agrees with the manifest. The page's service steps likewise as a
  user of its own (uid 65532) that can write to neither parent directory. In the container: M3 T2.
- **Decided** (*provisional*): the commands, the layout, the manifest, the messages; the manifest's
  SHA-256 is 70 lines of our own with FIPS vectors (`backup/sha256.rs`), since "another crypto crate" is
  the user's to accept (SRV-Q46). *Since the merge of `master`'s E24 M8 T9 it is `sha2`'s, the vectors kept
  as a test.*
- **Not run**: Windows (compiled and linted, tests included): there the files get the folder's rights, and
  a link put in place between the look and the opening is not noticed (`std` names no file id). No test
  kills a `backup` or `restore` in the middle: the cut-short data directory is laid out by the test, a
  cut-short backup by its missing manifest. A host's map game is backed up while it runs, its end *during*
  the copy only in the interleaving tests.

## M3 T1 — Networks in `trusted_proxies`

Commit 2ccf18b. `proxies.rs`, `TrustedProxy`: an entry is an address as before or a network in CIDR
notation; IPv4 mapped into IPv6 is IPv4 on both sides (`::ffff:172.18.0.0/112` is `172.18.0.0/16`).
*Provisional* (a configuration format): a network must lie wholly in a private range (10/8, 172.16/12,
192.168/16, 100.64/10, 127/8, 169.254/16, ::1, fc00::/7, fe80::/10), else the start is refused,
`0.0.0.0/0` first of all: whoever connects from a trusted address picks the address the limits count.
Refused, not warned about: nobody reads a warning on a server that runs. A public proxy is listed by
its address. An entry with host bits (`172.18.0.5/16`) is refused as a slip.

## M3 T2 — The image and the compose example

Commits edea5e4, d570ba2, e9096ba, 48fd084.

- **The image** (`packaging/image/`): `FROM scratch` with the archive's own folder at `/opt/h3-server`, the
  root certificates and their copyright file out of Google's distroless static base (debian13, pinned by
  its index's digest), nothing else. Against the distroless base itself: fewer files, no Debian packages
  whose GPL sources we would owe, nothing for a scanner to find; both need a new digest with every release
  for the certificates. No `RUN`, so arm64 is built without an emulator. User 65532 by number, `data/` the
  only thing it owns (0700, a volume), `STOPSIGNAL SIGTERM`, a health check without a shell: `h3-server
  card`, which the server answers over its own protocol. `build-image.sh` takes T3's archives, checks
  their sums, version and commit, writes one OCI archive of both architectures (23.9 MB with an unstripped
  trial binary) and the compose example with the image's digest pinned; the same archives give the same
  digest (tried with an empty build cache and another argument order). `image_config.py` makes the image's
  `server.toml` from the archive's: `bind` and `trusted_proxies` replaced, an error if either is not there
  exactly once, so the two cannot drift.
- **The compose example**: server and Caddy (2.11.9, by digest) in a network of their own with a fixed
  range, which `server.toml` trusts; only Caddy's 80 and 443 published; both read-only, `cap_drop: ALL`,
  `no-new-privileges`, Caddy with `NET_BIND_SERVICE` alone; logs rotated. Tried with `localhost` and Caddy's
  own authority: a battle through `wss://`, the certificate checked (`try-compose.sh`; the headless client
  speaks `ws://`, `tls-relay.py` in front of it). By hand with `connections_per_address = 1`: a second
  connection from the same address is refused, one from another container's address accepted, so the
  limits count the clients and not the proxy.
- **The stop, proved in docker** (x86_64; the server as process 1, `NSpid` read from the host; read-only, no
  capability):

  | `docker stop` | Time | Exit code | The player |
  |---|---|---|---|
  | idle, 3 times | 307 to 362 ms | 0 | none |
  | a battle of two connections running (`try-image.sh`) | 364 ms | 0 | "goodbye: the server shut down" |
  | two battles running | 339 ms | 0 | both told; both games restored at the next start on the volume |
  | during a drain (SIGINT 3 s before, 2 games in play) | 393 ms | 0 | not observed: that connection held no battle |

  SIGINT as process 1 drains: still running after 3 s with its line in the log. A build before T2 was killed
  after 11 s (exit 137). `try-image.sh` measures the second row in every release.
- **Backup, restore, upgrade in the container** (after the review), tried as the README says it: a backup
  while the server runs, a restore into a new volume, the same server key, the old volume still there;
  `try-compose.sh` repeats it, so `package.yml` tries it on both architectures. `./backup` is mounted from the
  start (a container gets a new folder only when it is made anew). An upgrade's order with a drain: a drained
  container stays down, and `compose start` brings the old one back.
- **An upgrade kept the old image** (the review's finding, seen here): `name:9.9.9@<old digest>` pulls and runs
  the old one, though no 9.9.9 exists. README and `compose.yaml` say to copy the whole `image:` line; a test
  holds both.
- **IPv6 behind compose**: documented, not switched on. Docker refuses an IPv6 network on a machine without
  IPv6 (seen here), so as a default it would stop such hosts. The image's `server.toml` trusts the optional
  range already (a random private one), two commented lines switch it on, and the simple way is no AAAA
  record. **Not proven**: that Docker names IPv6 players' addresses with it on.
- **Decided** (*provisional*): no `latest` tag (an upgrade ends games, so it is the operator's step).
- **arm64's image** ran on GitHub's hardware first (M1 T5, run 3). **Not run**: Caddy with a real name and Let's
  Encrypt; podman (it ignores the health check); a server that dials `wss://` peers from the image with its
  certificates.

## M3 T3 — The release workflow, the version guard, the source archive

Commits b5cb582, 284fc7f, f7b4a1f (after the review).

- **`release.yml`**: by hand, the version as input, `publish` off by default. The switch says "publish", not
  "dry run", so that a run without inputs publishes nothing. `plan` (version, tag, changelog, CI's
  fingerprint, the guard, branch, environment) → `package.yml` (T5) → `collect` (the page's files, checksums,
  text) → `publish` → `image-version`. A dry run does all but the last two, and what a release would stop at is
  a warning there. Only those two may write; they build nothing.
  - `publish` pushes the image that was tried, bit for bit, **under its digest alone**, attests each file and
    the image, and leaves a **draft**, which creates no tag: the user publishes it.
  - `image-version` waits for a second approval in the same environment and gives the image its version only if
    the release is published, its tag is at the run's commit and its files are the run's own. A dropped draft
    leaves the version free and an image nobody can name but by digest. A second job and not a second workflow:
    it has no other right to write than `packages: write`. A version that is there is never replaced.
  - The unprotected environment is caught before anything is built (`plan`) and as the first step of both jobs.
  - `plan.sh` refuses to publish while `SECURITY.md` says "no releases yet" and, since M4 T7, while the names a
    client leaves on a machine are not decided (`names.sh`); a tag made since `plan` stops the draft; a broken
    upload says "delete it and run this job again" (`gh` does not clean up after `--draft`).
- **The version guard** (`versions.py`) compares the tree with the last release's `versions.json`, a file every
  release carries: 18 constants (protocol, record format, both journals, both replay formats, the client's saves
  since M4 T7, the four state hashes, the four ruleset hashes, map import, RNG, hash), each pack's content
  without its comments, and the
  golden replays: one recorded again under its old name means the engine plays its commands differently, also
  where nobody raised a version, and one that is gone counts too; the same recording under another name does
  not. From `0.x.y` to `0.x.y+1` none may have moved. Nothing is committed for it (a file in the repository would
  have to follow each protocol bump of every lane); nothing is released yet, so 0.1.0 is accepted and records the
  first. It cannot see a changed rule that no golden replay plays and no version was raised for: a person reads
  the changelog. M2's two log formats are recorded and refuse nothing (commit 65c129a): a newer server reads every
  older one, so a step ends no game, but the last release does not read the new one, and the page says "The way
  back to <last> needs the backup from before the upgrade".
- **The source beside the binaries** (`source-archive.sh`, `homm3-<version>-source.tar.gz`): this commit, every
  crate of `Cargo.lock` (`cargo vendor`), the sources of Rust's standard library, musl and MinGW-w64's runtime
  (URLs from `notices.toml`, sums in `source-archives.sha256`), Rust's `musl.sh` at the toolchain's tag (the
  patches for CVE-2025-26519, which `musl-1.2.5.tar.gz` lacks), a `.cargo/config.toml` that makes it build
  without a network: `cargo check --offline -p h3-server` passes inside it with an empty cargo home. 66 MB.
  With the client's crates and SDL 76 MB (M4 T7).
  libgcc's is left out: its exception asks for none (SRV-Q43). The job runs `notices.py --check`, with `--release`
  when publishing: today that stops a release at graviola's open question, as it should; a dry run only warns of
  it, and its archives are built without `--release`, so their `SOURCE.txt` says they belong to no release (a
  public repository's artifacts are public).
- **The check of a download names the branch** (the review's finding): in `gh`'s source `--signer-workflow` is a
  pattern on the certificate's name without the ref, so any branch's copy of the file passed; `--source-ref
  refs/heads/master` compares the ref GitHub signed (`gh` 2.68 or later). It is in the README and the release's
  page, held by a test of both.
- **One list of sums**: the page keeps `SHA256SUMS`, the README's first steps use it, Windows' too; a test compares
  the files the README names with the files the release has.
- **Decided** (*provisional*): the images' and actions' pins renewed by hand with each release; `actions/attest`
  instead of `attest-build-provenance`, which since v4 is a wrapper of it; the Windows archive built on Linux by
  mingw-w64, tried on Windows.
- **Runs**: all of `packaging/tests`, shellcheck, actionlint; a real archive by `archive-server.sh`, its image
  through `try-image.sh` and `try-compose.sh`; the draft against a stand-in for `gh`; the push with the real skopeo
  1.13.3 against a local registry (first push, the same again, another digest under the same version refused, no
  registry refused); `ci-green.sh` against the real repository for b86ddf6, read only.

## M3 — What only a run on GitHub can show

`package.yml`'s part is green (M1 T5, "On GitHub"), the pinned BuildKit with buildx's `docker-container` driver
among it. Of `release.yml` the dry run has run (below); 1 and 2 are shown by it, 3 to 5 are open:

1. `plan`: `gh` with the workflow's own token (commit statuses, pull requests, the environment with `actions:
   read`; the environments' API is closed to the sandbox).
2. `package.yml` called from it, its artifacts' names and folders as `collect` expects them.
3. `publish`: the approval, the login, the push to ghcr, the attestations, the draft. GitHub's docs say that a push
   with the workflow's token creates the package, and contradict themselves on whether it starts private or as
   visible as the repository: look at it before publishing.
4. That a second job of one run asks for a second approval of the same environment (by the docs, per job). If one
   approval covered both, `image-version` fails while the draft is unpublished, and "Re-run failed jobs" does it
   later.
5. `gh attestation verify` on anything real: the sandbox does not reach Sigstore's key servers.

**How to try it without publishing**: after the merge, Actions → Release → Run workflow, `publish` off (`gh workflow
run release.yml --ref master -f version=0.1.0`); the artifact `release` is what would be published. `publish` itself
only in a throwaway public repository with its own environment `release`, or as the first release, which ends in a
draft.

## M3 T4 — The dry run

2026-12-22, run 51030264395 of `release.yml` on `master` (be586d2, the merge of #1771), version 0.1.0, `publish` off,
started for the user on their word: all 18 jobs green at the first try in 20 minutes, `publish` and `image-version`
skipped, no release, no tag.

- **`plan`** reads what it should with the workflow's own token (CI's verified fingerprint of the commit among it) and
  warns of four things a release would stop at (the fifth, SRV-Q43's licence, stops the archives' build): no date in `CHANGELOG.md`, `SECURITY.md` without the releases that
  get fixes, Q2 and CLT-Q190 open, no environment `release`.
- **`collect`** found every artifact under its name: the source, the server for three targets, the client for two, the
  compose example, `versions.json`, the page's text; 150 MB as the artifact `release`, kept 30 days.
- The packages merged with protocol v152 ran on real machines with it: `try-archive` on Linux x86_64, aarch64 and
  Windows, `try-image` on both architectures, `try-client` on Linux and Windows, the golden replays on aarch64 and
  Windows. musl.libc.org answered this time; the second address was not needed.
- Not looked at: the files themselves (GitHub's artifacts cannot be downloaded from the sandbox).

## M3 — The user's steps, and what each protects

The steps are in the epic (M3 T5); why:

- **The environment `release`** with the user as required reviewer is the approval itself. GitHub creates an
  environment nobody set up when a job names it, without any protection: hence the refusals above. "Prevent
  self-review" stays off, since the user starts and approves; the deployment branch `master` alone keeps another
  branch's copy of the workflow out of it. It holds no secret.
- **The ruleset for `v*` tags** (no creation, update or deletion; bypass: the repository's admin): the tag is what a
  release's name points at, and publishing the draft creates it.
- **Release immutability**: a published release's files and tag can then never be changed, also not by a stolen
  token. It protects from the publication on; a draft stays open.
- **Who can push**: whoever may push a branch can push a workflow that gives itself `contents: write` and `packages:
  write`, without the environment. GitHub's rules against pushed paths are for private repositories only.
- **The package's role** for the repository, Write and not Admin: no workflow can then delete a version.
- **What remains after all of that**: a pushed branch or a stolen token with write access can change a draft before it
  is published (`image-version` then stops, but the page is out: take it back), publish under a tag that is not `v*`,
  and push images. Only the check with `--source-ref` refuses these, for those who run it; and a workflow merged into
  `master` without an approval passes it too.
- **The code owner's approval** (SRV-Q44, `.github/CODEOWNERS`) closes that last hole for `.github/workflows/`, `packaging/`
  and itself, from the day the ruleset asks for it, and only if whoever opens the pull requests cannot approve or bypass:
  the agents work through the user's account, so an account of their own is what makes it a lock.
- **A dropped release** leaves its attestation in Sigstore's public log.

## M4 T1 to T5 — The player's client (with E28 M1 T1)

Commits e1b4b05, 75e3746, d38c1c1. What it does today, for whoever builds on it: `clients/README.md`, "The player's
program, its folders and its package".

- **T1, the player's folder (E28 M1 T1).** `h3_sdl::user_folder` (no window, no `SDL_Init`; `SDL_GetPrefPath` on Windows, on
  Linux the specification itself since the review) and `h3_battle_client::folder`: `%APPDATA%\homm3`;
  `$XDG_DATA_HOME/homm3`, else `~/.local/share/homm3`; 0700 when made.
  It holds `settings.toml`, `keys.toml`, `scores.toml`, `accounts.txt` (0600 as before), `pins.txt`, `games/`,
  `install.txt`. "A file in the working directory wins", decided: per name, a file that exists there is the one read
  *and* written; else both are the folder's, nothing is made in the working directory. `games` in the working
  directory counts only with a save of the client's in it (`~/games`, the original's `Games`). A working directory in
  an installation never counts. A replay reads neither. `$H3_PLAYER_DIR` names another folder: the harness
  (`h3drive.py`, `h3play.py`) and `check.sh` set it.
- **T2, the program's own files.** `assets::clients_dir`: `$H3_CLIENTS_DIR`, else from the program's folder up, else from
  the working directory up, the first `data/clients/` or `clients/` that holds the tables. No `CARGO_MANIFEST_DIR`
  outside tests. `h3-client check` reads them all without an installation; `h3-client version` names commit and
  protocol.
- **T3, the installation.** `h3_battle_client::install`: `--install`, `$H3_INSTALL`, a checkout's
  `original-data/install`, the remembered one, the usual places; else the first start asks in its terminal;
  `h3-client install [<folder>]`. `h3-client` alone starts the game's window. Valid: `Heroes3.exe` and the four LODs
  read. Read only: the archives' tables. GOG's registry number 1207658787 is from GOG's shop, never seen on a machine
  (CLT-Q190).
- **T4, the links.** `h3-client register-link`, `unregister-link`, `open`: on Linux a desktop entry and `xdg-mime`, on
  Windows `HKCU\Software\Classes\h3` by `reg.exe`, for the current user, without an administrator's rights.
  `unregister-link` removes only what registering wrote. `open` takes exactly one link of an address's characters,
  echoes none and answers "not yet" until E21 M2 and E28 M3. Tried with xdg-utils and GLib: a link with quotes,
  blanks, `$(…)` arrives as one argument; the desktop entry passes `desktop-file-validate`; unregistering leaves
  `mimeapps.list` as it was but for our name.
- **T5, the package** (`packaging/client/`: `build-client.sh`, `archive-client.sh`, `Containerfile`, `README.txt`,
  `test-archive.py`, `tests/`). `homm3-client-0.1.0-<target>`: Windows `.zip` 20.7 MB, Linux `.tar.gz` 18.3 MB (the
  programs 69 and 56 MB). `h3-client` alone: the viewers are developers' tools. Its data: tables, layouts, texts, the
  packs `base`, `ab`, `sod`; no scenario is needed. Built in Ubuntu 20.04 (`--container`) the program asks for glibc
  2.30; 2.31 is what the README promises. No path of the build machine in either program (Rust's and SDL's C paths
  remapped, a hit refused).
- **The notices**: `[[native]]` got `linked` and `committed`, `[program.*]` its own `packs` words; the client's Linux target
  with glibc 2.31's and GCC 9's start files; SDL 3.4.18's parts by others read in the sources and against both programs'
  linker maps: HIDAPI (BSD taken), yuv2rgb (BSD), stb_image, imKStoUCS and edid-parse (MIT), xsettings-client
  (HPND-sell-variant): `licences/sdl3-parts.txt`. `notices.py --map` passes on both. The server's notices are the same
  as before.
- **Tried under Wine 9** (the Windows package, unpacked in a folder with a blank): `version`, `check`, `install` (GOG's key
  and the original's `AppPath` set by hand, a typed `Data` folder, remembered), `register-link` (the three values),
  `unregister-link` (gone), `open`. Windows' shell pastes a link in as it is: one with a quote arrives as more
  arguments; `open` refuses all but one, whatever stands where.
- **Not run**: no window was opened with the packaged programs (no game files in the sandbox), nor were they seen on a
  Linux desktop (T6); on a real Windows only T7's trial without a window. SDL has no Wayland of its own in the Linux
  package (Xwayland). No release was built (`--release` stops at SRV-Q43).

## M4 T7 — The clients in the release

Commits beb5313, af58e54, b476d94, 6210d0b, 9ee52c5 (merged at be7acf9), after the second review 2c19efa, eca413e, 2deb959.

- **`package.yml` has two more jobs.** `client` (Windows, Linux; both on ubuntu-24.04, Linux' in
  `packaging/client/Containerfile`'s container) builds, packs and looks into the archive before the upload; `try-client`
  (windows-2025, ubuntu-24.04) starts it. **Unconditional and without a cache**: the file runs weekly, by hand and in a
  release, never per push; a skipped job would count as the release's success, and a cache is another run's word. The
  release's names, order and approvals are unchanged; the page has 9 files (was 7), `SHA256SUMS` 8 lines.
- **`packaging/try-client.py`** (Linux, Windows; Python alone) unpacks into a folder with a blank and a letter outside ASCII,
  starts `version`, `--version` (`SOURCE.txt`'s commit), `--help`, `check` (the package's own data), `install`, `install <empty
  folder>`, a wrong command and the bare start, then compares every file of the trial's folder: nothing written. No window,
  no real installation: `H3_INSTALL` names an empty folder, which the program does not pass over, and SDL gets its driver
  without a screen. `register-link` (it changes the system), `open` and the window are the user's machine's (T6).
- **The source archive** holds both lockfiles' crates (`cargo vendor --sync clients/Cargo.toml`), 76 MB. SDL is the crate
  `sdl3-src`: nothing patched, no git crate; the script refuses one, a test holds both lockfiles to crates.io with a sum. The
  offline check runs for both workspaces with an empty cargo home. `build-client.sh --container` mounts a source archive's
  `crates/` and `.cargo/`: without it the Linux client could not be built from the source we offer.
- **The names stop a release** (`packaging/release/names.sh`, called by `plan.sh`; a dry run warns): Q2 and CLT-Q190 must
  have left `OPEN-QUESTIONS.md` for an archive of answers. It tells open, answered, lost, and "the check finds nothing"
  apart. As built it stops the whole release, the server's part too: to release the server alone, the client's jobs and
  files would have to come out of `package.yml` and `collect.sh` (SRV-Q47).
- **The client cannot play on a server yet** (`CLT-STUB-6`; the second review's one major finding was what the page
  promised). `CHANGELOG.md`'s entry, `collect.sh`'s own words on the page and the package's `README.txt` say so once each;
  `test_release.py` (`test_what_the_client_cannot_do_yet_is_said`) wants the sentence in all three while the stub stands
  in `docs/stubs.toml` and in none once it is gone, so whoever takes the stub out is told the places. The server's README
  says it too (its introduction, "What your players need", "The test programs that can join a server"), held by no test.
- **Tried here** (6210d0b, 2 jobs on a shared machine):

  | What | Result |
  |---|---|
  | The source archive packed and unpacked, `cargo metadata --offline --locked` for both workspaces, an empty cargo home | passes, 45 to 80 s |
  | The Linux client from the unpacked archive in the container, no network, an empty cargo home | builds, 21 min, glibc 2.30; `version` names the commit, `check` whole |
  | Job `client`, Windows, its block in a clean clone; the map against the notices; the listing | passes, 1185 s, 20.7 MB |
  | The same for Linux, cut off once by a restart of the machine and taken up again | passes, 18.4 MB; no whole time of its own |
  | `try-client.py` on both (Windows' under Wine 9); the Linux program in plain Debian 11 (glibc 2.31) | passes |

- **On GitHub** (run 6): `client` Windows 6:28, Linux 7:44 (the job's limit is 45 min); `try-client` on windows-2025 22 s, on
  ubuntu-24.04 11 s, every answer as expected and nothing written: the first start of the client on a real Windows,
  without a window. `source` 1:21.
- **Not run**: the Windows client built from the unpacked source archive (its crates are there by `cargo metadata`);
  `release.yml` with these jobs. arm64 has no client.

## The reviews

Fresh reviewer agents over the merged work; the stranger's trial is M1 T6.

- **The release** (M3, and what it publishes): every claim checked first, all held but one half (immutable releases
  protect published files, a draft stays open). Fixed in 48fd084 and f7b4a1f, told above where they belong: a check
  that accepted any branch, an upgrade that kept the old image, the page's sums, the image's version last, IPv6 behind
  compose, the guard blind to a golden replay that is gone, backup and restore in the container, the nits.
  **A second round** (after M4 T7): no major hole. Its major finding was the promise, not the mechanics: the packaged client
  cannot join a server (M4 T7). Also: the guard records the client's save format; the page counts the golden replays, the
  run lists them; the page's `gh` commands are a line each; the compose example holds the server's README. Not run to its
  end here: `try-compose.sh` (GitHub's `try-image` runs it).
- **The server** (M1 T2, M2; commits ea073fa, 8b682cf, aefaca7, 56af410, merged at 855e48a): eleven findings, each held
  against the code, all fixed:
  1. *The address first* (`lib.rs`, `launch`): lock, bind, open, the card's bounds, the logs written, restore, accept.
     Before, a start whose address was taken ended every game of another engine; the card's bounds were checked after the
     restore too (the same hole, found on the way).
  2. *A start that fails writes no log* (`journal.rs`, `Log`; `write_held`): all lines a start adds wait in memory until
     everything has opened, is bound and fits; the format's line goes in one write with the first line of its own. A lazy
     format line alone would not do: a newer build's failing start also adds season and bot lines. `rebind` with an
     unknown login makes no log.
  3. `restore` refuses a data directory inside the backup, by its canonical path, before anything is made.
  4. `crate::shown` escapes and cuts what a manifest, a file's name or a void game's reason says, in `check`, `backup`,
     `restore` and the start's line; of a TOML error the line and column only.
  5. A journal in a **newer** format is copied into a backup as it is, named, and left out of the manifest's formats: one
     such game is no reason to have no backup of the others.
  6. A file is opened with `O_NONBLOCK` on Linux (a pipe in its place no longer holds the copy up). A *folder* on the way
     exchanged for a link in that moment is still followed: not to be closed without `unsafe` or a dependency; module doc,
     README and `docs/06-security.md` say so.
  7. `checked_add` on a manifest's times (only Windows' clock ends within its numbers). 8. The start gives `check`'s warning
     of a lost key. 9. `check` reads the ladders' logs before `players.log`. 10, 11. README: an empty target keeps the rights
     the operator gave it; Windows' shutdown promises nothing.
  - *`TCP_NODELAY`* on accept and on `client.rs`' forwarded dial. Release builds, loopback, `full.toml` against the bot, 5
    battles, twice each: 45.0 and 45.3 ms a command before, 0.99 and 1.20 after; the median wait for the next turn 44 ms, then
    under 0.5.
  - *A stop cut a game's answer off* (`net.rs`, `Wake::Stop`): the connection sent only what was queued at that instant, so a
    stop between two frames of an answer lost the rest (a clock). Older than `TCP_NODELAY`, made likely by it. Now it waits for
    the game's own last frame, or its queue's end, within the one `LINGER` it had. Proof: with clock frames 30 ms late the old
    stop fails both clock tests, the new one passes.
  - *The chess clock's test* (`a_side_whose_chess_clock_runs_out_…`, CI's random failure of 2026-12-16) counted its lower bound
    from when the client was told; from before the attack now, the bound unchanged. `ladders.rs`' two pause tests count one
    from an answer too, which a sooner answer helps: not touched.
  - Not run on Windows (clippy for it alone; GitHub's Windows trial covers a start, battles and a stop).
- **The client** (M4; commits 6e3b50e, 3291cbf, 62e080f, 1e9bcae, e084d08, 0b26bd7, merged at d823277): ten findings, fixed:
  - *The guard* (`h3_battle_client::writes`): every write of the three programs goes through it, **none into an installation**
    (known by `Data/H3bitmap.lod`), by the path's letters and by where its links lead; what a player names is asked at the start
    (`folder::settled`, `writes::settled`). A test reads the sources for a write around it. It touches 21 files of `h3-map-client`
    by a line or two each.
  - *The player's folder*: one that cannot be made is an error with the way out (`H3_PLAYER_DIR`), never the working
    directory; an empty or relative `XDG_DATA_HOME` counts as unset (`SDL_GetPrefPath` takes a relative one as it is).
  - *Links*: `register-link` asks `xdg-mime query default` and leaves another program's; on Windows one for all users
    (`HKLM`) is told; `unregister-link` takes this program's values and the keys left empty, nothing else.
  - `check` asks for each of the package's 28 files (`assets::FILES`, held equal to `test-archive.py`'s by a test); a stale
    `H3_INSTALL` is named; the registry is read by `reg export` (UTF-16, so a folder with `ü` is found); a typed `~`;
    `README.txt`'s commands as typed.
  - *Checked* at 0b26bd7: `clients/scripts/check.sh` whole (coverage 100 %); both packages built, `test-archive.py --run`;
    by hand Linux as an ordinary user from a foreign working directory with a synthetic installation and a real `xdg-mime`,
    Windows under Wine 9 with its `reg.exe`.

  **A second round** (commit 0df633c, merged at 06f5651) found six more ways to a write into an installation, contrived
  ones, and the source test too weak. All closed, each with a test that failed before:
  - A file is written under a name nothing has yet (`create_new`) and renamed, also where one is there (0.3 ms more a file):
    a link planted as `<name>.tmp` was written through, and a hard link to an installation's file is safe too.
  - The folder an entry lies in counts beside where the entry leads (a removal passed when that folder was the one last found
    clear); every folder named `Data` in any letters is looked at; the folder remembered as clear is compared as the system
    resolves it now.
  - `register-link` asks for `mimeapps.list`'s place before `xdg-mime` writes it, Windows' `reg export` file and the roaming
    folder are asked for before the system makes them; `h3-view connect --out` is settled at the start.
  - *`clients/clippy.toml`* bans the writes, the programs started and SDL's writes outside `writes.rs`: the engine's rules
    besides, which `check.sh` compares with the root's ("clippy policy"). The sources' test keeps what clippy does not see on
    Linux, the code of Windows alone.
  - **What the guard cannot know**, said at the head of `writes.rs` and in `docs/06-security.md`: a folder from below an
    installation shown elsewhere without a link (a bind mount, a network share), folders that cannot be listed, a place
    another program changes between the look and the write.
  - *Checked*: `clients/scripts/check.sh` whole, on 0df633c and again on the state merged with `master` (6565d1b); clippy and a
    build for `x86_64-pc-windows-gnu` by hand; the export and the roaming folder under Wine 9. No package was rebuilt here
    (GitHub's `client` jobs do).

## The user's answers (2026-12-22)

Asked interactively after the merge and the dry run; in full: `docs/lanes/server/QUESTIONS-ANSWERED.md` (SRV-Q43 to
SRV-Q47), `docs/lanes/client/QUESTIONS-ANSWERED.md` (CLT-Q190), `docs/OPEN-QUESTIONS.md` (Q2, still open). Every
recommendation was taken but one, the licence: GPL version 3 for the programs in place of a build without the
post-quantum key exchange.

- **M2 closed**, its section moved to `E22-archive.md`. **M1's checkpoint passed**; its one start on the user's Windows
  machine is still to come. M3 and M4 stay open.
- **The draft of the releases is ADR-0033**, with the user's addition: SemVer from 1.0 on. Seen while writing it in:
  the engine's identity was the major number from 1.0 on already, in `engine.rs` and in `versions.py`; but today's
  greeting refuses every other protocol number, so before 1.0 the protocol must learn to add, or each step on the wire is
  a major version.
- **What stops a release now**: the name alone among the questions (`names.sh` says "Q2" and exits 1), beside the day in
  `CHANGELOG.md`, `SECURITY.md`'s sentence and the environment `release`. The licence stopped it too, until
  `packaging/notices.toml` has the answer.
- **`.github/CODEOWNERS` is new**; it asks for a review, no more, until the user turns the ruleset's switch on.

## The client joins a server (2026-12-22, `e22-join`, after #1787)

`master` has E24 M8 T7c to T7e and T8b since 53e2e8ebc: what the release said, "the client cannot play on a server
yet", was no longer true. Looked at in the code, tried from the two packages, then written.

- **The case that counts, a host and two players with nothing but the two archives: it works.** Built from defba89e9
  (protocol v157), Linux x86_64, and the main case again from 73d985d94 (v158). The server's archive with its `server.toml`, of which only `bind` and `public_url`
  were filled in, as the README's "At home" says; the client's `data/` from its archive. No installation is in the
  sandbox, so **the packed `h3-client` opened no window**. In its place a small program of the try (not kept) ran the
  same crates' code from the dialog on, with an invented font: `[network] server` read from a `settings.toml`, TCP/IP,
  Host, the second player's Search, the list, Join, the scenario screen, a chat line, Begin, to the point where play
  opens. `h3-map-view connect` then took both seats again from `seats.toml` and played on, by a plain player that mostly
  ends its turns; longer games it opened and joined itself. The map: `fixtures/maps/e10-start-36.h3m`.
- **Seen so:** a connection cut for two seconds; seats left and taken again; 150 days with battles and a restart of the
  server in between (both back after four seconds); every record the server's, byte for byte; `seats.toml` its owner's
  alone, no token in what the shell's code prints. Through Caddy with a certificate of its own: `wss://` works, and is
  refused while the system does not trust that certificate.
- **What an operator must know, now in the README:** `anonymous = false` shuts the client out (Host: `NotLoggedIn`),
  so `server.toml` says to leave it; another address of the same server is refused ("the welcome names …"); two games
  left unfinished from one address block a third (`TooManyGames`) until they are over, given up by all or void after
  three days. The defaults were not changed.
- **For the map-client lane** (its inbox): a refused Host says nothing in the window; the menu has no way back into a
  game begun.
- **What came with it and concerns the package:** no write around the guard (clippy's bans hold); one new file,
  `seats.toml`, beside `pins.txt`; one new key, `[network] server`; no new file beside the program (the allow-list
  holds unchanged); the seat's token is printed by `h3-map-view connect` alone, which is not packed.
- **The windows themselves** were seen by E24's runs on Xvfb with the original's files, two clients on a local server
  (`E24-log-m8.md`, T7c to T7e, T8b: the list, Host, Join, Begin, play to the end, leaving, Save and the return), on
  this code but not from a package. **Nobody has seen:** the packed client with a server on a real desktop, on
  Windows at all; two machines; the internet's delay (each command waits for its answer, E24's review list, 21).
- **The test** that asked for the sentence while `CLT-STUB-6` stands now reads what the stub's reason and the client's
  commands say, and holds four texts against it, the server's README among them. Online needs no stub of its own:
  `CLT-STUB-6`, narrowed by T7c, names it.
- *Checked* at 73d985d94: `clients/scripts/check.sh` whole, the packaging's and the client package's tests, five of
  xtask's checks, `test-archive.py` for both archives, `try-archive.sh`, `try-client.py`. Not here: `try-service.sh` (it
  needs systemd), the Windows archives (GitHub's `package.yml` does both), the engine's own suites (no Rust line changed).
- **SRV-Q47's condition is not called met here**: that is the user's, after the hand test (M4 T6, step 6).

## The name (2026-12-28, `e22-hommage`)

The user: "Take HoMMage" (Q2, with the criterion and the refused names). Renamed at once, since it is free before the
first release and costs players and hosts something after it. `HoMMage` in texts and titles, `hommage` in identifiers,
"an unofficial rules engine for Heroes III" with it: the window's title, the desktop entry, Windows' description, the
copyright line, the release's title, the head of each README.

| What | Before | Now |
|---|---|---|
| the links | `h3://` | `hommage://` (letters only) |
| the desktop entry; its mark | `homm3-h3-link.desktop`; `X-Homm3-Link=1` | `hommage-link.desktop`; `X-HoMMage-Link=1` |
| the user's folder of the system | `homm3` | `hommage` |
| the client's program, archive | `h3-client`, `homm3-client-<v>-<target>` | `hommage`, `hommage-client-<v>-<target>` |
| the server's program, archive | `h3-server`, `homm3-server-<v>-<target>` | `hommage-server`, `hommage-server-<v>-<target>` |
| the source; the image, its archive and compose folder | `homm3-…` | `hommage-<v>-source`; `hommage-server`, `hommage-server-<v>-image`, `…-compose` |
| the service, its user, its folders | `h3-server.service`, `/opt/h3-server`, `/var/lib/h3-server` | `hommage-server.service`, `/opt/hommage-server`, `/var/lib/hommage-server` |
| the copyright line | the authors of homm3 | the authors of HoMMage |

- **The programs' names** (decision 16, *provisional*): cargo's stay, the archive's scripts name the file, and a program
  calls itself by its own file's name (`program()` in both `version.rs`; without `.exe`, whatever its case). A test starts
  the server's program as `hommage-server` and reads its usage, version and an error; the client's trial
  (`packaging/try-client.py`) reads the packed one's. A text for a checkout's reader
  (code comments, the lanes' docs) says `h3-client` and `h3-server` as before.
- **The registered link's command on Windows** is told from another program's by this program's own file name too, so a
  client renamed by its player still finds and removes its own.
- **Nothing moves the old folder, link or desktop entry**: nothing was released. Who tried a build before this day has
  `homm3` in their system's folder, and takes the old link back with that build's `unregister-link`.
- **The window's title** is the project's name and line; the map client's kits find the window by `HoMMage`
  (`H3PLAY_TITLE`).

**Left as it was, on purpose:**

- *The repository* `ChristopherRotter/homm3` and every address with it (the downloads' check, the image's labels, the
  packages' texts, `SOURCE.txt`): the user's own step.
- *The crates' prefix, cargo's packages and programs*, thread and test folder names, the tools for building
  (`h3-view`, `h3-map-view`, `h3-server-bench`, `h3-server-journals`).
- *The environment variables* `H3_INSTALL`, `H3_PLAYER_DIR` (both in the player's `README.txt` and the client's help),
  `H3_CLIENTS_DIR`, `H3_BUILD_COMMIT`: the harness, the kits and the gates set them.
- *What is on the wire*: the server's name in its greeting and card (`h3_server::server_name`, `h3-server <version>`),
  the clients' in their hello (`h3-client`, `h3-view <version>`, `h3-map-view <version>`, `h3-server card`). For people
  to read; nothing compares them, so they could change with any release.
- *What is in a file*: `by` in the first line of `players.log` and of a ladder's log, `program` in a backup's manifest
  (`h3-server <version>`; told when a file is newer than the build, never compared; golden texts of the tests and the
  upgrade test's fixture hold them); **the first line of the client's saves** (`# A saved game of the h3-view shell`, `# A saved
  network game of the h3-client shell`), by which a save is known: changed, every save before it is none.
- *What is signed or derived*: the strings `h3-login-v1`, `h3-rekey-v1`, `h3-welcome-v1`, `h3-card-v1`, `h3-list-v1`
  (`h3-protocol`'s `account.rs`), part of every signature, and `h3-account-v1:`, the salt of an account's key: a rename
  breaks every client, list and pinned card, the last one every account.

*Checked* at c1cbbe4b8: `h3-server`'s tests and clippy, `clients/scripts/check.sh` but for its coverage (in the crates
under the gate only a comment of the settings file changed), clippy for the clients' Windows code, the packaging's tests,
xtask's five checks, `names.sh`. The server's archive for x86_64 Linux built and tried (`try-archive.sh`), the client's
for Windows built and tried under Wine (`try-client.py`; `register-link`, `open`, `unregister-link` with what they leave
in its registry), the source archive packed. Not here: the image, compose and the service (no docker daemon, no systemd:
`package.yml` does them), the Linux client's archive, `release.yml`, a real Windows, a desktop, the window with the game.

## M4 T8 — The first start asks; the copy, the update, the install's own files (2026-12-28, `e22-first-start`)

**The user started the Windows client package on 2026-12-28**: it started at once, and a single game was played (a bug
found there is in the map-client lane's inbox). What was missing, in the user's words: "it did not ask me for my
installation path, nor did it offer to copy the assets into the local directory (preventing accidental manipulation or
deletion in the future)." It did not ask because it had found the game by itself, which it told on the console alone.

Asked for in three steps on the same day, each changing the one before; the words are in the epic, M4 T8:

1. The questions before the window, and a copy: first planned for a folder of the user's (`%LOCALAPPDATA%`).
2. The copy in the program's own folder, in plain sight, and before it "update an older install, or a new one?".
   *Read so (provisional)*: an older install of this program. The original is never patched.
3. Settings and saves in the install too. This replaces the rule of T1 (E28 M1 T1): all of the player's files in the
   user's own folder, because an update was then "unpack anew and delete the old folder". With an update of its own
   the program leaves them where they are, so the reason is gone.

How it is built: `clients/README.md`, "The player's program, its folders and its package". Why so:

- **The guard has no exception for the copy.** `writes` knows an installation by `Data/H3bitmap.lod`. The copy's archive
  of that name is written under another and renamed as the very last step, so the folder is open while it is made and
  closed from then on, by the same rule as every other. A target in an installation, by a link or by name, is refused
  before the first byte; so is a source inside the target. Tested, each with the installation's files compared before
  and after. The install's folder itself stays writable: `game` lies below it, not above.
- **What the client reads was taken from its code**, and a test reads the code again: a file of the original's opened
  somewhere new, and not in the copy, fails.
- **The manifest** (`FILES.txt`, written by `archive-client.sh`, compared with the archive by `test-archive.py`) names the
  program's file too: the project gets another name, and an update must replace `h3-client.exe` by one called otherwise.
  The first line, not the program's name, says what the folder is. A name that is not at the top or under `data/`, or that
  is one of the player's files, makes the whole list refused.
- **An update** stages the new files beside the old, moves the old aside, puts the new in place and the list last: until
  the list is there the next start, or the next update, puts the old ones back.
- **What stays in the user's own folder** is what is secret. **Found on the way:** the file of a server's game
  (`<name>.GM<n>`) holds the key to that save, so whoever has it can load it. Those files therefore stay in `games` there,
  apart from this machine's saves in `saves`; the lists show both. Whether they should lie with the others is a question
  to the user.
- **A person is there** when standard input is a terminal and the driver is not `dummy`. So from a Linux desktop's icon
  nothing is asked, and it goes on as before.

**Found by trying it** (the packages under Wine 9, the Linux program under Xvfb):

- On a full disk the broken-off copy could not be removed: its finished files are read-only already, and Windows does not
  remove those on a drive of an older format. The mark is taken off first now, for the copy's own files alone. The first
  form of that fix would have taken the guard's refusal for the system's and then unmarked a file *of the installation*;
  seen on reading it again, before it ran; a test holds it.
- An update rolled back and stopped once more, while its staged files were being removed, would have taken an old file,
  back at its place, for a new one and removed it. The staged list goes first now, right after the old files are back.
- Two starts of Wine in two mount namespaces have two servers and see no lock of each other: "the program runs just now"
  can only be tried in one.

**An independent review** of c5b63133f found no way into the original's folder, and ten faults around the update and the
texts, all fixed, each with a test that fails without the fix (taken out once each to see it):

1. *A folder called one to delete* that was the player's: the package unpacked straight into Heroes III, or among the
   downloads. Said now only when nothing but the package's files is in it, outside an installation.
2. *An update broken off could not be taken up*: the check for a whole install came before the putting right. Turned
   round, and tried by new starts at every moment (each move, each removal), with the program's name the same and another.
   An empty folder of the new version's was left at one of them.
3. *A file a virus scanner takes away* gave a success without a program, or the old program lost. A move from the staged
   files fails when there is none; an old file is never taken for a new one; what is lost is named. What is done is told
   by the new list kept in the work's own file, no longer by a staged file being gone.
4. *Windows' sharing violation* (32, 33) was not waited for, only "denied": both are, for renames and removals.
5. *Settings and saves of before the install* were gone from view: copied into it when it is set up, and told.
6. *A renamed program, a list that is missing* went on with the user's folder without a word: the name does not matter
   any more, the rest stops the start with the reason.
7. *`$H3_PLAYER_DIR` and a start in the install's own folder* mixed the two: the variable moves all of the files.
8. *A copy that lost one file* was cleared by the question alone, the player's own maps with it: only "Copy" clears, only
   what the copy's own list names, and nothing when anything else is there. Not mended in place: the archive that tells
   an installation is in it, so mending needs a way around the guard, and that way would lead into an installation the
   copy's file was moved to.
9. *"Go on" at every start* of an install that cannot be written: kept, in the user's own folder.
10. *A file of the player's with the name of a new one* was replaced: the update stops and names it.

**The second look** at those fixes found five smaller gaps, fixed on 2026-12-29, each with a test that fails without it:

- *An archive unpacked by hand over an update broken off* was refused for ever. The old version's: what is the same is
  kept, what is not gives way, and the start there goes on. The new version's or a third one's: that version stays, and
  what is left of the others goes. For this the work's own file has both lists: the old one's may be written over by then.
- *A map whose name is no text* blocked a copy broken off, as one side of the comparison was lossy. Both are now, and two
  maps of one lossy name are told apart by their number and lengths. A line's end in a name did the same.
- *Saves of a time in which the install could not be written* stayed out of view after it: copied in once, told, and the
  yes taken back. A save of a name that the install has already is left where it is, and named.
- *The update's lists were found behind an exact sentence.* By their own first line now. For every file that a later
  version must read (`FILES.txt`, `install.txt`, the two lists of installs, the work's and the copy's own files) a test
  holds the text of 0.1.0 word for word, so that no later edit of a constant goes unseen.
- *A program the player renamed* stayed as the old version unsaid: told after the update with the program to start, the
  links follow, and the update is refused while it runs.

And a settings file or a save written over waits for a program that has it open, as the other renames do.

**Seen under Wine**, with an invented installation (four archives that hold nothing): the three questions; a wrong folder
told and asked again; the copy; a second start without a question; the update of 0.1.0 (`h3-client.exe`) by 0.2.0
(`hommage.exe`, the same program under another name), the player's files and the copy the same bytes after it, the
updated one started; an update refused while the old one runs; the links following it; the package unpacked into the
game's folder, nothing written there; the copy deleted by Windows' `rd`. **Once more after the review and the rename**,
with two whole packages, 0.1.0 and the same source as 0.2.0: twelve updates killed while they staged and ten between
their moves or removals, each finished by the next start with the player's files and the copy the same bytes (one of them
through the dialogs: the new start proposes the half-updated install and puts it right before it asks); a file held for
1.5 s without sharing waited for, one held for good an error with the old version whole; a full disk told, and the copy
made once there was room; settings and a save of before brought in, `accounts.txt` not. **On Linux**: the questions in SDL's own box, in
the console without a display, none with nobody there. **Not seen:** a real Windows, its own look of the dialogs and its
Explorer; zenity and the portal's folder dialog (the container that builds the Linux package has no D-Bus headers, so it
knows zenity alone; without it the console asks); the game itself from a copy, since no original files were here.
