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
  faithful first). **T1 to T6 done** (T6 cut by the user by window: T6a the town-only windows,
  T6b the Thieves' Guild, T6c the town events' boxes, T6d M6's dialogs over the town screen, the
  last **T6d4** in play 2026-12-15: §7.54 the bars' dialogs, §7.55 the visit's level-ups).
  The inbox's **E09 T90 read-in** done 2026-12-15 (design §7.56: the town screen's facts asked,
  `GameQuery::TownScreen`, the ship and the growth box's parts, `stub: MCL-Q303` lifted;
  `TownCommand::Switch` at each switch; MCL-Q308's `Close` dropped). **Next: T7** (a whole
  hot-seat game; written in full and cut with the user at its start: the market, the Tavern, the
  Shipyard and the University still notices until M6 merges them, a build's visit
  `MCL-STUB-205`, the Castle Gate's arrival a load once hosted), then T8 (M7's closure). Each
  done task: `docs/epics/E24-log-m7.md`; the design: `E24-design-m7.md` (§7).
- **Beside it:** the lane (M5's T11b to T11d and closure, then M8) and `map-client-sub1` (M6,
  refined at its T0: the army's parts and the recruit dialog first). The dialogs the town screen
  shares with M6's windows are M6's (confirmed at both T0s): the town's own parts first, M6's
  hosted once merged (T6), a notice meanwhile.
- **Ids:** MCL-Q300 to Q399, MCL-STUB-200 to -299, MCL-QUIRK-200 to -299, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q313**, **MCL-STUB-206**;
  protocol **v140** (the town screen's query and `Switch` read since the T90 read-in, v139).
  Open: MCL-Q309 (the guild's best hero by its type), MCL-Q310 (the tactic line; both the town
  lane's, its inbox told; (a) built at T6b3), MCL-STUB-205 (a build's visit not shown in play: its
  boxes and level-ups; T6d4). MCL-Q300, -Q303, -Q304, -Q308 answered at the T90 read-in.
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M7 into this
  queue's inbox in your next pull request.
- **Open pull requests:** the T90 read-in's (`map-client/e24-m7-t90`: the map client, its view,
  the harness's data; not cross-lane); watch it until it merges. T6d4's #1681 merged.
- **M6's dialogs' sequences** (since T6d2): `town-frames --only <id>` of `hero-screen`,
  `hero-right`, `castle-upgrade` (about four minutes each under Wine), `dungeon-levels` (two) and
  since T6d3 `castle-morale` (MCL-Q312's); all five in `drawn` since T6d3 (the replay takes the
  kept armies, experience and level-up offers into its engine game: `town_frames/heroes.rs`,
  `levels.rs`, §7.52, §7.53).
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
  entry's and an opening's level-ups).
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

- **2026-12-15 (afternoon), the inbox's E09 T90 read-in and MCL-Q308's drop** (chosen by the
  user before T7; the originals staged from the user's machine at the start). #1681 found merged.
  One worker: play asks `GameQuery::TownScreen` after the opening's `Open`, at each switch and
  after each command (the ship, the cells, the growth box's parts; `stub: MCL-Q303` lifted), sends
  `TownCommand::Switch` at each switch (never on another's turn); the replay's engine game the
  same; a server's late answer renews the town (`Screen::renew`, *provisional*); MCL-Q308's
  `Close` dropped; four questions answered. The new play situation `ship-play` and game
  `town-ship`. check.sh whole (0 missed regions), 65 drawn town sequences the same digests,
  21 town games exact, the scoped verify after `master`'s merge. The log's "M7 T90 read-in".
  Slip at the start: `git status`/`log` ran in the user's repo folder **again** (no new lock).

- **2026-12-15, M7 T6d4** (offered cut in two by the session, a: the bars' dialogs in play, b:
  the visit's level-ups; **taken whole by the user**, the seam's stop not needed; the originals
  staged from the user's machine at the start). #1675 found merged. Built by two worker agents:
  part a (§7.54) the portrait's hero screen (`no_dismiss`), the right presses, the Upgrade with
  play's treasury (`MCL-STUB-202` lifted), the creature's steps and the remnant shared by both
  hosts, the gating and the cancel, `town-dialogs`; part b (§7.55) the level-ups from the
  engine's decisions at an opening and an entry (`MCL-STUB-201` lifted; an open level-up had
  refused the screen's commands; a build's visit `MCL-STUB-205`), `town-levels` on `levels-play`.
  Tests, check.sh twice (coverage 100 %), 65 drawn town sequences exact, the scoped verify; T6
  done; the PR.

- **2026-12-14/15, M7 T6d3** (offered cut in three, the hero screen and the right presses /
  the Upgrade / the level-ups; taken whole by the user; the originals staged from the user's
  machine at the start; a sandbox of two cores; two server stops, the second worker resumed from
  its transcript; the disk filled by `clients/target` and the ballast). #1664 found merged. Built
  by two worker agents: part A (§7.52) the hero screen from a portrait and the bars' right presses
  (quick view, the held creature dialog with the town), the replay's engine game given the kept
  armies and experience; part B (§7.53) the Upgrade's offer (the engine's `town_upgrades` and
  `upgrade_price`), its question and Yes, the visit's level-ups from the recording's offers.
  MCL-Q312 (the user: record it now): `castle-morale` recorded, the Brotherhood supersedes the
  Tavern (the engine's). `master` merged in twice. Tests, check.sh (coverage 0 missed), `drawn`
  (65 town sequences exact), the scoped verify; the PR.
