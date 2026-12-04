# Map client sub-lane 2 (`map-client-sub2`, E24 M7) — HANDOFF

Read after `docs/HANDOFF.md` and the lane's `docs/lanes/map-client/HANDOFF.md`, whose ownership,
autonomy contract, writer, engine side and checkpoints bind here. A temporary sub-lane
(`docs/08-work-process.md`, "Sub-lanes"; opened by the user 2026-12-04): the lane's paths,
branches (`map-client/e24-m7-<task>`), checks, scoped verify (`--scope map-client`) and consents;
one agent at a time. Tasks: `QUEUE.md` here. Traps: the lane's `TRAPS.md`. Budget and shape: the
lane HANDOFF's (three sessions).

## Current state

- **E24 M7** (the town screen: the epic's M7 section and "The parallel plan"): **refined**
  2026-12-04 at T0 with the user (the full town; the static facts from the engine's ruleset;
  faithful first). **T1a1, T1a2 and T1b1 done** (design §7.1 to §7.12: the code readings, then
  27 stills recorded twice, `clients/map/town/set.toml` with its digests and `kept/` live parts;
  `clients/map/town/base.toml` and `ab.toml` read by nothing until T2; MCL-Q300, Q301). **Next:
  M7 T1b2** (the sequences, the queue's entry; cut with the user at its start), then T2.
- **Beside it:** the lane (M5's T11b to T11d and closure, then M8) and `map-client-sub1` (M6,
  refined at its T0: the army's parts and the recruit dialog first). The dialogs the town screen
  shares with M6's windows are M6's (confirmed at both T0s): the town's own parts first, M6's
  hosted once merged (T6), a notice meanwhile.
- **Ids:** MCL-Q300 to Q399, MCL-STUB-200 to -299, MCL-QUIRK-200 to -299, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q302**, **MCL-STUB-200**.
  Done tasks in full: `docs/epics/E24-log-m7.md`; the design: `E24-design-m7.md` (§7).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M7 into this
  queue's inbox in your next pull request.
- **Open pull requests:** #1413, `map-client/e24-m7-t1b1` (T1b1; T1a2's #1410 merged): watch it
  until it merges.
- **The harness:** `h3map.py town` records the town screen's stills (the runbook's "The town
  screen's stills"); a still takes about 25 s under Wine here, the set about 12 minutes. Needs
  `clients/capture/setup.sh` and `cargo build --release -p h3-map-client`.
- **Original data:** staged in the session's sandbox at T0 (the LODs, executables, sounds,
  videos, maps, the MP3s); a new sandbox stages them again (`docs/08-work-process.md`, "Cloud
  sandbox").

## Recent sessions

- **2026-12-04, M7 T1b1** (T1b cut by the user: the stills now, the sequences T1b2). The harness's
  town screen still (the frozen clock through the opening's fades, the still at 1 050 ms), the
  situations' `bits`, 27 stills recorded twice; three draws taken out (the start's bonus, a
  standard set's dwelling, a Golem Factory's creature). #1410 (T1a2) merged.

- **2026-12-04, M7 T1a2** (#1404 merged; T1a2 taken whole by the user, the seam offered declined;
  the garrison bar M6 T1c shares read here, told in `sub1/QUEUE.md`'s inbox). Read the panel
  (contents, bars, hover, presses, keys), the opening, a switch and the closing with their fades
  and music; VCMI 1.7.5 compared by reading its sources; T1b's list for the panel (design §7.11).
  No new question. The sandbox's setup baseline (`verify-once clients`) passed.

- **2026-12-04, M7 T0 and T1a1** (M7 refined with the user: four answers, each the
  recommendation; the lane inbox's two M7 entries taken; #1402, merged with `master` after M6
  T0's #1400, then merged). T1a cut by the user into T1a1 and T1a2; T1a1 read the town's view (the pieces, their
  frames and clock, the click map, the hover, the right click), the table generated and compared
  with VCMI 1.7.5 by script (scratch scripts, not kept), MCL-Q300 noted in the town lane's inbox.
