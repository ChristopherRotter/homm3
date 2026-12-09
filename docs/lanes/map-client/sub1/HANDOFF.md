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
  MCL-Q207, Q208), **T4b2b done** 2026-12-09 (taken whole by the user, the hero screen's parts
  shared through `hero::Child`; fifty-five recordings exact, both heroes' records and the cursor
  compared; design §6.18; MCL-Q209 to Q211); **T4b3** (an ally's hero) cut by the user in two:
  **T4b3a done** 2026-12-09 (its facts in the engine's view and on the wire, `cross-lane` with
  the consent given at T4b's cut: `h3_game::hero_facts_of`, protocol **v133**), T4b3b the
  meeting with an ally's hero drawn, recorded and compared (MCL-Q211 bears on it: OK gives a held
  artifact to the visitor whoever it came from); T4b4 the meeting in play. **Next: T4b3b** (cut it
  with the user at its start if it is big).
- **Beside it:** the lane (M8) and `map-client-sub2` (M7). The dialogs the town screen shows too
  are this sub-lane's (confirmed at T0): tell `sub2/QUEUE.md`'s inbox each one's entry for a town
  when it merges (T1c2's, T2b's and T3a's facts told).
- **Ids:** MCL-Q200 to Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q212**, **MCL-STUB-107**.
  Done tasks in full: `docs/epics/E24-log-m6.md`; the design: `E24-design-m6.md` (§6); the
  queue's done tasks: `QUEUE-ARCHIVE.md` (T1 to T3 moved there at T4a).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M6 into this
  queue's inbox in your next pull request.
- **Open pull requests:** T4b3a's, the one open on `map-client/e24-m6-t4b3a` (`cross-lane`):
  watch it until it merges.

## Recent sessions

- **2026-12-09, M6 T4b3a** (the PC's originals staged first, the PC gone soon after; the setup's
  clients baseline CI's (light gates)). T4b3 cut with the user in two (T4b3a the engine's view and
  the wire, T4b3b the screen). `hero_facts_of`, `observe`'s met ally's facts, protocol v133 (the
  session's `Viewer::met`, told in `GameFacts`, ended by the fold at the close); the golden fold
  and session tests take them (`teams-conquest-s1`'s meeting); no bench workload counts the change.
  Both lanes' inboxes told. Its PR: the one open on the branch.

- **2026-12-09, M6 T4b2b** (the PC's originals staged first, the PC gone soon after; Wine's
  `libheif` 404 again, fixed by naming noble-updates' version, TRAPS; the setup's clients baseline
  green). Taken whole by the user ("mostly the hero screen's"); built by one worker agent: the
  hero screen's input routing moved into `hero::Child` and shared, `meeting::Open`'s army
  selection, moves, refusals, split mode and dialog, Dismiss, the artifacts' picks, drops, swaps,
  questions, the arrows and OK's close (the held artifact to the visitor); `h3map.py meeting`
  compares both heroes' records and the cursor; fifty-five recordings exact, the set's old 55
  drawn the same; MCL-Q209 to Q211. `master` merged (M8 T4b's inbox note done). PR #1586, merged.

- **2026-12-09, M6 T4b2a's follow-up** (a second session, started while #1576's was finishing:
  it took T4b2a again in parallel, cut in three with the user, its PR #1579 closed as a duplicate
  by the user's choice; Wine with `libheif` held at noble-updates' version, the security mirror's
  newer one 404; the VM restarted once, files kept). Ported its one new finding onto #1576's
  branch: the backpacks (and after a right press the rest) left as drawn after a portrait's hero
  screen; `portrait-stale` and `-right` exact at the first round; MCL-Q207, Q208. PR #1581.
