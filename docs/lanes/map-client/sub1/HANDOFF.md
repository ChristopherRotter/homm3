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
  lifted). **T4** (the meeting and a garrison's exchange) cut by the user 2026-12-09 into T4a (a
  map garrison's exchange on T1c's army dialog) and T4b (the meeting): **T4a done** 2026-12-09
  (fifteen recordings exact; hosted in play as the army dialog; design §6.15). **T4b** cut by the
  user 2026-12-09 in four: **T4b1 done** 2026-12-09 (#1569: the screen as it opens and its status
  line; twenty-six recordings exact; design §6.16); **T4b2** cut by the user in two: **T4b2a done**
  2026-12-09 (the boxes and the portraits' hero screens; twenty-seven recordings exact; design
  §6.17; its follow-up the backpacks left stale after a hero screen, two recordings exact,
  MCL-Q207, Q208), T4b2b every move and OK's close; T4b3 an ally's hero's facts in the engine's view
  (**`cross-lane`, the user's consent given at the cut**), T4b4 the meeting in play. **Next:
  T4b2b** (cut it with the user at its start if it is big: likely the armies' moves, then the
  artifacts' and OK).
- **Beside it:** the lane (M8) and `map-client-sub2` (M7). The dialogs the town screen shows too
  are this sub-lane's (confirmed at T0): tell `sub2/QUEUE.md`'s inbox each one's entry for a town
  when it merges (T1c2's, T2b's and T3a's facts told).
- **Ids:** MCL-Q200 to Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q209**, **MCL-STUB-107**.
  Done tasks in full: `docs/epics/E24-log-m6.md`; the design: `E24-design-m6.md` (§6); the
  queue's done tasks: `QUEUE-ARCHIVE.md` (T1 to T3 moved there at T4a).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M6 into this
  queue's inbox in your next pull request.
- **Open pull requests:** **#1576** (T4b2a, `map-client/e24-m6-t4b2`, rebased on `master` after #1569
  merged) and **#1581** (its follow-up, `map-client/e24-m6-t4b2a-stale`, stacked on #1576: once
  #1576 merges, `git rebase --onto origin/master <#1576's head>`, its base set to `master`):
  watch both until they merge.

## Recent sessions

- **2026-12-09, M6 T4b2a's follow-up** (a second session, started while #1576's was finishing:
  it took T4b2a again in parallel, cut in three with the user, its PR #1579 closed as a duplicate
  by the user's choice; Wine with `libheif` held at noble-updates' version, the security mirror's
  newer one 404; the VM restarted once, files kept). Ported its one new finding onto #1576's
  branch: the backpacks (and after a right press the rest) left as drawn after a portrait's hero
  screen; `portrait-stale` and `-right` exact at the first round; MCL-Q207, Q208. PR #1581.

- **2026-12-09, M6 T4b2a** (the PC's originals staged first, the PC gone soon after; the setup's
  clients baseline CI's (light gates); Wine set up; the VM restarted once before any job). T4b2
  cut with the user (T4b2a the boxes and the portraits' hero screens, T4b2b every move). Read
  `swap_manager_proc`'s presses whole and the click handlers' right branches; built
  `meeting::pressed`, the press's input and children, the hero screen hosted over the meeting
  (`crate::hero::Run`, `step`), the harness's verbs; twenty-seven recordings exact (two fixed:
  the cursor of a right press showing nothing, the move after the hero screen's close). #1569
  merged meanwhile: rebased on `master`.

- **2026-12-09, M6 T4b1** (the PC's originals staged first, the PC gone soon after; the setup's
  clients baseline green, finished seconds before the first compiled edit; Wine set up; the disk
  check's ballast re-balanced before each recording). T4b cut with the user (T4b1 to T4b4; the
  ally's facts `cross-lane`, consented). Read `swap_screen_create` whole (its items by one reader
  sub-agent), the open, the refreshes and the hover; built `h3_map_view::meeting`, `h3-map-view
  meeting`, `h3map.py meeting`; twenty-six recordings exact at the first round. PR #1569.
