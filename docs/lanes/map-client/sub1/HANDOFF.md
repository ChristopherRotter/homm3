# Map client sub-lane 1 (`map-client-sub1`, E24 M6) — HANDOFF

Read after `docs/HANDOFF.md` and the lane's `docs/lanes/map-client/HANDOFF.md`, whose ownership,
autonomy contract, writer, engine side and checkpoints bind here. A temporary sub-lane
(`docs/08-work-process.md`, "Sub-lanes"; opened by the user 2026-12-04): the lane's paths,
branches (`map-client/e24-m6-<task>`), checks, scoped verify (`--scope map-client`) and consents;
one agent at a time. Tasks: `QUEUE.md` here. Traps: the lane's `TRAPS.md`. Budget and shape: the
lane HANDOFF's (three sessions).

## Current state

- **E24 M6** (the hero's screens: the epic's M6 section and "The parallel plan"): **refined**
  2026-12-04 at T0 with the user (the log's "M6 T0"): the sketch plus a University, a map Tavern
  and a garrison's exchange; the battle's spell book and creature dialog moved into `h3-ui` with
  the client lane; the hero's facts (MCL-Q61, Q65, Q66) added to the engine's view by this
  sub-lane; the `cross-lane` consents for both. **T1** (the army's parts) cut by the user at its
  start into T1a to T1c (this queue). **T1a done** 2026-12-04 (the log's "M6 T1a"): one message
  box in `h3-ui` (`h3_ui::message`; `h3_view::message` its re-export) and the creature dialog
  moved there (`h3_ui::stats`), no window changed. **Next: T1b**, the creature dialog on the map
  with Dismiss and Upgrade, and the split dialog; then T1c, T2 (the recruit dialog).
- **Beside it:** the lane (M5's T11b to T11d and closure, then M8) and `map-client-sub2` (M7).
  The dialogs the town screen shows too are this sub-lane's (confirmed at T0): tell `sub2/QUEUE.md`'s
  inbox each one's entry for a town when it merges.
- **Ids:** MCL-Q200 to Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q200**, **MCL-STUB-100**.
  Done tasks in full: `docs/epics/E24-log-m6.md`; the design: `E24-design-m6.md` (§6).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M6 into this
  queue's inbox in your next pull request.
- **Open pull requests:** T1a's (`map-client/e24-m6-t1a`, label `cross-lane`): watch it until it
  merges.

## Recent sessions

- **2026-12-04, M6 T1a** (the PC's originals, MP3s and videos staged first; the VM restarted once,
  the baseline replaced by CI's green Clients run on `master`). T1 cut with the user (three
  pieces; the message boxes made one rather than the map's grown). The boxes merged into
  `h3_ui::message` (on `h3_ui::input`), `h3_view::stats` moved to `h3_ui::stats`, both re-exported
  from `h3-view`; check.sh passed (coverage 100 %), both viewers' `drawn` as kept. The client
  lane's, the lane's and sub2's inboxes told.

- **2026-12-04, M6 T0** (the session that opened the sub-lane: `shared/sub-lanes` #1397, the
  lane's `map-client/e24-sub-lanes` #1398). Surveyed the notices, the engine's decisions and
  commands, the readings, the client lane's battle dialogs and the facts the hero screen lacks;
  the user took each recommendation (four questions); the epic's M6 section, this queue's T1 to
  T8, the eight inbox entries moved here, MCL-Q61, Q65, Q66 answered. Docs only. Next: T1.
