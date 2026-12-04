# Map client sub-lane 1 (`map-client-sub1`, E24 M6) — HANDOFF

Read after `docs/HANDOFF.md` and the lane's `docs/lanes/map-client/HANDOFF.md`, whose ownership,
autonomy contract, writer, engine side and checkpoints bind here. A temporary sub-lane
(`docs/08-work-process.md`, "Sub-lanes"; opened by the user 2026-12-04): the lane's paths,
branches (`map-client/e24-m6-<task>`), checks, scoped verify (`--scope map-client`) and consents;
one agent at a time. Tasks: `QUEUE.md` here. Traps: the lane's `TRAPS.md`. Budget and shape: the
lane HANDOFF's (three sessions).

## Current state

- **E24 M6** (the hero's screens: the epic's M6 section and "The parallel plan"): **refined**
  2026-12-04 at T0 with the user (the log's "M6 T0"); **T1a done** (#1406 merged: one message box
  and the creature dialog in `h3-ui`). **T1b** cut by the user at its start (2026-12-04): T1b1 the
  creature dialog on the map **with its facts** (the engine's view, `cross-lane` under T0's
  consent), T1b2 the split dialog; both recorded over the original's hero screen, the host masked.
  **T1b1 done** in two parts: part one (#1416 merged, `cross-lane`: the engine's facts at
  **protocol v108**, GAM-HER-004, GAM-HER-005, `MCL-STUB-100`; the map's dialog
  `h3_map_view::creature`), part two (eight recordings over the original's hero screen, all exact:
  `h3map.py creature`, `h3-map-view creature`, `clients/map/creature/`; the name the plural,
  MCL-Q200). **Next: T1b2** the split dialog (the queue's entry), then T1c, T2.
- **Beside it:** the lane (M5's T11b to T11d and closure, then M8) and `map-client-sub2` (M7).
  The dialogs the town screen shows too are this sub-lane's (confirmed at T0): tell `sub2/QUEUE.md`'s
  inbox each one's entry for a town when it merges.
- **Ids:** MCL-Q200 to Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q201**, **MCL-STUB-101**.
  Done tasks in full: `docs/epics/E24-log-m6.md`; the design: `E24-design-m6.md` (§6).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M6 into this
  queue's inbox in your next pull request.
- **Open pull requests:** the one of T1b1 part two (`map-client/e24-m6-t1b1b`): watch it until it
  merges.

## Recent sessions

- **2026-12-04, M6 T1b1 part two** (the PC's originals staged first; the setup's baseline green;
  Wine set up; the disk check's ballast twice). The whole of part two at once (the user's choice).
  The situations' `worn` and `map_primary`; `h3-map-view creature` (the engine in-process, the
  dialog alone at the creature's frame given); `h3map.py creature` (the frozen clock stepped after
  each input: the cursor, TRAPS). Eight recordings exact at the second round (the status line's
  hint after the Dismiss's hover the one fix); the lone Beholder's plural (MCL-Q200) built as the
  original's. The Upgrade's seam in `sub2/QUEUE.md`'s inbox.

- **2026-12-04, M6 T1b1 part one** (the PC's originals staged first; the setup's baseline
  stopped, `master`'s Clients run green; Wine set up). T1b cut with the user (the dialog with its
  facts, then the split; recorded over the hero screen, masked; later `cross-lane` into the ai and
  battle lanes to avoid duplication). Read the map's dialog (design §6.1); `Form::Map`; two
  workers in `/home/claude/wt-facts`: the engine's facts (the computer's morale and luck port
  moved to `h3_game::facts`, `h3_battle::stack_stats` public) and the client's builder
  (`h3_view::account` shared with the battle client). `master` merged three times (v105 to v107 taken:
  ours v108); #1412's setup moved Judgement Day's pinned hash, re-pinned here (the window game
  run again with `h3play.py`). Disk ran short: the stale baseline build and the coverage builds
  removed.

- **2026-12-04, M6 T1a** (the PC's originals, MP3s and videos staged first; the VM restarted once,
  the baseline replaced by CI's green Clients run on `master`). T1 cut with the user (three
  pieces; the message boxes made one rather than the map's grown). The boxes merged into
  `h3_ui::message` (on `h3_ui::input`), `h3_view::stats` moved to `h3_ui::stats`, both re-exported
  from `h3-view`; check.sh passed (coverage 100 %), both viewers' `drawn` as kept. The client
  lane's, the lane's and sub2's inboxes told.
