# Map client sub-lane 1 (`map-client-sub1`, E24 M6) — HANDOFF

Read after `docs/HANDOFF.md` and the lane's `docs/lanes/map-client/HANDOFF.md`, whose ownership,
autonomy contract, writer, engine side and checkpoints bind here. A temporary sub-lane
(`docs/08-work-process.md`, "Sub-lanes"; opened by the user 2026-12-04): the lane's paths,
branches (`map-client/e24-m6-<task>`), checks, scoped verify (`--scope map-client`) and consents;
one agent at a time. Tasks: `QUEUE.md` here. Traps: the lane's `TRAPS.md`. Budget and shape: the
lane HANDOFF's (three sessions).

## Current state

- **E24 M6** (the hero's screens: the epic's M6 section and "The parallel plan"): **refined**
  2026-12-04 at T0 with the user (the log's "M6 T0"); **T1 done** (the army's parts): T1a (#1406:
  one message box and the creature dialog in `h3-ui`), T1b1 the creature dialog on the map with
  its facts (#1416, #1427: protocol v108, MCL-Q200), T1b2 the split dialog (#1438), T1c1 the army
  dialog as it opens (#1446, MCL-Q201) and **T1c2** its moves and the dialog in play (2026-12-05:
  `h3_map_view::army`'s clicks, `h3_map_client::army_play` hosting it over play's map in place of
  its notice; forty-seven army recordings exact; MCL-Q202, MCL-STUB-101). **Next: T2**, the
  recruit dialog (the queue's entry; its cut with the user at its start).
- **Beside it:** the lane (M5's follow-ups, then M8) and `map-client-sub2` (M7). The dialogs the
  town screen shows too are this sub-lane's (confirmed at T0): tell `sub2/QUEUE.md`'s inbox each
  one's entry for a town when it merges (T1c2's told).
- **Ids:** MCL-Q200 to Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q203**, **MCL-STUB-102**.
  Done tasks in full: `docs/epics/E24-log-m6.md`; the design: `E24-design-m6.md` (§6).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M6 into this
  queue's inbox in your next pull request.
- **Open pull requests:** the T1c2 branch `map-client/e24-m6-t1c2` (its number in the newest
  session entry): watch it until it merges.

## Recent sessions

- **2026-12-05, M6 T1c2** (the PC's originals staged first; the setup's baseline only the
  light gates; Wine set up, the disk check's ballast kept by a watcher). The whole of T1c2 at
  once (the user's choice). Read `town_garrison_click`'s modes 1 to 5, the right press and
  `split_dialog`'s bounds; the clicks as the engine's commands with the windows over the dialog
  their host's; the dialog in play (`army_play`, the timeline's `Question::window`, the session's
  `manage` and `view`, the status window's army after the close); the harness's new inputs and
  `closed` entries; twenty-two recordings exact at the first round; Leave Guards played in the
  window by `h3play.py` (`x11-utils` installed), its dialog exact against the captures.

- **2026-12-05, M6 T1c1** (the PC's originals staged first; the setup's baseline only the
  light gates, `master`'s Clients run green; Wine set up, the disk check's ballast kept by a
  watcher). T1c cut with the user after checking its overlap with M7 T2b (the bars: sub2's,
  being built: worked around, merged in from their branch, then `master` after #1443; the
  selection's frames added to their module as their note asked). Read `garrison_dialog_create`
  whole and its hover and procedure; built `h3_map_view::army` and `h3-map-view army`; the
  harness's `army`; twenty-five recordings exact once ours was given the parked pointer's hover.

- **2026-12-05, M6 T1b2** (the PC's originals staged first; the setup's baseline stopped,
  `master`'s Clients run green; Wine set up, the disk check's ballast). The whole of T1b2 at once
  (the user's choice). Read the dialog whole (design §6.2: its place its own, the edits' 0x200/0xC
  after every key, the procedure's [0, t]); built it in `h3-ui` (common, additive) and on the map
  (the OK's counts as the engine's `Move` or `Split`); the harness's `split`; fifteen recordings
  exact at the first round, recorded again.
