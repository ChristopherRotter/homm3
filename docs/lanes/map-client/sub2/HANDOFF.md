# Map client sub-lane 2 (`map-client-sub2`, E24 M7) — HANDOFF

Read after `docs/HANDOFF.md` and the lane's `docs/lanes/map-client/HANDOFF.md`, whose ownership,
autonomy contract, writer, engine side and checkpoints bind here. A temporary sub-lane
(`docs/08-work-process.md`, "Sub-lanes"; opened by the user 2026-12-04): the lane's paths,
branches (`map-client/e24-m7-<task>`), checks, scoped verify (`--scope map-client`) and consents;
one agent at a time. Tasks: `QUEUE.md` here. Traps: the lane's `TRAPS.md`. Budget and shape: the
lane HANDOFF's (three sessions).

## Current state

- **E24 M7** (the town screen: the epic's M7 section and "The parallel plan"): **refined**
  2026-12-04 at T0 with the user. **T1 to T7 done** and the inbox's read-ins (each in
  `docs/epics/E24-log-m7.md`, the design `E24-design-m7.md` §7). **T8** (M7's closure): the
  reviewers and their fixes (§7.62), the checkpoint (kit `m7a`), **T8b** (§7.63, #1724) and
  **T8c** (kit `m7b`'s fixes, §7.64) **done**. **T6e** cut by the user 2026-12-21: **T6e1** (the
  town's Shipyard and the Conflux's University, §7.65 to §7.68) and **T6e2** (the
  town's Tavern with its Thieves' Guild button, with `MCL-STUB-208`, §7.69 to §7.72) **done**;
  **next T6e3** (the market's screens: the Marketplace, the Freelancer's Guild, the Artifact
  Merchants; screen 3, the artifacts' sale, recorded from a town by sub1's T6d3b, #1753) and
  **T6e4** (the Castle Gate; the user, 2026-12-22: included). **R6** (the Upgrade's offer asked of
  the engine, with the first day's facts, §7.85, §7.86) **done** 2026-12-22. M7 closes when T6e is done and a last kit passes (the user; its parts 2
  and 7 not yet run by hand).
- **Sounds** (the user, 2026-12-16): every client task names its sounds and sets its rows in
  `docs/exe/sounds.toml` (`docs/08-work-process.md`, "Sounds"); the town's rows are this
  sub-lane's (`owner = "map-client-sub2 (E24 M7)"`).
- **Beside it:** the lane (M8) and `map-client-sub1` (M6). The dialogs both screens show are
  M6's (both T0s): hosted here once merged (T6), a notice meanwhile.
- **Ids:** MCL-Q300 to Q399, MCL-STUB-200 to -299, MCL-QUIRK-200 to -299, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q314**, **MCL-STUB-209**;
  protocol **v142** (E12 T28b's `DaySpells`; the town screen's query and `Switch` since v139).
  Open: MCL-Q310 (the tactic line; the town lane's, its inbox told; (a) built at T6b3).
  MCL-Q309 answered (b) and built by the town lane at E09 T92b; MCL-STUB-205 lifted at T7c2. Open stubs: `MCL-STUB-206` (the hall's kingdom bar's boxes), `-207` (the
  replay's `--engine` build's visit), both T8's; `-208` lifted at T6e2. MCL-Q313 answered (c)
  at T6e2 (the town tavern's Recruit hint on another player's turn: an empty line).
  MCL-Q300, -Q303, -Q304, -Q308 answered at the T90 read-in.
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M7 into this
  queue's inbox in your next pull request.
- **Open pull requests:** T6e2's and `MCL-STUB-208`'s **#1762** (`map-client/e24-m7-t6e2`, not
  cross-lane); watch it until it merges, then correct this line. T8c's and T6e1's #1741 merged
  2026-12-21.
- **M6's dialogs' sequences** (since T6d2): `town-frames --only <id>` of `hero-screen`,
  `hero-right`, `castle-upgrade` (about four minutes each under Wine), `dungeon-levels` (two) and
  since T6d3 `castle-morale` (MCL-Q312's); all five in `drawn` since T6d3 (the replay takes the
  kept armies, experience and level-up offers into its engine game: `town_frames/heroes.rs`,
  `levels.rs`, §7.52, §7.53).
  Since T6e1 `shipyard-build` (with `every` over the ship's show), `shipyard-poor`, `university`
  and `university-none` (`town-frames --only <id>`, in `drawn`); play's `town-shipyard` and
  `town-university` (`h3play.py run`). Since T6e2 `tavern-hire` and `tavern-visitor`
  (`town-frames --only <id>`, the situation's `tavern = true`: the engine's offers and rumour
  written into the original from `h3-map-view tavern <situation> --offers`; `setup.sh` with
  `H3_VIDEOS` naming `tavern-videos.vid`: the TRAPS), in `drawn`; play's `town-tavern`.
- **The town events' sequences** (since T6c2): `h3map.py frames --only <id> --no-check` of
  `seat-town-event`, `-many`, `-start` and `turn-town-visit` (about eight minutes each under Wine,
  `turn-town-visit` three; nothing compiling beside: the TRAPS), then `frames --reuse --only <id>`
  after each change of the viewer (seconds); all four in `drawn` since T6c3b.
- **The hall's sequences** (since T4c2): `town-frames hall-<id>` asks the engine for the hall's
  facts and the build (the runbook's "The town screen's sequences"); seconds each, no Wine.
- **The town-only windows' sequences** (since T6a2): `town-frames --only <id>` of `smith-*`,
  `transformer*` and `describe-*` (about two minutes each under Wine); ours since T6a3 by
  `drawn_town_sequences` (seconds each, no Wine); the Transformer's with play's facts since T6a4
  (`played_town_sequences`; the Blacksmith's visitor's random army is no engine's).
- **The hall in play** (since T4d1): `map/games/town-build.window.txt` on `castle-hall`'s map
  (`h3play.py run`, the release build; the runbook's "A game by hand in play"), about a minute;
  since T4d2 `town-fort.window.txt` (the same map) and `town-ally.window.txt` (`ally-play`); since
  T5d1 `town-windows.window.txt` (`castle-mixed`) and `town-book.window.txt` (`castle-book`); since
  T5d2 the hires': `town-hire` and `town-fort-hire` (`castle-mixed`), `town-horde`
  (`castle-horde`), `town-portal` (`dungeon-portal`); since T6a4 `town-smith` (`castle-smith`) and
  `town-transformer` (`necropolis-transformer`); `h3play.py`'s `rclick` for the right button; since
  T6b4 `town-thieves` (`den-four`: the Den's window), `rdown` and `rup` to hold the right button;
  since T6c4 `town-events` (`castle-events`, `h3play.py run --humans 0`: a single game) and
  `town-events-seat` (the same map, a hot seat): the turn start's boxes; since T6d4 `town-dialogs`
  (`castle-upgrade`: the bars' dialogs) and `town-levels` (`levels-play`, a play situation: an
  entry's and an opening's level-ups); since T7c2 `town-build-visit` (`build-visit-play`: a
  build's visit, both heroes' boxes and level-ups); `town-game` (`game-play`, to day 9 since
  T7c3, about 25 minutes).
- **The Thieves' Guild's stills** (since T6b2): `h3map.py thieves [--only <id>]`
  (`map/town/thieves.toml`, about 20 s a still under Wine; the Den's and the Tavern's ways in);
  ours since T6b3: `h3-map-view thieves kept/thieves-<id>.toml`, `drawn --only thieves-<id>`
  (seconds a still, no Wine).
- **The fort's and the guild's stills** (since T5b): `h3map.py fort` and `guild` (the runbook's
  "The fort's and the guild's stills"; about 30 s a still under Wine), `seed = 1` for every guild
  still; ours: `h3-map-view fort` and `guild kept/<fort|guild>-<id>.toml`, `drawn --only
  fort-<id>`, seconds a still; a fort sequence's `generator` the original's state (the runbook).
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

- **2026-12-21 (night) to 22, M7 T6e2 and `MCL-STUB-208`** on `map-client/e24-m7-t6e2` (the
  originals and `tavern-videos.vid` staged at the start; #1741 found merged; the setup's full
  baseline passed). The user took T6e2 whole with `MCL-STUB-208`; one worker (about 4 h, resumed
  once after the server and the VM stopped) recorded, drew and played the town's Tavern
  (`tavern-hire`, `tavern-visitor` exact; `town-tavern` exact) and laid the University out
  read-only on another player's turn; the lead re-ran M6's map Tavern (`tavern.window.txt` and the
  thirteen recordings' digests the same) and built MCL-Q313's answer (c). Gates: `check.sh` whole
  (coverage 100 %), the scoped verify `--with-original-data`, `exe.py sounds --check`. A slip at
  the start: `git log`/`status` ran in the user's repo folder (no lock left: checked at once).

- **2026-12-21 (evening), M7 T8c and T6e1** (the originals and the user's `m7b` notes, log and
  records staged at the start; the setup's light gates passed). `m7b`: parts 1, 6 and 8 run (2
  without a command; 3 to 5 and 7 not run); two findings fixed as **T8c** (design-m7 §7.64: a
  walked-in town's quick close keeps the town's track, MCL-Q12 narrowed after the user's check
  in the original; a hero in and out of the garrison on one screen faces right); the adventure
  map's right presses to the lane's inbox. The user cut T6e in four and took **T6e1**: one
  worker agent (about 1.7 h) recorded, drew and played the Shipyard and the University (four
  sequences exact, both play games exact; `check.sh` whole, coverage 100 %; the scoped verify
  `--with-original-data` no failing step; `exe.py sounds --check` 156 sites); `MCL-STUB-208`
  (the University on another player's turn). `master` merged in (clean); **#1741** opened. A slip
  at the start: `git log`/`status` ran in the user's repo folder (no new lock: checked at once).

- **2026-12-16 (evening) to 17, M7 T8's checkpoint and T8b** (the PC left a minute into the
  session; staged again ~8 h later; `m7a`'s notes and log in the user's `clients/out/win/`). The
  hand test triaged (design §7.63), the review list read with the user, a lighter sound process
  chosen (shared #1719: the ledger, the press sample, a Sounds line); "distribute the work across
  subagents": two read-only readers, the ledger's and the docs' agents, five fixers one at a time
  (the log's "M7 T8b"); `MCL-STUB-8` lifted besides; after `master`'s merge (#1719, #1720) the
  University's and the Shipyard's press samples and the ledger's five rows built. Gates: check.sh
  whole (coverage 100 %), the scoped verify `--with-original-data` passed, `exe.py sounds
  --check`. Next: the kit `m7b`.
