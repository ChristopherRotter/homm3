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
  built). **T3b3 done** 2026-12-07, whole (the user's choice; the core's Catapult a war
  machine's artifact "the same way the other war machines are done", every hero record wearing
  it, game state hash v48, `cross-lane`; ninety recordings exact without the situations'
  Catapult). **Next: T3c** (the screen's actions and the screen in play; cut with the user at
  its start).
- **Beside it:** the lane (M8) and `map-client-sub2` (M7). The dialogs the town screen shows too
  are this sub-lane's (confirmed at T0): tell `sub2/QUEUE.md`'s inbox each one's entry for a town
  when it merges (T1c2's, T2b's and T3a's facts told).
- **Ids:** MCL-Q200 to Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q205**, **MCL-STUB-103**.
  Done tasks in full: `docs/epics/E24-log-m6.md`; the design: `E24-design-m6.md` (§6).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M6 into this
  queue's inbox in your next pull request.
- **Open pull requests:** **#1519** (T3b3, `map-client/e24-m6-t3b3`, `cross-lane`): watch it
  until it merges.

## Recent sessions

- **2026-12-07, M6 T3b3** (the PC's originals staged first, the PC gone soon after; CI's
  fingerprint on `master` for the setup's baseline; Wine set up). Taken whole (the user's
  choice); the data the user's: "the same way the other war machines are done". Read
  `hero_reset`'s and `load_hero_body`'s Catapult; built the gap-fill's link, `h3_heroes::catapult`
  and every record's Catapult; 169 replays and the reports re-recorded (hash lines only); the
  situations' `worn = []`; ninety hero recordings exact again. `master` moved under the branch
  (replay format 37): merged in, every replay verified as it was. Judgement Day's script hash
  pinned anew; its window run waits on the inbox's item (out of step since T2b). CI's bench gate:
  the day starts' +22 % brought to +0.5 to +3.6 % on `master` (the derive sets, the placement),
  five workloads re-baselined. PR #1519.

- **2026-12-07, M6 T3b2b2** (the PC's originals staged first, the PC gone soon after; the setup's
  baseline passed all gates; Wine set up, a ballast for the disk check). T3b2b2 taken whole (the
  user's choice). Read the press cases of the portrait, the artifacts, the army, the list and the
  buttons, `artifact_box`, `artifact_description_text`, `combination_assemble_prompt` and
  `hero_displayed_army` whole; built `hero::pressed`, `artifact_box`, the quick view
  (`status::hero_quick_view`, `[hero_quick_view]`); thirty recordings exact at their first run
  (the presses that show nothing with the cursor kept). PR #1513.

- **2026-12-07, M6 T3b2b1** (the PC's originals staged first; CI green on `master` standing for the
  setup's baseline: its own run failed on serde_json's advisories, fixed on `master` by #1498;
  Wine set up, a ballast for the disk check). T3b2b cut with the user (the hero's own boxes, then
  the things'). Read the press branch of `hero_screen_proc` and the hero's morale and luck boxes;
  built `hero::told` and `Open::press`, the harness's presses; twenty recordings exact at their
  first run. PR #1503.
