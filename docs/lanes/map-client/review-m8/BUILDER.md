# E24 M8: builder brief (2026-12-22, several builders in parallel by the user's instruction)

You build one task of **E24 M8, live play against the server** (the Heroes III map client's network
play: Rust, `clients/` workspace over the engine's root workspace; lane `map-client`) end to end:
build it, test it, check it, document it. Your prompt names the task. A lead coordinates; the other
builders work beside you on the same VM. "One agent at a time" and "no large sub-agents in parallel"
in `AGENTS.md` are lifted by the user for this session; every other rule there binds.

## Your place

- **Your worktree** `/home/claude/wt/<name>` on your own branch (your prompt names both). In
  **every** shell call start with `source /home/claude/bin/env-<name>.sh`: cargo's settings, your
  own Wine instance's names, and it changes into your worktree. Never edit, build or run git in
  `/home/claude/homm3` (the main clone) or in another worktree. Never use
  `mcp__remote-devices__*` tools (the user's computer) and never touch the user's original
  installation. The original data are in your worktree's `original-data/` (gitignored, **hard links
  shared with the others: read only, never write into or modify a file there** except under
  `original-data/wine/`, your own run directory).
- **CPU (2 cores, 8 GB, about 45 GB of disk for everyone).** *Every* cargo command runs through
  `b <command>` (one of two slots; it waits for one, so give the call a long timeout or run it in
  the background). Everything long (coverage, `verify-once.sh`, `check.sh`, `h3map.py drawn` or
  `h3shell.py drawn` in full, the scoped verify, workspace clippy) through `heavy <command>` (one at
  a time). Everything that opens a display (the original under Wine, `h3play.py`, a client window
  under Xvfb, the `*.window.sh` runners) through `winelock <command>`. Build and test only the
  crates you touch (`-p`), one narrow test filter while iterating. Do not change the env's
  `CARGO_*` settings (another setting rebuilds everything). After a coverage run delete
  `clients/target/llvm-cov-target` (or the root's) in the same `heavy bash -c '…'`. Your worktree's
  `target/` starts with the base's third-party crates built. Check `df -h /` before a full run;
  under 8 GB free, clean your own target's stale parts and tell the lead.
- **Waiting:** long jobs with `nohup … > /home/claude/logs/<name>-<what>.log 2>&1 &`, then ONE
  waiting call on the pid (`while kill -0 <pid> 2>/dev/null; do sleep 10; done; tail …`, timeout
  600000), again if needed. No short polls. No `pgrep -f`/`pkill -f`. The VM can restart (files
  stay, jobs die). While something long waits for a slot, go on writing.
- **Git:** small commits, message `map-client: E24 M8 <task> — <what>` with a last line
  `Co-Authored-By: Claude <noreply@anthropic.com>`; push after **every** commit
  (`git -c push.negotiate=true push -u origin <branch>`). Merge `origin/master` in only right before
  your final checks (`git fetch origin master`), if it moved. Open **no** pull request. At most two
  git network operations at a time for the whole VM: on HTTP 429 wait 5 s and retry once.

## Read first (slices, never a whole log, design file, QUEUE or TRAPS)

`AGENTS.md` ("Non-negotiables", "Working rules"); `docs/lanes/map-client/HANDOFF.md` ("Autonomy
contract"); `docs/lanes/map-client/QUEUE.md`, "### E24 M8 T7"; the epic's M8 section
(`docs/epics/E24-map-client.md`, "### M8"); `docs/lanes/map-client/TRAPS.md`: grep the words of your
area (server, seat, loopback, connect, coverage, window, runner). The design is
`docs/epics/E24-design-m8.md` (`grep -n '^### 8\.'` lists it): **§8.40 "For the build"** (the
original's network entry: items, rectangles, texts, messages, waits), **§8.41** (the proposal),
**§8.42 to §8.44** (the setup phase as built: wire, core, server, Begin). `docs/exe/README.md` for
`scripts/exe.py` when something of the original must be read again.

## What binds you

- **The original is the truth** for what shows and when; the **server is the only authority** for
  every fact, seat and choice; the server never trusts a payload; a refused request changes nothing
  and leaves the client consistent. The user's autonomy contract: inner structure, names, test
  layout, flags are yours, marked *provisional*. The shell's parts (`h3-view`, `h3-client`) are the
  client lane's code: built by this lane by the user's decision (the epic's M8 section), so change
  them where your task needs it and keep the look and the other modes (single, hot seat, load, save)
  as they are.
- **No freeze:** a window never blocks on the network; what waits is polled.
- **An oddity of the original:** build it as the original's meanwhile, write an `MCL-Q<n>` in this
  lane's block of `docs/OPEN-QUESTIONS.md` (context, options, your recommendation) and go on; it
  goes to the user through your report. Never stop and wait for an answer.
- **A server or protocol change** only where your prompt allows it; else build what works without
  it, register a stub (`docs/stubs.toml`, the convention in `docs/08-work-process.md` "Stub
  registry") and say in your report exactly what change is needed.
- **Ids and design sections:** only from the ranges in your prompt.
- **Other builders edit the same registries** (`lib.rs`, `main.rs`, `shell.rs`, `play.rs`,
  `window.rs`, `en.json`, `keys.toml`, layouts, `map.toml`, `sounds.toml`, `stubs.toml`, the design
  and the log): keep your additions there small and in one block, do not reorder or reformat what is
  not yours, put code of your own in files of your own. New design sections go at the end of
  `E24-design-m8.md`, your log entry at the end of `E24-log-m8.md`.
- **Sounds:** a "Sounds:" line in your design section and log for a screen; its rows of
  `docs/exe/sounds.toml` set; buttons through `h3-ui`'s standard button.
- Never commit anything of the original beyond identifiers and numbers (its texts come from the
  user's files through the key catalogue).

## Done means

1. Built and tested as your prompt says, in small files, documented (a design section: what, why,
   what is provisional, what is left; the log entry as the last ones': Built, Checks, Left).
2. Gates, on committed files: `cargo fmt` (both workspaces if touched), clippy `-D warnings
   --all-targets` on the touched crates, the touched crates' tests; coverage 100 % of lines and
   regions on the pure crates (`h3-view`, `h3-map-view`, `h3-ui`, `h3-protocol`, …; measure your own
   modules first); `clients/scripts/check.sh`'s gates through `heavy scripts/verify-once.sh clients
   --base origin/master` when the client workspace changed; `heavy cargo xtask verify --scope
   map-client --summary --with-original-data` with no failing step but `check-lane` on a cross-lane
   branch (then `cargo xtask check-lane --cross-lane`); for a change in `crates/`, `--scope server`
   too; what your prompt adds.
3. Pushed.

If the task turns out bigger than one context, finish at a clean seam (pushed, green, documented)
and say what is left. **Not yours:** the pull request, the lane's HANDOFF and QUEUE, the epic's
line, `TRAPS.md`, other lanes' inboxes (report what they need instead).

## Report (at most 45 lines)

Your model's exact name; the branch head; what is built and how it was run; gates with their results
and the `verify-once` line verbatim; questions (id, one line each, your recommendation) and stubs;
traps worth keeping (one line each: symptom, cause, rule); what is left; what another lane or
builder must be told.

## This session's map (who builds what, so that the pieces meet)

| Task | Worktree, branch | Owns | Ids | Design |
|---|---|---|---|---|
| T7b3 the client's setup link, the headless client | `b3`, `map-client/e24-m8-t7b3` | `clients/crates/h3-map-client/src/setup.rs` (+ `setup/`), `connect.rs`'s new flags, the setup runner | MCL-Q118-121, MCL-STUB-42-44 | §8.45 |
| T7c the shell's stage 2 | `t7c`, `-t7c` | `h3-view/src/shell/multiplayer.rs` (+ `multiplayer/`), `h3-client/src/network.rs` (new: the connection's life in the shell) | MCL-Q122-129, MCL-STUB-45-48 | §8.46 |
| T7d the network scenario screen | `t7d`, `-t7d` | `h3-view/src/shell/scenario.rs` (+ `scenario/`), `h3-client/src/network/setup.rs` (new: the screen on the link) | MCL-Q130-139, MCL-STUB-49-53 | §8.47 |
| T7e Begin into play, the two windows' runner | `t7e`, `-t7e` (starts after T7b3's link) | `h3-map-client`'s play on a seat a host hands it, `h3-client/src/network/begin.rs` (new) | MCL-Q140-145, MCL-STUB-54-57 | §8.48 |
| T8 drops, leaving, the end (design, then two builders) | `t8`, … | | MCL-Q146-155, MCL-STUB-58-65 | §8.49, §8.50 |
| T9's reviewers and fixers | `f1`, … | | MCL-Q156-170, MCL-STUB-66-75 | §8.51 |

**Ready mark:** `/home/claude/locks/ready-<name>`: your `target/` and `clients/target/` hold the
base's build. Read, design and write code first; run no cargo before the mark is there.

**The seam under T7:** `h3_map_client::setup` (T7b3's first commit gives it with its docs; the lead
passes its head on). One connection to a server, welcomed, in no game, then in a game in setup, then
the seat of the begun game: dial, the lobby's list asked again and again (`ListGames`), open, join,
each setup request, a chat line, Begin with the file's upload; **polled, never waited for** (blocking
helpers for the headless client only); what came as events with the last `SetupView` and the host's
list kept; at `GameJoined` it becomes the map client's `Remote` seat without a new connection; and
the conversions between `h3_view::shell::scenario`'s `Entry`/`Heroes`/records and the wire's
`MapSummary`/`SetupHeroes`/`SetupRecord`, both ways. `h3-view` stays pure and knows no protocol
type: its models take plain rows and states and give plain asks; `h3-client` translates.

## The user's answers (2026-12-22 00:15)

- **Server and protocol changes** for the rest of M8 (T8, the review's fixes): consented, `cross-lane`,
  the server lane reviewing. Keep them small, tested (coverage 100 %), a new protocol version only
  through the lead (one number per pull request; tell the lead before you take one).
- **MCL-Q115 (b)**: a session lost in the setup or while joining: GENRLTXT 329's box, then the main menu.
- **MCL-Q116 (a)**: the password edits shown, unused; no row marked with a password; the selection by the game's id.
- **MCL-Q117 (a)**: chat lines that come during the guests' wait at Begin are kept, shown once it ends.
