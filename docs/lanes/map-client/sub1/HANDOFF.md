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
  #1463, T2b #1470); **T3 done** (the hero screen, 2026-12-06 to -08: T3a #1483 (protocol v114),
  T3b1 to T3b3 #1489 to #1519, T3c1a #1525, T3c1b #1530, T3c2a #1541, T3c2b1 #1550, T3c2b2 #1552:
  the moves in play, the held reads the `Host` seam's G read `MCL-STUB-106`); **T4 done**
  2026-12-09 to -10 (the meeting and a garrison's exchange, each piece cut with the user: T4a the
  exchange hosted as the army dialog; T4b1 #1569, T4b2a, T4b2b, T4b3a #1592 (protocol v133),
  T4b3b #1601 (`cross-lane`, MCL-Q212 to Q215), T4b4 the meeting in play (taken whole by the
  user: `crate::meeting_play`, the held reads of the hero dropped on, design §6.20); the log's
  entries, design §6.15 to §6.20). **Next: T5** (the spell book and the casts on the map; cut it
  with the user at its start, it is big: `cross-lane` with the client lane, consented at T0).
- **Beside it:** the lane (M8) and `map-client-sub2` (M7). The dialogs the town screen shows too
  are this sub-lane's (confirmed at T0): tell `sub2/QUEUE.md`'s inbox each one's entry for a town
  when it merges (T1c2's, T2b's and T3a's facts told).
- **Ids:** MCL-Q200 to Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q216**, **MCL-STUB-107**.
  Done tasks in full: `docs/epics/E24-log-m6.md`; the design: `E24-design-m6.md` (§6); the
  queue's done tasks: `QUEUE-ARCHIVE.md` (T1 to T3 moved there at T4a, T4 at T4b4).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M6 into this
  queue's inbox in your next pull request.
- **Open pull requests:** the T4b4 one (`map-client/e24-m6-t4b4`): watch it until it merges.

## Recent sessions

- **2026-12-10, M6 T4b4** (the PC's originals staged first; the setup's clients baseline CI's).
  Taken whole by the user (offered: the artifacts' moves in play cut off). Built by one worker
  agent: the meeting hosted in play, the held read of the hero dropped on, the switch for a
  session without it; `meeting.window.txt` 47 of 47 frames exact; no new question. T4 done.

- **2026-12-10, M6 T4b3b** (the PC's originals staged first, the shell videos and saves too; the
  VM restarted at the start, files kept; Wine's setup clean this time; the setup's clients
  baseline CI's). Offered a cut in two; the user took it whole. The original's owner tests read
  (§6.19); the user's calls: the engine takes the merge onto an ally's stack (MCL-Q212,
  `cross-lane`: `check_bar_owners`, `check_gift`; bench the same as `master`'s code), no
  combination question for an ally (MCL-Q213). Built and recorded by one worker agent: twenty-six
  recordings exact, the set's 110 earlier the same; MCL-Q214, Q215 open; the split onto an ally
  told to the adventure lane. PR #1601.
