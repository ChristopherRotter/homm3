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
  faithful first). **T1a1, T1a2, T1b1 and T1b2a done** (design §7.1 to §7.13: the code readings,
  27 stills recorded twice (`clients/map/town/set.toml`, `kept/`), ten sequences recorded twice
  (`sequences.toml`, `timelines/`); `clients/map/town/base.toml` and `ab.toml` read by nothing
  until T2; MCL-Q300, Q301). **Next: M7 T1b2b** (the switches, Space, the closing, the music:
  the queue's entry), then T2 (which also reads `dwelling_popup_town`, design §7.13).
- **Beside it:** the lane (M5's T11b to T11d and closure, then M8) and `map-client-sub1` (M6,
  refined at its T0: the army's parts and the recruit dialog first). The dialogs the town screen
  shares with M6's windows are M6's (confirmed at both T0s): the town's own parts first, M6's
  hosted once merged (T6), a notice meanwhile.
- **Ids:** MCL-Q300 to Q399, MCL-STUB-200 to -299, MCL-QUIRK-200 to -299, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q302**, **MCL-STUB-200**.
  Done tasks in full: `docs/epics/E24-log-m7.md`; the design: `E24-design-m7.md` (§7).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M7 into this
  queue's inbox in your next pull request.
- **Open pull requests:** the T1b2a PR, `map-client/e24-m7-t1b2a`: watch it until it merges.
- **The harness:** `h3map.py town` records the town screen's stills (the runbook's "The town
  screen's stills"; about 25 s a still under Wine here), `h3map.py town-frames` its sequences
  ("The town screen's sequences"; about 125 ms a millisecond, the ten about 50 minutes a round:
  one `--only` per run from a loop). Needs `clients/capture/setup.sh`, `cargo build --release -p
  h3-map-client` and a ballast for the game's disk check (the lane's TRAPS).
- **Original data:** staged in the session's sandbox at T0 (the LODs, executables, sounds,
  videos, maps, the MP3s); a new sandbox stages them again (`docs/08-work-process.md`, "Cloud
  sandbox").

## Recent sessions

- **2026-12-04, M7 T1b2a** (T1b2 cut by the user: T1b2a the harness's sequences, the view's and
  the panel's; T1b2b the rest). `h3map.py town-frames`, ten sequences recorded twice (design
  §7.13): the opening's fades and first step, the hover and outlines, the held boxes (a dwelling's
  own popup), the eighth cell, the arrows, Split. #1413 (T1b1) merged. Judgement Day's pinned hash
  fails on `master` with the originals (the lane's inbox).

- **2026-12-04, M7 T1b1** (T1b cut by the user: the stills now, the sequences T1b2). The harness's
  town screen still (the frozen clock through the opening's fades, the still at 1 050 ms), the
  situations' `bits`, 27 stills recorded twice; three draws taken out (the start's bonus, a
  standard set's dwelling, a Golem Factory's creature). #1410 (T1a2) merged.

- **2026-12-04, M7 T1a2** (#1404 merged; T1a2 taken whole by the user, the seam offered declined;
  the garrison bar M6 T1c shares read here, told in `sub1/QUEUE.md`'s inbox). Read the panel
  (contents, bars, hover, presses, keys), the opening, a switch and the closing with their fades
  and music; VCMI 1.7.5 compared by reading its sources; T1b's list for the panel (design §7.11).
  No new question. The sandbox's setup baseline (`verify-once clients`) passed.
