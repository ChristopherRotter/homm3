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
  faithful first). **T1 done** (T1a1, T1a2, T1b1, T1b2a, T1b2b; design §7.1 to §7.13: the code
  readings, 28 stills recorded twice (`clients/map/town/set.toml`, `kept/`, their view's digest
  `view` since T2a), 18 sequences recorded twice (`sequences.toml`, `timelines/`)). **T2** cut by
  the user 2026-12-05 into T2a, T2b, T2c: **T2a done** (design §7.14: `h3_map_view::town`, the
  town tables read; every still's view exact), **T2b done** (design §7.15: the panel's layout
  `layouts/town.toml`, `h3_map_view::garrison` (shared with M6's army dialog),
  `town::panel`, `town::still`; every still exact whole, `h3map.py drawn`). **Next: M7 T2c**
  (the sequences, the bars' selection frames among them; also reads `dwelling_popup_town`,
  design §7.13), cut again at its start.
  T3 takes §7.13's open point (a second Space did nothing).
- **Beside it:** the lane (M5's T11b to T11d and closure, then M8) and `map-client-sub1` (M6,
  refined at its T0: the army's parts and the recruit dialog first). The dialogs the town screen
  shares with M6's windows are M6's (confirmed at both T0s): the town's own parts first, M6's
  hosted once merged (T6), a notice meanwhile.
- **Ids:** MCL-Q300 to Q399, MCL-STUB-200 to -299, MCL-QUIRK-200 to -299, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q303**, **MCL-STUB-200**.
  Done tasks in full: `docs/epics/E24-log-m7.md`; the design: `E24-design-m7.md` (§7).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M7 into this
  queue's inbox in your next pull request.
- **Open pull requests:** the one of `map-client/e24-m7-t2b` (T2b; T2a's #1437 merged): watch it
  until it merges. Its first commit (`h3_map_view::garrison`) was pushed alone for M6 T1c at the
  user's ask (sub1's inbox told).
- **The harness:** `h3map.py town` records the town screen's stills (the runbook's "The town
  screen's stills"; about 25 s a still under Wine here), `h3map.py town-frames` its sequences
  ("The town screen's sequences"; about 125 ms a millisecond, the ten about 50 minutes a round:
  one `--only` per run from a loop). Needs `clients/capture/setup.sh`, `cargo build --release -p
  h3-map-client` and a ballast for the game's disk check (the lane's TRAPS).
- **Original data:** staged in the session's sandbox at T0 (the LODs, executables, sounds,
  videos, maps, the MP3s); a new sandbox stages them again (`docs/08-work-process.md`, "Cloud
  sandbox").

## Recent sessions

- **2026-12-05, M7 T2b** (offered in two, the bars apart; taken whole by the user, the bars as
  shared code). The originals staged; `town_dialog_create`'s item constructions read; the
  garrison bars first, pushed alone for M6 (the user's ask); the panel, the still's facts, the
  whole screen drawn; the 28 stills captured again, ours exact whole in all 28 (the cursor the one
  fix); MCL-Q302. #1437 (T2a) merged.

- **2026-12-05, M7 T2a** (T1b2b found merged; T2 cut by the user: T2a the view at the stills, T2b
  the panel, T2c the sequences). The originals staged from the PC; `h3_map_view::town` (the table,
  the pieces and their frames, the opening's clock), `h3-map-view town`; the 28 stills captured
  again for their view's digest, ours' view exact in all 28 (`drawn`, recorded). #1433 merged.

- **2026-12-04, M7 T1b2b** (offered in two, the music apart; taken whole by the user). xdd.c's
  13. logs `play_music`'s calls (`H3MUSIC`); `town-frames`' `every` and `music`; the still
  `list-pair`; eight sequences recorded twice (design §7.13's "T1b2b"): the switches, Space, the
  closing by Exit, Enter and Escape, the music. #1417 (T1b2a) merged.
