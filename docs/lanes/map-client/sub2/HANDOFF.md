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
  **T3** (the screen in play) cut by the user 2026-12-06 into T3a and T3b, each cut again:
  **T3 done** 2026-12-07 (T3a1, T3a2, T3b1, T3b2a, T3b2b; design §7.20 to §7.24): the screen
  hosted in play from the town list, the map and a hero's entry, the visit's boxes, the switch,
  Exit, the music; the bars' stacks' moves, the creature and split dialogs over it; the heroes'
  moves played through the session, the map told at every close from the engine's views
  (`engine::town_after`, `Closing::after`); `town-heroes.window.txt` and the three other town
  games read back exact. **T4** (the hall and its builds) written in full 2026-12-07 at its
  start (T4a the code read, T4b recorded, T4c drawn, T4d in play: the queue): **T4a done**
  (chosen by the user; design §7.25: the hall dialog, the build dialog, the build's show and
  flash, VCMI compared, T4b's recording list), **T4b done** (taken whole by the user; design
  §7.26: `h3map.py hall`, `map/town/hall.toml`'s 31 stills and eight `hall-*` sequences recorded
  twice, the reading confirmed throughout). **T4c** cut by the user 2026-12-07 at its start:
  **T4c1 done** (design §7.27: `town::hall`, `town::build` from the engine's ruleset and offer,
  `h3-map-view hall`, `drawn`'s hall stills; all 31 stills exact; MCL-Q305). **T4c2 done** (taken
  whole; design §7.28: the hall and the build's show in `town::sequence`'s `hall` module, the
  host's `Ask::Hall` and `Ask::Build`; all eight `hall-*` sequences exact; TWN-BLD-003 fixed
  `cross-lane`). **T4d** cut by the user 2026-12-08 at its start: **T4d1 done** (design §7.29:
  the hall and its builds on the town screen in play, the offer through `Session::offer`, Build
  through the session; MCL-Q305 answered (a) `cross-lane`: `TownBuildingsView::water`, protocol
  v122; `town-build.window.txt`). **Next: T4d2** (the map's side at the close, an ally's town;
  the queue's entry), offered whole or cut at its start.
- **Beside it:** the lane (M5's T11b to T11d and closure, then M8) and `map-client-sub1` (M6,
  refined at its T0: the army's parts and the recruit dialog first). The dialogs the town screen
  shares with M6's windows are M6's (confirmed at both T0s): the town's own parts first, M6's
  hosted once merged (T6), a notice meanwhile.
- **Ids:** MCL-Q300 to Q399, MCL-STUB-200 to -299, MCL-QUIRK-200 to -299, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q306**, **MCL-STUB-204**
  (MCL-Q305 answered at T4d1; protocol **v122** since T4d1, v121 M8 T2c3b's)
  (open: MCL-STUB-201, a visit's level-ups not over the town screen; -202, the creature dialog's
  upgrade over it; -203 lifted by T3b2b).
  Done tasks in full: `docs/epics/E24-log-m7.md`; the design: `E24-design-m7.md` (§7).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M7 into this
  queue's inbox in your next pull request.
- **Open pull requests:** T4d1's **#1532** (`map-client/e24-m7-t4d1`, `cross-lane`: the town view's boat
  spot and protocol v122, the user's consent); watch it until it merges (another protocol bump
  merged first moves T4d1's to the next version, as M8 T2c3b's v121 did). T4c2's bench follow-up
  #1527 merged.
- **The hall's sequences** (since T4c2): `town-frames hall-<id>` asks the engine for the hall's
  facts and the build (the runbook's "The town screen's sequences"); seconds each, no Wine.
- **The hall in play** (since T4d1): `map/games/town-build.window.txt` on `castle-hall`'s map
  (`h3play.py run`, the release build; the runbook's "A game by hand in play"), about a minute.
- **The hall's stills** (since T4c1): `h3-map-view hall kept/hall-<id>.toml` (the debug build
  with `--install`, the release one by `drawn`), `h3map.py drawn --only hall-<id>`; ours'
  digests in `town/kept/drawn.txt` as `hall-<id>`. Seconds a still, no Wine.
- **The harness:** play's town games (`map/games/town-*.window.txt`, `h3play.py run` with a
  situation's map; since T3b2b `town-heroes` on `castle-pair`): the release build, `xdotool` and
  `x11-utils`, no Wine. `h3map.py town` records the town screen's stills (the runbook's "The town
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

- **2026-12-08 (afternoon), M7 T4d1** (T4d offered cut at the screen's side against the map's;
  the user took T4d1 and MCL-Q305 (a) cross-lane in the same PR). #1523 (T4c2) found merged,
  #1527 (its bench follow-up) merged during the session; the originals staged from the user's
  machine at the start.
  Built the hall in play (the view's facts and the engine's offer, Build through the session,
  each faction's art at the opening and the switches); the town view's boat spot in the engine
  (protocol v122), checked against the 31 stills and eight sequences; a switch under the hall
  found and closed in the model. `town-build.window.txt` and the four town games read back
  exact. MCL-Q300's ship left open (a dynamic fact). `check.sh`, the scoped verify; PR #1532
  opened; CI's one red job the `h3-server` clock flake (re-run); `master` merged twice (#1530's
  Judgement Day pin taken).

- **2026-12-08, M7 T4c2** (offered cut at the opening, Exit and Cancel against the build's show;
  taken whole). #1517 (T4c1) found merged; the originals staged from the user's machine at the
  start (it left soon after). Built the hall and the build's show over the town screen; the flash's
  entries read again (96 and `game.pal`'s 128 on, not 110 and 142); the town's hover at the hall's
  end where the mouse moved; the town by its anchor (MCL-Q38). All eight sequences exact after an
  `h3-towns` fix the user consented to (an upgraded dwelling beside its base horde was never
  buildable; the town lane's inbox). `check.sh`, the scoped verify; #1523 merged by the user with
  the bench step red; four workloads re-baselined on a follow-up PR (the adventure inbox told).

- **2026-12-07 (night), M7 T4c1** (T4c offered cut at the stills and the sequences; the user
  took T4c1). #1511 (T4b) found merged; the originals staged from the user's machine at the start
  (it left soon after). Built `town::hall`, `town::build`, `h3-map-view hall` and `drawn`'s hall
  stills; read again the chain switch, the wrap and the constructor's name boxes (the Castle's
  at x, the others' at x − 1: the first run's 17 differences). All 31 stills exact. MCL-Q305 and
  the town lane's inbox; the battle client's catalogue test lists the two new tables (`cross-lane`,
  the user's consent). `check.sh`, the scoped verify; PR opened.
