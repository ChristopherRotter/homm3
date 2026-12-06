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
  `town::panel`, `town::still`; every still exact whole, `h3map.py drawn`). **T2c** cut by the
  user 2026-12-05 into T2c1, T2c2, T2c3 (whole sequences of §7.13): **T2c1 done** (design §7.16:
  `town::hover`, `town::sequence`, `h3-map-view town-frames`; the opening, the closing and the
  hover's eight sequences exact, `drawn` compares every frame ours writes, `timelines/drawn.txt`).
  **T2c2** cut by the user 2026-12-05 into T2c2a and T2c2b: **T2c2a done** (design §7.17: the
  held box and the OK box, the arrows' scroll, the growth box (`town::growth`, the engine's
  ruleset), `MessageBox::place_at`; `list-five-left` and `dungeon-portal-cells` exact).
  **T2c2b done** (taken whole; design §7.18: `town::describe`, `town::quick`, `town::dwelling`,
  `Shows`; `castle-panel-right` and `rampart-right` exact; MCL-STUB-200 lifted). **T2c3 done**
  (taken whole; design §7.19: the garrison logic shared with M6's army dialog, the selection,
  Split, Space and the switches; every message steps first; the harness's live parts after each
  change): **T2 done**, every one of the 18 sequences and 28 stills exact.
  **T3** cut by the user 2026-12-06 into T3a (the screen in play, read-only: the facts from the
  engine's view, the three entries with `Open` and their boxes, the switch, Exit, the music) and
  T3b (the bars' moves, Space's second press); T3a cut again by the user at its partial end:
  **T3a1 done** (design §7.20: the screen hosted in play from the town list's picture and the map
  click with `Open` through the session, the switch by place, Exit, the music; `TownShown`,
  `town::played`, `town_screen::Kit`; MCL-Q303, Q304), **T3a2 done** (taken whole; design §7.21: a
  hero's entry hosted with no `Open`, the visit's boxes GENRLTXT 580 to 586 from the engine's
  events, six `<faction>-visit` sequences recorded and exact, `town-frames --engine` (play's facts
  against the recordings: the display pieces, the list's top and the Pond's none fixed in play);
  MCL-STUB-201); T3b taken whole, then cut by the user at the map's side: **T3b1 done** (design
  §7.22: the bars' moves read, recorded (six sequences, the harness's `enter` and `refused`),
  modelled (`town::sequence::bars`: `Screen::ask`, `refuse`, the windows) and hosted
  (`town_play::{Bars, Over, Hosted}`: the stacks' moves and M6's creature and split dialogs
  through the session; the heroes' moves a notice, MCL-STUB-203; no upgrade, MCL-STUB-202); Space's
  second press answered); **T3b2** (the map learns the heroes' moves, then they play) cut by the
  user at its start: **T3b2a done** (design §7.23: the map's model told at the screen's close,
  `reach::TownAfter`, `Closing::after`, `Loop::town_after`, `Hover::leave`, `relist`; no host
  gives it yet), **next T3b2b** (the moves played through `TownCommand::Heroes`, the close's
  `TownAfter` from the engine's view, a played window game; `MCL-STUB-203` lifted).
- **Beside it:** the lane (M5's T11b to T11d and closure, then M8) and `map-client-sub1` (M6,
  refined at its T0: the army's parts and the recruit dialog first). The dialogs the town screen
  shares with M6's windows are M6's (confirmed at both T0s): the town's own parts first, M6's
  hosted once merged (T6), a notice meanwhile.
- **Ids:** MCL-Q300 to Q399, MCL-STUB-200 to -299, MCL-QUIRK-200 to -299, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q305**, **MCL-STUB-204**
  (open: MCL-STUB-201, a visit's level-ups not over the town screen; -202, the creature dialog's
  upgrade over it; -203, the heroes' moves a notice in play).
  Done tasks in full: `docs/epics/E24-log-m7.md`; the design: `E24-design-m7.md` (§7).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M7 into this
  queue's inbox in your next pull request.
- **Open pull requests:** T3b2a's #1493 (`map-client/e24-m7-t3b2a`; T3b1's #1491 merged): watch it
  until it merges.
- **The harness:** `h3map.py town` records the town screen's stills (the runbook's "The town
  screen's stills"; about 25 s a still under Wine here), `h3map.py town-frames` its sequences
  ("The town screen's sequences"; about 125 ms a millisecond, the ten about 50 minutes a round:
  one `--only` per run from a loop). Needs `clients/capture/setup.sh`, `cargo build --release -p
  h3-map-client` and a ballast for the game's disk check (the lane's TRAPS). Ours: `h3-map-view
  town-frames <id>` and `h3map.py drawn` (since T2c1; `drawn_town_sequences` alone from Python
  for the town's sequences without the map's sets); play's facts against them: `town-frames <id>
  --engine`, `h3map.played_town_sequences` (since T3a2; seconds, no Wine).
- **Original data:** staged in the session's sandbox at T0 (the LODs, executables, sounds,
  videos, maps, the MP3s); a new sandbox stages them again (`docs/08-work-process.md`, "Cloud
  sandbox").

## Recent sessions

- **2026-12-06, M7 T3b2a** (T3b2 cut by the user at its start: the map's side first). #1491
  (T3b1) found merged; the originals staged from the user's machine (it left mid-session).
  Read the map's side of the moves and of every opening's close (`manager_run`'s full update
  after any town screen: no stale list); built the model's side with seven tests; `check.sh`
  and the scoped verify. Nothing recorded; no frames change until T3b2b's host gives `after`.

- **2026-12-06, M7 T3b1** (T3b taken whole, then cut by the user at the map's side into T3b1
  and T3b2). #1484 (T3a2) found merged; the originals staged. Six sequences recorded in two rounds
  (a VM restart mid-round: `--only` per id from a loop); all exact with the kept facts and with
  play's but `castle-swap` (a staged garrison hero); the windows' driving moved to the client
  (coverage's two builds); `town-bars.window.txt` played (41 of 41 exact).

- **2026-12-06, M7 T3a2** (offered in two or three; taken whole by the user). #1479 (T3a1) found
  merged; the originals staged; `master` merged in (M8 T2b2). Built the entry and the boxes; six
  visit sequences recorded (exact at once) and again with fixed armies; `town-frames --engine`
  found three gaps in play's facts (fixed): every sequence an engine's map can hold exact with
  play's facts. Judgement Day's local-only test still fails on `master` (not ours).
