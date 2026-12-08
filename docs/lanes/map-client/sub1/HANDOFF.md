# Map client sub-lane 1 (`map-client-sub1`, E24 M6) — HANDOFF

Read after `docs/HANDOFF.md` and the lane's `docs/lanes/map-client/HANDOFF.md`, whose ownership,
autonomy contract, writer, engine side and checkpoints bind here. A temporary sub-lane
(`docs/08-work-process.md`, "Sub-lanes"; opened by the user 2026-12-04): the lane's paths,
branches (`map-client/e24-m6-<task>`), checks, scoped verify (`--scope map-client`) and consents;
one agent at a time. Tasks: `QUEUE.md` here. Traps: the lane's `TRAPS.md`. Budget and shape: the
lane HANDOFF's (three sessions).

## Current state

- **E24 M6** (the hero's screens: the epic's M6 section and "The parallel plan"): **refined**
  2026-12-04 at T0 with the user (the log's "M6 T0"); **T1 done** (the army's parts: T1a #1406,
  T1b1 #1416/#1427, T1b2 #1438, T1c1 #1446, T1c2 #1456); **T2 done** (the recruit dialog: T2a
  #1463, T2b #1470). **T3** (the hero screen) cut by the user 2026-12-06 into T3a (the facts,
  whole; the looks a public table), T3b (the screen drawn), T3c (its actions, in play): **T3a
  done** (#1483, protocol v114, game state hash v47, map import v33). **T3b** cut by the user
  2026-12-06 into T3b1 (the still) and T3b2 (the mouse): **T3b1 done** (#1489). **T3b2** cut by
  the user into T3b2a (the status line) and T3b2b (the boxes): **T3b2a done** 2026-12-06
  (thirty-one recordings exact; HEROSCRN's keys `cross-lane` by one word in the client lane's
  test). MCL-Q204 answered (a): **T3b3**, the engine's Catapult, a task of its own after T3b2b
  and before T3c. **T3b2b** cut by the user 2026-12-07 into T3b2b1 (the hero's own boxes) and
  T3b2b2 (the things' boxes): **T3b2b1 done** 2026-12-07 (twenty recordings exact); **T3b2b2
  done** 2026-12-07, whole (the user's choice: thirty recordings exact, the hero quick view
  built). **T3b3 done** 2026-12-07, whole (#1519: the core's Catapult a war machine's artifact,
  every hero record wearing it, game state hash v48, `cross-lane`). **T3c** cut by the user
  2026-12-08 into T3c1 (the screen in play, its buttons and the army's moves) and T3c2 (the
  artifacts' moves); **T3c1** cut again by the user mid-task into T3c1a (the moves and buttons
  recorded) and T3c1b (the screen in play, with the inbox's `judgement-day.window.txt` fix):
  **T3c1a done** 2026-12-08 (twenty-one recordings exact, the engine's army and flags after
  them the original's; design §6.10); **T3c1b done** 2026-12-08, whole (the user's choice: the
  hero screen hosted in play from the list and the map, its dismissal dissolved off the map, the
  army dialog's portrait; `judgement-day.window.txt` in step; design §6.11). **T3c2** cut by the
  user 2026-12-08 into T3c2a (the held artifact read, drawn and recorded) and T3c2b (the
  combinations and the moves in play), the stats while one is held a read of the engine:
  **T3c2a done** 2026-12-08 (`GameState::artifact_off`, `cross-lane`; twenty-two recordings
  exact, one the original's backpack gap, MCL-Q205; design §6.12). **Next: T3c2b**, then T4.
- **Beside it:** the lane (M8) and `map-client-sub2` (M7). The dialogs the town screen shows too
  are this sub-lane's (confirmed at T0): tell `sub2/QUEUE.md`'s inbox each one's entry for a town
  when it merges (T1c2's, T2b's and T3a's facts told).
- **Ids:** MCL-Q200 to Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q207**, **MCL-STUB-106**.
  Done tasks in full: `docs/epics/E24-log-m6.md`; the design: `E24-design-m6.md` (§6).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M6 into this
  queue's inbox in your next pull request.
- **Open pull requests:** **#1541** (T3c2a, `map-client/e24-m6-t3c2a`, `cross-lane`): watch it
  until it merges.
- **To do at T3c2b's start:** `script::tests::judgement_day_s_game…`'s pinned hash moved on
  `master` after #1530 (E12 T8c, #1532, #1534; now 17667319180829563894, the test with the
  installation staged): its window run again and the new hash pinned (TRAPS, "The shipped game is
  pinned by its hash").

## Recent sessions

- **2026-12-08, M6 T3c2a** (the PC's originals staged first, the PC gone soon after; the setup's
  baseline lost to a VM restart, CI's green Clients run on `master` taken; Wine set up). T3c2 cut
  with the user (T3c2a, T3c2b; the stats while held a read of the engine). Read the held
  artifact's paths; built `GameState::artifact_off` (`cross-lane`), `hero::Held` and
  `crate::held`; twenty-three recordings, twenty-two exact, one the original's backpack gap
  (MCL-Q205); MCL-Q206; the harness compares the artifacts and the cursor after the inputs.
  PR #1541.

- **2026-12-08, M6 T3c1b** (the PC's originals staged first, the PC gone soon after; the setup's
  baseline failed only on `judgement_day`'s pinned hash, moved on `master` by E09 T80's Grail;
  xdotool, x11-utils, ImageMagick installed for `h3play.py`). Taken whole (the user's choice).
  Read the close's dismissal and its callers' updates; built the timeline's ask, close and
  dismissal, `crate::hero_play`, the army dialog's portrait, `Key::B` (two `h3-client` test
  literals `cross-lane`, the user's consent); played the hero screen in
  play's window (every frame exact, every change the headless loop's); the window file's seven
  declines Escape, its run and the new hash. PR #1530.

- **2026-12-08, M6 T3c1a** (the PC's originals staged first, the PC gone soon after; CI's
  fingerprint on `master` for the setup's baseline; Wine set up, a ballast for the disk check;
  the VM restarted once mid-recording). T3c cut with the user (T3c1, T3c2), T3c1 cut again
  mid-task (the play's half being code). Read the click switch, the army's and the kingdom's
  presses, `hero_screen_army` and `hero_screen_show`'s close; built the screen's moves, buttons
  and windows (`hero/open.rs`), the CLI's in-process commands and the harness's clicks anywhere,
  Shift, keys and after-state; twenty-one recordings exact (one after the click's hover again).
  PR #1525.
