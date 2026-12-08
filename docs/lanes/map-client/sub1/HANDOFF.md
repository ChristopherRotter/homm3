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
  #1463, T2b #1470); **T3 done** (the hero screen, 2026-12-06 to -08, each piece cut with the
  user: the epic's M6 section, the log; design §6.5 to §6.14): T3a #1483 (protocol v114, game
  state hash v47, map import v33), T3b1 #1489, T3b2a, T3b2b1, T3b2b2, T3b3 #1519 (the engine's
  Catapult, game state hash v48, `cross-lane`), T3c1a #1525, T3c1b #1530, T3c2a #1541
  (`GameState::artifact_off`, `cross-lane`; MCL-Q205, Q206), T3c2b1 #1550 (the combinations'
  questions; the memory the client's per session), T3c2b2 #1552 (taken whole: the moves in play, the
  held reads the `Host` seam's G read `MCL-STUB-106`, the artifact cursor; `MCL-STUB-105`
  lifted). **Next: T4** (the meeting and a garrison's exchange), cut with the user at its start.
- **Beside it:** the lane (M8) and `map-client-sub2` (M7). The dialogs the town screen shows too
  are this sub-lane's (confirmed at T0): tell `sub2/QUEUE.md`'s inbox each one's entry for a town
  when it merges (T1c2's, T2b's and T3a's facts told).
- **Ids:** MCL-Q200 to Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q207**, **MCL-STUB-107**.
  Done tasks in full: `docs/epics/E24-log-m6.md`; the design: `E24-design-m6.md` (§6).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M6 into this
  queue's inbox in your next pull request.
- **Open pull requests:** **#1552** (T3c2b2, `map-client/e24-m6-t3c2b2`): watch it until it
  merges.

## Recent sessions

- **2026-12-08, M6 T3c2b2** (the PC's originals staged first, the PC gone soon after; the
  setup's clients baseline CI's (light gates); Wine, xdotool, `x11-utils` set up; the VM restarted
  once before any job). Taken whole (the user's choice). Read the cursor's type 4 and its hot
  spots; built `Host::artifact_held` (`MCL-STUB-106`), the seat's combinations, play's moves with
  the give-back, the artifact cursor (`Dialog::artifact`, play's `--drawn-cursor`) and
  `h3-map-view hero --pointer`; twelve held recordings exact with the cursor;
  `hero-artifacts.window.txt` run (every frame exact). sub2's inbox told. PR #1552.

- **2026-12-08, M6 T3c2b1** (the PC's originals staged first, the PC gone soon after; the
  setup's clients baseline green; Wine and `x11-utils` set up). T3c2b cut with the user (T3c2b1,
  T3c2b2; the once-per-player memory the client's, per session). Read the combinations' question
  after a drop, the right press's yes, `hero_give_artifact` and the close's give-back; built the
  questions in `hero::Open` (`Answer::Commands`, `Open::pending`, `with_combinations`), `rclick`
  in `h3-map-view hero` and the harness; twelve recordings exact; three stale `test_h3map.py`
  hero tests fixed. `judgement-day.window.txt` run again: the pinned 0xf52eed3082ca9bf6, every
  view's frames exact. PR #1550.

- **2026-12-08, M6 T3c2a** (the PC's originals staged first, the PC gone soon after; the setup's
  baseline lost to a VM restart, CI's green Clients run on `master` taken; Wine set up). T3c2 cut
  with the user (T3c2a, T3c2b; the stats while held a read of the engine). Read the held
  artifact's paths; built `GameState::artifact_off` (`cross-lane`), `hero::Held` and
  `crate::held`; twenty-three recordings, twenty-two exact, one the original's backpack gap
  (MCL-Q205); MCL-Q206; the harness compares the artifacts and the cursor after the inputs.
  PR #1541.
