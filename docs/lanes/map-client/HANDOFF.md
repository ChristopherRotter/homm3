# Map client lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **E24** (`docs/epics/E24-map-client.md`; log `E24-log.md`, design `E24-design.md`): **M1** to
  **M5** closed and archived (`E24-archive.md`); M5's rules bind what follows: **the engine and
  the server the only authority**, **the shell on top**, **no freeze for loading content** (the
  epic's decisions). The crates `clients/crates/h3-map-view` (pure) and `h3-map-client` (its
  adapters, play and the `h3-map-view` binary); 56 situations and every sequence and scripted game
  as recorded (a viewer change runs `h3map.py drawn` first: the runbook, "Which captures a change
  needs"; the scripted ones need `h3` and `h3-server` in the root's `target/debug`). **Hand
  tests** (the user, 2026-12-05): kept to a minimum; a reported issue reproduced and its fix
  verified here before another kit. **M8** (live play against the server; the epic's M8 section,
  design `E24-design-m8.md`, log `E24-log-m8.md`): **T1** to **T4 done** (design-m8 §8.2 to
  §8.18); **T5a**, **T5b** done (§8.19 to §8.30: the view on a connection, the others' turns
  live, the waiting view's input and screens, the chat); **T5c** cut in three by the user
  (2026-12-14): **T5c1 done** (the server's clock, §8.31), **T5c2 done** (a drop and re-join in
  the window, §8.32), the agent's addition **T5c's check done** (2026-12-15, before T5c3 by the
  user: the replay's grafts kept in the window's start for its headless check, a quiet seat's
  keep-alive against the server's idle timeout; §8.33), **T5c3 done** (2026-12-15, kept whole by
  the user: the runner `clients/map/games/judgement-day.online.window.sh`, Red's window by mouse
  and keys against a headless Blue on a local server; §8.34): **T5 done**; **T6** (battles over
  the wire) cut in three by the user (2026-12-15, the queue): **T6a in progress** (the seat's own
  battle in the window, §8.35: built and loopback-tested; its window run against a server waits
  for the original data, the PC away), then T6b (two humans' battle, a computer's attack on a
  waiting seat, the battle's and a level-up's clocks, `MCL-STUB-33`, `-37`), T6c (Auto Combat,
  MCL-Q98, `MCL-STUB-31`, `cross-lane`). `SRV-STUB-10` deferred by the
  user until a view needs it; `[limits] host_map_file_bytes` 1 MiB since T2c3b. The pictures' and
  texts' conversion copies: `BACKLOG.md`'s refactoring target (T3b's `shared/`).
- **Sub-lanes** (the user, 2026-12-04; `docs/08-work-process.md`, "Sub-lanes"; the epic's "The
  parallel plan"): **`map-client-sub1`** runs M6 (`sub1/HANDOFF.md`, `QUEUE.md`), **`-sub2`** M7
  (`sub2/`), beside this lane's M8; their branches `map-client/e24-m6-…`, `-m7-…`. Ids by
  range: this lane MCL-Q94 to Q199, MCL-STUB-27 to -99, MCL-QUIRK-1 to -99; sub1 MCL-Q200 to
  Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199; sub2 MCL-Q300 to Q399, MCL-STUB-200 to -299,
  MCL-QUIRK-200 to -299. This queue's inbox stays the one inbox: its M6 and M7 entries are the
  sub-lanes' to take.
- **Open questions:** MCL-Q29 to Q46, Q48, Q49, Q58 to Q60, Q63, Q64, Q67 to Q74, Q76 to Q83,
  Q85 to Q88, Q92, Q93, Q95, Q96, Q100, Q105, Q108 (Enter on the map; none blocks); MCL-Q87
  and Q88 asked of the engine lanes.
  Answered lately: Q106 (b) and Q107 (c) (T5b2c4b), Q103 (a) and Q104 (b) (T5b2c3), Q102 (a)
  (T5b2c4), Q98 (T3's cut: the server plays Auto Combat one action at a time; T6).
  **Stubs** (`docs/stubs.toml`): `MCL-STUB-1`, `-4`, `-5`, `-7`, `-8`, `-11` to `-16`, `-20` to
  `-26`, `-31` (Auto Combat over the wire only since T4b), `-32` (a re-join inside a battle, T8),
  `-33` (the window's battles over the wire, T6), `-36` (the chat's cheat codes, line check and
  wrapped lines' count), `-37` (a level-up's time over the wire in the window, T6), `-38` (a
  window's re-join after the server cut the seat's record). Next ids **MCL-Q109**, **MCL-STUB-39**.
- **Open pull requests** (2026-12-15): none (T5c3's merged). T6a's branch
  `map-client/e24-m8-t6a` pushed, its pull request after the window's run (the user).
  The review branches `map-client/e24-m3-t7-review`, `-m4-t6-review`, `-m5-t8-review` are not for
  merging. Merged branches are the user's to delete (the proxy refuses it).
- **Ownership** (`lanes.toml`): this lane's crates in the client workspace (`clients/crates/h3-map…`: `h3-map-view`, `h3-map-client`), its data folder `clients/map/`, `docs/epics/E24*` and this folder; branches `map-client/<task>`; ids `MCL-Q<n>`, `MCL-QUIRK-<n>` (asset fixes), `MCL-STUB-<n>`; ADR drafts in `adr-drafts/`. **Common** with the client lane: the foundation (`h3-assets`, `h3-render`, `h3-sdl`, `h3-ui`, the workspace's `Cargo.toml`, `deny.toml`, `.gitignore`, `README.md`, `scripts/`, the string catalogue `clients/text/`, kept common by the user at T0) and the capture harness `clients/capture/` (the adventure lane changes it too): an additive change freely, a change in behaviour noted in the client lane's inbox. The rest of `clients/` is the client lane's (`h3-view` included).
- **The writer:** this lane adds what its situations need to `h3_map::writer` (the adventure lane's) in additive `cross-lane` pull requests, noted in that lane's inbox (`docs/formats/h3m.md`). It refuses an owner that is no player: a situation gives each owning colour a hero.
- **From E17** (`clients/README.md`; ADR-0020, ADR-0024): the decoders, the compositor, the SDL 3 adapter, the string catalogue, the gate, the harness (the original under Wine, `h3mem.py`, `h3map.py`: the runbook `clients/capture/README.md`).
- **The engine side:** `h3_map::parse` gives the raw map with every picture (`h3_map_view::art` reads it); the import keeps none; a view's objects come in tile order without an index (found in the file by type and anchor, `h3_map_view::engine`); `h3-server record` writes a whole game's record per player (protocol v76, record format 5); every shipped map imports (E09).
- **Checkpoints** per milestone (the autonomy contract below): fresh reviewers (one per area), the user's review list, a hand test on the user's machine where the window changed (`clients/out/win/`: a `.cmd` with the checks on screen, a notes file).

## Autonomy contract (agreed by the user, 2026-10-12, for the client lane; this lane's since the split, 2026-10-23)

- **Agent decides, marked provisional:** the inner structure of the client crates, names, test layout, CLI flags, caching, debug output; asset fixes whose source is a code reading or a reference frame (each an entry with its id). Mark it `provisional` (code comment or epic log).
- **Queue for the milestone review:** choices with a lasting cost that stay inside the lane: a light dependency (`png`, an MP3 decoder), the asset tables' and layouts' formats, a visual deviation from the original without a reference. List them in the epic's review list and go on.
- **Ask as an open question** (the user, 2026-10-22): every oddity of the original a reading or a recording finds becomes an `MCL-Q<n>` in the same task (copy, fix with the original's for the comparisons only, or an option; a recommendation); build it as the original's meanwhile.
- **Stop the line:** a change to an engine crate or another lane's paths (CLT-Q1 was one; a change to the client lane's paths, `h3-view` included), shared paths (CI, `lanes.toml`: a `shared/` PR), heavy dependencies (the window/audio library, a GPU stack, a UI framework, a video codec), licence questions (reading MMArchive's, homm3-unpacker's or DDrawCompat's code included), committing anything taken from the original beyond identifiers and numbers (ADR-0009), anything that would write into the installation. Write the question (`MCL-Q<n>`), stop that task and take the next independent one.

## Standing traps

Moved to `TRAPS.md`: the gate's and `h3map.py`'s staged files, a template's class in memory, `STALE` situations, one game at a time; the client lane's traps apply to the foundation and the harness (`docs/lanes/client/TRAPS.md`).

## Asset notes

The user's dictation (2026-10-12): `docs/lanes/client/ASSET-NOTES.md`; this lane's research items: `ASSET-NOTES.md` here.

## Recent sessions

- **2026-12-15, E24 M8 T6a** (in progress; T6 cut in three by the user; the PC away at the start:
  no original data). The seat's own battle in the window over the wire (§8.35): a server's battle
  holds no clock, the time it took moves the view's timer on; a turn run out in it lives on; the
  return waits for its `GameTurn`; the targets asked without waiting. Built, h3-map-view's and
  h3-map-client's tests passing, clippy clean, pushed. **Next:** stage the original data when the
  PC is back, run the window against a server with a battle (the runner's extension), then
  `check.sh`, the docs' last lines (epic, queue) and the pull request.

- **2026-12-15, E24 M8 T5c3** (kept whole by the user; the original data staged before the PC
  left). The runner: `judgement-day.online.window.sh` plays Red's seat in a window under Xvfb by
  `judgement-day.online.window.txt` (`h3play.py run --connect`; a refused key's step, a walk by
  clicks, a key's step, a chat line, End Turn; the drop and the expiry on day 2; quit on day 3)
  against a headless Blue in 1-minute turns, and checks every frame, the headless check, both
  records, the chat heard (`heard from player 0: hello`, new in the headless report) and the
  journal's commands. Passed. **T5 done**; next T6.

- **2026-12-15, E24 M8 T5c's check** (the agent's addition, taken before T5c3 by the user; the
  original data staged before the PC left). T5c2's three defects reproduced with two idle windows:
  (1) and (2) one (the replay's grafts not in the window's start: the headless check closed
  another human's turn at once), now kept (`Hosted::grafts`); (3) the server's idle timeout against
  an idle window (an error drops the window's report), now a keep-alive. Run again: every frame
  exact, the check all the same, both records the server's. Next T5c3.
