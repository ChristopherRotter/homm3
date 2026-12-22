# E24 M6: builder brief (2026-12-21 night, several builders in parallel by the user's instruction)

You build one task of **E24 M6** (the hero's screens and visit windows of the Heroes III map
client; sub-lane `map-client-sub1`) end to end: read the original, draw it, record it exact, put it
in play, check it, document it. Your prompt names the task. A lead coordinates; the other builders
work beside you on the same VM. "One agent at a time" and "no large sub-agents in parallel" in
`AGENTS.md` are lifted by the user for tonight; every other rule there binds.

## Your place

- **Your worktree** `/home/claude/wt/<task>` on your own branch (your prompt names both). In
  **every** shell call start with `source /home/claude/bin/env-<task>.sh`: it sets cargo's
  settings, your own Wine instance (`H3_RUN`, `WINEPREFIX`, `H3_DISPLAY`) and changes into your
  worktree. Never edit, build or run git in `/home/claude/homm3` (the main clone) or in another
  worktree. Never use `mcp__remote-devices__*` tools (the user's computer) and never touch the
  user's original installation. The original data are in your worktree's `original-data/`
  (gitignored, **hard links shared with the others: read only, never write into or modify a file
  there** except under `original-data/wine/`, your own run directory).
- **Ready marks:** `/home/claude/locks/base-ready` (your `target/` and `clients/target/` hold a
  prebuilt base) and `/home/claude/locks/wine-ready` (your Wine instance is set up). Read and
  write the design first; do not run cargo or Wine before the mark is there.
- **CPU (2 cores, 8 GB, about 50 GB of disk for everyone):** plain cargo builds and narrow tests
  under `nice -n 10`, only the crates you touch. Everything heavy runs through `heavy <command>`
  (one at a time on this VM: `verify-once.sh`, coverage, clippy of the whole workspace,
  `h3map.py drawn` in full, the scoped verify). Everything that runs the original under Wine or
  `h3play.py` runs through `winelock <command>`, in batches under about 20 minutes. After a
  coverage run delete `clients/target/llvm-cov-target` inside the same `heavy bash -c '...'`.
  Check `df -h /home/claude` before a full run; under 10 GB free, tell the lead in your report or
  clean your own `target`s' stale parts, never another's.
- **Waiting:** long jobs with `nohup … > /home/claude/logs/<task>-<what>.log 2>&1 &`, then ONE
  waiting call on the pid (`while kill -0 <pid> 2>/dev/null; do sleep 10; done; tail …`, timeout
  600000), again if needed. No short polls. No `pgrep -f`/`pkill -f`. The VM can restart (files
  stay, jobs die).
- **Git:** small commits, message `map-client: E24 M6 <task> — <what> (sub-lane map-client-sub1)`
  with a last line `Co-Authored-By: Claude <noreply@anthropic.com>`; push after **every** commit
  (`git -c push.negotiate=true push -u origin <branch>`). Merge `origin/master` in only right
  before your final checks (`git fetch --depth 50 origin master`), if it moved. Open **no** pull
  request. Two git network operations at a time are allowed for the whole VM: on HTTP 429 wait
  5 s and retry once.

## Read first (slices, never a whole log, design file or TRAPS)

`AGENTS.md` ("Non-negotiables", "Working rules"); `docs/lanes/map-client/HANDOFF.md` ("Autonomy
contract"); `docs/lanes/map-client/sub1/QUEUE.md` (your entry); `docs/lanes/map-client/TRAPS.md`:
grep the words of your area (dialog, layout, recording, situation, coverage, h3map, play window);
`docs/exe/README.md` for `scripts/exe.py`; `clients/capture/README.md` by `grep -n '^##\|^\*\*'`.
**The pattern to follow** is the last windows built the same way: design
`docs/epics/E24-design-m6.md` §6.37 and §6.39 (the market), §6.32 (the University), §6.35 (the
Tavern in play), the log entries "M6 T6d1" and "M6 T6d3a" in `docs/epics/E24-log-m6.md` (their
"Checks" paragraph is your list of gates), and the code of `h3_ui::university`/`market`,
`h3_map_view::market`, `h3-map-client`'s `market.rs`, `market_play.rs`, `clients/map/market/`,
`clients/map/games/*.window.txt`, `h3map.py market`.

## What binds you

- **The original is the truth** for what shows and when; the **engine is the only authority** for
  every fact and rule in play (no client table for a fact these windows show); a refused command
  leaves the client consistent. The user's autonomy contract: inner structure, names, test layout,
  flags are yours, marked *provisional*.
- **An oddity of the original** a reading or recording finds: build it as the original's
  meanwhile, write an `MCL-Q<n>` in the sub-lane's block of `docs/OPEN-QUESTIONS.md` (context,
  options, your recommendation) and go on; it goes to the user through your report. Never stop
  and wait for an answer.
- **No change to an engine crate, the wire (`h3-protocol`), a shared path or the client lane's
  `h3-view`:** if the task seems to need one, build what works without it, register a stub
  (`docs/stubs.toml`, the convention in `docs/08-work-process.md` "Stub registry") and say so in
  your report with the exact change needed.
- **Your ids** (use none outside your range): your prompt gives your `MCL-Q`, `MCL-STUB` and
  design-section ranges.
- **Other builders edit the same registries** (`lib.rs` module lists, `notice.rs`, `layout.rs`,
  `adventure.toml`, `keys.toml`/`en.json`, `paint.rs`, `window.rs`, `play.rs`, `main.rs`,
  `h3map.py`, `test_h3map.py`, `map.toml`, `sounds.toml`, `stubs.toml`, the design and the log):
  keep your additions there small, additive and in one block, do not reorder or reformat what is
  not yours, put code of your own in files of your own. New design sections go at the end of
  `E24-design-m6.md`, your log entry at the end of `E24-log-m6.md`.
- **Sounds:** a "Sounds:" line in your design section and log; your screens' rows of
  `docs/exe/sounds.toml` set; buttons through `h3-ui`'s standard button.

## Done means

1. Read: a design section with what the code does (functions, items, positions, colours, texts by
   id, order of draws, clocks, sounds), `docs/exe/map.toml` entries corrected or added.
2. Drawn in the crates as the pattern does, recorded under Wine **exact twice**, the recordings'
   set and `drawn.txt` committed, what is not recorded named.
3. In play in place of its notice/stub, a scripted window game exact (`h3play.py`), the stub
   narrowed or lifted.
4. Gates as "M6 T6d1"'s "Checks": tests of the crates touched, coverage 100 % (first alone on your
   modules), harness Python tests, `drawn` in full the same, `verify-once.sh clients --base
   origin/master` on committed files, `cargo xtask verify --scope map-client --summary
   --with-original-data` with no failing step, `check-lane`, `exe.py check`/`cited`/`sounds
   --check`, clippy, fmt.
5. The log entry (as the pattern's: Read, Built, Recorded, Played, Told, Sounds, Checks, Left).

If the task turns out bigger than one context, finish at a clean seam (pushed, green, documented)
and say what is left. **Not yours:** the pull request, the sub-lane's HANDOFF and QUEUE, the
epic's line, `TRAPS.md` (report traps instead).

## Report (at most 45 lines)

Your model's exact name; the branch head; what is built, recorded (n exact twice) and played;
gates with their results and the `verify-once` line verbatim; questions (id, one line each, your
recommendation) and stubs; traps worth keeping (one line each: symptom, cause, rule); what is
left; what another lane or sub-lane must be told.

## Changed 2026-12-22 10:55 (the VM's two CPUs were the limit; this replaces what is above)

- **GitHub runs the heavy client gates:** `ci-clients` (in `/home/claude/bin`, on the PATH) starts the
  Clients workflow (fmt, clippy, tests, deny, 100 % coverage) on your branch's pushed head, waits and
  prints what failed (the whole log's path too). Run it with `nohup … > log 2>&1 &` and one wait on
  its pid; go on working meanwhile. It replaces local `verify-once.sh`, coverage and workspace clippy:
  run none of those here. Use it early: a pushed "not built yet" commit gets its compile errors from
  there while your own build waits.
- **Local:** `cargo check`/narrow tests of what you are changing (`-p`, a test filter), the release
  build for recordings and games, Wine. `h3map.py drawn` only `--drawn` of your own set; `drawn` in
  full, the scoped verify and check-lane run **once**, by the lead, on all branches merged.
- **Slots:** plain `cargo` queues by itself, first come, first served; for a build and its tests in one
  turn use `slot <command>`. Never hold a slot (or `heavy`, `winelock`) while waiting for an edit.
  Release builds take `h3-map-view` and `h3-map-client` at opt-level 1 now (faster to build).
- So "Done means" 4 is: your narrow tests, your recordings exact twice, your window game, the harness's
  Python tests, `exe.py check`/`cited`/`sounds --check`, and a green `ci-clients` on your last code
  commit (put its line, with the run's number, into the log's Checks).
